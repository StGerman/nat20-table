// DEPRECATED(CON-56): drop; the TS parity test it serves goes with the TS table, and byte-equal
// output with it (N02 dropped by Stas, 2026-12-11).
//! `cargo run -p xtask -- responses replay <case.json> <responses.jsonl>`: plays a session case on
//! the Rust Responses session (CON-50, design rust-table-design §7.3) over a recording the TS table
//! made of the same case, and prints what came of it as JSON. `game/test/responses-parity.test.ts`
//! writes the case and the recording and holds the two tables' results side by side. Every body the
//! Rust session posts must find its recorded match by key; the report says whether it did, and
//! `bodies` holds the text of each body as posted, for the test to compare key order.

use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex};

use nat20_table::responses::{
    FunctionTool, ReplayTransport, ResponsesCall, SessionConfig, SessionHandle, ToolResult,
    ToolSet, ToolsFuture, Transport, read_recording,
};
use nat20_table::usage::UsageLog;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    agent: String,
    model: String,
    effort: String,
    system_prompt: String,
    #[serde(default)]
    settle_on: HashMap<String, Vec<String>>,
    #[serde(default)]
    stop_on: HashMap<String, Vec<String>>,
    tools: Vec<FunctionTool>,
    answers: HashMap<String, Vec<Answer>>,
    turns: Vec<Turn>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Answer {
    text: String,
    #[serde(default)]
    is_error: bool,
    #[serde(default)]
    settles_as: Option<String>,
}

#[derive(Deserialize)]
struct Turn {
    message: String,
    purpose: String,
}

/// Each tool answers from its queue in the case, in order, as the TS test's handlers do.
struct Scripted {
    tools: Vec<FunctionTool>,
    answers: Mutex<HashMap<String, VecDeque<Answer>>>,
    heard: Mutex<Vec<Value>>,
}

impl ToolSet for Scripted {
    fn tools(&self) -> Vec<FunctionTool> {
        self.tools.clone()
    }

    fn run<'a>(&'a self, name: &'a str, args: Value) -> ToolsFuture<'a> {
        Box::pin(async move {
            self.heard
                .lock()
                .expect("heard")
                .push(json!({"tool": name, "args": args}));
            let next = self
                .answers
                .lock()
                .expect("answers")
                .get_mut(name)
                .and_then(VecDeque::pop_front);
            match next {
                Some(a) => ToolResult {
                    text: a.text,
                    is_error: a.is_error,
                    settles_as: a.settles_as,
                },
                None => ToolResult {
                    text: format!("{name}: no answer left"),
                    is_error: true,
                    settles_as: None,
                },
            }
        })
    }
}

/// Runs `responses replay`.
pub fn run(args: &[&str]) {
    let ["replay", case, recording] = args else {
        fail("usage: cargo run -p xtask -- responses replay <case.json> <responses.jsonl>");
    };
    let case: Case = std::fs::read_to_string(case)
        .map_err(|e| e.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|e| e.to_string()))
        .unwrap_or_else(|e| fail(&format!("responses replay: {case}: {e}")));
    let calls = read_recording(Path::new(recording))
        .unwrap_or_else(|e| fail(&format!("responses replay: {e}")));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a tokio runtime");
    let out = runtime.block_on(play(case, calls));
    println!("{out}");
}

async fn play(case: Case, calls: Vec<nat20_table::responses::RecordedCall>) -> Value {
    let stops = Arc::new(Mutex::new(Vec::<String>::new()));
    let heard_stops = stops.clone();
    let replay = Arc::new(ReplayTransport::new(calls, move |why| {
        heard_stops.lock().expect("stops").push(why.into());
    }));
    let usage = Arc::new(Mutex::new(UsageLog::new(None).expect("a log in memory")));
    let mut config =
        SessionConfig::new(&case.agent, &case.model, &case.effort, &case.system_prompt);
    config.settle_on = case.settle_on;
    config.stop_on = case.stop_on;
    config.usage = Some(usage.clone());
    config.retry_delays_ms = [0, 0, 0];
    let answers = case
        .answers
        .into_iter()
        .map(|(name, list)| (name, list.into_iter().collect()))
        .collect();
    let tools = Arc::new(Scripted {
        tools: case.tools,
        answers: Mutex::new(answers),
        heard: Mutex::new(Vec::new()),
    });
    let seen = Arc::new(Seen {
        inner: replay.clone(),
        bodies: Mutex::new(Vec::new()),
    });
    let session = SessionHandle::open(config, seen.clone(), tools.clone());
    let mut results = Vec::new();
    for turn in case.turns {
        let result = session.turn(&turn.message, &turn.purpose).await;
        results.push(match result {
            Ok(r) => {
                json!({"text": r.text, "final": r.final_text, "outcome": r.usage.outcome.as_str()})
            }
            Err(e) => json!({"error": e.to_string()}),
        });
    }
    session.close().await;
    let records = usage.lock().expect("usage").records.clone();
    json!({
        "results": results,
        "usage": records,
        "heard": *tools.heard.lock().expect("heard"),
        "report": replay.report(),
        "stops": *stops.lock().expect("stops"),
        "bodies": *seen.bodies.lock().expect("bodies"),
    })
}

/// Keeps the text of every body the session posts, in order, so the test can compare key order
/// apart from the replay key, which sorts (design §7.3).
struct Seen {
    inner: Arc<ReplayTransport>,
    bodies: Mutex<Vec<String>>,
}

impl Transport for Seen {
    fn post(&self, body: &Value, cancel: CancellationToken) -> ResponsesCall {
        self.bodies.lock().expect("bodies").push(body.to_string());
        self.inner.post(body, cancel)
    }

    fn held(&self) -> Option<tokio::sync::watch::Receiver<bool>> {
        self.inner.held()
    }

    fn sign_in_fix(&self) -> Option<String> {
        self.inner.sign_in_fix()
    }
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2)
}
