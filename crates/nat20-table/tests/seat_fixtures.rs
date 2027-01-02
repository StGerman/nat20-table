//! Replays every `contract/seat/*.jsonl` fixture (except the tapes they play) against a running
//! server on `127.0.0.1` (CON-49, Rule 1). A fixture line is one of:
//!
//! - `{"admin": {method, path, body?, token?}, "answer": {status, body}}`: an `/admin` call and its
//!   exact answer, asked again for up to 2 s until it matches (a game ends a moment after its last
//!   message);
//! - `{"connect": {table, token?, origin?}, "status"?: 401}`: open the table's seat wire with the
//!   token its link carries (or the one given); with `status`, the upgrade must be refused so;
//! - `{"page": message}`: what the window sends;
//! - `{"host": message}`: the next message the window must get, exactly.
//!
//! A first line `{"server": {"remote": true}}` starts the server to be reached from any network, with
//! the key and the relay below; nothing dials it (`tests/remote.rs` does).
//!
//! `$TAPE` is the fixture's tape (`<name>-tape.jsonl`), `$PORT` the server's port, `$TOKEN` the
//! seat token of the last table opened, `$SEAT_HASH` the seat wire's hash.

use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use futures_util::{SinkExt, StreamExt};
use nat20_table::{
    remote::{self, RemoteConfig},
    server,
};
use serde_json::Value;
use tokio_tungstenite::tungstenite::{Message, client::IntoClientRequest, http::HeaderValue};

const ADMIN: &str = "0123456789abcdef0123456789abcdef";

/// The server's key and relay in a fixture that asks for them: made up, so its link is always the
/// same.
fn made_up_remote() -> RemoteConfig {
    RemoteConfig {
        key: iroh::SecretKey::from_bytes(&[7; 32]),
        relay: remote::RELAY.parse().unwrap(),
        pass: "the-relay-pass".into(),
    }
}

fn fixtures() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contract/seat");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.extension().is_some_and(|e| e == "jsonl")
                && !p.to_string_lossy().ends_with("-tape.jsonl")
        })
        .collect();
    files.sort();
    files
}

struct Vars {
    tape: String,
    port: u16,
    token: String,
    relay: String,
}

impl Vars {
    fn fill(&self, value: &Value) -> Value {
        let text = value
            .to_string()
            .replace("$TAPE", &self.tape)
            .replace("$PORT", &self.port.to_string())
            .replace("$TOKEN", &self.token)
            .replace("$RELAY", &self.relay)
            .replace("$SEAT_HASH", &nat20_runtime::wires::seat().hash);
        serde_json::from_str(&text).unwrap()
    }
}

type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn admin(port: u16, call: &Value) -> (u16, Value) {
    let method: reqwest::Method = call["method"].as_str().unwrap().parse().unwrap();
    let mut request = nat20_table::http::builder()
        .no_proxy()
        .build()
        .unwrap()
        .request(
            method,
            format!("http://127.0.0.1:{port}{}", call["path"].as_str().unwrap()),
        )
        .bearer_auth(call["token"].as_str().unwrap_or(ADMIN));
    if let Some(body) = call.get("body") {
        request = request.json(body);
    }
    let response = request.send().await.unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap())
}

async fn next_text(socket: &mut Socket) -> Value {
    loop {
        let frame = tokio::time::timeout(Duration::from_secs(5), socket.next())
            .await
            .expect("the table sent nothing for 5 s")
            .expect("the socket closed")
            .unwrap();
        if let Message::Text(text) = frame {
            return serde_json::from_str(&text).unwrap();
        }
    }
}

/// Asks an `/admin` call until its answer is the fixture's, for up to 2 s.
async fn answered(vars: &mut Vars, call: &Value, answer: &Value, at: &str) {
    let call = vars.fill(call);
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let (status, body) = admin(vars.port, &call).await;
        if let Some(link) = body.pointer("/link").and_then(Value::as_str)
            && let Some(token) = link.split("token=").nth(1)
        {
            vars.token = token.split('&').next().unwrap().to_owned();
        }
        if let Some(link) = body.pointer("/link").and_then(Value::as_str)
            && let Some(relay) = link.split("relay=").nth(1)
        {
            vars.relay = relay.split('&').next().unwrap().to_owned();
        }
        let expected = vars.fill(answer);
        let actual = serde_json::json!({ "status": status, "body": body });
        if actual == expected {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "{at}: admin answer differs:\n  got  {actual}\n  want {expected}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Opens the seat wire as a fixture line asks. With `status`, the upgrade must be refused so.
async fn connected(
    vars: &Vars,
    connect: &Value,
    status: Option<&Value>,
    at: &str,
) -> Option<Socket> {
    let token = connect["token"].as_str().unwrap_or(&vars.token).to_owned();
    let url = format!(
        "ws://127.0.0.1:{}/table/{}/seat?token={token}",
        vars.port,
        connect["table"].as_str().unwrap()
    );
    let mut request = url.into_client_request().unwrap();
    if let Some(origin) = connect["origin"].as_str() {
        request
            .headers_mut()
            .insert("origin", HeaderValue::from_str(origin).unwrap());
    }
    match (tokio_tungstenite::connect_async(request).await, status) {
        (Ok((ws, _)), None) => Some(ws),
        (Err(tokio_tungstenite::tungstenite::Error::Http(response)), Some(status)) => {
            assert_eq!(
                response.status().as_u16() as u64,
                status.as_u64().unwrap(),
                "{at}"
            );
            None
        }
        (other, status) => panic!(
            "{at}: connect gave {:?}, wanted {status:?}",
            other.map(|_| ())
        ),
    }
}

async fn replay(path: &Path) {
    let name = path.file_stem().unwrap().to_string_lossy().to_string();
    let text = std::fs::read_to_string(path).unwrap();
    let remote = text.starts_with(r#"{"server":{"remote":true}}"#);
    let running = server::start(server::ServerConfig {
        bind: [127, 0, 0, 1].into(),
        port: 0,
        link_host: "127.0.0.1".into(),
        admin_token: ADMIN.into(),
        art: nat20_table::art::ArtRoots::of_studio(&nat20_table::pack::studio_of(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        )),
        repo: std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        runs: std::env::temp_dir().join(format!("nat20-seat-fixtures-{}", std::process::id())),
        token_file: None,
        traces: None,
        remote: remote.then(made_up_remote),
        stories: None,
        account: None,
        stall_rounds: None,
    })
    .await
    .unwrap();
    let mut vars = Vars {
        tape: path
            .with_file_name(format!("{name}-tape.jsonl"))
            .to_string_lossy()
            .into_owned(),
        port: running.addr.port(),
        token: String::new(),
        relay: String::new(),
    };
    let mut socket: Option<Socket> = None;
    for (index, line) in text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let at = format!("{name}:{}", index + 1);
        let step: Value = serde_json::from_str(line).unwrap();
        if step.get("server").is_some() {
            // Read before the server started.
        } else if let Some(call) = step.get("admin") {
            answered(&mut vars, call, &step["answer"], &at).await;
        } else if let Some(connect) = step.get("connect") {
            if let Some(ws) = connected(&vars, connect, step.get("status"), &at).await {
                socket = Some(ws);
            }
        } else if let Some(page) = step.get("page") {
            let ws = socket.as_mut().expect("connect first");
            ws.send(Message::Text(vars.fill(page).to_string().into()))
                .await
                .unwrap();
        } else if let Some(host) = step.get("host") {
            let ws = socket.as_mut().expect("connect first");
            assert_eq!(
                next_text(ws).await,
                vars.fill(host),
                "{at}: host message differs"
            );
        } else {
            panic!("{at}: unknown fixture line");
        }
    }
    running.stop.cancel();
    running.done.await.unwrap().unwrap();
}

#[tokio::test]
async fn seat_fixtures_replay_exactly() {
    let files = fixtures();
    assert!(!files.is_empty());
    for path in files {
        replay(&path).await;
    }
}

/// A second window with the token takes the seat; the first is closed with `CLOSE_REPLACED`.
#[tokio::test]
async fn a_second_window_replaces_the_first() {
    let running = server::start(server::ServerConfig {
        bind: [127, 0, 0, 1].into(),
        port: 0,
        link_host: "127.0.0.1".into(),
        admin_token: ADMIN.into(),
        art: nat20_table::art::ArtRoots::of_studio(&nat20_table::pack::studio_of(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        )),
        repo: std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        runs: std::env::temp_dir().join(format!("nat20-seat-fixtures-{}", std::process::id())),
        token_file: None,
        traces: None,
        remote: None,
        stories: None,
        account: None,
        stall_rounds: None,
    })
    .await
    .unwrap();
    let port = running.addr.port();
    let tape = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contract/seat/replay-tape.jsonl");
    let (_, opened) = admin(
        port,
        &serde_json::json!({"method": "POST", "path": "/admin/tables", "body": {"source": {"kind": "replay", "tape": tape}}}),
    )
    .await;
    let link = opened["link"].as_str().unwrap();
    let token = link
        .split("token=")
        .nth(1)
        .unwrap()
        .split('&')
        .next()
        .unwrap();
    let url = format!("ws://127.0.0.1:{port}/table/t1/seat?token={token}");
    let (mut first, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    assert_eq!(next_text(&mut first).await["type"], "hello");
    let (mut second, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    assert_eq!(next_text(&mut second).await["type"], "hello");
    let closed = loop {
        match first.next().await {
            Some(Ok(Message::Close(frame))) => break frame.map(|f| u16::from(f.code)),
            Some(Ok(_)) => {}
            other => panic!("first window: {other:?}"),
        }
    };
    assert_eq!(closed, Some(nat20_seat_contract::CLOSE_REPLACED));
    running.stop.cancel();
    running.done.await.unwrap().unwrap();
}
