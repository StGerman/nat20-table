//! A table over iroh (CON-101, `docs/design/iroh-transport-design.md` §3): a phone that knows only
//! the server's key and a relay, here one of our own on `127.0.0.1`, sits at the table, sees its
//! pictures, and finds neither the relay wire nor `/admin` there. No model, nothing off this machine.

use std::{path::Path, sync::Arc, time::Duration};

use iroh::{RelayUrl, SecretKey};
use iroh_relay::server::{self as relay_server, Access, AccessControl, ClientRequest};
use nat20_runtime::{Heard, LineError, TableAddress, TableLine, TableWindow, Ways};
use nat20_table::{art::ArtRoots, remote::RemoteConfig, server};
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

/// A server on this machine that phones reach through `relay`, with one picture on disk.
async fn table_server(relay: &RelayUrl, name: &str) -> server::Running {
    let root = std::env::temp_dir().join(format!("nat20-remote-{name}-{}", std::process::id()));
    let pictures = root.join("worlds/wend/places/pictures");
    std::fs::create_dir_all(&pictures).unwrap();
    std::fs::write(pictures.join("green.jpg"), picture()).unwrap();
    server::start(server::ServerConfig {
        bind: [127, 0, 0, 1].into(),
        port: 0,
        link_host: "127.0.0.1".into(),
        admin_token: ADMIN.into(),
        art: ArtRoots::of_studio(&root),
        repo: root.clone(),
        runs: root.join("runs"),
        token_file: None,
        remote: Some(RemoteConfig {
            key: SecretKey::generate(),
            relay: relay.clone(),
            pass: PASS.into(),
        }),
    })
    .await
    .unwrap()
}

/// Opens a replayed table and gives its link.
async fn open_table(port: u16, tape: &str) -> url::Url {
    let tape = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contract/seat")
        .join(tape);
    let opened: Value = nat20_table::http::builder()
        .no_proxy()
        .build()
        .unwrap()
        .post(format!("http://127.0.0.1:{port}/admin/tables"))
        .bearer_auth(ADMIN)
        .json(&json!({"source": {"kind": "replay", "tape": tape, "pace_ms": 0}}))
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
async fn only_the_seat_and_its_art_answer_over_iroh() {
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
