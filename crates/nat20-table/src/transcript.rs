//! The run's transcript (TS `transcript.ts`): every line any seat received or wrote, with its
//! channel and the roll ids it cites (M6 spec §3.5, §3.6). `nat20-dev audit`
//! (`crates/nat20-duel/src/game_audit.rs`) checks it against the session log.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

/// What kind of line a record is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    /// The DM's narration.
    Narration,
    /// A character's spoken line.
    Speech,
    /// A DM question to the human.
    Question,
    /// An engine line.
    Engine,
    /// What a character sets out to do out of combat.
    Intent,
    /// An AI player's private note.
    Note,
    /// A fact the DM established.
    Memory,
    /// A refused decision.
    Retry,
    /// A decision the loop fell back from.
    Fallback,
    /// An error.
    Error,
    /// The orchestrator's own line.
    System,
    /// A raised hand (party talk §4.3).
    Hand,
    /// A card line the describer reworded (AGT-127).
    Described,
}

/// Which DM wake a line came from (AGT-100; TS `DmWake`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DmWake {
    /// A scene was loaded: open it.
    SceneOpen,
    /// The human acted out of combat, with the AI players' declarations after it.
    TableTurn,
    /// The human typed free text on their combat turn: map it to decisions (D5).
    MapCombat,
    /// New engine events to narrate.
    Narrate,
    /// The human answered a surrender offer in words (AGT-30).
    SurrenderWords,
    /// A fight ended.
    CombatOver,
    /// The road moved on (AGT-80).
    Road,
    /// A draw offered two or three road cards (AGT-88).
    Pick,
    /// A road card came with no pick (AGT-100).
    Card,
    /// A player's own words on the road card waiting (API-56, AGT-99).
    CardWords,
    /// The journey is over (AGT-91): suggest road cards.
    Suggest,
    /// A turn that is not its character's own: what the body does (AGT-199).
    Drive,
    /// The scene's summary.
    Summary,
}

/// Why a decision fell back (M7 design §3.3; TS `FallbackCause`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FallbackCause {
    /// Its retries were spent on refusals.
    Retries,
    /// Its wake timed out.
    Timeout,
    /// Its wake failed.
    Error,
    /// The DM couldn't map the human's words.
    Unmapped,
    /// The wake ended with nothing refused and nothing done.
    Unanswered,
    /// The wake ran out of time after its narration was shown (AGT-97).
    CutAfterNarration,
}

/// One line of the run's transcript (TS `TranscriptRecord`), its fields in TS's order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptRecord {
    /// When it was written.
    pub at: String,
    /// `dm`, a character handle, `engine` or `table` (the orchestrator).
    pub speaker: String,
    /// `table`, `dm`, `run`, `memory:dm`, `to:<handle>` or `notes:<handle>`.
    pub channel: String,
    /// What kind of line it is.
    pub kind: RecordKind,
    /// The line.
    pub text: String,
    /// Roll ids the text cites, `rN`.
    pub rolls: Vec<String>,
    /// The engine log's length when the line was written.
    pub log_head: u64,
    /// For a human line: it is the human's own, so the leak scan skips it (spec §3.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub human: Option<bool>,
    /// For speech: the character it is spoken to (party talk §4.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// For a fallback: why the decision fell back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<FallbackCause>,
    /// For the human's refusals: the decision they belong to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<String>,
    /// For a DM narration, error or fallback: the wake it came from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wake: Option<DmWake>,
    /// For a DM wake's error or fallback: whether a narration was shown in that wake.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narrated: Option<bool>,
    /// For `described`: whose card line the describer reworded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    /// For `described`: the authored line `text` replaced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authored: Option<String>,
}

/// A line to add: what the caller says; the transcript stamps the time, the rolls and the log head.
#[derive(Debug, Clone)]
pub struct Entry {
    /// Who wrote it.
    pub speaker: String,
    /// Where it went.
    pub channel: String,
    /// What kind of line it is.
    pub kind: RecordKind,
    /// The line.
    pub text: String,
    /// The human's own line.
    pub human: bool,
    /// Whom speech is spoken to.
    pub to: Option<String>,
    /// A fallback's cause.
    pub cause: Option<FallbackCause>,
    /// The decision a refusal belongs to.
    pub decision: Option<String>,
    /// The wake a line came from.
    pub wake: Option<DmWake>,
    /// Whether a narration was shown in the wake.
    pub narrated: Option<bool>,
    /// Whose card line was reworded.
    pub person: Option<String>,
    /// The authored line replaced.
    pub authored: Option<String>,
}

impl Entry {
    /// A line with no optional field set.
    pub fn new(speaker: &str, channel: &str, kind: RecordKind, text: &str) -> Self {
        Entry {
            speaker: speaker.into(),
            channel: channel.into(),
            kind,
            text: text.into(),
            human: false,
            to: None,
            cause: None,
            decision: None,
            wake: None,
            narrated: None,
            person: None,
            authored: None,
        }
    }
}

static CITED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[r([0-9]+)\]").expect("compiles"));

/// Every `[rN]` the text cites, in order.
pub fn cited_rolls(text: &str) -> Vec<String> {
    CITED
        .captures_iter(text)
        .map(|c| format!("r{}", &c[1]))
        .collect()
}

type Sink = Box<dyn FnMut(&str) + Send>;
type Clock = Box<dyn Fn() -> String + Send>;
type LogHead = Box<dyn Fn() -> u64 + Send>;

/// The transcript: its records, and where each line goes as it is written (TS's file, or a game's
/// outbox).
pub struct Transcript {
    /// Every line so far, in order.
    pub records: Vec<TranscriptRecord>,
    sink: Option<Sink>,
    log_head: LogHead,
    clock: Clock,
}

impl Transcript {
    /// A transcript that hands each line as JSON to `sink`, stamps it with `clock` (a fixture
    /// passes a fixed one so the transcript replays exactly) and the engine's `log_head`.
    pub fn new(
        sink: Option<Sink>,
        log_head: impl Fn() -> u64 + Send + 'static,
        clock: impl Fn() -> String + Send + 'static,
    ) -> Self {
        Transcript {
            records: Vec::new(),
            sink,
            log_head: Box::new(log_head),
            clock: Box::new(clock),
        }
    }

    /// Adds a line and hands it on.
    pub fn add(&mut self, entry: Entry) -> TranscriptRecord {
        let record = TranscriptRecord {
            at: (self.clock)(),
            rolls: cited_rolls(&entry.text),
            log_head: (self.log_head)(),
            speaker: entry.speaker,
            channel: entry.channel,
            kind: entry.kind,
            text: entry.text,
            human: entry.human.then_some(true),
            to: entry.to.filter(|t| !t.is_empty()),
            cause: entry.cause,
            decision: entry.decision.filter(|d| !d.is_empty()),
            wake: entry.wake,
            narrated: entry.narrated,
            person: entry.person.filter(|p| !p.is_empty()),
            authored: entry.authored,
        };
        if let Some(sink) = &mut self.sink {
            sink(&serde_json::to_string(&record).unwrap_or_default());
        }
        self.records.push(record.clone());
        record
    }
}

/// The system line that says the table is in scene `id` from here on.
pub fn scene_line(id: &str) -> String {
    format!("scene {id}")
}

impl TranscriptRecord {
    /// The scene the table is in from this line on, when it is a [`scene_line`].
    pub fn enters(&self) -> Option<&str> {
        let id = self.text.strip_prefix("scene ")?;
        (self.kind == RecordKind::System && !id.contains(' ')).then_some(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_cites_its_rolls_and_keeps_only_the_fields_set() {
        let lines = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let out = lines.clone();
        let mut t = Transcript::new(
            Some(Box::new(move |l: &str| out.lock().unwrap().push(l.into()))),
            || 7,
            || "T".into(),
        );
        let mut entry = Entry::new(
            "dm",
            "table",
            RecordKind::Narration,
            "Hit [r3], miss [r12] [rx]",
        );
        entry.wake = Some(DmWake::SceneOpen);
        t.add(entry);
        assert_eq!(
            lines.lock().unwrap()[0],
            r#"{"at":"T","speaker":"dm","channel":"table","kind":"narration","text":"Hit [r3], miss [r12] [rx]","rolls":["r3","r12"],"log_head":7,"wake":"scene_open"}"#
        );
    }
}
