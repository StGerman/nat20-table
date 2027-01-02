//! The lobby over HTTP, with a pretended host for its tables and a signer of its own (CON-73).
//! No model, no Fly, no OpenAI.
//!
//! `contract/seat/lobby/*.jsonl` (Rule 1) is replayed line by line: `{"lobby": {method, path,
//! token?, body?}, "answer": {status, body}}` is a request and its exact answer, and `{"full":
//! true}` lets no table start from there on. A `$NAME` in an answer is kept the first time and must
//! be the same after that; `$ID_TOKEN` is a sign-in of `oaiapp_phone` with the last `$NONCE`.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering::SeqCst},
    },
};

use axum::{Json, Router, routing::get};
use data_encoding::BASE64URL_NOPAD;
use nat20_lobby::{
    Games, Later, Lobby, LobbyConfig, Records,
    book::{Claim, Opening, Table},
    pass::Passes,
    routes,
};
use nat20_seat_contract::{GameOrder, GameStore, UploadForm};
use ring::signature::{RSA_PKCS1_SHA256, RsaKeyPair, RsaPublicKeyComponents};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

const CLIENT: &str = "oaiapp_phone";
const KEY: &str = "0123456789abcdef0123456789abcdef";

/// What happened, in order.
type Told = Arc<Mutex<Vec<String>>>;

/// A host that starts nothing and says so.
#[derive(Default)]
struct Pretend {
    told: Told,
    started: AtomicU32,
    running: Mutex<Vec<String>>,
    games: Mutex<Vec<GameOrder>>,
    /// What each game started from.
    images: Mutex<Vec<String>>,
    fails: AtomicBool,
}

impl Games for Pretend {
    fn start<'a>(&'a self, game: &'a GameOrder, image: &'a str) -> Later<'a, String> {
        Box::pin(async move {
            tokio::task::yield_now().await;
            if self.fails.load(SeqCst) {
                return Err("no Machine".into());
            }
            self.running.lock().unwrap().push(game.table.clone());
            self.games.lock().unwrap().push(game.clone());
            self.images.lock().unwrap().push(image.to_owned());
            let n = self.started.fetch_add(1, SeqCst) + 1;
            Ok(format!("fineprint://table?token={n}"))
        })
    }

    fn runs<'a>(&'a self, table: &'a str) -> Later<'a, bool> {
        Box::pin(async move { Ok(self.running.lock().unwrap().iter().any(|t| t == table)) })
    }

    fn all(&self) -> Later<'_, Vec<String>> {
        Box::pin(async move { Ok(self.running.lock().unwrap().clone()) })
    }

    fn stop<'a>(&'a self, table: &'a str) -> Later<'a, ()> {
        Box::pin(async move {
            tokio::task::yield_now().await;
            self.told.lock().unwrap().push("stopped".into());
            self.running.lock().unwrap().retain(|t| t != table);
            Ok(())
        })
    }
}

/// A store that keeps nothing and says what it is told to delete.
#[derive(Default)]
struct Shelf {
    told: Told,
    fails: AtomicBool,
}

impl Records for Shelf {
    fn store<'a>(&'a self, opening: &'a Opening) -> Later<'a, GameStore> {
        let number = opening.number;
        Box::pin(async move {
            let write = UploadForm {
                url: "https://store.example/".into(),
                folder: format!("accounts/a/s/{number}/"),
                fields: [("policy".into(), "signed".into())].into(),
            };
            let read = (1..number).map(|n| format!("https://store.example/{n}"));
            Ok(GameStore {
                write,
                read: read.collect(),
                hero: None,
            })
        })
    }

    fn delete<'a>(&'a self, _: &'a str, story: Option<&'a str>) -> Later<'a, ()> {
        Box::pin(async move {
            if self.fails.load(SeqCst) {
                return Err("the store does not answer".into());
            }
            let what = if story.is_some() { "story" } else { "account" };
            self.told.lock().unwrap().push(format!("{what} purged"));
            Ok(())
        })
    }
}

/// A signer of ID tokens with one of the keys in `tests/fixtures/`, made for these tests only.
struct Signer(RsaKeyPair);

impl Signer {
    fn of(key: &[u8]) -> Self {
        Signer(RsaKeyPair::from_pkcs8(key).unwrap())
    }

    fn openai() -> Self {
        Self::of(include_bytes!("fixtures/signer.der"))
    }

    fn sign(&self, head: &Value, claims: &Value) -> String {
        let part = |v: &Value| BASE64URL_NOPAD.encode(v.to_string().as_bytes());
        let signed = format!("{}.{}", part(head), part(claims));
        let mut signature = vec![0; self.0.public().modulus_len()];
        let random = ring::rand::SystemRandom::new();
        self.0
            .sign(
                &RSA_PKCS1_SHA256,
                &random,
                signed.as_bytes(),
                &mut signature,
            )
            .unwrap();
        format!("{signed}.{}", BASE64URL_NOPAD.encode(&signature))
    }

    fn keys(&self) -> Value {
        let public: RsaPublicKeyComponents<Vec<u8>> = self.0.public().into();
        let key = json!({"kty": "RSA", "kid": "one", "alg": "RS256", "use": "sig",
            "n": BASE64URL_NOPAD.encode(&public.n), "e": BASE64URL_NOPAD.encode(&public.e)});
        json!({"keys": [{"kty": "EC", "kid": "two", "crv": "P-256"}, key]})
    }
}

fn claims(subject: &str, nonce: &str) -> Value {
    let exp = jiff::Timestamp::now().as_second() + 3600;
    json!({"iss": "https://auth.openai.com", "sub": subject, "aud": [CLIENT], "exp": exp,
        "nonce": nonce, "email": "reader@example.org", "name": "A Reader"})
}

fn head() -> Value {
    json!({"alg": "RS256", "kid": "one", "typ": "JWT"})
}

/// The writers' content with the Mill and the prologue offered.
fn studio(dir: &Path) -> PathBuf {
    let (from, to) = (nat20_table::pack::studio(), dir.join("studio"));
    std::fs::create_dir_all(to.join("scenarios")).unwrap();
    for shared in ["worlds", "characters", "lore"] {
        std::os::unix::fs::symlink(from.join(shared), to.join(shared)).unwrap();
    }
    for (pack, offer) in [
        (
            "the_silent_mill",
            Some(
                json!({"order": 1, "line": "The mill has stopped.", "line_ru": "Мельница встала."}),
            ),
        ),
        (
            "the_lodgers_birthday",
            Some(json!({"order": 2, "line": "A first hour.", "line_ru": "Первый час."})),
        ),
        ("full_board", None),
    ] {
        let (source, folder) = (
            from.join("scenarios").join(pack),
            to.join("scenarios").join(pack),
        );
        std::fs::create_dir(&folder).unwrap();
        for part in ["prose", "scenes"] {
            std::os::unix::fs::symlink(source.join(part), folder.join(part)).unwrap();
        }
        let text = std::fs::read(source.join("adventure.json")).unwrap();
        let mut skeleton: Value = serde_json::from_slice(&text).unwrap();
        skeleton.as_object_mut().unwrap().remove("offer");
        if let Some(offer) = offer {
            skeleton["offer"] = offer;
        }
        std::fs::write(folder.join("adventure.json"), skeleton.to_string()).unwrap();
    }
    to
}

/// A lobby that runs on this machine, and everything it talks to.
struct House {
    dir: PathBuf,
    lobby: Arc<Lobby>,
    games: Arc<Pretend>,
    records: Arc<Shelf>,
    told: Told,
    at: String,
    http: reqwest::Client,
    stop: CancellationToken,
}

impl Drop for House {
    fn drop(&mut self) {
        self.stop.cancel();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

async fn listen(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    at
}

impl House {
    async fn open(name: &str, max_tables: u32) -> Self {
        let dir = std::env::temp_dir().join(format!("nat20-lobby-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let keys = Signer::openai().keys();
        let keys = listen(Router::new().route("/keys", get(|| async { Json(keys) }))).await;
        let told = Told::default();
        let games = Arc::new(Pretend {
            told: told.clone(),
            ..Default::default()
        });
        let records = Arc::new(Shelf {
            told: told.clone(),
            ..Default::default()
        });
        let config = LobbyConfig {
            book: dir.join("lobby.sqlite"),
            studio: studio(&dir),
            max_tables,
            keys: format!("{keys}/keys"),
            behind_fly: false,
            image: "now".into(),
            wires: "now-wires".into(),
            passes: Passes::new(KEY).unwrap(),
        };
        let lobby = Lobby::new(config, games.clone(), records.clone()).unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = format!("http://{}", listener.local_addr().unwrap());
        let stop = CancellationToken::new();
        tokio::spawn(routes::serve(lobby.clone(), listener, stop.clone()));
        let http = nat20_table::http::builder().no_proxy().build().unwrap();
        House {
            dir,
            lobby,
            games,
            records,
            told,
            at,
            http,
            stop,
        }
    }

    async fn ask(
        &self,
        method: &str,
        path: &str,
        token: &str,
        body: Option<&Value>,
    ) -> (u16, Value) {
        let url = format!("{}{path}", self.at);
        let mut request = self.http.request(method.parse().unwrap(), url);
        if !token.is_empty() {
            request = request.bearer_auth(token);
        }
        if let Some(body) = body {
            request = request.json(body);
        }
        let answer = request.send().await.unwrap();
        (answer.status().as_u16(), answer.json().await.unwrap())
    }

    async fn nonce(&self) -> String {
        let (_, body) = self.ask("GET", "/nonce", "", None).await;
        body["nonce"].as_str().unwrap().to_owned()
    }

    /// Signs `subject` up, or in again, and gives the account token.
    async fn sign_up(&self, subject: &str) -> String {
        let id_token = Signer::openai().sign(&head(), &claims(subject, &self.nonce().await));
        let body = json!({"id_token": id_token, "client_id": CLIENT});
        let (status, body) = self.ask("POST", "/signup", "", Some(&body)).await;
        assert_eq!(status, 200, "{body}");
        body["account_token"].as_str().unwrap().to_owned()
    }

    async fn begin(&self, token: &str, request: &str) -> (u16, Value) {
        let body = json!({"kind": "new", "request": request, "adventure": "the_silent_mill",
            "language": "en"});
        self.ask("POST", "/open", token, Some(&body)).await
    }

    async fn resume(&self, token: &str, story: &Value) -> (u16, Value) {
        let body = json!({"kind": "continue", "story": story});
        self.ask("POST", "/open", token, Some(&body)).await
    }

    /// The Machine of `table` says how it leaves, and its place is free.
    async fn left(&self, table: &str, left: &Value) {
        let pass = Passes::new(KEY).unwrap().of(table);
        let path = format!("/games/{table}/left");
        let (status, _) = self.ask("POST", &path, &pass, Some(left)).await;
        assert_eq!(status, 200);
        self.lobby.clear(table).await.unwrap();
    }

    /// The Machine of `table` gives the lobby a hero called `name`, whom its arrivals book made.
    async fn hero(&self, table: &str, name: &str) {
        let pass = Passes::new(KEY).unwrap().of(table);
        let hero = hero(name, false, false);
        let path = format!("/games/{table}/hero");
        let (status, _) = self.ask("POST", &path, &pass, Some(&hero)).await;
        assert_eq!(status, 200);
    }

    async fn heroes(&self, token: &str) -> Vec<Value> {
        let (_, body) = self.ask("GET", "/heroes", token, None).await;
        body["heroes"].as_array().unwrap().clone()
    }

    async fn stories(&self, token: &str) -> Vec<Value> {
        let (_, body) = self.ask("GET", "/stories", token, None).await;
        body["stories"].as_array().unwrap().clone()
    }
}

fn hero(name: &str, travelled: bool, dead: bool) -> Value {
    json!({"name": name, "species": "human", "trade": "fighter", "level": 1,
        "travelled": travelled, "dead": dead,
        "files": {"id": "wren", "files": {"build.json": "{}"}}})
}

/// Puts what is known in place of each `$NAME` in `value`.
fn filled(value: &Value, known: &HashMap<String, String>) -> Value {
    let mut text = value.to_string();
    for (name, value) in known {
        text = text.replace(name, value);
    }
    serde_json::from_str(&text).unwrap()
}

/// Whether `got` is `want`; a `$NAME` that is not known yet is from now on.
fn same(want: &Value, got: &Value, known: &mut HashMap<String, String>) -> bool {
    match (want, got) {
        (Value::String(name), Value::String(got)) if name.starts_with('$') => {
            *known.entry(name.clone()).or_insert_with(|| got.clone()) == *got
        }
        (Value::Object(want), Value::Object(got)) => {
            want.len() == got.len()
                && want
                    .iter()
                    .all(|(k, v)| got.get(k).is_some_and(|g| same(v, g, known)))
        }
        (Value::Array(want), Value::Array(got)) => {
            want.len() == got.len() && want.iter().zip(got).all(|(w, g)| same(w, g, known))
        }
        _ => want == got,
    }
}

async fn replay(path: &Path) {
    let name = path.file_stem().unwrap().to_string_lossy().into_owned();
    let house = House::open(&format!("fixture-{name}"), 1).await;
    // What the Machine of table `t1` shows.
    let pass = Passes::new(KEY).unwrap().of("t1");
    let mut known = HashMap::from([("$PASS".to_owned(), pass)]);
    for (index, line) in std::fs::read_to_string(path).unwrap().lines().enumerate() {
        let at = format!("{name}:{}", index + 1);
        let step: Value = serde_json::from_str(line).unwrap();
        if step.get("full").is_some() {
            let other = house.sign_up("another").await;
            assert_eq!(house.begin(&other, "theirs").await.0, 200);
            continue;
        }
        let call = filled(&step["lobby"], &known);
        let text = |key: &str| call[key].as_str().unwrap_or_default().to_owned();
        let (method, path, token) = (text("method"), text("path"), text("token"));
        let got = house.ask(&method, &path, &token, call.get("body")).await;
        let got = json!({"status": got.0, "body": got.1});
        assert!(same(&step["answer"], &got, &mut known), "{at}: got {got}");
        if path == "/nonce" {
            let token = Signer::openai().sign(&head(), &claims("reader", &known["$NONCE"]));
            known.insert("$ID_TOKEN".into(), token);
        }
    }
}

#[tokio::test]
async fn the_fixtures_replay_exactly() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contract/seat/lobby");
    let files = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path());
    let files: Vec<PathBuf> = files.collect();
    assert!(!files.is_empty());
    for file in files {
        replay(&file).await;
    }
}

/// Only a token OpenAI signed, for the client the app names, in time and with our nonce, signs
/// anybody up.
#[tokio::test]
async fn no_other_token_signs_anybody_up() {
    let house = House::open("tokens", 1).await;
    let ours = Signer::openai();
    let with = |claims: &Value, key: &str, value: Value| {
        let mut claims = claims.clone();
        claims[key] = value;
        claims
    };
    let good = claims("reader", &house.nonce().await);
    let stranger = Signer::of(include_bytes!("fixtures/stranger.der"));
    let unsigned = |claims: &Value| {
        let token = ours.sign(&json!({"alg": "none", "kid": "one"}), claims);
        token.rsplit_once('.').unwrap().0.to_owned() + "."
    };
    for (what, token) in [
        ("another's signature", stranger.sign(&head(), &good)),
        ("no signature", unsigned(&good)),
        (
            "another key",
            ours.sign(&json!({"alg": "RS256", "kid": "three"}), &good),
        ),
        (
            "an issuer like it",
            ours.sign(
                &head(),
                &with(&good, "iss", json!("https://auth.openai.com.example.org")),
            ),
        ),
        (
            "another client",
            ours.sign(&head(), &with(&good, "aud", json!("oaiapp_other"))),
        ),
        (
            "two clients, asked by the other",
            ours.sign(
                &head(),
                &with(
                    &with(&good, "aud", json!([CLIENT, "oaiapp_other"])),
                    "azp",
                    json!("oaiapp_other"),
                ),
            ),
        ),
        (
            "over",
            ours.sign(&head(), &with(&good, "exp", json!(1_700_000_000))),
        ),
        (
            "a nonce of its own",
            ours.sign(&head(), &with(&good, "nonce", json!("made-up"))),
        ),
        (
            "no nonce",
            ours.sign(&head(), &with(&good, "nonce", Value::Null)),
        ),
    ] {
        let body = json!({"id_token": token, "client_id": CLIENT});
        let (status, body) = house.ask("POST", "/signup", "", Some(&body)).await;
        assert_eq!(
            (status, &body["code"]),
            (401, &json!("bad_sign_in")),
            "{what}: {body}"
        );
    }
    assert_eq!(house.lobby.book().accounts().unwrap(), []);
    // None of them spent the nonce.
    let body = json!({"id_token": ours.sign(&head(), &good), "client_id": CLIENT});
    assert_eq!(house.ask("POST", "/signup", "", Some(&body)).await.0, 200);
}

/// Two devices of one player that ask for two stories at once leave one table running and both
/// stories on the list, and each story goes on from the table that played it last.
#[tokio::test]
async fn two_devices_leave_one_table_running() {
    let house = House::open("devices", 8).await;
    let (phone, tablet) = (house.sign_up("reader").await, house.sign_up("reader").await);
    let (one, two) = tokio::join!(house.begin(&phone, "one"), house.begin(&tablet, "two"));
    assert_eq!((one.0, two.0), (200, 200));
    assert_eq!(house.games.running.lock().unwrap().len(), 1);
    assert_eq!(house.stories(&phone).await.len(), 2);

    let runs = house
        .lobby
        .book()
        .tables()
        .unwrap()
        .remove(0)
        .story
        .unwrap();
    let rests = if one.1["story"] == *runs {
        &two.1
    } else {
        &one.1
    };
    assert_eq!(house.resume(&tablet, &rests["story"]).await.0, 200);
    assert_eq!(house.games.running.lock().unwrap().len(), 1);
    // Opened the second time, it writes apart from the first and reads what that left.
    let table = house.lobby.book().tables().unwrap().remove(0).id;
    let pass = Passes::new(KEY).unwrap().of(&table);
    let path = format!("/games/{table}/store");
    let (_, store) = house.ask("POST", &path, &pass, Some(&Value::Null)).await;
    assert_eq!(store["write"]["folder"], "accounts/a/s/2/");
    assert_eq!(store["read"], json!(["https://store.example/1"]));

    let account = house.lobby.book().accounts().unwrap().remove(0);
    assert_eq!(account.tables_opened, 3);
    assert_eq!(account.email.as_deref(), Some("reader@example.org"));
}

/// The cap counts tables over every account; one that is put away makes room.
#[tokio::test]
async fn a_full_host_says_so_until_a_table_is_put_away() {
    let house = House::open("full", 1).await;
    let (one, two) = (house.sign_up("one").await, house.sign_up("two").await);
    let story = house.begin(&one, "a").await.1["story"].clone();
    assert_eq!(house.begin(&two, "b").await.1["code"], "host_busy");
    // Their own table gives its place to another story of theirs.
    assert_eq!(house.begin(&one, "c").await.0, 200);
    assert_eq!(house.resume(&one, &story).await.0, 200);

    let table = house.lobby.book().tables().unwrap().remove(0).id;
    house.left(&table, &json!({"place": "the mill yard"})).await;
    let listed = house.stories(&one).await;
    let listed = listed.iter().find(|s| s["id"] == story).unwrap();
    assert_eq!(listed["place"], "the mill yard");
    assert_eq!(house.begin(&two, "b").await.0, 200);

    // A story that is over leaves the list, and does not open again.
    let table = house.lobby.book().tables().unwrap().remove(0);
    house.left(&table.id, &json!({"ended": true})).await;
    assert_eq!(house.stories(&two).await, Vec::<Value>::new());
    assert_eq!(
        house.resume(&two, &json!(table.story)).await.1["code"],
        "no_story"
    );
    assert_eq!(house.begin(&two, "b").await.1["code"], "no_story");

    // Nor does a deleted one, though nothing of it is left: a late copy of its request.
    let path = format!("/stories/{}", story.as_str().unwrap());
    assert_eq!(house.ask("DELETE", &path, &one, None).await.0, 200);
    assert_eq!(house.begin(&one, "a").await.1["code"], "no_story");
}

/// A table that did not start takes no place and no story; the same request begins the story later.
#[tokio::test]
async fn a_table_that_does_not_start_costs_nothing() {
    let house = House::open("fails", 1).await;
    let token = house.sign_up("reader").await;
    house.games.fails.store(true, SeqCst);
    let (status, body) = house.begin(&token, "one").await;
    assert_eq!((status, &body["code"]), (503, &json!("unavailable")));
    assert!(
        !body.to_string().contains("Machine"),
        "why is for the log: {body}"
    );
    assert_eq!(house.lobby.book().tables().unwrap(), []);
    assert!(house.stories(&token).await.is_empty());
    house.games.fails.store(false, SeqCst);
    assert_eq!(house.begin(&token, "one").await.0, 200);

    // The lobby went down while a table started: it is stopped before the next one.
    let book = house.lobby.book();
    let held = book
        .table(&book.accounts().unwrap()[0].id)
        .unwrap()
        .unwrap();
    book.gone(&held.id).unwrap();
    let lost = Table {
        id: "lost".into(),
        link: None,
        ..held
    };
    assert_eq!(book.claim(&lost, 1, 0).unwrap(), Claim::Yours);
    house.told.lock().unwrap().clear();
    assert_eq!(house.begin(&token, "one").await.0, 200);
    assert_eq!(*house.told.lock().unwrap(), ["stopped"]);
    assert_ne!(book.tables().unwrap()[0].id, "lost");
}

/// Decision 0141's order: nobody gets in, the table goes, then what is kept, and the account last. A
/// step that fails is taken again later, and the player may sign up anew meanwhile.
#[tokio::test]
async fn what_is_nobodys_is_stopped_and_what_is_gone_gives_its_place_back() {
    let house = House::open("tidy", 2).await;
    let (one, two) = (house.sign_up("one").await, house.sign_up("two").await);
    for token in [&one, &two] {
        assert_eq!(house.begin(token, "r").await.0, 200);
    }
    let held = house.lobby.book().tables().unwrap();
    let running = || house.games.running.lock().unwrap();
    // One Machine is lost, and one is there that the book does not know.
    running().retain(|table| *table == held[0].id);
    running().push("a-stray".into());
    house.lobby.tidy().await.unwrap();
    assert_eq!(*running(), [held[0].id.clone()]);
    assert_eq!(house.lobby.book().tables().unwrap(), held[..1]);
    // Its story is not lost with it.
    for token in [&one, &two] {
        assert_eq!(house.stories(token).await.len(), 1);
    }
}

/// A made hero is the account's (CON-144): in one story at a time, as the last one that ended left
/// them, and gone with the account.
#[tokio::test]
async fn a_hero_is_in_one_story_at_a_time() {
    let house = House::open("heroes", 8).await;
    let token = house.sign_up("reader").await;
    let table = || {
        house
            .games
            .games
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .table
            .clone()
    };
    let open = async |request: &str, adventure: &str, hero: &Value| {
        let body = json!({"kind": "new", "request": request, "adventure": adventure,
            "hero": hero, "language": "en"});
        house.ask("POST", "/open", &token, Some(&body)).await
    };
    let mut made = Vec::new();
    for name in ["Wren", "Hale"] {
        let visit = json!({"kind": "arrivals", "language": "en"});
        let (status, _) = house.ask("POST", "/open", &token, Some(&visit)).await;
        assert_eq!(status, 200);
        // Said twice, as after an answer that got lost, it is one hero; two visits may make two
        // of the same folder.
        house.hero(&table(), name).await;
        house.hero(&table(), name).await;
        house.left(&table(), &json!({"ended": true})).await;
        made.insert(0, house.heroes(&token).await[0]["id"].clone());
    }
    let listed = house.heroes(&token).await;
    assert_eq!((&listed[0]["name"], listed.len()), (&json!("Hale"), 2));
    assert!(house.stories(&token).await.is_empty());
    let (hale, wren) = (&made[0], &made[1]);

    // A table that did not open holds nobody.
    house.games.fails.store(true, SeqCst);
    assert_eq!(open("lost", "the_silent_mill", wren).await.0, 503);
    house.games.fails.store(false, SeqCst);
    let (status, opened) = open("one", "the_lodgers_birthday", wren).await;
    assert_eq!(status, 200, "{opened}");
    assert_eq!(house.heroes(&token).await[1]["story"], opened["story"]);
    assert_eq!(house.stories(&token).await[0]["hero"], "Wren");
    let pass = Passes::new(KEY).unwrap().of(&table());
    let path = format!("/games/{}/store", table());
    let (_, store) = house.ask("POST", &path, &pass, None).await;
    assert_eq!(store["hero"]["files"]["build.json"], "{}");
    let (status, refused) = open("two", "the_silent_mill", wren).await;
    assert_eq!((status, &refused["code"]), (409, &json!("hero_busy")));
    // Nor does it come back for a hero who has gone into another story since.
    let (status, refused) = open("lost", "the_silent_mill", wren).await;
    assert_eq!((status, &refused["code"]), (409, &json!("hero_busy")));
    assert_eq!(house.stories(&token).await.len(), 1);

    // The story over, the hero is as it left them: not for a first adventure any more.
    let ended = |name, dead| json!({"ended": true, "hero": hero(name, true, dead)});
    house.left(&table(), &ended("Wren", false)).await;
    let (status, _) = open("three", "the_lodgers_birthday", wren).await;
    assert_eq!(status, 404);
    assert_eq!(open("four", "the_silent_mill", wren).await.0, 200);
    house.left(&table(), &ended("Wren", true)).await;
    let living = house.heroes(&token).await;
    assert_eq!((&living[0]["id"], living.len()), (hale, 1));

    // A story deleted while its Machine says how it ended leaves the hero as they were before it.
    let (_, opened) = open("five", "the_lodgers_birthday", hale).await;
    let book = house.lobby.book();
    let account = &book.accounts().unwrap()[0].id;
    let story = opened["story"].as_str().unwrap();
    assert!(book.delete_story(account, story).unwrap());
    house.left(&table(), &ended("Hale", true)).await;
    house.lobby.finish_deletions().await.unwrap();
    assert_eq!(house.heroes(&token).await, living);

    // Nobody else's, and nobody's once the account is gone.
    let other = house.sign_up("another").await;
    assert!(house.heroes(&other).await.is_empty());
    let (_, done) = house.ask("DELETE", "/account", &token, None).await;
    assert_eq!(done["done"], true);
    let again = house.sign_up("reader").await;
    assert!(house.heroes(&again).await.is_empty());
}

#[tokio::test]
async fn an_account_is_deleted_in_order_and_to_the_end() {
    let house = House::open("deletion", 8).await;
    let token = house.sign_up("reader").await;
    assert_eq!(house.begin(&token, "one").await.0, 200);
    house.records.fails.store(true, SeqCst);
    let (status, body) = house.ask("DELETE", "/account", &token, None).await;
    assert_eq!((status, body), (200, json!({"done": false})));
    assert_eq!(*house.told.lock().unwrap(), ["stopped"]);
    assert_eq!(house.begin(&token, "two").await.1["code"], "no_account");

    let again = house.sign_up("reader").await;
    assert!(house.stories(&again).await.is_empty());
    let marked: Vec<_> = house.lobby.book().accounts().unwrap();
    let marked: Vec<_> = marked.iter().filter(|a| a.deleting).collect();
    assert_eq!(
        (marked.len(), &marked[0].email, &marked[0].name),
        (1, &None, &None)
    );

    house.records.fails.store(false, SeqCst);
    house.lobby.finish_deletions().await.unwrap();
    assert_eq!(*house.told.lock().unwrap(), ["stopped", "account purged"]);
    assert_eq!(house.lobby.book().accounts().unwrap().len(), 1);
    assert_eq!(house.lobby.book().deleting().unwrap(), []);
}

/// What opens an account is in no file of the lobby's: not its token, not the sign-in's.
#[tokio::test]
async fn no_token_is_written_down() {
    let house = House::open("secrets", 8).await;
    let id_token = Signer::openai().sign(&head(), &claims("reader", &house.nonce().await));
    let body = json!({"id_token": id_token, "client_id": CLIENT});
    let (_, body) = house.ask("POST", "/signup", "", Some(&body)).await;
    let token = body["account_token"].as_str().unwrap();
    assert_eq!(house.begin(token, "one").await.0, 200);
    let mut read = 0;
    for file in std::fs::read_dir(&house.dir).unwrap() {
        let file = file.unwrap().path();
        if !file.is_file() {
            continue;
        }
        let bytes = std::fs::read(&file).unwrap();
        let holds = |secret: &str| bytes.windows(secret.len()).any(|w| w == secret.as_bytes());
        let signature = id_token.rsplit('.').next().unwrap();
        for secret in [token, signature, "Bearer"] {
            assert!(!holds(secret), "{} holds a secret", file.display());
        }
        read += bytes.len();
    }
    assert!(read > 0, "the book is there");
}
