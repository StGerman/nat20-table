//! A table over iroh (CON-101, `docs/design/iroh-transport-design.md` §3): a phone that knows only
//! the server's key and a relay, here one of our own on `127.0.0.1`, sits at the table, sees its
//! pictures, and finds neither the relay wire nor `/admin` there. No model, nothing off this machine.

use std::{path::Path, sync::Arc, time::Duration};

use futures_util::{SinkExt, StreamExt};
use iroh::{
    Endpoint, EndpointAddr, RelayConfig, RelayMap, RelayMode, RelayUrl, SecretKey,
    endpoint::{Connection, RecvStream, SendStream, presets},
};
use iroh_relay::server::{self as relay_server, Access, AccessControl, ClientRequest};
use nat20_table::{
    art::ArtRoots,
    remote::{ALPN, RemoteConfig},
    server,
};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt, Join};
use tokio_tungstenite::{
    WebSocketStream,
    tungstenite::{Error, Message},
};

const ADMIN: &str = "0123456789abcdef0123456789abcdef";
const PASS: &str = "the-relay-pass";
const PICTURE: &str = "places/wend/green.jpg";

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
    std::fs::write(pictures.join("green.jpg"), b"a green").unwrap();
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

/// A phone somewhere else: it has the link and no way to the server but the relay.
struct Phone {
    endpoint: Endpoint,
    connection: Connection,
}

impl Phone {
    async fn dial(link: &url::Url) -> Self {
        let via: RelayUrl = said(link, "via").parse().unwrap();
        let relay = RelayConfig::from(via.clone()).with_auth_token(said(link, "pass"));
        let endpoint = Endpoint::builder(presets::Minimal)
            .relay_mode(RelayMode::Custom(RelayMap::from(relay)))
            .clear_ip_transports()
            .bind()
            .await
            .unwrap();
        let to = EndpointAddr::new(said(link, "peer").parse().unwrap()).with_relay_url(via);
        let connection = tokio::time::timeout(Duration::from_secs(10), endpoint.connect(to, ALPN))
            .await
            .expect("the table never answered")
            .unwrap();
        Self {
            endpoint,
            connection,
        }
    }

    async fn stream(&self) -> Join<RecvStream, SendStream> {
        let (send, recv) = self.connection.open_bi().await.unwrap();
        tokio::io::join(recv, send)
    }

    async fn socket(
        &self,
        path: &str,
    ) -> Result<WebSocketStream<Join<RecvStream, SendStream>>, Error> {
        let stream = self.stream().await;
        tokio_tungstenite::client_async(format!("ws://table{path}"), stream)
            .await
            .map(|(socket, _)| socket)
    }

    /// One GET, its status line and body, on a stream of its own.
    async fn get(&self, path: &str, token: &str) -> (u16, Vec<u8>) {
        let mut stream = self.stream().await;
        let ask = format!(
            "GET {path} HTTP/1.1\r\nHost: table\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
        );
        stream.write_all(ask.as_bytes()).await.unwrap();
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).await.unwrap();
        let head = answer.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let status = std::str::from_utf8(&answer[9..12]).unwrap();
        (status.parse().unwrap(), answer[head + 4..].to_vec())
    }
}

async fn next(socket: &mut WebSocketStream<Join<RecvStream, SendStream>>) -> Option<Value> {
    loop {
        let frame = tokio::time::timeout(Duration::from_secs(10), socket.next())
            .await
            .expect("the table said nothing for 10 s")?;
        match frame.ok()? {
            Message::Text(text) => return Some(serde_json::from_str(&text).unwrap()),
            Message::Close(_) => return None,
            _ => {}
        }
    }
}

fn status(refused: Result<WebSocketStream<Join<RecvStream, SendStream>>, Error>) -> u16 {
    match refused {
        Err(Error::Http(response)) => response.status().as_u16(),
        other => panic!("not refused: {:?}", other.map(|_| ())),
    }
}

#[tokio::test]
async fn a_phone_elsewhere_plays_a_scene_and_sees_its_picture() {
    let (_relay, url) = relay().await;
    let running = table_server(&url, "scene").await;
    let link = open_table(running.addr.port(), "goldens/place-pictures-ru.tape.jsonl").await;
    let token = said(&link, "token");
    let phone = Phone::dial(&link).await;
    let picture = format!("/table/t1/art/{PICTURE}");

    let mut seat = phone
        .socket(&format!("/table/t1/seat?token={token}"))
        .await
        .unwrap();
    let hello = next(&mut seat).await.unwrap();
    assert_eq!(hello["type"], "hello");
    let mut last = 0;
    while !hello_is_past(&mut seat, &mut last).await {}
    assert_eq!(
        phone.get(&picture, &token).await,
        (200, b"a green".to_vec())
    );
    assert_eq!(phone.get(&picture, "0000").await.0, 401);

    // The phone's app closes and comes back: a new connection goes on after what it had.
    drop(seat);
    phone.connection.close(0u32.into(), b"locked");
    phone.endpoint.close().await;
    let phone = Phone::dial(&link).await;
    let mut seat = phone
        .socket(&format!("/table/t1/seat?token={token}"))
        .await
        .unwrap();
    assert_eq!(next(&mut seat).await.unwrap()["type"], "hello");
    let resume = json!({"type": "resume", "seq": last - 1}).to_string();
    seat.send(Message::Text(resume.into())).await.unwrap();
    let again = next(&mut seat).await.unwrap();
    assert_eq!(again["seq"], json!(last), "{again}");

    running.stop.cancel();
    running.done.await.unwrap().unwrap();
}

/// Reads one message, keeps its number, and says whether it showed the place's picture.
async fn hello_is_past(
    seat: &mut WebSocketStream<Join<RecvStream, SendStream>>,
    last: &mut u64,
) -> bool {
    let message = next(seat).await.unwrap();
    if let Some(seq) = message["seq"].as_u64() {
        *last = seq;
    }
    message.to_string().contains(PICTURE)
}

#[tokio::test]
async fn only_the_seat_and_its_art_answer_over_iroh() {
    let (_relay, url) = relay().await;
    let running = table_server(&url, "refused").await;
    let link = open_table(running.addr.port(), "replay-tape.jsonl").await;
    let token = said(&link, "token");
    let phone = Phone::dial(&link).await;

    let seat = |token: &str| format!("/table/t1/seat?token={token}");
    assert_eq!(status(phone.socket(&seat("0000")).await), 401);
    // Model calls and the server's own routes are not on this side, whatever the token.
    let relay_wire = format!("/table/t1/relay?relay={token}");
    assert_eq!(status(phone.socket(&relay_wire).await), 404);
    assert_eq!(phone.get("/admin/tables", ADMIN).await.0, 404);
    assert_eq!(phone.get("/admin/heroes", ADMIN).await.0, 404);

    // A frame past the seat's bound drops that window, never the connection or the table.
    let mut window = phone.socket(&seat(&token)).await.unwrap();
    assert_eq!(next(&mut window).await.unwrap()["type"], "hello");
    let long = "x".repeat(65 * 1024);
    let _ = window.send(Message::Text(long.into())).await;
    while next(&mut window).await.is_some() {}
    let mut window = phone.socket(&seat(&token)).await.unwrap();
    assert_eq!(next(&mut window).await.unwrap()["type"], "hello");

    running.stop.cancel();
    running.done.await.unwrap().unwrap();
}
