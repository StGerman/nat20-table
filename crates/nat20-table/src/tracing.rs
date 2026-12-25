//! Langfuse tracing of agent turns (TS `game/src/tracing.ts`; AGT-16, CON-51). Off unless the
//! three `LANGFUSE_*` keys are there ([`crate::langfuse`]); then every turn a session records in
//! `usage.jsonl` is also sent as one Langfuse trace: an agent observation, a generation per API
//! call and a tool observation per table tool call. Nothing reads traces back.
//!
//! The spans go over OTLP/HTTP as JSON with the TS table's exporter's values: the same span
//! names and times, attributes in the same order and encoding, the same resource, scope and
//! Langfuse headers (`game/test/tracing-parity.test.ts` holds this against the TS exporter's own
//! POSTs). Two things differ and Langfuse reads neither: one POST carries one turn's spans (the
//! TS processor batches by count and time), and the body is not gzipped.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};

use crate::langfuse::{LangfuseKeys, half_set_in_shell, langfuse_env, process_env};
use crate::pack::json::Json;
use crate::usage::{Outcome, UsageRecord};

/// The scope and version the TS exporter names its spans with.
const SCOPE: (&str, &str) = ("langfuse-sdk", "6.2.0");

/// Epoch milliseconds as the TS table keeps them: `performance.timeOrigin + performance.now()`
/// has a fraction, which `new Date(ms)` cuts off toward zero.
fn whole_ms<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<i64, D::Error> {
    let ms = f64::deserialize(reader)?;
    if !ms.is_finite() || ms.abs() > 8.64e15 {
        return Err(serde::de::Error::custom(format!("{ms} is not a time")));
    }
    #[allow(clippy::cast_possible_truncation)] // in range, checked above
    Ok(ms.trunc() as i64)
}

/// [`whole_ms`] for a time that may be missing.
fn whole_ms_or_none<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<Option<i64>, D::Error> {
    #[derive(Deserialize)]
    struct Ms(#[serde(deserialize_with = "whole_ms")] i64);
    Ok(Option::<Ms>::deserialize(reader)?.map(|Ms(ms)| ms))
}

/// One API call of a traced turn. Times are epoch milliseconds.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TracedCall {
    /// The model that answered.
    pub model: String,
    /// When it started.
    #[serde(deserialize_with = "whole_ms")]
    pub started: i64,
    /// When it ended.
    #[serde(deserialize_with = "whole_ms")]
    pub ended: i64,
    /// Time of the first token, when known.
    #[serde(default, deserialize_with = "whole_ms_or_none")]
    pub first_token: Option<i64>,
    /// Input tokens not cached.
    pub input: u64,
    /// Input tokens read from the cache.
    pub cache_read: u64,
    /// Input tokens written to the cache.
    pub cache_write: u64,
    /// Output tokens.
    pub output: u64,
    /// Its API-equivalent price.
    pub usd: f64,
    /// Its content blocks as the API returned them, in their key order.
    pub content: Vec<Json>,
}

/// One table tool call of a traced turn.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TracedTool {
    /// The tool.
    pub name: String,
    /// The API call that asked for it, from 0.
    pub call: usize,
    /// When it started.
    #[serde(deserialize_with = "whole_ms")]
    pub started: i64,
    /// When it ended.
    #[serde(deserialize_with = "whole_ms")]
    pub ended: i64,
    /// Its arguments, in the model's key order.
    pub input: Json,
    /// What the table answered.
    pub output: String,
    /// Whether the table refused it.
    pub refused: bool,
}

/// Everything a turn's trace is built from, gathered once the turn's record is written.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TracedTurn {
    /// The session's role: `dm`, `player`, `suggest` or `describe`.
    #[serde(default)]
    pub role: Option<String>,
    /// The seat's own name, a value, never a key.
    pub seat: String,
    /// What the turn was for.
    pub purpose: String,
    /// The system prompt, on a session's first turn only.
    #[serde(default)]
    pub system_prompt: Option<String>,
    /// The message the turn answered.
    pub message: String,
    /// The turn's final text.
    #[serde(rename = "final")]
    pub final_text: String,
    /// When it started.
    #[serde(deserialize_with = "whole_ms")]
    pub started: i64,
    /// When it ended.
    #[serde(deserialize_with = "whole_ms")]
    pub ended: i64,
    /// Its usage record.
    pub usage: UsageRecord,
    /// Its API calls.
    pub calls: Vec<TracedCall>,
    /// Its tool calls.
    pub tools: Vec<TracedTool>,
}

/// What groups a run's traces: the run id as Langfuse session, and short tags.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TraceRun {
    /// The run id.
    pub session_id: String,
    /// Short tags.
    pub tags: Vec<String>,
}

/// An OTLP attribute value, as the JS exporter encodes it.
fn string(text: &str) -> Value {
    json!({"stringValue": text})
}

fn attr(key: &str, value: Value) -> Value {
    json!({"key": key, "value": value})
}

/// A Langfuse input or output: a string as it is, anything else as compact JSON in its key order.
fn io(value: &Json) -> Value {
    match value {
        Json::String(text) => string(text),
        other => string(&serde_json::to_string(other).unwrap_or_default()),
    }
}

/// `JSON.stringify` of a string.
fn quoted(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_default()
}

/// `JSON.stringify(new Date(ms))`: ISO 8601 in UTC with milliseconds, quoted; `null` outside the
/// years -9999 to 9999 that `jiff` holds.
pub(crate) fn iso(ms: i64) -> String {
    jiff::Timestamp::from_millisecond(ms).map_or_else(|_| "null".into(), |t| format!("\"{t:.3}\""))
}

/// Hex of `n` random bytes: a trace id (16) or a span id (8). Should the system's randomness
/// fail, std's per-call hasher keys, the clock and a counter still give each id its own bytes.
fn random_id(n: usize) -> String {
    let mut bytes = vec![0u8; n];
    if getrandom::fill(&mut bytes).is_err() {
        use std::hash::{BuildHasher, Hasher};
        static COUNT: AtomicU64 = AtomicU64::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        for chunk in bytes.chunks_mut(8) {
            let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
            hasher.write_u128(nanos);
            hasher.write_u64(COUNT.fetch_add(1, Ordering::Relaxed));
            chunk.copy_from_slice(&hasher.finish().to_le_bytes()[..chunk.len()]);
        }
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// One span as the JS exporter writes it.
fn span(
    trace: &str,
    id: &str,
    parent: Option<&str>,
    name: &str,
    start: i64,
    end: i64,
    attributes: Vec<Value>,
) -> Value {
    let nanos = |ms: i64| (i128::from(ms) * 1_000_000).to_string();
    let mut span = json!({
        "traceId": trace,
        "spanId": id,
        "name": name,
        "kind": 1,
        "startTimeUnixNano": nanos(start),
        "endTimeUnixNano": nanos(end),
        "attributes": attributes,
        "droppedAttributesCount": 0,
        "events": [],
        "droppedEventsCount": 0,
        "status": {"code": 0},
        "links": [],
        "droppedLinksCount": 0,
        "flags": 257,
    });
    if let Some(parent) = parent {
        span["parentSpanId"] = json!(parent);
    }
    span
}

/// One turn as its spans are built: every span carries the trace's ids and attributes.
struct TurnTrace<'a> {
    run: &'a TraceRun,
    turn: &'a TracedTurn,
    /// The trace's name: the role and what the turn was for.
    name: String,
    trace: String,
    root: String,
}

impl TurnTrace<'_> {
    /// What `propagateAttributes` puts on every span of the turn.
    fn attrs(&self) -> Vec<Value> {
        let t = self.turn;
        let tags: Vec<Value> = self.run.tags.iter().map(|t| string(t)).collect();
        vec![
            attr("session.id", string(&self.run.session_id)),
            attr("langfuse.trace.name", string(&self.name)),
            attr(
                "langfuse.trace.tags",
                json!({"arrayValue": {"values": tags}}),
            ),
            attr("langfuse.trace.metadata.seat", string(&quoted(&t.seat))),
            attr(
                "langfuse.trace.metadata.purpose",
                string(&quoted(&t.purpose)),
            ),
        ]
    }

    /// The span of the turn's API call `i`, linked to its role's prompt version (AGT-152).
    fn generation(&self, i: usize, c: &TracedCall, link: Option<(&str, u64)>, id: &str) -> Value {
        let mut a = self.attrs();
        a.push(attr("langfuse.observation.type", string("generation")));
        a.push(attr("langfuse.observation.input", self.call_input(i)));
        a.push(attr(
            "langfuse.observation.output",
            io(&Json::Array(c.content.clone())),
        ));
        a.push(attr("langfuse.observation.model.name", string(&c.model)));
        a.push(attr(
            "langfuse.observation.usage_details",
            string(&format!(
                "{{\"input\":{},\"output\":{},\"cache_read_input_tokens\":{},\"cache_creation_input_tokens\":{}}}",
                c.input, c.output, c.cache_read, c.cache_write
            )),
        ));
        a.push(attr(
            "langfuse.observation.cost_details",
            string(&json!({"total": c.usd}).to_string()),
        ));
        if let Some(first) = c.first_token {
            a.push(attr(
                "langfuse.observation.completion_start_time",
                string(&iso(first)),
            ));
        }
        if let Some((prompt, version)) = link {
            a.push(attr("langfuse.observation.prompt.name", string(prompt)));
            a.push(attr(
                "langfuse.observation.prompt.version",
                json!({"intValue": version}),
            ));
        }
        let (trace, root) = (&self.trace, Some(self.root.as_str()));
        span(trace, id, root, &c.model, c.started, c.ended, a)
    }

    /// What the turn's API call `i` was given: the message, then the answers of the tools the call
    /// before it asked for.
    fn call_input(&self, i: usize) -> Value {
        if i == 0 {
            return string(&self.turn.message);
        }
        let asked: Vec<String> = self
            .turn
            .tools
            .iter()
            .filter(|tool| tool.call + 1 == i)
            .map(|tool| {
                format!(
                    "{{\"tool\":{},\"answer\":{}}}",
                    quoted(&tool.name),
                    quoted(&tool.output)
                )
            })
            .collect();
        string(&format!("[{}]", asked.join(",")))
    }

    fn tool(&self, tool: &TracedTool, id: &str) -> Value {
        let mut a = self.attrs();
        a.push(attr("langfuse.observation.type", string("tool")));
        if tool.refused {
            a.push(attr("langfuse.observation.level", string("WARNING")));
            a.push(attr(
                "langfuse.observation.status_message",
                string("refused"),
            ));
        }
        a.push(attr("langfuse.observation.input", io(&tool.input)));
        a.push(attr("langfuse.observation.output", string(&tool.output)));
        let (trace, root) = (&self.trace, Some(self.root.as_str()));
        span(trace, id, root, &tool.name, tool.started, tool.ended, a)
    }

    /// The turn's own span, the root of the others.
    fn agent(&self) -> Value {
        let t = self.turn;
        let u = &t.usage;
        let mut a = self.attrs();
        a.push(attr(
            "langfuse.internal.is_app_root",
            json!({"boolValue": true}),
        ));
        a.push(attr("langfuse.observation.type", string("agent")));
        if u.outcome != Outcome::Ok {
            a.push(attr("langfuse.observation.level", string("WARNING")));
            a.push(attr(
                "langfuse.observation.status_message",
                string(u.outcome.as_str()),
            ));
        }
        let input = match &t.system_prompt {
            None => string(&t.message),
            Some(system) => string(&format!(
                "{{\"system\":{},\"message\":{}}}",
                quoted(system),
                quoted(&t.message)
            )),
        };
        a.push(attr("langfuse.observation.input", input));
        a.push(attr("langfuse.observation.output", string(&t.final_text)));
        let mut metadata = vec![
            ("seat", quoted(&t.seat)),
            ("session_turn", u.session_turn.to_string()),
            ("outcome", quoted(u.outcome.as_str())),
            ("effort", quoted(&u.effort)),
        ];
        if u.settled_early == Some(true) {
            metadata.push(("settled_early", "true".into()));
            if let Some(waited) = u.waited_ms {
                metadata.push(("waited_ms", waited.to_string()));
            }
        }
        for (key, value) in metadata {
            a.push(attr(
                &format!("langfuse.observation.metadata.{key}"),
                string(&value),
            ));
        }
        span(
            &self.trace,
            &self.root,
            None,
            &self.name,
            t.started,
            t.ended,
            a,
        )
    }
}

/// The spans of one turn, in the order the TS exporter sends them (each as it ends: the
/// generations, the tools, then the agent), with fresh ids from `id`.
pub fn turn_spans(
    run: &TraceRun,
    t: &TracedTurn,
    link: Option<(&str, u64)>,
    id: &mut dyn FnMut(usize) -> String,
) -> Vec<Value> {
    let turn = TurnTrace {
        run,
        turn: t,
        name: format!(
            "{}.{}",
            t.role.as_deref().unwrap_or("agent"),
            t.purpose.replace(' ', "_")
        ),
        trace: id(16),
        root: id(8),
    };
    let mut spans = Vec::new();
    for (i, call) in t.calls.iter().enumerate() {
        spans.push(turn.generation(i, call, link, &id(8)));
    }
    for tool in &t.tools {
        spans.push(turn.tool(tool, &id(8)));
    }
    spans.push(turn.agent());
    spans
}

/// The OTLP request body for these spans.
pub fn export_body(spans: Vec<Value>) -> Value {
    json!({"resourceSpans": [{
        "resource": {"attributes": [attr("service.name", string("nat20-table"))], "droppedAttributesCount": 0},
        "scopeSpans": [{"scope": {"name": SCOPE.0, "version": SCOPE.1}, "spans": spans}],
    }]})
}

/// A role's prompt and the version a run plays ([`crate::prompts::Prompts::link`]), which every
/// generation of the turn links (AGT-152).
pub type PromptLink = (String, u64);

enum Job {
    Turn(Box<TracedTurn>, Option<PromptLink>),
    Flush(oneshot::Sender<()>),
}

/// Where a run's sessions send their turns: a background task that posts each turn's trace to
/// Langfuse. A turn is handed over and never waited on; a trace that fails is one line on stderr,
/// never a failed turn.
#[derive(Clone)]
pub struct Tracer {
    jobs: mpsc::UnboundedSender<Job>,
    failed: Arc<AtomicUsize>,
}

impl Tracer {
    /// A tracer posting to Langfuse with `keys`. Call it inside a tokio runtime.
    pub fn langfuse(run: TraceRun, keys: LangfuseKeys, client: reqwest::Client) -> Self {
        let (jobs, mut inbox) = mpsc::unbounded_channel::<Job>();
        let failed = Arc::new(AtomicUsize::new(0));
        let failures = failed.clone();
        tokio::spawn(async move {
            while let Some(job) = inbox.recv().await {
                match job {
                    Job::Turn(turn, link) => {
                        let link = link
                            .as_ref()
                            .map(|(name, version)| (name.as_str(), *version));
                        let spans = turn_spans(&run, &turn, link, &mut random_id);
                        if let Err(e) = post(&client, &keys, &export_body(spans)).await {
                            failures.fetch_add(1, Ordering::Relaxed);
                            eprintln!("tracing: a turn was not traced ({e})");
                        }
                    }
                    Job::Flush(done) => {
                        let _ = done.send(());
                    }
                }
            }
        });
        Self { jobs, failed }
    }

    /// How many turns Langfuse did not take so far.
    pub fn failed(&self) -> usize {
        self.failed.load(Ordering::Relaxed)
    }

    /// Hands a turn over with its role's prompt link; returns at once.
    pub fn turn(&self, turn: TracedTurn, link: Option<PromptLink>) {
        let _ = self.jobs.send(Job::Turn(Box::new(turn), link));
    }

    /// Waits until every turn handed over before it is sent, at most `timeout`; never fails.
    /// Whether it was all sent in time.
    pub async fn flush(&self, timeout: Duration) -> bool {
        let (done, sent) = oneshot::channel();
        if self.jobs.send(Job::Flush(done)).is_err() {
            return false;
        }
        let in_time = matches!(tokio::time::timeout(timeout, sent).await, Ok(Ok(())));
        if !in_time {
            eprintln!(
                "tracing: Langfuse did not answer in {} s; some traces may be missing",
                timeout.as_secs()
            );
        }
        in_time
    }
}

/// Posts one body to Langfuse's OTLP endpoint with the TS exporter's headers.
async fn post(client: &reqwest::Client, keys: &LangfuseKeys, body: &Value) -> Result<(), String> {
    let response = client
        .post(keys.url("/api/public/otel/v1/traces"))
        .header("authorization", keys.authorization())
        .header("x-langfuse-sdk-name", "javascript")
        .header("x-langfuse-sdk-version", SCOPE.1)
        .header("x-langfuse-public-key", &keys.public_key)
        .header("x-langfuse-ingestion-version", "4")
        .header("content-type", "application/json")
        // The TS exporter's own default.
        .timeout(Duration::from_secs(5))
        .body(body.to_string())
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = response.status();
    if status.is_success() {
        return Ok(());
    }
    let text = response.text().await.unwrap_or_default();
    Err(format!(
        "HTTP {} {}",
        status.as_u16(),
        text.chars().take(200).collect::<String>()
    ))
}

/// A run command's tracer: Langfuse when the keys are there (shell, else `.env` at the
/// repository root), otherwise none, with one line on stderr when the shell sets only some keys.
pub fn tracer_from_env(run: TraceRun) -> Option<Tracer> {
    let env = process_env();
    let Some(keys) = langfuse_env(&env, &crate::pack::repo().join(".env")) else {
        if let Some((set, missing)) = half_set_in_shell(&env) {
            eprintln!(
                "tracing: off, the shell sets {} but not {}, so .env is not read (all three come from one place)",
                set.join(", "),
                missing.join(", ")
            );
        }
        return None;
    };
    match crate::http::client() {
        Ok(client) => Some(Tracer::langfuse(run, keys, client)),
        Err(e) => {
            eprintln!("tracing: off, Langfuse did not start ({e})");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_written_as_javascript_writes_it() {
        assert_eq!(iso(0), "\"1970-01-01T00:00:00.000Z\"");
        assert_eq!(iso(1_794_513_600_120), "\"2026-11-12T20:00:00.120Z\"");
        assert_eq!(iso(951_782_400_000), "\"2000-02-29T00:00:00.000Z\"");
        assert_eq!(iso(-1), "\"1969-12-31T23:59:59.999Z\"");
    }

    #[test]
    fn ids_are_hex_of_their_length() {
        assert_eq!(random_id(16).len(), 32);
        assert!(random_id(8).bytes().all(|b| b.is_ascii_hexdigit()));
    }
}
