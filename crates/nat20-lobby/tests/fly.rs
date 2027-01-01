//! Tables on Fly, with a pretended Machines API that runs each game's Machine in this process
//! (CON-77, CON-104): the lobby makes one, a phone that knows only the link's key and a relay sits
//! down at it, and it goes when the phone is gone. No model, nothing off this machine.

use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    Json, Router,
    extract::{Path as UrlPath, Query, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use iroh_relay::server as relay_server;
use nat20_lobby::{
    Later, Lobby, LobbyConfig, Records,
    book::Book,
    fly::{Fly, FlyConfig},
    machine::{self, LOBBY_VAR, MachineConfig, ORDER_VAR, PASS_VAR},
    open::NotOpened,
    pass::Passes,
    routes,
    sign_in::SignedIn,
};
use nat20_runtime::{Heard, TableAddress, TableLine, Ways};
use nat20_seat_contract::{Language, OpenStory};
use nat20_table::{art::ArtRoots, remote::RemoteConfig};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

const KEY: &str = "0123456789abcdef0123456789abcdef";
const TOKEN: &str = "the-fly-token";

/// A Machine of the pretended Fly.
struct Made {
    asked: Value,
    state: &'static str,
    stop: CancellationToken,
}

/// The pretended Fly.
struct Cloud {
    dir: PathBuf,
    relay: iroh::RelayUrl,
    made: Mutex<BTreeMap<String, Made>>,
    /// Makes Machines whose game never starts.
    broken: bool,
    idle: Duration,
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
    fn seen(&self) -> Vec<(&'static str, Value)> {
        let made = self.made.lock().unwrap();
        made.values().map(|m| (m.state, m.asked.clone())).collect()
    }

    /// What the image of a game does on its Machine.
    async fn play(&self, id: &str, env: &Value, stop: CancellationToken) -> Result<(), String> {
        let said = |name: &str| env[name].as_str().unwrap().to_owned();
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
            home: self.dir.join(id),
            idle: self.idle,
        };
        machine::run(config, http(), stop).await
    }
}

fn http() -> reqwest::Client {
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
            state: "started",
            stop: stop.clone(),
        };
        made.insert(id.clone(), machine);
        id
    };
    let (there, of) = (cloud.clone(), id.clone());
    tokio::spawn(async move {
        if !there.broken
            && let Err(why) = there.play(&of, &asked["config"]["env"], stop).await
        {
            eprintln!("the Machine: {why}");
        }
        there.state(&of, "destroyed");
    });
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
            && m.asked["config"]["metadata"]["nat20_table"] == by["metadata.nat20_table"]
    });
    let listed = asked.map(|(id, m)| json!({"id": id, "state": m.state}));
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

/// Keeps nothing.
struct NoRecords;

impl Records for NoRecords {
    fn delete<'a>(&'a self, _: &'a str, _: Option<&'a str>) -> Later<'a, ()> {
        Box::pin(async { Ok(()) })
    }
}

/// The whole cloud on this machine.
struct World {
    dir: PathBuf,
    cloud: Arc<Cloud>,
    lobby_at: String,
    fly_at: String,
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

impl World {
    async fn new(name: &str, broken: bool, idle_s: u64) -> Self {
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
        });
        let api = Router::new()
            .route("/v1/apps/tables/machines", get(list).post(create))
            .route("/v1/apps/tables/machines/{id}/wait", get(wait))
            .route("/v1/apps/tables/machines/{id}/stop", post(stop))
            .with_state(cloud.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let fly_at = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, api).await.unwrap() });
        World {
            dir,
            cloud,
            lobby_at: String::new(),
            fly_at,
            _relay: relay,
        }
    }

    /// A lobby that starts new games from `image`.
    async fn lobby(&mut self, image: &str) -> Arc<Lobby> {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        self.lobby_at = format!("http://{}", listener.local_addr().unwrap());
        let passes = Passes::new(KEY).unwrap();
        let fly = FlyConfig {
            api: self.fly_at.clone(),
            app: "tables".into(),
            token: TOKEN.into(),
            image: image.into(),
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
            passes,
        };
        let fly = Arc::new(Fly::new(fly, http()));
        let lobby = Lobby::new(config, fly, Arc::new(NoRecords)).unwrap();
        let app = routes::serve(lobby.clone(), listener, CancellationToken::new());
        tokio::spawn(app);
        lobby
    }
}

/// The writers' content with the Mill offered.
fn offered(dir: &Path) -> PathBuf {
    let (from, to) = (nat20_table::pack::studio(), dir.join("studio"));
    if to.exists() {
        return to;
    }
    let (source, pack) = (
        from.join("scenarios/the_silent_mill"),
        to.join("scenarios/the_silent_mill"),
    );
    std::fs::create_dir_all(&pack).unwrap();
    let link = |from: PathBuf, to: PathBuf| std::os::unix::fs::symlink(from, to).unwrap();
    for shared in ["worlds", "characters", "lore"] {
        link(from.join(shared), to.join(shared));
    }
    for part in ["prose", "scenes"] {
        link(source.join(part), pack.join(part));
    }
    let text = std::fs::read(source.join("adventure.json")).unwrap();
    let mut skeleton: Value = serde_json::from_slice(&text).unwrap();
    skeleton["offer"] =
        json!({"order": 1, "line": "The mill has stopped.", "line_ru": "Мельница встала."});
    std::fs::write(pack.join("adventure.json"), skeleton.to_string()).unwrap();
    to
}

fn account(book: &Book, subject: &str) -> String {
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

fn new(request: &str) -> OpenStory {
    OpenStory::New {
        request: request.into(),
        adventure: "the_silent_mill".into(),
        hero: None,
        language: Language::En,
    }
}

/// Waits until `done`, for half a minute.
async fn until(what: &str, mut done: impl FnMut() -> bool) {
    for _ in 0..300 {
        if done() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("{what}: not in half a minute");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_plays_on_its_own_machine_until_it_is_gone() {
    let mut world = World::new("plays", false, 4).await;
    let lobby = world.lobby("registry.fly.io/tables@sha256:one").await;
    let reader = account(lobby.book(), "reader-subject");
    let opened = lobby.open(&reader, new("one")).await.unwrap();
    let story = opened.story.clone().unwrap();

    // The link names the Machine's own key, and the phone needs nothing but it and the relay.
    let link: url::Url = opened.link.parse().unwrap();
    let said: HashMap<_, _> = link.query_pairs().into_owned().collect();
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
    let Heard::Text(hello) = window.hear.recv().await.unwrap() else {
        panic!("the table closed")
    };
    let hello: Value = serde_json::from_str(&hello).unwrap();
    assert_eq!(hello["type"], "hello", "{hello}");

    // Asked again, it is the same table; a player who has one is given no second Machine.
    let same = OpenStory::Continue {
        story: story.clone(),
    };
    assert_eq!(lobby.open(&reader, same).await.unwrap(), opened);
    let (state, asked) = world.cloud.seen().remove(0);
    assert_eq!((world.cloud.seen().len(), state), (1, "started"));
    let config = &asked["config"];
    assert_eq!(config["image"], "registry.fly.io/tables@sha256:one");
    assert_eq!(
        (&config["auto_destroy"], &config["restart"]["policy"]),
        (&json!(true), &json!("no"))
    );
    // Fly is told nothing of who plays (spec R2), and the record names our own id.
    for private in ["reader-subject", "reader@example.org", "A Reader", TOKEN] {
        assert!(!asked.to_string().contains(private), "{private}");
    }

    // A build that comes out meanwhile is for new games only.
    let newer = world.lobby("registry.fly.io/tables@sha256:two").await;
    let other = account(newer.book(), "another");
    newer.open(&other, new("one")).await.unwrap();
    let images: Vec<Value> = world.cloud.seen().into_iter().map(|(_, a)| a).collect();
    assert_eq!(
        images[0]["config"]["image"],
        "registry.fly.io/tables@sha256:one"
    );
    assert_eq!(
        images[1]["config"]["image"],
        "registry.fly.io/tables@sha256:two"
    );
    assert_eq!(world.cloud.seen()[0].0, "started", "a deploy stops no game");

    // The phone is gone: so is the Machine, and the story waits on the list.
    phone.close().await;
    until("the Machines go", || {
        world
            .cloud
            .seen()
            .iter()
            .all(|(state, _)| *state == "destroyed")
    })
    .await;
    until("the tables are out of the book", || {
        lobby.book().tables().unwrap().is_empty()
    })
    .await;
    let listed = lobby.book().stories(&reader).unwrap();
    assert_eq!((listed.len(), &listed[0].id), (1, &story));
    let runs = world.dir.join("00000000000001/runs");
    let run = std::fs::read_dir(runs)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let record = std::fs::read(run.join("run.json")).unwrap();
    let record: Value = serde_json::from_slice(&record).unwrap();
    assert_eq!(record["account"], *reader);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_machine_that_falls_over_leaves_nothing() {
    let mut world = World::new("falls", true, 2).await;
    let lobby = world.lobby("registry.fly.io/tables@sha256:one").await;
    let reader = account(lobby.book(), "reader");
    let refused = lobby.open(&reader, new("one")).await.unwrap_err();
    assert!(
        matches!(&refused, NotOpened::Failed(why) if why.contains("ended")),
        "{refused:?}"
    );
    assert_eq!(lobby.book().tables().unwrap(), []);
    assert!(lobby.book().stories(&reader).unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_table_is_stopped_to_make_room_for_another_story() {
    let mut world = World::new("stops", false, 600).await;
    let lobby = world.lobby("registry.fly.io/tables@sha256:one").await;
    let reader = account(lobby.book(), "reader");
    lobby.open(&reader, new("one")).await.unwrap();
    lobby.open(&reader, new("two")).await.unwrap();
    let states: Vec<_> = world.cloud.seen().iter().map(|(s, _)| *s).collect();
    assert_eq!(states, ["destroyed", "started"]);
    assert_eq!(lobby.book().stories(&reader).unwrap().len(), 2);

    // A Machine that did not hear the answer says it is ready again.
    let held = lobby.book().tables().unwrap().remove(0);
    for (link, wanted) in [
        (held.link.unwrap(), true),
        ("nat20://cloud/other".into(), false),
    ] {
        let asked = http()
            .post(format!("{}/games/{}/ready", world.lobby_at, held.id))
            .bearer_auth(Passes::new(KEY).unwrap().of(&held.id))
            .json(&json!({"link": link}));
        let heard: Value = asked.send().await.unwrap().json().await.unwrap();
        assert_eq!(heard["wanted"], wanted);
    }

    // Nobody else speaks for a table.
    let table = lobby.book().tables().unwrap().remove(0).id;
    let passes = Passes::new(KEY).unwrap();
    for (pass, status) in [(passes.of("another"), 401), (passes.of(&table), 200)] {
        let url = format!("{}/games/{table}/left", world.lobby_at);
        let asked = http()
            .post(url)
            .bearer_auth(pass)
            .json(&json!({"place": "the yard"}));
        assert_eq!(asked.send().await.unwrap().status().as_u16(), status);
    }
    let listed = lobby.book().stories(&reader).unwrap();
    assert_eq!(listed[0].place.as_deref(), Some("the yard"));
}
