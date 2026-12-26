//! A run's model calls, kept so the run can be played again with no model (TS `record.ts`; CON-46,
//! design §7.2, §7.3). [`RecordingTransport`] appends one line per call to `responses.jsonl`: the
//! body as sent and the SSE payloads of its last attempt. [`ReplayTransport`] serves those lines
//! back, each to the call with the same body. Both read and write the TS table's files as they are,
//! keyed as TS keys them, so a run recorded by either table replays on the other. The body holds no
//! token, but it holds the Narrator's hidden scene data: a recording is a run record and stays out
//! of the repository.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;

use nat20_runtime::{
    CallEnd, CallItem, ResponsesCall, SharedTransport, Transport, call_pair, ended_call, streamed,
};

/// One recorded call: what was posted and what came back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecordedCall {
    /// The call's number in the run, from 1, in the order the calls were posted.
    pub n: u64,
    /// The request body as the table sent it.
    pub body: Value,
    /// The SSE `data:` payloads of the call's last attempt, verbatim, in order.
    pub events: Vec<String>,
    /// How many times the call started over; the earlier attempts are not kept.
    pub restarts: u64,
    /// Set when the run aborted the call before it ended.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aborted: bool,
    /// How it ended.
    pub end: CallEnd,
}

/// Wraps a transport and records every call it carries to `file`, one JSON line each.
pub struct RecordingTransport {
    inner: SharedTransport,
    file: PathBuf,
    posted: AtomicUsize,
    lock: std::sync::Arc<Mutex<()>>,
    /// Calls whose line is not written yet, and a bell rung as each is.
    writing: std::sync::Arc<(AtomicUsize, tokio::sync::Notify)>,
}

impl RecordingTransport {
    /// Records `inner`'s calls to `file`, made with its folder at the first call.
    pub fn new(inner: SharedTransport, file: &Path) -> Self {
        RecordingTransport {
            inner,
            file: file.to_path_buf(),
            posted: AtomicUsize::new(0),
            lock: std::sync::Arc::new(Mutex::new(())),
            writing: std::sync::Arc::new((AtomicUsize::new(0), tokio::sync::Notify::new())),
        }
    }

    /// Waits until every call posted so far has its line in the file: a run awaits it before it
    /// ends, since a cut call's line is written by its own task after the session has let it go.
    pub async fn written(&self) {
        let (left, bell) = &*self.writing;
        loop {
            let rung = bell.notified();
            if left.load(Ordering::SeqCst) == 0 {
                return;
            }
            rung.await;
        }
    }
}

/// Counts a call's line as written when dropped, on every way out of its task.
struct Writing(std::sync::Arc<(AtomicUsize, tokio::sync::Notify)>);

impl Drop for Writing {
    fn drop(&mut self) {
        self.0.0.fetch_sub(1, Ordering::SeqCst);
        self.0.1.notify_waiters();
    }
}

fn append_line(file: &Path, line: &RecordedCall, lock: &Mutex<()>) {
    let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let text = serde_json::to_string(line).unwrap_or_default();
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
        .and_then(|mut f| f.write_all(format!("{text}\n").as_bytes()));
    if let Err(e) = written {
        eprintln!("responses: {}: {e}", file.display());
    }
}

impl Transport for RecordingTransport {
    fn post(&self, body: &Value, cancel: CancellationToken) -> ResponsesCall {
        let n = self.posted.fetch_add(1, Ordering::SeqCst) as u64 + 1;
        let sent = body.clone();
        let mut inner = self.inner.post(body, cancel.clone());
        let (items, done, call) = call_pair();
        let (file, lock) = (self.file.clone(), self.lock.clone());
        self.writing.0.fetch_add(1, Ordering::SeqCst);
        let writing = Writing(self.writing.clone());
        tokio::spawn(async move {
            let mut events = Vec::new();
            let mut restarts = 0;
            // `Some(code)` when the call was cut: by a cancel, or by its reader going away.
            let cut = loop {
                let item = tokio::select! {
                    biased;
                    () = cancel.cancelled() => break Some("aborted"),
                    item = inner.items.recv() => item,
                };
                // Written once handed on, as TS writes what its reader pulled.
                let sent = match item {
                    None => break None,
                    Some(CallItem::Restart) => items.send(CallItem::Restart).map(|()| {
                        events.clear();
                        restarts += 1;
                    }),
                    Some(CallItem::Data(payload)) => items
                        .send(CallItem::Data(payload.clone()))
                        .map(|()| events.push(payload)),
                };
                // The reader went away with no cancel: written as TS writes it, never as an answer.
                if sent.is_err() {
                    break Some("broken_off");
                }
            };
            let line = |events: Vec<String>, restarts, end: CallEnd| RecordedCall {
                n,
                body: sent.clone(),
                events,
                restarts,
                aborted: cancel.is_cancelled(),
                end,
            };
            // A cut call's line goes out at once; an answer's once its end is known.
            if let Some(code) = cut {
                append_line(
                    &file,
                    &line(events, restarts, CallEnd::of(0, Some(code))),
                    &lock,
                );
                drop(writing);
                let end = inner.done.await.unwrap_or_else(|_| CallEnd::of(0, None));
                let _ = done.send(end);
                return;
            }
            drop(items);
            let end = inner.done.await.unwrap_or_else(|_| CallEnd::of(0, None));
            append_line(&file, &line(events, restarts, end.clone()), &lock);
            drop(writing);
            let _ = done.send(end);
        });
        call
    }

    fn held(&self) -> Option<tokio::sync::watch::Receiver<bool>> {
        self.inner.held()
    }

    fn sign_in_fix(&self) -> Option<String> {
        self.inner.sign_in_fix()
    }
}

/// The calls of a `responses.jsonl` or `responses.jsonl.gz`, in call order.
pub fn read_recording(file: &Path) -> Result<Vec<RecordedCall>, String> {
    let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let text = if file.extension().is_some_and(|e| e == "gz") {
        let mut text = String::new();
        flate2::read::MultiGzDecoder::new(&bytes[..])
            .read_to_string(&mut text)
            .map_err(|e| format!("{}: {e}", file.display()))?;
        text
    } else {
        String::from_utf8(bytes).map_err(|e| format!("{}: {e}", file.display()))?
    };
    let mut calls = text
        .split('\n')
        .filter(|line| !line.trim().is_empty())
        .map(serde_json::from_str::<RecordedCall>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("{}: {e}", file.display()))?;
    calls.sort_by_key(|call| call.n);
    Ok(calls)
}

/// A key that is an array index, which a JS object lists first, in numeric order.
fn array_index(key: &str) -> Option<u32> {
    let digits = !key.is_empty() && key.bytes().all(|b| b.is_ascii_digit());
    if !digits || (key != "0" && key.starts_with('0')) {
        return None;
    }
    key.parse::<u32>().ok().filter(|i| *i != u32::MAX)
}

/// TS `JSON.stringify` of the body rebuilt with sorted keys: index keys first in numeric order,
/// then the rest by UTF-16 code unit (`sort()`); numbers as JS writes them.
pub fn request_key_text(value: &Value) -> String {
    let mut out = String::new();
    write_sorted(value, &mut out);
    out
}

fn write_sorted(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&js_number(n)),
        Value::String(s) => out.push_str(&serde_json::to_string(s).unwrap_or_default()),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_sorted(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| match (array_index(a), array_index(b)) {
                (Some(x), Some(y)) => x.cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => a.encode_utf16().cmp(b.encode_utf16()),
            });
            out.push('{');
            for (i, key) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key).unwrap_or_default());
                out.push(':');
                write_sorted(&map[*key], out);
            }
            out.push('}');
        }
    }
}

/// A number as `JSON.stringify` writes what `JSON.parse` read.
fn js_number(n: &serde_json::Number) -> String {
    const SAFE: u64 = 1 << 53;
    if let Some(i) = n.as_u64().filter(|i| *i <= SAFE) {
        return i.to_string();
    }
    if let Some(i) = n.as_i64().filter(|i| i.unsigned_abs() <= SAFE) {
        return i.to_string();
    }
    js_float(n.as_f64().unwrap_or(0.0))
}

/// A float as JavaScript's `Number.prototype.toString` writes it: the shortest digits that read
/// back (Rust's `{:e}` gives the same digits), in plain notation for exponents -7 to 20 and
/// `1.5e-7`, `1e+21` beyond them; `-0` is `0`. The recordings' request key keeps this form, so
/// a recording replays on the build after the one that made it.
fn js_float(f: f64) -> String {
    if f == 0.0 {
        return "0".into();
    }
    let sign = if f < 0.0 { "-" } else { "" };
    let sci = format!("{:e}", f.abs());
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let k = digits.len() as i32;
    // The decimal point stands after `n` digits.
    let n = exp.parse::<i32>().unwrap_or(0) + 1;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let rest = if k > 1 {
            format!(".{}", &digits[1..])
        } else {
            String::new()
        };
        let e = n - 1;
        format!("{}{rest}e{}{e}", &digits[..1], if e < 0 { "" } else { "+" })
    };
    format!("{sign}{body}")
}

/// The key a call is found by in a recording: the sha256 of its body as JSON with object keys
/// sorted, as TS's `requestKey` writes it, but for the session's id, which every game makes anew
/// (AGT-198; TS sent none).
pub fn request_key(body: &Value) -> String {
    let mut body = body.clone();
    if let Some(fields) = body.as_object_mut() {
        fields.remove("prompt_cache_key");
    }
    let digest = Sha256::digest(request_key_text(&body).as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// What a replay served.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ReplayReport {
    /// Calls answered from the recording.
    pub answered: usize,
    /// Calls the recorded run cut, held until the table cut them again.
    pub cut: usize,
    /// Calls missing from the recording, taken for aborted calls an older recorder never wrote.
    pub unrecorded: usize,
    /// Recorded calls nobody asked for.
    pub unused: usize,
    /// Why the replay stopped the run, when it did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stopped: Option<String>,
}

/// The run report's line on a replay.
pub fn replay_line(r: &ReplayReport) -> String {
    let unrecorded = if r.unrecorded > 0 {
        format!(
            ", {} missing from the recording and cut by the table (taken for calls an older recorder never wrote)",
            r.unrecorded
        )
    } else {
        String::new()
    };
    let stopped = r
        .stopped
        .as_ref()
        .map(|why| format!("; stopped: {why}"))
        .unwrap_or_default();
    format!(
        "Replay: {} calls answered from the recording, {} cut by the table as in the recorded run{unrecorded}, {} recorded calls not asked for{stopped}",
        r.answered, r.cut, r.unused
    )
}

struct ReplayState {
    by_key: HashMap<String, VecDeque<RecordedCall>>,
    gaps: u64,
    posted: u64,
    counts: ReplayReport,
}

type OnStop = dyn Fn(&str) + Send + Sync;

/// Plays a recording back (TS `ReplayTransport`): each call is answered by the recorded call with
/// the same body, so calls made side by side may come in another order than they were recorded. A
/// call the recorded run aborted streams what it streamed then and waits until the table cuts it
/// again. As many calls as the recording has gaps in its numbers may match nothing and are held the
/// same way. Any other call that matches nothing, or one past the recording's end, stops the run.
pub struct ReplayTransport {
    state: Mutex<ReplayState>,
    on_stop: Box<OnStop>,
}

impl ReplayTransport {
    /// A replay of `calls`; `on_stop` hears why, if the run goes another way.
    pub fn new(calls: Vec<RecordedCall>, on_stop: impl Fn(&str) + Send + Sync + 'static) -> Self {
        let last = calls.iter().map(|c| c.n).max().unwrap_or(0);
        let distinct = calls.iter().map(|c| c.n).collect::<HashSet<_>>().len() as u64;
        let unused = calls.len();
        let mut by_key: HashMap<String, VecDeque<RecordedCall>> = HashMap::new();
        for call in calls {
            by_key
                .entry(request_key(&call.body))
                .or_default()
                .push_back(call);
        }
        ReplayTransport {
            state: Mutex::new(ReplayState {
                by_key,
                gaps: last.saturating_sub(distinct),
                posted: 0,
                counts: ReplayReport {
                    unused,
                    ..ReplayReport::default()
                },
            }),
            on_stop: Box::new(on_stop),
        }
    }

    /// What it served so far.
    pub fn report(&self) -> ReplayReport {
        self.state
            .lock()
            .map(|s| s.counts.clone())
            .unwrap_or_default()
    }
}

impl Transport for ReplayTransport {
    fn post(&self, body: &Value, cancel: CancellationToken) -> ResponsesCall {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.posted += 1;
        let n = state.posted;
        if state.counts.stopped.is_some() {
            return ended_call(CallEnd::of(400, Some("replay_stopped")));
        }
        if let Some(recorded) = state
            .by_key
            .get_mut(&request_key(body))
            .and_then(VecDeque::pop_front)
        {
            state.counts.unused -= 1;
            if !recorded.aborted {
                state.counts.answered += 1;
                return answered(recorded.events, Some(recorded.end), cancel);
            }
            state.counts.cut += 1;
            return answered(recorded.events, None, cancel);
        }
        if state.gaps > 0 {
            state.gaps -= 1;
            state.counts.unrecorded += 1;
            return answered(Vec::new(), None, cancel);
        }
        let why = if state.counts.unused == 0 {
            format!("call {n}: the recording ends here")
        } else {
            format!("call {n} matches no recorded call: the run went another way")
        };
        state.counts.stopped.get_or_insert_with(|| why.clone());
        drop(state);
        (self.on_stop)(&why);
        ended_call(CallEnd::of(400, Some("replay_stopped")))
    }
}

/// A recorded answer, payload by payload, then its end; with no end, a call the recorded run cut:
/// what it streamed, then nothing until the table cuts it.
fn answered(events: Vec<String>, end: Option<CallEnd>, cancel: CancellationToken) -> ResponsesCall {
    let events = events.into_iter().map(CallItem::Data).collect();
    let cut = cancel.clone();
    streamed(events, cancel, async move {
        match end {
            Some(end) if !cut.is_cancelled() => end,
            Some(_) => CallEnd::of(0, Some("aborted")),
            None => {
                cut.cancelled().await;
                CallEnd::of(0, Some("aborted"))
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use nat20_runtime::{
        FakeTransport, FunctionTool, ScriptedAnswer, SessionConfig, SessionHandle, SharedTransport,
        ToolResult, ToolSet, ToolsFuture,
    };
    use serde_json::json;

    use super::*;

    #[test]
    fn a_float_is_written_as_javascript_writes_it() {
        for (f, js) in [
            (0.0, "0"),
            (-0.0, "0"),
            (5.0, "5"),
            (-12.5, "-12.5"),
            (0.1, "0.1"),
            (0.000001, "0.000001"),
            (1.5e-7, "1.5e-7"),
            (1e-7, "1e-7"),
            (123456789012345680000.0, "123456789012345680000"),
            (1e21, "1e+21"),
            (1.25e22, "1.25e+22"),
            (0.30000000000000004, "0.30000000000000004"),
        ] {
            assert_eq!(js_float(f), js, "{f}");
        }
    }

    #[test]
    fn the_key_is_written_as_js_writes_a_sorted_object() {
        let body: Value = serde_json::from_str(
            r#"{"b":[1.0,2.5,1e21],"a":{"10":1,"2":2,"é":3,"z":4,"Z":5,"😀":6,"ｚ":7,"+1":8,"01":9}}"#,
        )
        .unwrap();
        assert_eq!(
            request_key_text(&body),
            r#"{"a":{"2":2,"10":1,"+1":8,"01":9,"Z":5,"z":4,"é":3,"😀":6,"ｚ":7},"b":[1,2.5,1e+21]}"#
        );
        assert_eq!(request_key(&json!({})).len(), 64);
    }

    #[test]
    fn a_recording_line_reads_and_writes_as_ts_writes_it() {
        let line = r#"{"n":3,"body":{"a":1},"events":["x"],"restarts":1,"aborted":true,"end":{"status":0,"code":"aborted"}}"#;
        let call: RecordedCall = serde_json::from_str(line).unwrap();
        assert!(call.aborted && call.end.code.as_deref() == Some("aborted"));
        assert_eq!(serde_json::to_string(&call).unwrap(), line);
        let plain = r#"{"n":1,"body":{},"events":[],"restarts":0,"end":{"status":429,"code":"c","message":"m","resetsAt":1800000000}}"#;
        let call: RecordedCall = serde_json::from_str(plain).unwrap();
        assert_eq!(call.end.resets_at, Some(1_800_000_000.0));
        assert!(!call.aborted);
    }

    #[test]
    fn a_gzipped_recording_of_several_members_reads_whole() {
        use std::io::Write as _;
        let dir = std::env::temp_dir().join(format!("nat20-gz-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("responses.jsonl.gz");
        let member = |n: u64| {
            let line = format!(
                r#"{{"n":{n},"body":{{}},"events":[],"restarts":0,"end":{{"status":200}}}}"#
            );
            let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
            gz.write_all(format!("{line}\n").as_bytes()).unwrap();
            gz.finish().unwrap()
        };
        std::fs::write(&file, [member(2), member(1)].concat()).unwrap();
        let calls = read_recording(&file).unwrap();
        assert_eq!(calls.iter().map(|c| c.n).collect::<Vec<_>>(), vec![1, 2]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Hands out one call made in the test, so the test feeds it item by item.
    struct Manual(Mutex<Option<ResponsesCall>>);

    impl Transport for Manual {
        fn post(&self, _body: &Value, _cancel: CancellationToken) -> ResponsesCall {
            self.0.lock().unwrap().take().unwrap()
        }
    }

    #[tokio::test]
    async fn a_call_its_reader_dropped_is_written_broken_off() {
        let dir = std::env::temp_dir().join(format!("nat20-broken-{}", std::process::id()));
        let file = dir.join("responses.jsonl");
        let (items, done, inner) = nat20_runtime::call_pair();
        let manual = Manual(Mutex::new(Some(inner)));
        let recording = RecordingTransport::new(std::sync::Arc::new(manual), &file);
        let mut call = recording.post(&json!({"x": 1}), CancellationToken::new());
        items.send(CallItem::Data("a".into())).unwrap();
        assert_eq!(call.items.recv().await, Some(CallItem::Data("a".into())));
        drop(call.items);
        items.send(CallItem::Data("b".into())).unwrap();
        drop(items);
        done.send(CallEnd::of(200, None)).unwrap();
        assert_eq!(call.done.await.unwrap(), CallEnd::of(200, None));
        let calls = read_recording(&file).unwrap();
        assert_eq!(calls[0].end, CallEnd::of(0, Some("broken_off")));
        assert_eq!(
            calls[0].events,
            vec!["a".to_string()],
            "what the reader never took is not written"
        );
        assert!(!calls[0].aborted);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn a_cut_calls_line_is_written_before_written_returns() {
        let dir = std::env::temp_dir().join(format!("nat20-written-{}", std::process::id()));
        let file = dir.join("responses.jsonl");
        let (_items, _done, inner) = nat20_runtime::call_pair();
        let recording =
            RecordingTransport::new(std::sync::Arc::new(Manual(Mutex::new(Some(inner)))), &file);
        let cancel = CancellationToken::new();
        let call = recording.post(&json!({"x": 1}), cancel.clone());
        drop(call);
        cancel.cancel();
        recording.written().await;
        let calls = read_recording(&file).unwrap();
        assert!(calls[0].aborted, "the cut call's line is in the file");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn a_replay_answers_by_body_holds_cut_calls_and_stops_on_a_stranger() {
        let call = |n, body: Value, aborted| RecordedCall {
            n,
            body,
            events: vec!["e".into()],
            restarts: 0,
            aborted,
            end: CallEnd::of(200, None),
        };
        let stops = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
        let heard = stops.clone();
        let replay = ReplayTransport::new(
            vec![
                call(1, json!({"x": 1}), false),
                call(2, json!({"x": 2}), true),
                call(4, json!({"x": 1}), false),
            ],
            move |why| heard.lock().unwrap().push(why.into()),
        );
        let cancel = CancellationToken::new();
        let mut first = replay.post(&json!({"x": 1}), cancel.clone());
        assert_eq!(first.items.recv().await, Some(CallItem::Data("e".into())));
        assert_eq!((&mut first.done).await.unwrap(), CallEnd::of(200, None));
        let cut = CancellationToken::new();
        let held = replay.post(&json!({"x": 2}), cut.clone());
        let gap = replay.post(&json!({"x": 9}), cut.clone());
        cut.cancel();
        assert_eq!(held.done.await.unwrap(), CallEnd::of(0, Some("aborted")));
        assert_eq!(gap.done.await.unwrap(), CallEnd::of(0, Some("aborted")));
        let stranger = replay.post(&json!({"x": 9}), cancel.clone());
        assert_eq!(
            stranger.done.await.unwrap(),
            CallEnd::of(400, Some("replay_stopped"))
        );
        let report = replay.report();
        assert_eq!(
            (
                report.answered,
                report.cut,
                report.unrecorded,
                report.unused
            ),
            (1, 1, 1, 1)
        );
        assert_eq!(
            *stops.lock().unwrap(),
            vec!["call 4 matches no recorded call: the run went another way"]
        );
        assert_eq!(
            replay_line(&report),
            "Replay: 1 calls answered from the recording, 1 cut by the table as in the recorded run, 1 missing from the recording and cut by the table (taken for calls an older recorder never wrote), 1 recorded calls not asked for; stopped: call 4 matches no recorded call: the run went another way"
        );
    }

    /// One tool, `say`, that answers `said`.
    struct Say;

    impl ToolSet for Say {
        fn tools(&self) -> Vec<FunctionTool> {
            vec![FunctionTool {
                name: "say".into(),
                description: "Say it.".into(),
                parameters: json!({"type": "object", "properties": {}}),
            }]
        }

        fn run<'a>(&'a self, _name: &'a str, _args: Value) -> ToolsFuture<'a> {
            Box::pin(async {
                ToolResult {
                    text: "said".into(),
                    ..ToolResult::default()
                }
            })
        }
    }

    fn text(t: &str) -> ScriptedAnswer {
        let item = json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": t}]});
        ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {"output": [item]}}).to_string(),
            )],
            end: None,
        }
    }

    fn open(transport: SharedTransport) -> SessionHandle {
        let config = SessionConfig::new("dm", "gpt-6.1-terra", "medium", "You are the Narrator.");
        SessionHandle::open(config, transport, Arc::new(Say))
    }

    /// A turn recorded through the rig path plays again with no model: each call finds its
    /// recorded answer by its body, the same result comes back, and nothing is left over.
    #[tokio::test]
    async fn a_recorded_turn_replays_through_the_rig_path_with_no_model() {
        let say =
            json!({"type": "function_call", "call_id": "c1", "name": "say", "arguments": "{}"});
        let reasoning =
            json!({"type": "reasoning", "id": "rs_1", "encrypted_content": "E", "summary": []});
        let script = move |_: &Value, n: usize| match n {
            1 => ScriptedAnswer {
                events: vec![CallItem::Data(
                    json!({"type": "response.completed", "response": {
                        "output": [reasoning.clone(), say.clone()],
                        "usage": {"input_tokens": 10, "output_tokens": 2,
                                  "input_tokens_details": {"cached_tokens": 8}}}})
                    .to_string(),
                )],
                end: None,
            },
            _ => text("The green is quiet."),
        };
        let dir = std::env::temp_dir().join(format!("nat20-rig-replay-{}", std::process::id()));
        let file = dir.join("responses.jsonl");
        let recording = Arc::new(RecordingTransport::new(
            Arc::new(FakeTransport::new(script)),
            &file,
        ));
        let session = open(recording.clone());
        let first = session.turn("Narrate.", "narrate").await.expect("a turn");
        let second = session.turn("Again.", "narrate").await.expect("a turn");
        session.close().await;
        recording.written().await;
        assert_eq!(first.usage.cache_read_tokens, 8);
        assert_eq!(first.usage.input_tokens, 2);
        assert_eq!(first.usage.tools, vec!["say".to_string()]);

        let calls = read_recording(&file).expect("the recording");
        assert_eq!(calls.len(), 3);
        let stops = Arc::new(Mutex::new(Vec::new()));
        let heard = stops.clone();
        let replay = Arc::new(ReplayTransport::new(calls, move |why| {
            heard.lock().unwrap().push(why.to_string());
        }));
        let again = open(replay.clone());
        let replayed = again.turn("Narrate.", "narrate").await.expect("a turn");
        let replayed_second = again.turn("Again.", "narrate").await.expect("a turn");
        again.close().await;
        assert_eq!(replayed.final_text, first.final_text);
        assert_eq!(replayed_second.final_text, second.final_text);
        let report = replay.report();
        assert_eq!((report.answered, report.unused), (3, 0));
        assert!(stops.lock().unwrap().is_empty(), "{:?}", report.stopped);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
