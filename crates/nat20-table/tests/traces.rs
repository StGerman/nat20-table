//! What a server started with Langfuse keys sends there (CON-128): every turn of a table's agents,
//! a live game's and the arrivals clerk's, from a table opened as `nat20 new` opens it, whether the
//! table thinks for them or the phone does. The phone is this test's, and Langfuse is a stand-in on
//! `127.0.0.1`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::{Json, Router, extract::State, http::HeaderMap, routing::post};
use futures_util::{SinkExt, StreamExt};
use nat20_table::{art::ArtRoots, langfuse::LangfuseKeys, server};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio::sync::{Notify, Semaphore, mpsc};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite::Message};

const ADMIN: &str = "admin-token";
const SAID: &str = "The wheel stands still.";

/// Langfuse's trace endpoint: each request's body, once its keys are checked.
async fn langfuse() -> (LangfuseKeys, mpsc::UnboundedReceiver<Value>) {
    langfuse_behind(Arc::new(Semaphore::new(1))).await
}

/// The same, which answers no request until `gate` has a permit.
async fn langfuse_behind(gate: Arc<Semaphore>) -> (LangfuseKeys, mpsc::UnboundedReceiver<Value>) {
    type Took = (mpsc::UnboundedSender<Value>, Arc<Semaphore>);
    async fn take(State((took, gate)): State<Took>, headers: HeaderMap, Json(body): Json<Value>) {
        assert_eq!(headers["authorization"], "Basic cGs6c2s=");
        let _ = took.send(body);
        let _ = gate.acquire().await;
    }
    let (took, taken) = mpsc::unbounded_channel();
    let app = Router::new()
        .route("/api/public/otel/v1/traces", post(take))
        .with_state((took, gate));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let keys = LangfuseKeys {
        public_key: "pk".into(),
        secret_key: "sk".into(),
        base_url: format!("http://{}", listener.local_addr().unwrap()),
    };
    tokio::spawn(async move { axum::serve(listener, app).await });
    (keys, taken)
}

/// A server of this checkout with its runs in a folder of its own.
async fn table_server(name: &str, traces: LangfuseKeys) -> (server::Running, PathBuf) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let runs = std::env::temp_dir().join(format!("nat20-traces-{name}-{}", std::process::id()));
    let running = server::start(server::ServerConfig {
        bind: [127, 0, 0, 1].into(),
        port: 0,
        link_host: "127.0.0.1".into(),
        admin_token: ADMIN.into(),
        art: ArtRoots::of_studio(&nat20_table::pack::studio_of(&repo)),
        repo,
        runs: runs.clone(),
        token_file: None,
        traces: Some(traces),
        remote: None,
        stories: None,
        account: None,
        stall_rounds: None,
    })
    .await
    .unwrap();
    (running, runs)
}

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// A table this test opened, and its link's tokens.
struct Table {
    port: u16,
    token: String,
    relay: String,
}

impl Table {
    async fn open(port: u16, source: Value) -> Self {
        let opened: Value = nat20_table::http::builder()
            .no_proxy()
            .build()
            .unwrap()
            .post(format!("http://127.0.0.1:{port}/admin/tables"))
            .bearer_auth(ADMIN)
            .json(&json!({ "source": source }))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let link = url::Url::parse(opened["link"].as_str().expect("the table's link")).unwrap();
        let said = |key: &str| {
            let found = link.query_pairs().find(|(k, _)| k == key);
            found.expect("in the link").1.into_owned()
        };
        Table {
            port,
            token: said("token"),
            relay: said("relay"),
        }
    }

    /// Its window `door`, such as `seat?token=…`.
    async fn window(&self, door: &str) -> Socket {
        let url = format!("ws://127.0.0.1:{}/table/t1/{door}", self.port);
        tokio_tungstenite::connect_async(url).await.unwrap().0
    }
}

async fn say(window: &mut Socket, said: Value) {
    let said = Message::text(said.to_string());
    window.send(said).await.unwrap();
}

async fn next(window: &mut Socket) -> Value {
    let heard = tokio::time::timeout(Duration::from_secs(60), window.next()).await;
    let heard = heard
        .expect("the table speaks")
        .expect("the window is open");
    serde_json::from_str(heard.unwrap().to_text().unwrap()).unwrap()
}

/// Opens a table and sits a phone down at it, whose model always says [`SAID`]. Gives a signal for
/// each call it answered.
async fn seated_phone(port: u16, source: Value) -> Arc<Notify> {
    let table = Table::open(port, source).await;
    let mut seat = table.window(&format!("seat?token={}", table.token)).await;
    let mut relay = table.window(&format!("relay?relay={}", table.relay)).await;
    tokio::spawn(async move {
        say(&mut seat, json!({"type": "resume", "seq": 0})).await;
        while seat.next().await.is_some_and(|heard| heard.is_ok()) {}
    });
    let answered = Arc::new(Notify::new());
    let each = answered.clone();
    tokio::spawn(async move {
        let id = nat20_runtime::wires::relay();
        let hello = json!({"type": "hello", "wire": id.version, "hash": id.hash});
        say(&mut relay, hello).await;
        while let Some(Ok(heard)) = relay.next().await {
            let Ok(call) = serde_json::from_str::<Value>(heard.to_text().unwrap_or("")) else {
                continue;
            };
            if call["type"] == "call" {
                for answer in answers(&call["id"]) {
                    say(&mut relay, answer).await;
                }
                each.notify_one();
            }
        }
    });
    answered
}

/// The model's whole answer to the call `id`, as the phone hands it back.
fn answers(id: &Value) -> [Value; 2] {
    let item = json!({"type": "message", "role": "assistant",
        "content": [{"type": "output_text", "text": SAID}]});
    let data = json!({"type": "response.completed", "response": {
        "model": "gpt-6.2-sol",
        "output": [item],
        "usage": {"input_tokens": 10, "input_tokens_details": {"cached_tokens": 8},
            "output_tokens": 2, "total_tokens": 12},
    }});
    [
        json!({"type": "event", "id": id, "data": data.to_string()}),
        json!({"type": "done", "id": id, "status": 200}),
    ]
}

/// The next turn Langfuse takes: its spans.
async fn next_turn(taken: &mut mpsc::UnboundedReceiver<Value>) -> Vec<Value> {
    let turn = tokio::time::timeout(Duration::from_secs(60), taken.recv()).await;
    let body = turn.expect("a turn is traced").unwrap();
    let spans = &body["resourceSpans"][0]["scopeSpans"][0]["spans"];
    spans.as_array().expect("spans").clone()
}

/// A span's attribute as text.
fn attribute<'a>(span: &'a Value, key: &str) -> &'a str {
    let mut all = span["attributes"].as_array().unwrap().iter();
    let found = all.find(|a| a["key"] == key);
    found.map_or("", |a| a["value"]["stringValue"].as_str().unwrap_or(""))
}

async fn stopped(running: server::Running, runs: &Path) {
    running.stop.cancel();
    running.done.await.unwrap().unwrap();
    let _ = std::fs::remove_dir_all(runs);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_live_games_turns_reach_langfuse() {
    let (keys, mut taken) = langfuse().await;
    let (running, runs) = table_server("live", keys).await;
    let mill = json!({"kind": "adventure", "adventure": "the_silent_mill"});
    seated_phone(running.addr.port(), mill).await;

    // The Narrator's prompt is read by itself before their first wake (AGT-214).
    let read = next_turn(&mut taken).await;
    assert_eq!(read.last().expect("the turn")["name"], "dm.prompt");
    let spans = next_turn(&mut taken).await;
    let [call, turn] = &spans[..] else {
        panic!("one model call and its turn: {spans:?}")
    };
    assert_eq!(turn["name"], "dm.scene_open");
    let run = std::fs::read_dir(&runs).unwrap().next().unwrap().unwrap();
    let run = run.file_name().into_string().unwrap();
    assert_eq!(attribute(turn, "session.id"), run);
    assert!(attribute(turn, "langfuse.observation.input").contains("Osric"));
    assert_eq!(attribute(turn, "langfuse.observation.output"), SAID);
    assert_eq!(call["parentSpanId"], turn["spanId"]);
    assert!(attribute(call, "langfuse.observation.output").contains(SAID));
    let usage = attribute(call, "langfuse.observation.usage_details");
    assert!(usage.starts_with(r#"{"input":2,"output":2,"cache_read_input_tokens":8"#));

    stopped(running, &runs).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_clerks_turns_reach_langfuse() {
    let (keys, mut taken) = langfuse().await;
    let (running, runs) = table_server("arrivals", keys).await;
    seated_phone(running.addr.port(), json!({"kind": "arrivals"})).await;

    let spans = next_turn(&mut taken).await;
    let turn = spans.last().expect("the turn");
    assert!(turn["name"].as_str().unwrap().starts_with("clerk."));
    assert!(attribute(turn, "session.id").starts_with("arrivals-"));
    stopped(running, &runs).await;
}

/// The usage a phone's runtime says of the Narrator's first turn.
fn usage() -> Value {
    json!({"agent": "dm", "model": "gpt-6.2-sol", "effort": "medium", "purpose": "scene_open",
        "session_turn": 1, "outcome": "ok", "input_tokens": 2, "cache_read_tokens": 8,
        "cache_write_tokens": 0, "output_tokens": 2, "api_calls": 2, "wall_ms": 5, "ttft_ms": 3,
        "api_equivalent_usd": 0.0, "tools": ["narrate"], "at": "2026-12-26T13:00:00.000Z"})
}

/// The phone thinks for the Narrator: the table has no model call to trace, and traces what it
/// heard.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_turn_thought_on_the_phone_reaches_langfuse() {
    let (keys, mut taken) = langfuse().await;
    let (running, runs) = table_server("phone", keys).await;
    let mill = json!({"kind": "adventure", "adventure": "the_silent_mill"});
    let table = Table::open(running.addr.port(), mill).await;
    let mut agents = table.window(&format!("agents?relay={}", table.relay)).await;
    let id = nat20_runtime::wires::agent();
    let hello = json!({"type": "hello", "wire": id.version, "hash": id.hash,
        "pack": nat20_seat_contract::PACK_VERSIONS});
    say(&mut agents, hello).await;
    let epoch = next(&mut agents).await["epoch"].clone();
    let mut seat = table.window(&format!("seat?token={}", table.token)).await;
    say(&mut seat, json!({"type": "resume", "seq": 0})).await;

    let wake = next(&mut agents).await["wake"].clone();
    let narrate = json!({"audience": "table", "text": SAID}).to_string();
    let calls = json!([{"op": 1, "name": "narrate", "arguments": narrate}]);
    let made = json!({"type": "tool_calls", "epoch": epoch, "wake": wake, "calls": calls});
    say(&mut agents, made).await;
    assert_eq!(next(&mut agents).await["type"], "tool_results");
    let spent = json!({"type": "usage", "epoch": epoch, "record": usage()});
    say(&mut agents, spent).await;
    let done = json!({"type": "turn_done", "epoch": epoch, "wake": wake, "text": "The end."});
    say(&mut agents, done).await;

    let spans = next_turn(&mut taken).await;
    let [model, tool, turn] = &spans[..] else {
        panic!("the model's part, one tool and the turn: {spans:?}")
    };
    assert_eq!(turn["name"], "dm.scene_open");
    let input = attribute(turn, "langfuse.observation.input");
    assert!(input.contains("Osric") && input.starts_with(r#"{"system":"#));
    assert_eq!(attribute(turn, "langfuse.observation.output"), "The end.");
    assert_eq!(tool["name"], "narrate");
    assert!(attribute(tool, "langfuse.observation.input").contains(SAID));
    let tokens = attribute(model, "langfuse.observation.usage_details");
    assert!(tokens.starts_with(r#"{"input":2,"output":2,"cache_read_input_tokens":8"#));

    stopped(running, &runs).await;
}

/// A server that stops takes no turn with it: it is not done until Langfuse answers for the last.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stopping_server_waits_for_the_last_turn() {
    let gate = Arc::new(Semaphore::new(0));
    let (keys, mut taken) = langfuse_behind(gate.clone()).await;
    let (mut running, runs) = table_server("stop", keys).await;
    let answered = seated_phone(running.addr.port(), json!({"kind": "arrivals"})).await;
    answered.notified().await;
    running.stop.cancel();
    next_turn(&mut taken).await;
    let done = tokio::time::timeout(Duration::from_secs(1), &mut running.done).await;
    assert!(done.is_err(), "the server left with a turn on its way");
    gate.add_permits(1);
    stopped(running, &runs).await;
}
