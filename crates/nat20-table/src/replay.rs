//! A recorded seat wire played to a seat with no model (`nat20 new --replay`, design §5.4): a run's
//! `seat-wire.jsonl` (`{seq, seat, event}` and `{seat, message}` lines) or a golden
//! `*.tape.jsonl` (the same, a `hello` first and the page's own actions between). Events go out at
//! the tape's pace once a phone sits down; each ask waits for any answer, which moves the tape
//! on, and a `quit` ends it.

use std::{path::Path, time::Duration};

use nat20_seat_contract::{HostMessage, Language, PlayerIntent, SeatCommand, TableEvent};
use serde::Deserialize;
use serde_json::Value;

use crate::seat::{Asked, SeatConfig, SeatHandle, Waits};

/// The pause between events when the request names none.
pub const DEFAULT_PACE_MS: u64 = 300;

/// One line of a tape the replay reads; a page's action reads as neither and is skipped.
#[derive(Deserialize)]
struct Line {
    #[serde(default)]
    event: Option<Value>,
    #[serde(default)]
    message: Option<Value>,
    #[serde(default)]
    seat: Option<String>,
}

/// One step the replay takes.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Show this event.
    Event(TableEvent),
    /// Send this message (an ask is asked, the rest forwarded).
    Message(HostMessage),
}

/// A tape read and checked.
#[derive(Debug, Clone)]
pub struct Tape {
    /// What the seat says in `hello`.
    pub config: SeatConfig,
    /// The steps, in order.
    pub steps: Vec<Step>,
}

impl Tape {
    /// Reads a tape; `run` names it when its `hello` does not.
    pub fn read(path: &Path) -> Result<Tape, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("tape")
            .trim_end_matches(".jsonl")
            .trim_end_matches(".tape")
            .to_owned();
        // A run folder's `seat-wire.jsonl` has no `hello`: its folder is the run's id.
        let name = match path.parent().and_then(Path::file_name) {
            Some(folder) if name == "seat-wire" => folder.to_string_lossy().into_owned(),
            _ => name,
        };
        Tape::parse(&text, &name)
    }

    /// Reads a tape's text.
    pub fn parse(text: &str, name: &str) -> Result<Tape, String> {
        let mut config = SeatConfig {
            run: name.to_owned(),
            language: Language::En,
            handle: String::new(),
            title: String::new(),
            names: None,
            tape: None,
        };
        let mut steps = Vec::new();
        for (index, raw) in text.lines().enumerate() {
            if raw.trim().is_empty() {
                continue;
            }
            let line: Line = serde_json::from_str(raw)
                .map_err(|error| format!("line {}: not a tape line: {error}", index + 1))?;
            if let Some(seat) = &line.seat
                && config.handle.is_empty()
            {
                config.handle.clone_from(seat);
            }
            if let Some(event) = line.event {
                // An event this table cannot type (an older run's, or a kind it does not know) is
                // skipped, as a window skips it; the rest of the tape still plays.
                match serde_json::from_value::<TableEvent>(event) {
                    Ok(TableEvent::Unknown) | Err(_) => {}
                    Ok(event) => steps.push(Step::Event(event)),
                }
            } else if let Some(message) = line.message {
                let message: HostMessage = serde_json::from_value(message).map_err(|error| {
                    format!("line {}: not a seat-wire message: {error}", index + 1)
                })?;
                match message {
                    HostMessage::Hello {
                        run,
                        language,
                        handle,
                        title,
                        names,
                        ..
                    } => {
                        config = SeatConfig {
                            run,
                            language,
                            handle,
                            title,
                            names,
                            tape: None,
                        };
                    }
                    // What the table refused was never the table's to say again.
                    HostMessage::Refused { .. } => {}
                    other => steps.push(Step::Message(other)),
                }
            }
        }
        if steps.is_empty() {
            return Err("the tape holds no seat-wire line".into());
        }
        if config.handle.is_empty() {
            return Err("the tape names no seat".into());
        }
        Ok(Tape { config, steps })
    }

    /// The tape's title for `nat20 ls`: its adventure's, else its run's.
    pub fn title(&self) -> String {
        if self.config.title.is_empty() {
            self.config.run.clone()
        } else {
            self.config.title.clone()
        }
    }
}

/// Plays `steps` to the seat once a window sits down. Returns when the tape ends or the human
/// quits.
pub async fn play(seat: SeatHandle, steps: Vec<Step>, pace: Duration) {
    seat.seated().await;
    let mut asked = None;
    for step in steps {
        // An ask stays open while the messages after it (suggestions, who the table waits on)
        // go out; the next event or ask waits for its answer.
        if matches!(
            step,
            Step::Event(_) | Step::Message(HostMessage::Ask { .. })
        ) && let Some(open) = asked.take()
            && answered_quit(open).await
        {
            return;
        }
        match step {
            Step::Event(event) => {
                seat.show(event).await;
                tokio::time::sleep(pace).await;
            }
            Step::Message(HostMessage::Ask { prompt, .. }) => {
                asked = Some(seat.ask_open(prompt).await);
            }
            Step::Message(HostMessage::Busy { on, who, lands }) => {
                seat.busy(Waits { on, who, lands }).await;
            }
            Step::Message(HostMessage::Preview { text }) => seat.preview(text).await,
            Step::Message(HostMessage::Unnarrated {}) => seat.unnarrated().await,
            Step::Message(HostMessage::Answering { on }) => seat.answering(on).await,
            Step::Message(HostMessage::Suggest { state, rows }) => seat.suggest(state, rows).await,
            Step::Message(_) => {}
        }
    }
    if let Some(open) = asked
        && answered_quit(open).await
    {
        return;
    }
    seat.busy(Waits::default()).await;
}

async fn answered_quit(asked: Asked) -> bool {
    asked.wait().await
        == PlayerIntent::Command {
            name: SeatCommand::Quit,
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_golden_tape_reads() {
        let tape = Tape::read(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../contract/seat/goldens/yard.tape.jsonl"),
        )
        .unwrap();
        assert_eq!(tape.config.handle, "bren");
        assert_eq!(tape.config.run, "yard");
        assert!(
            tape.steps
                .iter()
                .any(|s| matches!(s, Step::Message(HostMessage::Ask { .. })))
        );
    }

    #[test]
    fn a_run_wire_without_hello_takes_its_seat_and_name() {
        let tape = Tape::parse(
            r#"{"seq":1,"seat":"bren","event":{"kind":"narration","speaker":"dm","text":"x"}}"#,
            "seat-wire",
        )
        .unwrap();
        assert_eq!(tape.config.handle, "bren");
        assert_eq!(tape.title(), "seat-wire");
    }

    /// The next message the window gets that is not `hello`, or nothing within 200 ms.
    async fn next(rx: &mut tokio::sync::mpsc::Receiver<nat20_runtime::Outgoing>) -> Option<Value> {
        loop {
            let got = tokio::time::timeout(Duration::from_millis(200), rx.recv())
                .await
                .ok()??;
            let nat20_runtime::Outgoing::Text(text) = got else {
                return None;
            };
            let value: Value = serde_json::from_str(&text).unwrap();
            if value["type"] != "hello" {
                return Some(value);
            }
        }
    }

    #[tokio::test]
    async fn what_follows_an_ask_goes_out_before_its_answer_and_the_next_event_after() {
        let tape = Tape::parse(
            concat!(
                r#"{"seq":1,"seat":"bren","event":{"kind":"narration","speaker":"dm","text":"one"}}"#,
                "\n",
                r#"{"seat":"bren","message":{"type":"ask","id":"a1","prompt":{"kind":"explore"}}}"#,
                "\n",
                r#"{"seat":"bren","message":{"type":"suggest","state":"rows","rows":["Go"]}}"#,
                "\n",
                r#"{"seq":2,"seat":"bren","event":{"kind":"narration","speaker":"dm","text":"two"}}"#,
            ),
            "t",
        )
        .unwrap();
        assert_eq!(tape.steps.len(), 4, "{:?}", tape.steps);
        let stop = tokio_util::sync::CancellationToken::new();
        let seat = SeatHandle::spawn(tape.config, stop.clone());
        let (out, mut rx) = tokio::sync::mpsc::channel(nat20_runtime::OUTBOX);
        seat.connect(1, out).await;
        tokio::spawn(play(seat.clone(), tape.steps, Duration::ZERO));
        assert_eq!(next(&mut rx).await.unwrap()["type"], "event");
        assert_eq!(next(&mut rx).await.unwrap()["type"], "ask");
        assert_eq!(next(&mut rx).await.unwrap()["type"], "suggest");
        assert_eq!(next(&mut rx).await, None, "event 2 waits for the answer");
        seat.frame(
            1,
            r#"{"type":"intent","id":"a1","intent":{"kind":"text","text":"go"}}"#.into(),
        )
        .await;
        assert_eq!(next(&mut rx).await.unwrap()["event"]["text"], "two");
        stop.cancel();
    }

    #[test]
    fn a_run_folders_seat_wire_is_named_by_its_folder() {
        let dir = std::env::temp_dir().join(format!("full-2026-12-06-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("seat-wire.jsonl");
        std::fs::write(
            &path,
            r#"{"seq":1,"seat":"bren","event":{"kind":"narration","speaker":"dm","text":"x"}}"#,
        )
        .unwrap();
        let tape = Tape::read(&path).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(tape.config.run, dir.file_name().unwrap().to_str().unwrap());
    }

    #[test]
    fn an_event_it_cannot_type_is_skipped() {
        let tape = Tape::parse(
            concat!(
                r#"{"seq":1,"seat":"bren","event":{"kind":"said","text":"/pause"}}"#,
                "\n",
                r#"{"seq":2,"seat":"bren","event":{"kind":"later","text":"x"}}"#,
                "\n",
                r#"{"seq":3,"seat":"bren","event":{"kind":"status","text":"ok"}}"#,
            ),
            "x",
        )
        .unwrap();
        assert_eq!(
            tape.steps,
            vec![Step::Event(TableEvent::Status { text: "ok".into() })]
        );
    }

    #[test]
    fn an_empty_tape_is_refused() {
        assert!(Tape::parse("{\"action\":\"answered\"}\n", "x").is_err());
    }

    /// Values as a tape compares them: nulls dropped, numbers as `f64` (TS writes `5`, serde `5.0`
    /// for a float field).
    fn normal(value: &Value) -> Value {
        match value {
            Value::Object(map) => Value::Object(
                map.iter()
                    .filter(|(_, v)| !v.is_null())
                    .map(|(k, v)| (k.clone(), normal(v)))
                    .collect(),
            ),
            Value::Array(items) => Value::Array(items.iter().map(normal).collect()),
            Value::Number(n) => serde_json::json!(n.as_f64()),
            other => other.clone(),
        }
    }

    /// A golden tape played to a seat with a run folder writes the same `seat-wire.jsonl` back:
    /// every event and message, `hello` and the page's actions aside, numbered from 1.
    #[tokio::test]
    async fn a_played_tape_writes_itself_back() {
        let goldens = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contract/seat/goldens");
        let mut names: Vec<String> = std::fs::read_dir(&goldens)
            .unwrap()
            .filter_map(|e| {
                e.unwrap()
                    .file_name()
                    .to_str()?
                    .strip_suffix(".tape.jsonl")
                    .map(str::to_owned)
            })
            .collect();
        names.sort();
        assert!(names.len() >= 7, "{names:?}");
        for name in names {
            let path = goldens.join(format!("{name}.tape.jsonl"));
            let mut tape = Tape::read(&path).unwrap();
            let written =
                std::env::temp_dir().join(format!("{name}-{}.seat-wire.jsonl", std::process::id()));
            let _ = std::fs::remove_file(&written);
            tape.config.tape = Some(written.clone());
            let handle = tape.config.handle.clone();
            let stop = tokio_util::sync::CancellationToken::new();
            let seat = SeatHandle::spawn(tape.config, stop.clone());
            let (out, mut rx) = tokio::sync::mpsc::channel(nat20_runtime::OUTBOX);
            seat.connect(1, out).await;
            let window = tokio::spawn({
                let seat = seat.clone();
                async move {
                    // The window answers every ask, as a human would, until the table goes quiet.
                    while let Some(message) = next(&mut rx).await {
                        if message["type"] == "ask" {
                            let id = message["id"].as_str().unwrap();
                            let frame = format!(
                                r#"{{"type":"intent","id":"{id}","intent":{{"kind":"text","text":"go"}}}}"#
                            );
                            seat.frame(1, frame).await;
                        }
                    }
                }
            });
            play(seat.clone(), tape.steps, Duration::ZERO).await;
            window.await.unwrap();
            stop.cancel();
            let lines = |text: &str| -> Vec<Value> {
                text.lines()
                    .filter(|l| !l.trim().is_empty())
                    .map(|l| serde_json::from_str::<Value>(l).unwrap())
                    .filter(|l| l.get("action").is_none() && l["message"]["type"] != "hello")
                    .collect()
            };
            let want = lines(&std::fs::read_to_string(&path).unwrap());
            let mut got = lines(&std::fs::read_to_string(&written).unwrap());
            std::fs::remove_file(&written).unwrap();
            // The table's own last word: nobody is waited on once the tape ends.
            let seat = Value::from(handle.clone());
            assert!(
                got.iter().all(|line| line["seat"] == seat),
                "{name}: every line names the seat"
            );
            assert_eq!(
                got.pop(),
                Some(serde_json::json!({"seat": seat, "message": {"type": "busy"}})),
                "{name}"
            );
            assert_eq!(got.len(), want.len(), "{name}");
            let mut seq = 0;
            for (got, want) in got.iter().zip(&want) {
                if let Some(n) = got.get("seq") {
                    seq += 1;
                    assert_eq!(n, seq, "{name}: events numbered from 1");
                }
                let strip = |v: &Value| {
                    let mut v = normal(v);
                    let fields = v.as_object_mut().unwrap();
                    fields.remove("seq");
                    // A tape cut by hand may leave out whose seat a line was for.
                    fields.remove("seat");
                    v
                };
                assert_eq!(strip(got), strip(want), "{name}");
            }
        }
    }
}
