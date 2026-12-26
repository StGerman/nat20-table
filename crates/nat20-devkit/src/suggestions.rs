//! `nat20-dev suggestions <run>…`: what the table suggested to the human and what they sent
//! instead (AGT-181; nat20-app `docs/dock-field-state-design.md` §6), read from each run's
//! `suggestions.jsonl` and, for the questions themselves, its `inputs.jsonl`.
//!
//! First the counts, one block for each version of `prompts/suggest.md` with its model, over all
//! the runs named; then every question with its rows beside what was sent. The counts only point at
//! where to read: a prompt is never chosen by how many rows were taken, and the share of answers
//! in the player's own words must not fall.
//!
//! `--replay` asks every saved question again, with the prompt its run had and with the
//! checkout's `prompts/suggest.md` (or `--prompt <file>`), and prints both answers under what the
//! player sent. Two model calls a question, with `NAT20_CHATGPT_TOKEN_FILE`.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use nat20_runtime::SharedTransport;
use nat20_table::agent_wire::AgentWire;
use nat20_table::prompts::{PromptName, parse_prompt_file};
use nat20_table::responses::DirectTransport;
use nat20_table::suggest::{
    LOG_FILE, NoRows, Suggestion, ask_rows, instructions, last_heard, pack_alone, seat_of,
};
use serde::Deserialize;

use crate::Outcome;
use crate::moves_check::{SceneCheck, checked, own_totals, totals};

/// A replayed call that takes longer is given up, so one that hangs doesn't hold the report back.
/// The table waits less (`nat20_table::suggest::LIMIT`): here a slow answer is still worth reading.
const REPLAY_LIMIT: Duration = Duration::from_secs(30);

/// One question of a run.
pub struct Question {
    /// Its line in the record.
    pub record: Suggestion,
    /// The message the suggester read; none when the rows of an earlier question were sent again,
    /// or when the run kept no inputs.
    pub message: Option<String>,
}

/// A run's questions, in the order they closed.
pub struct Asked {
    /// The run folder's name.
    pub run: String,
    /// The questions.
    pub questions: Vec<Question>,
    /// The prompt the suggester had, from the run's inputs.
    pub prompt: Option<String>,
    /// What Dina found in the scenes she has read; empty from [`read`].
    pub checks: Vec<SceneCheck>,
}

/// A line of `inputs.jsonl`, as far as the suggester's lines go.
#[derive(Deserialize)]
struct Input {
    seat: String,
    text: String,
    ask: Option<String>,
}

/// Reads a run's record and what the suggester read. A run with no record is refused: it had the
/// suggestions off, or it is older than they are.
pub fn read(run: &Path) -> Result<Asked, String> {
    let name = run
        .canonicalize()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| run.display().to_string());
    if !run.join(LOG_FILE).is_file() {
        return Err(format!(
            "{name}: no {LOG_FILE}: nobody was suggested a move in this run"
        ));
    }
    let records: Vec<Suggestion> = lines_of(&name, LOG_FILE, &crate::read(run, LOG_FILE)?)?;
    // A run whose inputs are gone is still counted: it only can't be asked again.
    let inputs: Vec<Input> = match crate::read(run, "inputs.jsonl") {
        Ok(text) => lines_of(&name, "inputs.jsonl", &text)?,
        Err(_) => Vec::new(),
    };
    let mut prompt = None;
    let mut messages: BTreeMap<(String, String), String> = BTreeMap::new();
    for input in inputs {
        if !records.iter().any(|r| seat_of(&r.hero) == input.seat) {
            continue;
        }
        match input.ask {
            Some(ask) => {
                messages.insert((input.seat, ask), input.text);
            }
            None => prompt = prompt.or(Some(input.text)),
        }
    }
    let questions = records
        .into_iter()
        .map(|record| Question {
            message: messages.remove(&(seat_of(&record.hero), record.ask.clone())),
            record,
        })
        .collect();
    Ok(Asked {
        run: name,
        questions,
        prompt,
        checks: Vec::new(),
    })
}

/// [`read`], with what Dina found in the run so far beside it.
pub fn read_checked(run: &Path) -> Result<Asked, String> {
    Ok(Asked {
        checks: checked(run)?,
        ..read(run)?
    })
}

fn lines_of<T: serde::de::DeserializeOwned>(
    run: &str,
    file: &str,
    text: &str,
) -> Result<Vec<T>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(i, line)| {
            serde_json::from_str(line).map_err(|e| format!("{run}/{file} line {}: {e}", i + 1))
        })
        .collect()
}

/// What the player sent, beside the rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sent {
    /// A row as it was offered.
    Offered(u32),
    /// Words that began as a row.
    Changed(u32),
    /// Words of their own.
    Own,
    /// An option, a command, a way back: no words.
    Else,
}

pub(crate) fn sent(record: &Suggestion) -> Sent {
    let sent = &record.sent;
    if sent["kind"] != "text" {
        return Sent::Else;
    }
    let row = sent["n"].as_u64().and_then(|n| u32::try_from(n).ok());
    match row {
        Some(n) if sent["edited"] == true => Sent::Changed(n),
        Some(n) => Sent::Offered(n),
        None => Sent::Own,
    }
}

/// The row the answer began as.
fn row_of(sent: Sent) -> Option<u32> {
    match sent {
        Sent::Offered(n) | Sent::Changed(n) => Some(n),
        Sent::Own | Sent::Else => None,
    }
}

/// How many of `records` hold.
fn count<'a>(records: &[&'a Suggestion], holds: impl Fn(&'a Suggestion) -> bool) -> usize {
    records.iter().filter(|r| holds(r)).count()
}

/// The counts, one block for each prompt and model that wrote rows.
pub fn counts(runs: &[Asked]) -> Vec<String> {
    let mut versions: BTreeMap<(&str, &str, &str), Vec<&Suggestion>> = BTreeMap::new();
    for record in runs.iter().flat_map(|r| &r.questions).map(|q| &q.record) {
        versions
            .entry((&record.prompt, &record.model, &record.effort))
            .or_default()
            .push(record);
    }
    let mut lines = Vec::new();
    for ((prompt, model, effort), records) in versions {
        lines.push(format!(
            "Prompt {prompt}, {model} {effort}: {} questions",
            records.len()
        ));
        lines.push(format!("  no rows: {}", none_counts(&records)));
        lines.extend(use_counts(&records));
        lines.extend(time_counts(&records));
        let read = runs.iter().flat_map(|r| &r.checks);
        let read: Vec<&SceneCheck> = read
            .filter(|c| (&*c.prompt, &*c.model, &*c.effort) == (prompt, model, effort))
            .collect();
        if !read.is_empty() {
            lines.push(format!("  Dina read {}", totals(&read)));
            lines.push(format!("  the player's own moves: {}", own_totals(&read)));
        }
    }
    lines
}

fn none_counts(records: &[&Suggestion]) -> String {
    let why = [
        (NoRows::Timeout, "timeout"),
        (NoRows::Error, "error"),
        (NoRows::Unusable, "unusable"),
        (NoRows::Late, "answered first"),
        (NoRows::Quiet, "chosen silence"),
    ];
    let counts: Vec<String> = why
        .iter()
        .map(|(why, name)| format!("{name} {}", count(records, |r| r.none == Some(*why))))
        .collect();
    counts.join(", ")
}

/// How the rows were used, where the player saw them.
fn use_counts(records: &[&Suggestion]) -> Vec<String> {
    let seen: Vec<&Suggestion> = records
        .iter()
        .copied()
        .filter(|r| r.rows.is_some() && r.seen == Some(true))
        .collect();
    let unsaid = count(records, |r| r.rows.is_some() && r.seen.is_none());
    let left = count(&seen, |r| {
        let used = row_of(sent(r));
        r.tapped.iter().flatten().any(|n| Some(*n) != used)
    });
    let places: Vec<String> = ["first", "second", "third"]
        .into_iter()
        .zip(1..)
        .map(|(place, n)| {
            let taken = count(&seen, |r| row_of(sent(r)) == Some(n));
            format!("{place} {taken}")
        })
        .collect();
    vec![
        format!(
            "  rows seen: {} (not seen {}, the window didn't say {unsaid})",
            seen.len(),
            count(records, |r| r.rows.is_some() && r.seen == Some(false)),
        ),
        format!(
            "  sent where they were seen: as offered {}, changed {}, own words {}, not words {}",
            count(&seen, |r| matches!(sent(r), Sent::Offered(_))),
            count(&seen, |r| matches!(sent(r), Sent::Changed(_))),
            count(&seen, |r| sent(r) == Sent::Own),
            count(&seen, |r| sent(r) == Sent::Else),
        ),
        format!("  tapped, then another row or none: {left}"),
        format!("  taken by place: {}", places.join(", ")),
    ]
}

/// How long the rows took, rows sent again left out, against how long the player did.
fn time_counts(records: &[&Suggestion]) -> Vec<String> {
    let new = records.iter().filter(|r| r.rows_from.is_none());
    let rows: Vec<u64> = new.filter_map(|r| r.rows_ms).collect();
    let ahead: Vec<u64> = records.iter().filter_map(|r| r.ahead_ms).collect();
    let answers: Vec<u64> = records.iter().map(|r| r.answer_ms).collect();
    let mut lines = Vec::new();
    for (what, times) in [
        ("asked for ahead of the question", ahead),
        ("rows after", rows),
        ("answered after", answers),
    ] {
        if let (Some(half), Some(most)) = (nth(&times, 50), nth(&times, 95)) {
            lines.push(format!(
                "  {what}: p50 {}, p95 {}",
                seconds(half),
                seconds(most)
            ));
        }
    }
    lines
}

/// The nearest-rank percentile.
fn nth(times: &[u64], percent: usize) -> Option<u64> {
    let mut times = times.to_vec();
    times.sort_unstable();
    let rank = (times.len() * percent).div_ceil(100);
    times.get(rank.checked_sub(1)?).copied()
}

/// Tenths of a second, from milliseconds.
fn seconds(ms: u64) -> String {
    let tenths = (ms + 50) / 100;
    format!("{}.{} s", tenths / 10, tenths % 10)
}

/// A question as a person reads it: the last story line, the rows, what was sent.
pub fn question_lines(question: &Question) -> Vec<String> {
    let r = &question.record;
    let scene = r.scene.as_deref().unwrap_or("no scene");
    let mut lines = vec![format!(
        "{} · {scene} · answered after {}",
        r.ask,
        seconds(r.answer_ms)
    )];
    if let Some(heard) = question.message.as_deref().and_then(last_heard) {
        lines.push(format!("  … {heard}"));
    }
    lines.extend(offered_lines(r).into_iter().map(|line| format!("  {line}")));
    lines.push(format!("  sent, {}", sent_line(r)));
    lines
}

/// What was offered at a question, or why nothing was.
pub(crate) fn offered_lines(r: &Suggestion) -> Vec<String> {
    let from = r.rows_from.as_ref();
    let from = from.map_or(String::new(), |ask| {
        format!(", as at {ask}, not written again")
    });
    let seen = match r.seen {
        Some(true) => ", seen",
        Some(false) => ", not seen",
        None => "",
    };
    match (&r.rows, r.none) {
        (Some(rows), _) => {
            let after = seconds(r.rows_ms.unwrap_or_default());
            let ahead = r
                .ahead_ms
                .map(|ms| format!(", asked for {} ahead", seconds(ms)));
            let ahead = ahead.unwrap_or_default();
            let mut lines = vec![format!("rows after {after}{ahead}{from}{seen}:")];
            lines.extend(row_lines(rows, r.tapped.as_deref().unwrap_or_default()));
            lines
        }
        (None, why) => vec![format!("no rows: {}{from}", why_none(why))],
    }
}

fn why_none(why: Option<NoRows>) -> &'static str {
    match why {
        Some(NoRows::Timeout) => "they took too long",
        Some(NoRows::Error) => "the call failed",
        Some(NoRows::Unusable) => "not three rows the table could show",
        Some(NoRows::Late) => "the player answered first",
        Some(NoRows::Quiet) => "the suggester chose silence",
        None => "the record doesn't say why",
    }
}

fn row_lines(rows: &[String], tapped: &[u32]) -> Vec<String> {
    (1..)
        .zip(rows)
        .map(|(n, row)| {
            let mark = if tapped.contains(&n) { " (tapped)" } else { "" };
            format!("  {n} {row}{mark}")
        })
        .collect()
}

/// What the player sent, in one line.
pub(crate) fn sent_line(record: &Suggestion) -> String {
    let words = record.sent["text"].as_str().unwrap_or_default();
    match sent(record) {
        Sent::Offered(n) => format!("row {n} as offered: {words}"),
        Sent::Changed(n) => format!("row {n} changed: {words}"),
        Sent::Own => format!("own words: {words}"),
        Sent::Else => format!("not words: {}", record.sent),
    }
}

/// The report over runs: the counts, then each run's questions. With `replay`, both prompts'
/// answers stand under each question that can be asked again.
pub async fn report(runs: &[Asked], replay: Option<&Replay>) -> Outcome {
    let mut lines = counts(runs);
    for run in runs {
        lines.push(String::new());
        lines.push(format!("{}:", run.run));
        for question in &run.questions {
            lines.push(String::new());
            lines.extend(question_lines(question));
            if let Some(replay) = replay {
                lines.extend(replay.lines(run, question).await);
            }
        }
    }
    Outcome {
        lines,
        passed: true,
    }
}

/// Asks saved questions again.
pub struct Replay {
    /// The instructions of the new `prompts/suggest.md`.
    pub prompt: String,
    /// Where the calls go.
    pub transport: SharedTransport,
}

impl Replay {
    /// With the prompt in the file `prompt`, the calls made with the sign-in in `token_file`.
    pub fn new(prompt: &Path, token_file: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(prompt)
            .map_err(|e| format!("cannot read {}: {e}", prompt.display()))?;
        let transport: SharedTransport = Arc::new(DirectTransport::new(token_file)?);
        Ok(Replay {
            prompt: instructions(&parse_prompt_file(PromptName::Suggest, &raw).text)?,
            transport,
        })
    }

    async fn lines(&self, run: &Asked, question: &Question) -> Vec<String> {
        let Some(message) = &question.message else {
            return Vec::new();
        };
        let mut lines = Vec::new();
        let old = run.prompt.as_deref();
        for (which, prompt) in [
            ("its own prompt", old),
            ("the new prompt", Some(&self.prompt)),
        ] {
            let Some(prompt) = prompt else {
                continue;
            };
            let r = &question.record;
            // A wire keeps the first pack it is given, so each prompt has a wire of its own.
            let wire = AgentWire::here(self.transport.clone());
            let started = Instant::now();
            let rows = match wire.carry(&pack_alone(prompt, &r.hero, &r.model, &r.effort)) {
                Ok(()) => {
                    let agent = seat_of(&r.hero);
                    let asking = ask_rows(&wire, &agent, message);
                    let rows = tokio::time::timeout(REPLAY_LIMIT, asking).await;
                    rows.unwrap_or(Err(NoRows::Timeout))
                }
                Err(_) => Err(NoRows::Error),
            };
            let took = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
            match rows {
                Ok(rows) => {
                    lines.push(format!("  again with {which}, after {}:", seconds(took)));
                    let rows = row_lines(&rows, &[]);
                    lines.extend(rows.into_iter().map(|row| format!("  {row}")));
                }
                Err(why) => {
                    let why = why_none(Some(why));
                    lines.push(format!("  again with {which}, no rows: {why}"));
                }
            }
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    use nat20_runtime::{CallItem, FakeTransport, ResponsesCall, ScriptedAnswer, Transport};
    use serde_json::{Value, json};
    use tokio_util::sync::CancellationToken;

    const STORY: &str = "The table waits for the player's words. Three moves:";

    /// A line of the record at ask `ask`, with `over` laid over it.
    fn record(ask: &str, over: Value) -> Value {
        let mut line = json!({
            "at": "2026-12-27T18:04:11Z", "ask": ask, "scene": "s1", "hero": "bren", "lang": "en",
            "model": "m", "effort": "low", "prompt": "0123456789abcdef",
            "rows": ["Look over the wheel", "Ask the reeve who saw it", "Walk on"], "none": null,
            "rows_ms": 3120, "seen": true, "tapped": [],
            "sent": {"kind": "text", "text": "I sit down"}, "answer_ms": 21400,
        });
        for (key, value) in over.as_object().expect("an object") {
            line[key] = value.clone();
        }
        line
    }

    /// A run folder with these questions, and what the suggester read at `a1`.
    fn run_of(name: &str, records: &[Value]) -> PathBuf {
        let run = std::env::temp_dir().join(format!("suggestions-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&run).expect("the run folder");
        let text = |lines: &[Value]| -> String { lines.iter().map(|l| format!("{l}\n")).collect() };
        std::fs::write(run.join(LOG_FILE), text(records)).expect("the record");
        let message = format!("Bren.\n\ndm: The wheel has stopped.\n\n{STORY}");
        let inputs = [
            json!({"seat": "suggest:bren", "text": "The old prompt."}),
            json!({"seat": "torva", "text": "Not the suggester's."}),
            json!({"seat": "suggest:bren", "text": "A moment no question came of."}),
            json!({"seat": "suggest:bren", "ask": "a1", "text": message}),
        ];
        std::fs::write(run.join("inputs.jsonl"), text(&inputs)).expect("the inputs");
        run
    }

    fn text(words: &str, n: u32, edited: bool) -> Value {
        json!({"kind": "text", "text": words, "n": n, "edited": edited})
    }

    #[test]
    fn the_counts_say_how_the_rows_were_used() {
        let run = run_of(
            "counts",
            &[
                record("a1", json!({"ahead_ms": 4200})),
                record(
                    "a2",
                    json!({"tapped": [1], "sent": text("Look over the wheel", 1, false)}),
                ),
                record(
                    "a3",
                    json!({"tapped": [1, 2], "sent": text("Ask the reeve", 2, true),
                        "rows_from": "a2", "rows_ms": 9}),
                ),
                record(
                    "a4",
                    json!({"tapped": [3], "sent": {"kind": "option", "number": 1}}),
                ),
                record("a5", json!({"seen": false})),
                record("a6", json!({"rows": null, "none": "late", "rows_ms": null})),
                record("a7", json!({"prompt": "fedcba9876543210"})),
            ],
        );
        let lines = counts(&[read(&run).expect("the run")]);
        std::fs::remove_dir_all(&run).expect("cleaned");
        assert_eq!(
            lines[..10],
            [
                "Prompt 0123456789abcdef, m low: 6 questions",
                "  no rows: timeout 0, error 0, unusable 0, answered first 1, chosen silence 0",
                "  rows seen: 4 (not seen 1, the window didn't say 0)",
                "  sent where they were seen: as offered 1, changed 1, own words 1, not words 1",
                "  tapped, then another row or none: 2",
                "  taken by place: first 1, second 1, third 0",
                "  asked for ahead of the question: p50 4.2 s, p95 4.2 s",
                "  rows after: p50 3.1 s, p95 3.1 s",
                "  answered after: p50 21.4 s, p95 21.4 s",
                "Prompt fedcba9876543210, m low: 1 questions",
            ]
        );
    }

    /// Each question stands with its rows and what was sent; asked again, the run's own prompt
    /// goes first and the new one second, on the same message.
    #[tokio::test]
    async fn a_question_is_asked_again_with_both_prompts() {
        let edited = json!({"ahead_ms": 4200, "tapped": [2], "sent": text("Ask the reeve his name", 2, true)});
        let run = run_of("replay", &[record("a1", edited), record("a2", json!({}))]);
        let asked = read(&run).expect("the run");
        std::fs::remove_dir_all(&run).expect("cleaned");
        let model = Arc::new(FakeTransport::new(|_, n| {
            let rows = if n == 1 {
                "Look\nAsk\nWait"
            } else {
                "Look\nAsk"
            };
            let item = json!({"type": "message", "role": "assistant",
                "content": [{"type": "output_text", "text": rows}]});
            let done = json!({"type": "response.completed", "response": {"output": [item]}});
            ScriptedAnswer {
                events: vec![CallItem::Data(done.to_string())],
                end: None,
            }
        }));
        let to = model.clone();
        let replay = Replay {
            prompt: "The new prompt.".into(),
            transport: to.clone(),
        };
        let report = report(&[asked], Some(&replay)).await;
        let from = report.lines.iter().position(|l| l.starts_with("a1 "));
        let lines = &report.lines[from.expect("the question")..];
        assert_eq!(
            lines[..7],
            [
                "a1 · s1 · answered after 21.4 s",
                "  … dm: The wheel has stopped.",
                "  rows after 3.1 s, asked for 4.2 s ahead, seen:",
                "    1 Look over the wheel",
                "    2 Ask the reeve who saw it (tapped)",
                "    3 Walk on",
                "  sent, row 2 changed: Ask the reeve his name",
            ]
        );
        assert!(lines[7].starts_with("  again with its own prompt, after "));
        assert_eq!(lines[8], "    1 Look");
        let refused = "  again with the new prompt, no rows: not three rows the table could show";
        assert_eq!(lines[11], refused);
        // The rows of `a2` came with no saved message: it is not asked again.
        let bodies: Vec<String> = model.bodies().iter().map(Value::to_string).collect();
        assert_eq!(bodies.len(), 2);
        assert!(bodies[0].contains("The old prompt.") && bodies[1].contains("The new prompt."));
        assert!(bodies.iter().all(|b| b.contains("The wheel has stopped.")));
    }

    /// A model that takes the call and never answers.
    struct Never;

    impl Transport for Never {
        fn post(&self, _body: &Value, cancel: CancellationToken) -> ResponsesCall {
            let (items, done, call) = nat20_runtime::call_pair();
            tokio::spawn(async move {
                cancel.cancelled().await;
                drop((items, done));
            });
            call
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_call_that_hangs_does_not_hold_the_report() {
        let run = run_of("hangs", &[record("a1", json!({}))]);
        let asked = read(&run).expect("the run");
        std::fs::remove_dir_all(&run).expect("cleaned");
        let replay = Replay {
            prompt: "The new prompt.".into(),
            transport: Arc::new(Never),
        };
        let report = report(&[asked], Some(&replay)).await;
        let last = "  again with the new prompt, no rows: they took too long";
        assert_eq!(report.lines.last().map(String::as_str), Some(last));
    }

    #[test]
    fn a_run_with_no_record_is_refused() {
        let run = run_of("none", &[]);
        std::fs::remove_file(run.join(LOG_FILE)).expect("removed");
        let why = read(&run).err().expect("refused");
        std::fs::remove_dir_all(&run).expect("cleaned");
        assert!(why.contains("no suggestions.jsonl"), "{why}");
    }
}
