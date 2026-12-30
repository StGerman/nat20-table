//! Three moves suggested to the human at an open question out of a fight (AGT-181; nat20-app
//! `docs/picture-book-design.md` §7.1 and `docs/dock-field-state-design.md` §6): the first side
//! agent of the agent harness (design §3.3). [`Suggester`] writes the rows with one model call
//! and no tools, from what the human's seat may see and nothing else (Rule 3). When it is asked,
//! and what the seat is sent, is the table loop's (`table_loop::suggested`).
//!
//! Each question is asked in a session of its own, so the message it read, kept in `inputs.jsonl`
//! under the seat [`seat_of`] with the ask's id, is all there is to it: `nat20-dev suggestions`
//! asks it again with another prompt. OpenAI keeps a cache up to the end of a call's last message
//! and no shorter part of it, so nothing of a question is read from the cache: it costs its 2,500
//! tokens or so.
//!
//! The call starts before the question, once the Narrator's line stands ([`Written`]): his turn
//! goes on for some seconds after it, and the player is reading.
//!
//! A [`Suggestion`] is a line of `suggestions.jsonl`: what was offered at each question and what the
//! human sent. No agent reads it, and none is told that a line was suggested (decision 0156).

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use futures_util::future::{BoxFuture, FutureExt, Shared};
use nat20_api_contract::Handle;
use nat20_runtime::template::prompt_parts;
use nat20_runtime::{FunctionTool, ToolResult, ToolSet, ToolsFuture, TurnError};
use nat20_seat_contract::{AgentPack, Language, PACK_VERSIONS, PackAgent, PlayerIntent, WakeKind};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio_util::task::AbortOnDropHandle;

use crate::agent_wire::{AgentSession, AgentWire, WakeRules};
use crate::agents::player::{card_name, card_russian_voice, prompt_card};
use crate::agents::prompt::paragraph;
use crate::briefing::data;
use crate::prompts::{Prompt, PromptName};

/// How many rows a question gets.
pub const ROWS: usize = 3;
/// How many questions' rows it is reminded of.
pub const REMEMBERED: usize = 3;
/// The longest row, in characters: it stands on the phone in one line or two.
pub const MAX_ROW: usize = 60;
/// The whole answer of a suggester that offers nothing: chosen silence, told apart from an answer
/// that went wrong.
const SILENCE: [&str; 3] = ["-", "–", "—"];
/// Rows that are not there this long after the question are not shown. The question is open all the
/// while, and a person reads it for longer than this.
pub const LIMIT: Duration = Duration::from_secs(15);
/// The run's record of what was suggested and what was sent.
pub const LOG_FILE: &str = "suggestions.jsonl";

/// What stands over each part of a message ([`Suggester::message`], read back by [`parts`]).
const SHEET: &str = "The character sheet:";
const SEES: &str = "Where the character is, and what they see (\"You\" is the character):";
const OFFERED: &str = "Lines offered at the last questions:";
const HEARD: &str =
    "What happened at the table lately, the last line last (\"to you\" is to the character):";
/// The last line of every message.
const CLOSING: &str = "The table waits for the player's words.";

/// What a suggester's seat is called in `inputs.jsonl` and `usage.jsonl`, before its hero.
const SEAT: &str = "suggest:";

/// The seat the suggester for `hero` is recorded under.
pub fn seat_of(hero: &str) -> String {
    format!("{SEAT}{hero}")
}

/// The last story line a saved message holds: what the player had just read when the question came.
pub fn last_heard(message: &str) -> Option<&str> {
    let (story, _) = message.rsplit_once(CLOSING)?;
    story.lines().rev().find(|line| !line.trim().is_empty())
}

/// A saved message, taken apart as it was put together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parts<'a> {
    /// The language, who the character is, the card.
    pub who: &'a str,
    /// The sheet.
    pub sheet: &'a str,
    /// Where the character is, and what they see.
    pub sees: &'a str,
    /// The last story lines.
    pub story: &'a str,
}

/// The parts of a saved message; none when it isn't one of [`Suggester::message`]'s.
pub fn parts(message: &str) -> Option<Parts<'_>> {
    let (who, rest) = message.split_once(SHEET)?;
    let (sheet, rest) = rest.split_once(SEES)?;
    let (sees, rest) = rest.split_once(HEARD)?;
    let (story, _) = rest.rsplit_once(CLOSING)?;
    Some(Parts {
        who,
        sheet,
        sees: sees.split(OFFERED).next().unwrap_or(sees),
        story,
    })
}

/// The part of the prompt file `suggest` that is its instructions.
const PART: &str = "suggest";

/// The instructions in the text of `prompts/suggest.md`.
pub fn instructions(text: &str) -> Result<String, String> {
    prompt_parts(text)?
        .swap_remove(PART)
        .ok_or_else(|| format!("prompts/suggest.md has no part \"# {PART}\""))
}

/// The suggester for `hero` in the prompt pack.
fn packed(hero: &str, model: &str, effort: &str) -> PackAgent {
    PackAgent {
        agent: seat_of(hero),
        role: PromptName::Suggest.as_str().into(),
        model: model.into(),
        effort: effort.into(),
        prompt: vec![paragraph(PromptName::Suggest.as_str(), PART, &[])],
        tools: Vec::new(),
        ends_on: BTreeMap::new(),
    }
}

/// A pack with nobody but the suggester for `hero` in it, on these `instructions`: a saved question
/// is asked again with it.
pub fn pack_alone(instructions: &str, hero: &str, model: &str, effort: &str) -> AgentPack {
    let text = format!("# {PART}\n\n{instructions}\n");
    let briefing = include_str!("../../../prompts/briefing.md");
    AgentPack {
        versions: PACK_VERSIONS,
        files: BTreeMap::from([
            (PromptName::Suggest.as_str().into(), text),
            ("briefing".into(), briefing.into()),
        ]),
        agents: vec![packed(hero, model, effort)],
    }
}

/// Why a question had no rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoRows {
    /// They were not there in time ([`SuggesterConfig::limit`]).
    Timeout,
    /// The model call, or a read of the engine, failed.
    Error,
    /// The answer was not three rows, one was too long, or the table's guard refused one.
    Unusable,
    /// The player had answered.
    Late,
    /// The suggester chose to offer nothing at this moment: its whole answer was a dash.
    Quiet,
}

/// The session has no tools: the suggester only writes (Rule 4).
struct NoTools;

impl ToolSet for NoTools {
    fn tools(&self) -> Vec<FunctionTool> {
        Vec::new()
    }

    fn run<'a>(&'a self, name: &'a str, _args: Value) -> ToolsFuture<'a> {
        Box::pin(async move {
            ToolResult {
                text: format!("No tool {name}."),
                is_error: true,
                settles_as: None,
            }
        })
    }
}

/// A question's session. Dropped, it cuts the call still out: the player has answered, the time is
/// up, or the story went on.
struct Asking(AgentSession);

impl Drop for Asking {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

/// What became of a call for rows.
pub type Rows = Result<Vec<String>, NoRows>;

/// The rows for one message, being written or there. Dropped, it cuts the call still out.
#[derive(Clone)]
pub struct Written {
    /// The moment they are written for: the message with no lines offered before.
    pub moment: String,
    /// What they are written from.
    pub message: String,
    /// The rows, for everyone who waits for them.
    pub rows: Shared<BoxFuture<'static, Rows>>,
    /// When the call started.
    pub since: Instant,
    /// The first question they were for; none while no question has opened since.
    pub ask: Option<String>,
}

/// What the suggester for one hero is made with.
pub struct SuggesterConfig {
    /// The human's character.
    pub hero: Handle,
    /// The character's card, its Russian voice included; empty for one with none.
    pub card: String,
    /// The run's language: the rows are written in it.
    pub language: Language,
    /// The party's and the known places' Russian names, as an AI player's prompt has them.
    pub names: Vec<String>,
    /// The model.
    pub model: String,
    /// The table's effort name.
    pub effort: String,
    /// `prompts/suggest.md`.
    pub prompt: Prompt,
    /// Where its sessions are opened: it thinks where the table's agents do.
    pub wire: AgentWire,
    /// Where [`LOG_FILE`] is written; nowhere when absent.
    pub run_dir: Option<PathBuf>,
    /// How long after the question its rows may still come: [`LIMIT`] at a real table.
    pub limit: Duration,
}

/// Writes three moves for the human's character, one model call a question.
pub struct Suggester {
    config: SuggesterConfig,
    /// Its instructions, as its runtime reads them.
    instructions: String,
    /// What every message begins with: the language, who the character is and the card.
    head: String,
    /// The rows for the story as it stands, asked for last. Its lock is held while they are asked
    /// for, so the same story is never asked for twice.
    pub written: tokio::sync::Mutex<Option<Written>>,
    /// The rows the seat was sent lately, the newest last. The suggester is the only agent that
    /// reads them: without them it offered the same help three questions in a row.
    offered: Mutex<Vec<String>>,
    log: Mutex<SuggestionLog>,
}

impl Suggester {
    /// A suggester of `config`.
    pub fn new(config: SuggesterConfig) -> Result<Self, String> {
        let log = SuggestionLog::new(config.run_dir.as_deref());
        Ok(Suggester {
            instructions: instructions(&config.prompt.text)?,
            head: head(&config),
            written: tokio::sync::Mutex::default(),
            offered: Mutex::default(),
            log: Mutex::new(log),
            config,
        })
    }

    /// What the prompt pack says of it: all its runtime needs to think as the suggester.
    pub fn pack_agent(&self) -> PackAgent {
        let c = &self.config;
        packed(&c.hero.0, &c.model, &c.effort)
    }

    /// How long after a question its rows may still come.
    pub fn limit(&self) -> Duration {
        self.config.limit
    }

    /// The human's character.
    pub fn hero(&self) -> &Handle {
        &self.config.hero
    }

    /// Its instructions.
    pub fn prompt(&self) -> &str {
        &self.instructions
    }

    /// What it reads at a question: the character, the sheet, what the character sees, the rows
    /// `offered` before, and the story lines the player was shown lately.
    pub fn message(&self, sheet: &str, sees: &str, offered: &[String], heard: &[String]) -> String {
        let mut lines = vec![
            self.head.clone(),
            SHEET.into(),
            sheet.into(),
            String::new(),
            SEES.into(),
            sees.into(),
            String::new(),
        ];
        if !offered.is_empty() {
            lines.push(OFFERED.into());
            lines.extend(offered.iter().map(|row| format!("- {row}")));
            lines.push(String::new());
        }
        lines.push(HEARD.into());
        if heard.is_empty() {
            lines.push("(nothing yet)".into());
        }
        lines.extend(heard.iter().cloned());
        lines.push(String::new());
        lines.push(CLOSING.into());
        lines.join("\n")
    }

    /// The rows the seat was sent lately.
    pub fn offered(&self) -> Vec<String> {
        let offered = self.offered.lock();
        offered.unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Keeps the rows the seat was sent, those of the last three questions.
    pub fn sent(&self, rows: &[String]) {
        let mut offered = self.offered.lock().unwrap_or_else(PoisonError::into_inner);
        offered.extend(rows.iter().cloned());
        let over = offered.len().saturating_sub(REMEMBERED * ROWS);
        offered.drain(..over);
    }

    /// Takes the rows a save kept in place of its own.
    pub fn take_back(&self, rows: Vec<String>) {
        *self.offered.lock().unwrap_or_else(PoisonError::into_inner) = rows;
    }

    /// Starts the call that writes the rows for `message`, at `moment`.
    pub fn write(&self, moment: String, message: String) -> Written {
        let c = &self.config;
        let seat = seat_of(&c.hero.0);
        let (wire, asked) = (c.wire.clone(), message.clone());
        let call = tokio::spawn(async move { ask_rows(&wire, &seat, &asked).await });
        let rows = AbortOnDropHandle::new(call).map(|rows| rows.unwrap_or(Err(NoRows::Error)));
        Written {
            moment,
            message,
            rows: rows.boxed().shared(),
            since: Instant::now(),
            ask: None,
        }
    }

    /// The record of the question `ask` in `scene`, before anything came of it.
    pub fn question(&self, ask: &str, scene: Option<String>) -> Suggestion {
        let c = &self.config;
        Suggestion {
            at: nat20_runtime::now_iso(),
            ask: ask.into(),
            scene,
            hero: c.hero.0.clone(),
            lang: c.language,
            model: c.model.clone(),
            effort: c.effort.clone(),
            prompt: c.prompt.digest(),
            rows: None,
            none: None,
            rows_ms: None,
            rows_from: None,
            ahead_ms: None,
            seen: None,
            tapped: None,
            sent: Value::Null,
            answer_ms: 0,
        }
    }

    /// Writes a closed question down.
    pub fn log(&self, question: &Suggestion) {
        self.log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .write(question);
    }
}

/// The rows `agent`, the suggester's seat in `wire`'s pack, writes for `message` in a session of its
/// own, or why there are none. A saved message is asked again with it
/// (`nat20-dev suggestions --replay`).
pub async fn ask_rows(wire: &AgentWire, agent: &str, message: &str) -> Rows {
    let session = Asking(wire.open(agent, WakeRules::default()));
    let wake = session
        .0
        .wake(WakeKind::Suggest, vec![data(message)], Arc::new(NoTools));
    let answer = match wake.await {
        Err(TurnError::Timeout(_)) => return Err(NoRows::Timeout),
        Err(_) => return Err(NoRows::Error),
        Ok(answer) => answer,
    };
    rows_of(&answer)
}

/// What every message of a run begins with.
fn head(config: &SuggesterConfig) -> String {
    let name = card_name(&config.hero.0, &config.card);
    let language = match config.language {
        Language::En => "The language: English.",
        Language::Ru => "The language: Russian.",
    };
    let mut lines = vec![
        language.to_string(),
        format!("The character is {name} (handle {}).", config.hero.0),
    ];
    if config.language == Language::Ru && !config.names.is_empty() {
        lines.push(format!(
            "Names in Russian, each with its cases: {}.",
            config.names.join("; ")
        ));
    }
    lines.push(String::new());
    let card = prompt_card(&config.card);
    if !card.is_empty() {
        lines.push(format!("Who {name} is, from the character's card:"));
        lines.push(card);
        lines.push(String::new());
    }
    let voice = card_russian_voice(&config.card).filter(|_| config.language == Language::Ru);
    if let Some(voice) = voice {
        lines.push(format!("How {name} speaks Russian, from the same card:"));
        lines.push(voice.into());
        lines.push(String::new());
    }
    lines.join("\n")
}

/// The rows of a model's answer: exactly [`ROWS`] different lines, a number, a bullet and a last
/// full stop taken off each. [`NoRows::Quiet`] when it is a dash alone; unusable when they are fewer
/// or more, when one is longer than [`MAX_ROW`], or when one would read as a command.
pub fn rows_of(answer: &str) -> Rows {
    if SILENCE.contains(&answer.trim()) {
        return Err(NoRows::Quiet);
    }
    let rows: Vec<String> = answer
        .lines()
        .map(bare)
        .filter(|row| !row.is_empty())
        .map(String::from)
        .collect();
    let fits = |row: &String| row.chars().count() <= MAX_ROW && !row.starts_with('/');
    let mut different: Vec<String> = rows.iter().map(|row| row.to_lowercase()).collect();
    different.sort();
    different.dedup();
    if rows.len() == ROWS && different.len() == ROWS && rows.iter().all(fits) {
        Ok(rows)
    } else {
        Err(NoRows::Unusable)
    }
}

/// A row without the list mark a model puts before it (`1.`, `2)`, `-`, `•`) and the full stop
/// after it; an ellipsis stays.
fn bare(line: &str) -> &str {
    let line = line.trim();
    let unnumbered = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let line = match unnumbered.strip_prefix(['.', ')']) {
        Some(rest) if unnumbered.len() < line.len() => rest,
        _ => line,
    };
    let line = line.trim_start_matches(['-', '•', '*', '–', '—']).trim();
    match line.strip_suffix('.') {
        Some(rest) if !rest.ends_with('.') => rest,
        _ => line,
    }
}

/// One line of [`LOG_FILE`]: a question the suggester was asked at, written once it closed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Suggestion {
    /// When the question was asked.
    pub at: String,
    /// The ask's id on the seat's wire, as in `seat-wire.jsonl` and `inputs.jsonl`.
    pub ask: String,
    /// The scene.
    pub scene: Option<String>,
    /// The human's character.
    pub hero: String,
    /// The run's language.
    pub lang: Language,
    /// The model that was asked.
    pub model: String,
    /// Its effort.
    pub effort: String,
    /// Which text of `prompts/suggest.md` it had ([`Prompt::digest`]).
    pub prompt: String,
    /// The rows the seat was sent.
    pub rows: Option<Vec<String>>,
    /// Why there were none.
    pub none: Option<NoRows>,
    /// How long after the question the rows were there.
    pub rows_ms: Option<u64>,
    /// How long before the question their call started; absent when it started with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ahead_ms: Option<u64>,
    /// The ask these rows were written for, when nothing had happened since and they were sent
    /// again (the player looked at the sheet, or an option was refused).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows_from: Option<String>,
    /// Whether the rows were on the player's screen; absent when the window didn't say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<bool>,
    /// The rows tapped, from 1, in order; absent when the window didn't say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tapped: Option<Vec<u32>>,
    /// What closed the question ([`sent_of`]).
    pub sent: Value,
    /// How long after the question that was.
    pub answer_ms: u64,
}

/// What closed a question, as the log says it: the intent, with the suggestion it started from
/// beside its words (`{kind: text, text, n, edited}`).
pub fn sent_of(intent: &PlayerIntent) -> Value {
    if let PlayerIntent::Text {
        text,
        suggestion: Some(used),
    } = intent
    {
        return json!({"kind": "text", "text": text, "n": used.n, "edited": used.edited});
    }
    serde_json::to_value(intent).unwrap_or_default()
}

/// The run's [`LOG_FILE`], opened at its first line. One that can't be written is said once on
/// stderr and left: the game never stops for it.
struct SuggestionLog {
    path: Option<PathBuf>,
    file: Option<File>,
}

impl SuggestionLog {
    fn new(run_dir: Option<&Path>) -> Self {
        SuggestionLog {
            path: run_dir.map(|dir| dir.join(LOG_FILE)),
            file: None,
        }
    }

    fn write(&mut self, question: &Suggestion) {
        let Some(path) = &self.path else {
            return;
        };
        if let Err(error) = append(path, &mut self.file, question) {
            eprintln!(
                "{} not written, the record stops here: {error}",
                path.display()
            );
            self.path = None;
        }
    }
}

/// Appends one line to `path`, opening it into `file` the first time.
fn append(path: &Path, file: &mut Option<File>, question: &Suggestion) -> std::io::Result<()> {
    let line = serde_json::to_string(question)?;
    let file = match file {
        Some(file) => file,
        None => file.insert(OpenOptions::new().create(true).append(true).open(path)?),
    };
    writeln!(file, "{line}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prompts::PromptName;

    #[test]
    fn three_rows_or_none() {
        let rows = |answer: &str| rows_of(answer).map(|rows| rows.join("|"));
        assert_eq!(
            rows("1. Look over the wheel.\n\n2) Ask the reeve\n- Wait...\n").as_deref(),
            Ok("Look over the wheel|Ask the reeve|Wait...")
        );
        assert_eq!(
            rows("«Кто видел его последним?»\nОсмотреть колесо\n3 монеты на стол").as_deref(),
            Ok("«Кто видел его последним?»|Осмотреть колесо|3 монеты на стол")
        );
        for bad in [
            "",
            "Look\nAsk",
            "Look\nAsk\nWait\nRun",
            "Look\nAsk\nlook",
            "Look\nAsk\n/quit",
        ] {
            assert_eq!(rows(bad), Err(NoRows::Unusable), "{bad:?}");
        }
        for silence in ["-", " —\n"] {
            assert_eq!(rows(silence), Err(NoRows::Quiet), "{silence:?}");
        }
        // Sixty characters, not bytes: a Russian line has as much room as an English one.
        let line = |n: usize| format!("Ждать\nСпросить\n{}", "я".repeat(n));
        assert!(rows(&line(MAX_ROW)).is_ok());
        assert_eq!(rows(&line(MAX_ROW + 1)), Err(NoRows::Unusable));
    }

    fn suggester(language: Language) -> Suggester {
        let prompts = crate::prompts::prompts_dir();
        Suggester::new(SuggesterConfig {
            hero: Handle("bren".into()),
            card: "# Bren\n\nA farrier's son.\n\n## Voice in Russian\n\nКоротко.\n".into(),
            language,
            names: vec!["bren: Брен (Брена)".into()],
            model: "m".into(),
            effort: "low".into(),
            prompt: crate::prompts::read_prompt_file(PromptName::Suggest, &prompts)
                .expect("the prompt"),
            wire: AgentWire::new(),
            run_dir: None,
            limit: LIMIT,
        })
        .expect("the instructions")
    }

    /// The message begins with what stays the same all run, and names the run's language.
    #[test]
    fn the_message_begins_with_what_does_not_change() {
        let ru = suggester(Language::Ru);
        let offered = ["Осмотреть лёд".into()];
        let first = ru.message("{}", "Scene s1, explore.", &[], &[]);
        let second = ru.message("{}", "Scene s1, explore.", &offered, &["dm: Лёд.".into()]);
        assert!(first.starts_with(
            "The language: Russian.\nThe character is Bren (handle bren).\nNames in Russian,"
        ));
        let same = first
            .bytes()
            .zip(second.bytes())
            .take_while(|(a, b)| a == b)
            .count();
        assert!(first[..same].contains("A farrier's son."));
        assert_eq!(last_heard(&second), Some("dm: Лёд."));
        assert!(second.contains("\ndm: Лёд.\n") && !first.contains("Лёд"));
        let read = parts(&second).expect("its parts");
        assert_eq!(read.sheet.trim(), "{}");
        assert_eq!(read.sees.trim(), "Scene s1, explore.");
        assert_eq!(read.story.trim(), "dm: Лёд.");
        assert!(second.contains("\n- Осмотреть лёд\n") && !first.contains("offered"));
        // The rows are the character's own words, so the Russian voice of the card is read in
        // Russian; in English there is nothing Russian to read.
        let voice = "\n\nHow Bren speaks Russian, from the same card:\nКоротко.\n\n";
        assert_eq!(first.matches("Коротко.").count(), 1);
        assert!(first[..same].contains(voice));
        let en = suggester(Language::En).message("", "", &[], &[]);
        assert!(!en.contains("Брен") && !en.contains("Коротко"));
    }
}
