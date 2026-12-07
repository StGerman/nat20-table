//! A recorded seat wire played to a seat with no model (`nat20 new --replay`, design §5.4): a run's
//! `seat-wire.jsonl` (`{seq, seat, event}` and `{seat, message}` lines) or a golden
//! `*.tape.jsonl` (the same, a `hello` first and the page's own actions between). Events go out at
//! the tape's pace once a phone sits down; each ask waits for any answer, which moves the tape
//! on, and a `quit` ends it.

use std::{path::Path, time::Duration};

use nat20_seat_contract::{HostMessage, Language, PlayerIntent, SeatCommand};
use serde::Deserialize;
use serde_json::Value;

use crate::seat::{SeatConfig, SeatHandle};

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
    Event(Value),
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
                steps.push(Step::Event(event));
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
    for step in steps {
        match step {
            Step::Event(event) => {
                seat.show(event).await;
                tokio::time::sleep(pace).await;
            }
            Step::Message(HostMessage::Ask { prompt, .. }) => {
                let intent = seat.ask(prompt).await;
                if intent
                    == (PlayerIntent::Command {
                        name: SeatCommand::Quit,
                    })
                {
                    break;
                }
            }
            Step::Message(HostMessage::Busy { on }) => seat.busy(on).await,
            Step::Message(HostMessage::Preview { text }) => seat.preview(text).await,
            Step::Message(HostMessage::Unnarrated {}) => seat.unnarrated().await,
            Step::Message(HostMessage::Answering { on }) => seat.answering(on).await,
            Step::Message(HostMessage::Suggest { state, rows }) => seat.suggest(state, rows).await,
            Step::Message(_) => {}
        }
    }
    seat.busy(None).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_golden_tape_reads() {
        let tape = Tape::read(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../game/test/goldens/yard.tape.jsonl"),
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
            r#"{"seq":1,"seat":"bren","event":{"kind":"narration","text":"x"}}"#,
            "seat-wire",
        )
        .unwrap();
        assert_eq!(tape.config.handle, "bren");
        assert_eq!(tape.title(), "seat-wire");
    }

    #[test]
    fn an_empty_tape_is_refused() {
        assert!(Tape::parse("{\"action\":\"answered\"}\n", "x").is_err());
    }
}
