//! The whole cloud on this machine: a pretended Machines API that runs each game's Machine in this
//! process, a pretended S3, a relay and the lobby.

use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path as UrlPath, Query, State},
    http::{HeaderMap, StatusCode},
    routing::{delete, get, post},
};
use data_encoding::BASE64;
use iroh_relay::server as relay_server;
use nat20_lobby::{
    Lobby, LobbyConfig,
    book::Book,
    fly::{Fly, FlyConfig},
    machine::{self, LOBBY_VAR, MachineConfig, ORDER_VAR, PASS_VAR},
    pass::Passes,
    routes,
    s3::{Bucket, Kept},
    sign_in::SignedIn,
};
use nat20_runtime::{Heard, TableAddress, TableLine, TableWindow, Ways};
use nat20_table::{art::ArtRoots, remote::RemoteConfig};
use serde_json::{Value, json};
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;

pub const KEY: &str = "0123456789abcdef0123456789abcdef";
pub const TOKEN: &str = "the-fly-token";

/// A Machine of the pretended Fly.
struct Made {
    asked: Value,
    state: &'static str,
    stop: CancellationToken,
}

/// The pretended Fly.
pub struct Cloud {
    dir: PathBuf,
    relay: iroh::RelayUrl,
    made: Mutex<BTreeMap<String, Made>>,
    /// Makes Machines whose game never starts.
    broken: bool,
    idle: Duration,
    /// Set, the next Machine is made, and the answer that says so gets lost when this is told.
    pub loses: Mutex<Option<Arc<Notify>>>,
    /// The made heroes' folder of this process, where a test makes some.
    heroes: Option<PathBuf>,
}

type Fake = State<Arc<Cloud>>;

impl Cloud {
    fn state(&self, id: &str, state: &'static str) {
        let mut made = self.made.lock().unwrap();
        let machine = made.get_mut(id).unwrap();
        // What is gone stays gone, whoever still asks it to stop.
        if machine.state != "destroyed" {
            machine.state = state;
        }
    }

    /// The state and the request of every Machine there was.
    pub fn seen(&self) -> Vec<(&'static str, Value)> {
        let made = self.made.lock().unwrap();
        made.values().map(|m| (m.state, m.asked.clone())).collect()
    }

    /// What the image of a game does on its Machine.
    async fn play(&self, id: &str, env: &Value, stop: CancellationToken) -> Result<(), String> {
        let said = |name: &str| env[name].as_str().unwrap().to_owned();
        let home = self.dir.join(id);
        if let Some(heroes) = &self.heroes {
            // A new Machine's disk is empty. The table server finds its heroes by the
            // environment, which is one for all of this process.
            let _ = std::fs::remove_dir_all(heroes);
            std::fs::create_dir_all(heroes).unwrap();
            std::fs::create_dir_all(&home).unwrap();
            std::os::unix::fs::symlink(heroes, home.join("characters")).unwrap();
        }
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let config = MachineConfig {
            order: serde_json::from_str(&said(ORDER_VAR)).unwrap(),
            lobby: said(LOBBY_VAR),
            pass: said(PASS_VAR),
            remote: RemoteConfig {
                key: iroh::SecretKey::generate(),
                relay: self.relay.clone(),
                pass: "the-relay-pass".into(),
            },
            art: ArtRoots::of_studio(&nat20_table::pack::studio()),
            repo,
            home,
            idle: self.idle,
        };
        machine::run(config, http(), stop).await
    }
}

pub fn http() -> reqwest::Client {
    nat20_table::http::builder().no_proxy().build().unwrap()
}

fn allowed(headers: &HeaderMap) -> Result<(), StatusCode> {
    let good = headers["authorization"] == format!("Bearer {TOKEN}").as_str();
    good.then_some(()).ok_or(StatusCode::UNAUTHORIZED)
}

async fn create(
    State(cloud): Fake,
    headers: HeaderMap,
    Json(asked): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    allowed(&headers)?;
    let stop = CancellationToken::new();
    let id = {
        let mut made = cloud.made.lock().unwrap();
        let id = format!("{:014x}", made.len() + 1);
        let machine = Made {
            asked: asked.clone(),
            state: if asked["skip_launch"] == true {
                "created"
            } else {
                "started"
            },
            stop: stop.clone(),
        };
        made.insert(id.clone(), machine);
        id
    };
    if asked["skip_launch"] == true {
        return Ok(Json(json!({"id": id, "state": "created"})));
    }
    let (there, of) = (cloud.clone(), id.clone());
    tokio::spawn(async move {
        if !there.broken
            && let Err(why) = there.play(&of, &asked["config"]["env"], stop).await
        {
            eprintln!("the Machine: {why}");
        }
        there.state(&of, "destroyed");
    });
    let loses = cloud.loses.lock().unwrap().take();
    if let Some(lost) = loses {
        lost.notified().await;
        return Err(StatusCode::BAD_GATEWAY);
    }
    Ok(Json(json!({"id": id, "state": "created"})))
}

async fn list(
    State(cloud): Fake,
    headers: HeaderMap,
    Query(by): Query<HashMap<String, String>>,
) -> Result<Json<Value>, StatusCode> {
    allowed(&headers)?;
    let made = cloud.made.lock().unwrap();
    let asked = made.iter().filter(|(_, m)| {
        m.state != "destroyed"
            && by.iter().all(|(mark, value)| {
                let mark = mark.strip_prefix("metadata.").unwrap();
                m.asked["config"]["metadata"][mark] == *value
            })
    });
    let listed =
        asked.map(|(id, m)| json!({"id": id, "state": m.state, "config": m.asked["config"]}));
    Ok(Json(listed.collect()))
}

async fn wait(State(cloud): Fake, UrlPath(id): UrlPath<String>) -> StatusCode {
    for _ in 0..20 {
        if cloud.made.lock().unwrap()[&id].state == "destroyed" {
            return StatusCode::OK;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    StatusCode::REQUEST_TIMEOUT
}

async fn stop(State(cloud): Fake, UrlPath(id): UrlPath<String>, Json(how): Json<Value>) {
    assert_eq!(how["signal"], "SIGTERM");
    cloud.state(&id, "stopping");
    cloud.made.lock().unwrap()[&id].stop.cancel();
}

async fn destroy(State(cloud): Fake, UrlPath(id): UrlPath<String>) {
    cloud.state(&id, "destroyed");
}

/// The pretended S3: what lies there, by name.
pub type Objects = Arc<Mutex<BTreeMap<String, String>>>;

pub fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let (_, rest) = text.split_once(start).unwrap();
    rest.split_once(end).unwrap().0
}

/// Takes an upload whose name the form's own policy allows.
async fn put(State(objects): State<Objects>, body: String) -> StatusCode {
    let field = |name: &str| between(&body, &format!("name=\"{name}\"\r\n\r\n"), "\r\n--");
    let policy = BASE64.decode(field("policy").as_bytes()).unwrap();
    let policy: Value = serde_json::from_slice(&policy).unwrap();
    let folder = policy["conditions"][1][2].as_str().unwrap();
    assert!(field("key").starts_with(folder), "{}", field("key"));
    let piece = between(&body, "application/json\r\n\r\n", "\r\n--").to_owned();
    objects
        .lock()
        .unwrap()
        .insert(field("key").to_owned(), piece);
    StatusCode::NO_CONTENT
}

async fn names(
    State(objects): State<Objects>,
    Query(by): Query<HashMap<String, String>>,
) -> String {
    let objects = objects.lock().unwrap();
    let under = objects
        .keys()
        .filter(|name| name.starts_with(&by["prefix"]));
    under.map(|name| format!("<Key>{name}</Key>")).collect()
}

async fn get_one(
    State(objects): State<Objects>,
    UrlPath(name): UrlPath<String>,
) -> Result<String, StatusCode> {
    let object = objects.lock().unwrap().get(&name).cloned();
    object.ok_or(StatusCode::NOT_FOUND)
}

async fn delete_one(State(objects): State<Objects>, UrlPath(name): UrlPath<String>) -> StatusCode {
    objects.lock().unwrap().remove(&name);
    StatusCode::NO_CONTENT
}

/// The whole cloud on this machine.
pub struct World {
    pub dir: PathBuf,
    pub cloud: Arc<Cloud>,
    pub lobby_at: String,
    fly_at: String,
    pub objects: Objects,
    s3_at: String,
    _relay: relay_server::Server,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

async fn relay() -> (relay_server::Server, iroh::RelayUrl) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url: iroh::RelayUrl = format!("http://{}", listener.local_addr().unwrap())
        .parse()
        .unwrap();
    let mut relay = relay_server::RelayConfig::from_http_listener(listener).unwrap();
    relay.relay_urls = Some(relay_server::RelayUrls::new([url.clone()]).unwrap());
    let mut config = relay_server::ServerConfig::default();
    config.relay = Some(relay);
    (relay_server::Server::spawn(config).await.unwrap(), url)
}

/// Serves `app` on this machine and gives its address.
async fn serve(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    at
}

impl World {
    pub async fn new(name: &str, broken: bool, idle_s: u64) -> Self {
        let dir = std::env::temp_dir().join(format!("nat20-fly-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (relay, url) = relay().await;
        let cloud = Arc::new(Cloud {
            dir: dir.clone(),
            relay: url,
            made: Mutex::default(),
            broken,
            idle: Duration::from_secs(idle_s),
            loses: Mutex::default(),
            heroes: std::env::var_os("NAT20_CHARACTERS_DIR").map(PathBuf::from),
        });
        let api = Router::new()
            .route("/v1/apps/tables/machines", get(list).post(create))
            .route("/v1/apps/tables/machines/{id}/wait", get(wait))
            .route("/v1/apps/tables/machines/{id}/stop", post(stop))
            .route("/v1/apps/tables/machines/{id}", delete(destroy))
            .with_state(cloud.clone());
        let objects = Objects::default();
        let s3 = Router::new()
            .route("/", get(names).post(put))
            .route("/{*name}", get(get_one).delete(delete_one))
            .layer(DefaultBodyLimit::disable())
            .with_state(objects.clone());
        World {
            dir,
            cloud,
            lobby_at: String::new(),
            fly_at: serve(api).await,
            objects,
            s3_at: serve(s3).await,
            _relay: relay,
        }
    }

    /// A lobby that starts new games from `image`.
    pub async fn lobby(&mut self, image: &str) -> Arc<Lobby> {
        self.lobby_of(image, "the-wires").await
    }

    /// The same, of a build that speaks `wires`.
    pub async fn lobby_of(&mut self, image: &str, wires: &str) -> Arc<Lobby> {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        self.lobby_at = format!("http://{}", listener.local_addr().unwrap());
        let passes = Passes::new(KEY).unwrap();
        let fly = FlyConfig {
            api: self.fly_at.clone(),
            app: "tables".into(),
            token: TOKEN.into(),
            region: "iad".into(),
            memory_mb: 512,
            lobby: self.lobby_at.clone(),
            passes: passes.clone(),
            patience: Duration::from_secs(60),
            grace: Duration::from_secs(60),
        };
        let config = LobbyConfig {
            book: self.dir.join("lobby.sqlite"),
            studio: offered(&self.dir),
            max_tables: 8,
            keys: "http://127.0.0.1:9".into(),
            behind_fly: true,
            image: image.into(),
            wires: wires.into(),
            passes,
        };
        let fly = Arc::new(Fly::new(fly, http()));
        let kept = Kept {
            bucket: Bucket {
                at: self.s3_at.clone(),
                name: "stories".into(),
                region: "us-east-1".into(),
                key: "the-key".into(),
                secret: "the-secret".into(),
            },
            http: http(),
        };
        let lobby = Lobby::new(config, fly, Arc::new(kept)).unwrap();
        let app = routes::serve(lobby.clone(), listener, CancellationToken::new());
        tokio::spawn(app);
        lobby
    }
}

/// The writers' content with the Mill and the prologue offered.
fn offered(dir: &Path) -> PathBuf {
    let (from, to) = (nat20_table::pack::studio(), dir.join("studio"));
    if to.exists() {
        return to;
    }
    std::fs::create_dir_all(to.join("scenarios")).unwrap();
    let link = |from: PathBuf, to: PathBuf| std::os::unix::fs::symlink(from, to).unwrap();
    for shared in ["worlds", "characters", "lore"] {
        link(from.join(shared), to.join(shared));
    }
    for (order, pack) in ["the_silent_mill", "the_lodgers_birthday"]
        .iter()
        .enumerate()
    {
        let (from, to) = (
            from.join("scenarios").join(pack),
            to.join("scenarios").join(pack),
        );
        std::fs::create_dir(&to).unwrap();
        for part in ["prose", "scenes"] {
            link(from.join(part), to.join(part));
        }
        let text = std::fs::read(from.join("adventure.json")).unwrap();
        let mut skeleton: Value = serde_json::from_slice(&text).unwrap();
        skeleton["offer"] = json!({"order": order, "line": "A line.", "line_ru": "Строка."});
        std::fs::write(to.join("adventure.json"), skeleton.to_string()).unwrap();
    }
    to
}

pub fn account(book: &Book, subject: &str) -> String {
    book.keep_nonce(subject, 0).unwrap();
    let who = SignedIn {
        subject: subject.into(),
        nonce: subject.into(),
        email: Some("reader@example.org".into()),
        name: Some("A Reader".into()),
    };
    assert!(book.sign_up(&who, subject, 1).unwrap());
    book.account(subject, 2).unwrap().unwrap()
}

/// Waits until `done`, for half a minute.
pub async fn until(what: &str, mut done: impl FnMut() -> bool) {
    for _ in 0..300 {
        if done() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("{what}: not in half a minute");
}

/// What a table's link says.
pub fn of_link(link: &str) -> HashMap<String, String> {
    let link: url::Url = link.parse().unwrap();
    link.query_pairs().into_owned().collect()
}

/// A phone at the seat of `link`, and the table's hello.
pub async fn sit_down(link: &str) -> (TableLine, TableWindow, Value) {
    let said = of_link(link);
    let port = said["port"].parse().unwrap();
    let address = TableAddress::new(
        &said["peer"],
        &said["via"],
        &said["pass"],
        &said["host"],
        port,
    );
    let seat = format!("/table/{}/seat?token={}", said["table"], said["token"]);
    let phone = TableLine::dial(&address.unwrap(), Ways::RelayOnly)
        .await
        .unwrap();
    let mut window = phone.window(&seat).await.unwrap();
    let hello = heard(&mut window).await;
    assert_eq!(hello["type"], "hello", "{hello}");
    (phone, window, hello)
}

pub async fn heard(window: &mut TableWindow) -> Value {
    let Heard::Text(text) = window.hear.recv().await.unwrap() else {
        panic!("the table closed")
    };
    serde_json::from_str(&text).unwrap()
}
