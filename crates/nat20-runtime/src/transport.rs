//! What a session posts through (TS `transport.ts`): the session composes every body, and a
//! transport carries it. [`FakeTransport`] answers from a script; whoever runs the sessions brings
//! the rest (the table its relay, its developer's sign-in, its recording and replay).

use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::{mpsc, oneshot, watch};
use tokio_util::sync::CancellationToken;

/// What a call's reader takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallItem {
    /// One SSE `data:` payload.
    Data(String),
    /// The call started over: drop what was read and read from the start.
    Restart,
}

/// How a call ended: the HTTP status (0 for no answer at all), the error's `code`, its message for
/// the trace, and when the plan's usage limit resets (Unix seconds), when the answer said.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CallEnd {
    /// The status.
    pub status: u16,
    /// The error's code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// The error body's message; never shown to a player as it stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// When the plan's usage limit resets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resets_at: Option<f64>,
}

impl CallEnd {
    /// An end with a status and a code only.
    pub fn of(status: u16, code: Option<&str>) -> Self {
        CallEnd {
            status,
            code: code.map(str::to_string),
            ..CallEnd::default()
        }
    }
}

/// One call in flight: every SSE `data:` payload in order, [`CallItem::Restart`] when it starts
/// over, then how it ended. A `done` whose sender is gone reads as no answer.
pub struct ResponsesCall {
    /// The payloads as they come.
    pub items: mpsc::UnboundedReceiver<CallItem>,
    /// How it ended, after its last payload.
    pub done: oneshot::Receiver<CallEnd>,
}

/// A call's two ends, for the transport that feeds it.
pub fn call_pair() -> (
    mpsc::UnboundedSender<CallItem>,
    oneshot::Sender<CallEnd>,
    ResponsesCall,
) {
    let (items_tx, items) = mpsc::unbounded_channel();
    let (done_tx, done) = oneshot::channel();
    (items_tx, done_tx, ResponsesCall { items, done })
}

/// A call that ends at once, with no payload.
pub fn ended_call(end: CallEnd) -> ResponsesCall {
    let (_, done_tx, call) = call_pair();
    let _ = done_tx.send(end);
    call
}

/// A call that hands on `events` one by one, stopping once `cancel` is cancelled, then ends as
/// `end` resolves.
pub fn streamed(
    events: Vec<CallItem>,
    cancel: CancellationToken,
    end: impl Future<Output = CallEnd> + Send + 'static,
) -> ResponsesCall {
    let (items, done, call) = call_pair();
    tokio::spawn(async move {
        for item in events {
            if cancel.is_cancelled() {
                break;
            }
            tokio::task::yield_now().await;
            let _ = items.send(item);
        }
        let end = end.await;
        drop(items);
        let _ = done.send(end);
    });
    call
}

/// Where a session's calls go.
pub trait Transport: Send + Sync {
    /// Posts one body as it is; `cancel` aborts the call. Called inside a tokio runtime.
    fn post(&self, body: &Value, cancel: CancellationToken) -> ResponsesCall;
    /// Whether calls are held now and on every change (the phone that carries them is away); a
    /// turn's clock stops while they are. None for a transport that never holds.
    fn held(&self) -> Option<watch::Receiver<bool>> {
        None
    }
    /// What to do when the sign-in is refused, if not the phone's.
    fn sign_in_fix(&self) -> Option<String> {
        None
    }
}

/// One scripted answer: its payloads, and how the call ends (200 by default).
#[derive(Debug, Clone, Default)]
pub struct ScriptedAnswer {
    /// The payloads, in order.
    pub events: Vec<CallItem>,
    /// How it ends; `None` is 200.
    pub end: Option<CallEnd>,
}

type Script = dyn Fn(&Value, usize) -> ScriptedAnswer + Send + Sync;

/// Answers each call from a script, with no model and no network: the script gets the body and its
/// number from 1. Every body is kept, so a test can check what the table sent.
pub struct FakeTransport {
    answer: Box<Script>,
    bodies: Mutex<Vec<Value>>,
}

impl FakeTransport {
    /// A transport answering with `answer`.
    pub fn new(answer: impl Fn(&Value, usize) -> ScriptedAnswer + Send + Sync + 'static) -> Self {
        FakeTransport {
            answer: Box::new(answer),
            bodies: Mutex::new(Vec::new()),
        }
    }

    /// Every body posted so far.
    pub fn bodies(&self) -> Vec<Value> {
        self.bodies.lock().map(|b| b.clone()).unwrap_or_default()
    }
}

impl Transport for FakeTransport {
    fn post(&self, body: &Value, cancel: CancellationToken) -> ResponsesCall {
        let n = {
            let mut bodies = self.bodies.lock().unwrap_or_else(|e| e.into_inner());
            bodies.push(body.clone());
            bodies.len()
        };
        let scripted = (self.answer)(body, n);
        let end = scripted.end.unwrap_or_else(|| CallEnd::of(200, None));
        streamed(scripted.events, cancel, std::future::ready(end))
    }
}

/// A transport shared by every session of a run.
pub type SharedTransport = Arc<dyn Transport>;
