//! A table over iroh (CON-101, `docs/design/iroh-transport-design.md` §3): a phone that knows only
//! the server's key and a relay, here one of our own on `127.0.0.1`, sits at the table, sees its
//! pictures, runs its agents, and finds neither the relay wire nor `/admin` there. No model, nothing
//! off this machine.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use iroh::{RelayUrl, SecretKey};
use iroh_relay::server::{self as relay_server, Access, AccessControl, ClientRequest};
use nat20_phone::{PhoneTable, TableLink};
use nat20_runtime::{Heard, LineError, Pack, TableAddress, TableLine, TableWindow, Ways};
use nat20_seat_contract::PACK_VERSIONS;
use nat20_table::{
    art::ArtRoots,
    remote::{self, RemoteConfig},
    server,
};
use serde_json::{Value, json};

const ADMIN: &str = "0123456789abcdef0123456789abcdef";
const PASS: &str = "the-relay-pass";
const PICTURE: &str = "places/wend/green.jpg";

/// As large as a place's picture: it crosses the relay in many pieces.
fn picture() -> Vec<u8> {
    (0..318_000u32).map(|i| (i % 251) as u8).collect()
}

/// Admits who has the pass, as our relay on Fly does (`access.shared_token`).
#[derive(Debug)]
struct PassOnly;

impl AccessControl for PassOnly {
    async fn on_connect(&self, request: &ClientRequest) -> Access {
        if request.auth_token().as_deref() == Some(PASS) {
            Access::Allow
        } else {
            Access::Deny { reason: None }
        }
    }
}

async fn relay() -> (relay_server::Server, RelayUrl) {
    // Taken first, since the relay names its own address in the handshake.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url: RelayUrl = format!("http://{}", listener.local_addr().unwrap())
        .parse()
        .unwrap();
    let mut relay = relay_server::RelayConfig::from_http_listener(listener).unwrap();
    relay.access = Arc::new(PassOnly);
    relay.relay_urls = Some(relay_server::RelayUrls::new([url.clone()]).unwrap());
    let mut config = relay_server::ServerConfig::default();
    config.relay = Some(relay);
    let server = relay_server::Server::spawn(config).await.unwrap();
    (server, url)
}

/// One test's own folder for its runs.
fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("nat20-remote-{name}-{}", std::process::id()))
}

/// A server on this machine that phones reach through `relay`, with one picture on disk.
async fn table_server(relay: &RelayUrl, name: &str) -> server::Running {
    let root = scratch(name);
    let pictures = root.join("worlds/wend/places/pictures");
    std::fs::create_dir_all(&pictures).unwrap();
    std::fs::write(pictures.join("green.jpg"), picture()).unwrap();
    server_of(relay, root.clone(), ArtRoots::of_studio(&root), &root).await
}

/// A server on this machine over the content of `repo`, its runs in `root`.
async fn server_of(relay: &RelayUrl, repo: PathBuf, art: ArtRoots, root: &Path) -> server::Running {
    server::start(config_of(relay, repo, art, root))
        .await
        .unwrap()
}

fn config_of(relay: &RelayUrl, repo: PathBuf, art: ArtRoots, root: &Path) -> server::ServerConfig {
    server::ServerConfig {
        bind: [127, 0, 0, 1].into(),
        port: 0,
        link_host: "127.0.0.1".into(),
        admin_token: ADMIN.into(),
        art,
        repo,
        runs: root.join("runs"),
        token_file: None,
        traces: None,
        stories: None,
        account: None,
        stall_rounds: None,
        remote: Some(RemoteConfig {
            key: SecretKey::generate(),
            relay: relay.clone(),
            pass: PASS.into(),
        }),
    }
}

/// A UDP port held on this machine whose TCP twin is free. Below the ports the system hands out
/// by itself, so no other test's connection can take the TCP one in between.
fn taken_for_udp() -> std::net::UdpSocket {
    let held = |port: u16| {
        let udp = std::net::UdpSocket::bind(("127.0.0.1", port)).ok()?;
        std::net::TcpListener::bind(("127.0.0.1", port)).ok()?;
        Some(udp)
    };
    (20_000..30_000).find_map(held).expect("a free port")
}

#[tokio::test]
async fn a_server_that_cannot_open_the_way_from_outside_frees_its_port_for_the_home_network() {
    // `nat20 serve` starts again without the endpoint then, on the port it was given.
    let taken = taken_for_udp();
    let root = scratch("taken");
    let relay = "http://127.0.0.1:9".parse().unwrap();
    let mut config = config_of(&relay, root.clone(), ArtRoots::of_studio(&root), &root);
    config.port = taken.local_addr().unwrap().port();
    assert!(server::start(config.clone()).await.is_err());
    config.remote = None;
    let running = server::start(config.clone()).await.unwrap();
    assert_eq!(running.addr.port(), config.port);
    running.stop.cancel();
    running.done.await.unwrap().unwrap();
}

/// A server on this machine over this checkout, so it opens the real adventures and the book.
async fn checkout_server(relay: &RelayUrl, name: &str) -> server::Running {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let art = ArtRoots::of_studio(&nat20_table::pack::studio_of(&repo));
    server_of(relay, repo, art, &scratch(name)).await
}

/// Opens a replayed table and gives its link.
async fn open_table(port: u16, tape: &str) -> url::Url {
    let tape = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contract/seat")
        .join(tape);
    open(port, json!({"kind": "replay", "tape": tape, "pace_ms": 0})).await
}

/// Opens a table of `source` and gives its link.
async fn open(port: u16, source: Value) -> url::Url {
    let opened: Value = nat20_table::http::builder()
        .no_proxy()
        .build()
        .unwrap()
        .post(format!("http://127.0.0.1:{port}/admin/tables"))
        .bearer_auth(ADMIN)
        .json(&json!({"source": source}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    opened["link"].as_str().unwrap().parse().unwrap()
}

fn said(link: &url::Url, name: &str) -> String {
    let (_, value) = link.query_pairs().find(|(n, _)| n == name).unwrap();
    value.into_owned()
}

fn address(link: &url::Url) -> TableAddress {
    let port = said(link, "port").parse().unwrap();
    let [peer, via, pass, host] = ["peer", "via", "pass", "host"].map(|name| said(link, name));
    TableAddress::new(&peer, &via, &pass, &host, port).unwrap()
}

/// A phone somewhere else: it has the link and no way to the server but the relay.
async fn dial(link: &url::Url) -> TableLine {
    TableLine::dial(&address(link), Ways::RelayOnly)
        .await
        .unwrap()
}

/// The next message, or the code the wire ended with.
async fn next(window: &mut TableWindow) -> Result<Value, Option<u16>> {
    let heard = tokio::time::timeout(Duration::from_secs(10), window.hear.recv())
        .await
        .expect("the table said nothing for 10 s");
    match heard.expect("a wire says how it ended") {
        Heard::Text(text) => Ok(serde_json::from_str(&text).unwrap()),
        Heard::Closed(code) => Err(code),
    }
}

async fn refusal(phone: &TableLine, path: &str) -> LineError {
    phone.window(path).await.unwrap_err()
}

#[tokio::test]
async fn a_phone_elsewhere_plays_a_scene_and_sees_its_picture() {
    let (_relay, url) = relay().await;
    let running = table_server(&url, "scene").await;
    let link = open_table(running.addr.port(), "goldens/place-pictures-ru.tape.jsonl").await;
    let token = said(&link, "token");
    let phone = dial(&link).await;
    let path = format!("/table/t1/seat?token={token}");
    let art = format!("/table/t1/art/{PICTURE}");

    let mut seat = phone.window(&path).await.unwrap();
    assert_eq!(next(&mut seat).await.unwrap()["type"], "hello");
    let mut last = 0;
    loop {
        let message = next(&mut seat).await.unwrap();
        last = message["seq"].as_u64().unwrap_or(last);
        if message.to_string().contains(PICTURE) {
            break;
        }
    }
    let shown = phone.get(&art, &token, None).await.unwrap();
    assert_eq!(shown.status, 200);
    assert!(shown.body == picture(), "{} bytes came", shown.body.len());
    let kept = phone.get(&art, &token, shown.etag.as_deref()).await;
    assert_eq!(kept.unwrap().status, 304);
    assert_eq!(phone.get(&art, "0000", None).await.unwrap().status, 401);

    // The phone's app closes and comes back: a new connection goes on after what it had.
    phone.close().await;
    while next(&mut seat).await.is_ok() {}
    let phone = dial(&link).await;
    let mut seat = phone.window(&path).await.unwrap();
    assert_eq!(next(&mut seat).await.unwrap()["type"], "hello");
    let resume = json!({"type": "resume", "seq": last - 1}).to_string();
    seat.say.send(resume).await.unwrap();
    let again = next(&mut seat).await.unwrap();
    assert_eq!(again["seq"], json!(last), "{again}");

    running.stop.cancel();
    running.done.await.unwrap().unwrap();
    assert_eq!(phone.window(&path).await.unwrap_err(), LineError::Lost);
}

#[tokio::test]
async fn no_model_call_and_no_admin_answer_over_iroh() {
    let (_relay, url) = relay().await;
    let running = table_server(&url, "refused").await;
    let link = open_table(running.addr.port(), "replay-tape.jsonl").await;
    let token = said(&link, "token");
    let phone = dial(&link).await;

    let seat = |token: &str| format!("/table/t1/seat?token={token}");
    assert_eq!(
        refusal(&phone, &seat("0000")).await,
        LineError::Refused(401)
    );
    // Model calls and the server's own routes are not on this side, whatever the token.
    let relay_wire = format!("/table/t1/relay?relay={token}");
    assert_eq!(refusal(&phone, &relay_wire).await, LineError::Refused(404));
    // A replay has no agents to run.
    let agents = format!("/table/t1/agents?relay={token}");
    assert_eq!(refusal(&phone, &agents).await, LineError::Refused(401));
    for path in ["/admin/tables", "/admin/heroes"] {
        assert_eq!(phone.get(path, ADMIN, None).await.unwrap().status, 404);
    }

    // A frame past the seat's bound drops that window, never the connection or the table.
    let mut window = phone.window(&seat(&token)).await.unwrap();
    assert_eq!(next(&mut window).await.unwrap()["type"], "hello");
    window.say.send("x".repeat(65 * 1024)).await.unwrap();
    while next(&mut window).await.is_ok() {}
    let mut window = phone.window(&seat(&token)).await.unwrap();
    assert_eq!(next(&mut window).await.unwrap()["type"], "hello");

    // A second window takes the seat, and the first hears why it went.
    let _second = phone.window(&seat(&token)).await.unwrap();
    let code = loop {
        if let Err(code) = next(&mut window).await {
            break code;
        }
    };
    assert_eq!(code, Some(4001));

    running.stop.cancel();
    running.done.await.unwrap().unwrap();
}

#[tokio::test]
async fn a_check_from_outside_says_whether_a_phone_elsewhere_reaches_the_table() {
    let (_relay, url) = relay().await;
    let root = scratch("check");
    let mut config = config_of(&url, root.clone(), ArtRoots::of_studio(&root), &root);
    let running = server::start(config.clone()).await.unwrap();
    let link = open_table(running.addr.port(), "replay-tape.jsonl").await;

    // A seated phone keeps its seat through the check.
    let phone = dial(&link).await;
    let path = format!("/table/t1/seat?token={}", said(&link, "token"));
    let mut seat = phone.window(&path).await.unwrap();
    assert_eq!(next(&mut seat).await.unwrap()["type"], "hello");
    remote::reach(link.as_str()).await.unwrap();
    assert!(next(&mut seat).await.is_ok());

    let wrong = link.as_str().replace(&said(&link, "token"), "0000");
    let why = remote::reach(&wrong).await.unwrap_err();
    assert!(why.contains("401"), "{why}");
    running.stop.cancel();
    running.done.await.unwrap().unwrap();
    let why = remote::reach(link.as_str()).await.unwrap_err();
    assert!(why.contains("does not answer"), "{why}");

    config.remote = None;
    let running = server::start(config).await.unwrap();
    let link = open_table(running.addr.port(), "replay-tape.jsonl").await;
    let why = remote::reach(link.as_str()).await.unwrap_err();
    assert!(why.contains("this network only"), "{why}");
    running.stop.cancel();
    running.done.await.unwrap().unwrap();
}

#[tokio::test]
async fn a_phone_away_goes_through_the_relay_past_the_silent_home_address() {
    let (_relay, url) = relay().await;
    let running = table_server(&url, "away").await;
    let link = open_table(running.addr.port(), "replay-tape.jsonl").await;
    let [peer, via, pass] = ["peer", "via", "pass"].map(|name| said(&link, name));
    // The link's host is the Mac's address at home. On another network nothing answers there.
    let to = TableAddress::new(&peer, &via, &pass, "192.0.2.1", 8765).unwrap();
    let phone = TableLine::dial(&to, Ways::Any).await.unwrap();
    phone.close().await;
    running.stop.cancel();
    running.done.await.unwrap().unwrap();
}

#[tokio::test]
async fn a_dial_that_fails_says_what_the_relay_did() {
    let (_relay, url) = relay().await;
    let nobody = SecretKey::generate().public().to_string();
    let why = |via: RelayUrl, pass: &'static str| {
        let to = TableAddress::new(&nobody, via.as_str(), pass, "table.local", 8765).unwrap();
        async move {
            let failed = TableLine::dial(&to, Ways::RelayOnly).await;
            failed.unwrap_err().to_string()
        }
    };
    let off = "http://127.0.0.1:9".parse().unwrap();
    let (absent, refused, off) = tokio::join!(
        why(url.clone(), PASS),
        why(url, "a-wrong-pass"),
        why(off, PASS)
    );
    assert!(absent.ends_with("the relay: connected"), "{absent}");
    assert!(refused.contains("denied our authentication"), "{refused}");
    assert!(!refused.contains("a-wrong-pass"), "{refused}");
    assert!(off.contains("the relay: not found, 127.0.0.1: "), "{off}");
}

#[tokio::test]
async fn a_phone_at_home_needs_no_relay() {
    let nobody: RelayUrl = "http://127.0.0.1:9".parse().unwrap();
    let running = table_server(&nobody, "home").await;
    let link = open_table(running.addr.port(), "replay-tape.jsonl").await;
    let phone = TableLine::dial(&address(&link), Ways::Any).await.unwrap();
    let path = format!("/table/t1/seat?token={}", said(&link, "token"));
    let mut seat = phone.window(&path).await.unwrap();
    assert_eq!(next(&mut seat).await.unwrap()["type"], "hello");
    phone.close().await;
    running.stop.cancel();
    running.done.await.unwrap().unwrap();
}

/// The arrivals book is visited from any network (CON-129): its clerk thinks on the phone like the
/// Narrator, and his first question stands on the page with the answers he wrote for it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_phone_elsewhere_visits_the_clerks_book() {
    let (_relay, url) = relay().await;
    let running = checkout_server(&url, "clerk").await;
    let link = open(running.addr.port(), json!({"kind": "arrivals"})).await;
    let phone = dial(&link).await;
    let (mut agents, welcome) = agents_of(&phone, &link).await;
    let mut seat = phone
        .window(&format!("/table/t1/seat?token={}", said(&link, "token")))
        .await
        .unwrap();
    let resume = json!({"type": "resume", "seq": 0}).to_string();
    seat.say.send(resume).await.unwrap();

    let wake = next(&mut agents).await.unwrap();
    assert_eq!(
        (&wake["agent"], &wake["kind"]),
        (&json!("clerk"), &json!("book"))
    );
    let path = format!("/table/t1/pack/{}", welcome["pack"].as_str().unwrap());
    let pack = phone.get(&path, &said(&link, "relay"), None).await.unwrap();
    let pack = Pack::read(welcome["pack"].as_str().unwrap(), &pack.body).unwrap();
    let clerk = &pack.setup("clerk").expect("the clerk").config;
    assert!(
        clerk
            .system_prompt
            .contains("You are the clerk of the arrivals book")
    );

    let names = ["Ann", "Corwin Ash", "Old Peg"].map(|name| json!({"text": name}));
    let choose = json!({"move": "ask:name", "answers": names}).to_string();
    let calls = json!([{"op": 1, "name": "choose", "arguments": choose}]);
    let made = json!({"type": "tool_calls", "epoch": welcome["epoch"], "wake": wake["wake"], "calls": calls});
    agents.say.send(made.to_string()).await.unwrap();
    let answered = next(&mut agents).await.unwrap();
    assert_eq!(answered["results"][0]["settles_as"], "choose", "{answered}");
    while !next(&mut seat)
        .await
        .unwrap()
        .to_string()
        .contains("Corwin Ash")
    {}

    running.stop.cancel();
    running.done.await.unwrap().unwrap();
    let _ = std::fs::remove_dir_all(scratch("clerk"));
}

/// The agents' wire of the table at `link`, taken over by `phone`, and the table's `welcome`.
async fn agents_of(phone: &TableLine, link: &url::Url) -> (TableWindow, Value) {
    let path = format!("/table/t1/agents?relay={}", said(link, "relay"));
    let mut agents = phone.window(&path).await.unwrap();
    let id = nat20_runtime::wires::agent();
    let hello =
        json!({"type": "hello", "wire": id.version, "hash": id.hash, "pack": PACK_VERSIONS});
    agents.say.send(hello.to_string()).await.unwrap();
    let welcome = next(&mut agents).await.unwrap();
    assert_eq!(welcome["type"], "welcome");
    (agents, welcome)
}

/// The phone runs the table's agents from any network (CON-96): the Narrator's wake comes to it,
/// the narration it sends back is told at its seat, and nothing asks the relay for a model.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_phone_elsewhere_runs_the_tables_agents() {
    let (_relay, url) = relay().await;
    let running = checkout_server(&url, "agents").await;
    let mill = json!({"kind": "adventure", "adventure": "the_silent_mill"});
    let link = open(running.addr.port(), mill).await;
    let phone = dial(&link).await;
    let seat = format!("/table/t1/seat?token={}", said(&link, "token"));
    let wrong = format!("/table/t1/agents?relay={}", said(&link, "token"));
    assert_eq!(refusal(&phone, &wrong).await, LineError::Refused(401));

    let (mut agents, welcome) = agents_of(&phone, &link).await;
    the_pack_comes_with_the_agents_token(&phone, &link, welcome["pack"].as_str().unwrap()).await;
    let epoch = &welcome["epoch"];
    let mut seat = phone.window(&seat).await.unwrap();
    seat.say
        .send(json!({"type": "resume", "seq": 0}).to_string())
        .await
        .unwrap();

    // The Narrator opens the scene, and the phone thinks for them.
    let wake = next(&mut agents).await.unwrap();
    assert_eq!(
        (&wake["type"], &wake["agent"]),
        (&json!("wake"), &json!("dm"))
    );
    assert_eq!(wake["kind"], "scene_open");
    let line = "The wheel stands still.";
    let narrate = json!({"audience": "table", "text": line}).to_string();
    let calls = json!([{"op": 1, "name": "narrate", "arguments": narrate}]);
    let made = json!({"type": "tool_calls", "epoch": epoch, "wake": wake["wake"], "calls": calls});
    agents.say.send(made.to_string()).await.unwrap();
    let answered = next(&mut agents).await.unwrap();
    assert_eq!(answered["type"], "tool_results", "{answered}");
    assert_eq!(answered["results"][0]["is_error"], false, "{answered}");
    while !next(&mut seat).await.unwrap().to_string().contains(line) {}

    running.stop.cancel();
    running.done.await.unwrap().unwrap();
    let _ = std::fs::remove_dir_all(scratch("agents"));
}

/// The pack `welcome` named opens to the token that runs the agents alone, and the phone's runtime
/// reads the Narrator from it.
async fn the_pack_comes_with_the_agents_token(phone: &TableLine, link: &url::Url, id: &str) {
    let path = format!("/table/t1/pack/{id}");
    let token = said(link, "relay");
    let answer = phone.get(&path, &token, None).await.unwrap();
    assert_eq!(answer.status, 200);
    let pack = Pack::read(id, &answer.body).expect("a pack the runtime can use");
    let narrator = pack.setup("dm").expect("the Narrator");
    assert!(narrator.config.system_prompt.contains("Osric"));
    assert_eq!(
        phone
            .get(&path, &said(link, "token"), None)
            .await
            .unwrap()
            .status,
        401
    );
    let another = format!("/table/t1/pack/{}", "0".repeat(64));
    assert_eq!(phone.get(&another, &token, None).await.unwrap().status, 404);
}

/// The app's end of the agents' calls: it says `hello` and gives the next call's id and body.
struct App {
    calls: TableWindow,
}

impl App {
    /// The app in front, its player signed in.
    async fn signed_in(phone: &PhoneTable) -> Self {
        let mut calls = phone.calls().await;
        let id = nat20_runtime::wires::relay();
        let hello = json!({"type": "hello", "wire": id.version, "hash": id.hash});
        calls.say.send(hello.to_string()).await.unwrap();
        assert_eq!(next(&mut calls).await.unwrap()["type"], "welcome");
        App { calls }
    }

    async fn call(&mut self) -> Value {
        let call = next(&mut self.calls).await.unwrap();
        assert_eq!(call["type"], "call", "{call}");
        call
    }

    /// Answers a call as OpenAI would, with one item.
    async fn answer(&mut self, call: &Value, item: Value) {
        let data = json!({"type": "response.completed", "response": {"output": [item]}});
        let id = &call["id"];
        let event = json!({"type": "event", "id": id, "data": data.to_string()});
        let done = json!({"type": "done", "id": id, "status": 200});
        for frame in [event, done] {
            self.calls.say.send(frame.to_string()).await.unwrap();
        }
    }
}

/// The app at `link`'s table; `keep` is the phone's folder for its agents.
fn phone_table(link: &url::Url, keep: &Path) -> (PhoneTable, tokio::sync::oneshot::Receiver<u16>) {
    PhoneTable::new(TableLink {
        to: address(link),
        ways: Ways::RelayOnly,
        table: said(link, "table"),
        seat: said(link, "token"),
        agents: Some(said(link, "relay")),
        keep: keep.into(),
    })
}

/// The app's Rust half at a real table (CON-98): the Narrator thinks on the phone, the app makes
/// their model call, neither a trip to the background in the middle of it nor the system taking the
/// app away costs anything, and what they say is told at the seat. A second phone then takes the agents, and the first hears it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_app_plays_a_table_and_its_agents_think_on_the_phone() {
    let (_relay, url) = relay().await;
    let root = std::env::temp_dir().join(format!("nat20-remote-app-{}", std::process::id()));
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let art = ArtRoots::of_studio(&nat20_table::pack::studio_of(&repo));
    let running = server_of(&url, repo, art, &root).await;
    let mill = json!({"kind": "adventure", "adventure": "the_silent_mill"});
    let link = open(running.addr.port(), mill).await;
    let (phone, _) = phone_table(&link, &root.join("phone"));
    assert_eq!(phone.seat().await.unwrap_err(), LineError::Lost);

    phone.start();
    let mut app = App::signed_in(&phone).await;
    let seat = phone.seat().await.unwrap();
    let resume = json!({"type": "resume", "seq": 0}).to_string();
    seat.say.send(resume.clone()).await.unwrap();

    // Taken away while the Narrator's prompt is read by itself (AGT-214): it is read again, and
    // the wake behind it comes all the same.
    let prompt = app.call().await;
    assert!(prompt["body"].to_string().contains("Osric"), "{prompt}");
    drop((phone, seat));
    let (phone, _left) = phone_table(&link, &root.join("phone"));
    phone.start();
    let mut app = App::signed_in(&phone).await;
    let mut seat = phone.seat().await.unwrap();
    seat.say.send(resume.clone()).await.unwrap();
    let again = app.call().await;
    assert_eq!(again["body"], prompt["body"]);
    let nothing = json!({"type": "message", "role": "assistant", "content": []});
    app.answer(&again, nothing).await;
    let call = app.call().await;
    assert_ne!(call["body"], prompt["body"]);

    // Off the screen and back while the model answers.
    phone.rest();
    while next(&mut seat).await.is_ok() {}
    phone.start();

    // Taken away by the system, and opened again: the Narrator asks the same.
    drop(phone);
    let (phone, left) = phone_table(&link, &root.join("phone"));
    phone.start();
    let mut app = App::signed_in(&phone).await;
    let again = app.call().await;
    assert_eq!(again["body"], call["body"]);
    let call = again;
    let line = "The wheel stands still.";
    let arguments = json!({"audience": "table", "text": line}).to_string();
    let narrate = json!({"type": "function_call", "call_id": "call_1", "name": "narrate",
        "arguments": arguments});
    app.answer(&call, narrate).await;
    let mut seat = phone.seat().await.unwrap();
    seat.say.send(resume).await.unwrap();
    while !next(&mut seat).await.unwrap().to_string().contains(line) {}

    let (second, _) = phone_table(&link, &root.join("another"));
    second.start();
    let mut taken = second.seat().await.unwrap();
    let left = tokio::time::timeout(Duration::from_secs(10), left).await;
    assert_eq!(left.expect("the agents leave the first phone"), Ok(4001));

    // A player who leaves the table takes their line with them.
    drop(second);
    while next(&mut taken).await.is_ok() {}

    running.stop.cancel();
    running.done.await.unwrap().unwrap();
    let _ = std::fs::remove_dir_all(&root);
}
