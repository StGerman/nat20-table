//! The seat wire (decision 0090; TS `game/src/seat-wire/messages.ts`): one WebSocket between the
//! table and the human's window. The table numbers every event from 1 and keeps them, so a window
//! that drops comes back with `resume` and is sent what it missed.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{HumanPrompt, TableEvent};

/// The seat wire's version: bumped on any change to a message, with the hash.
pub const WIRE_VERSION: u32 = 1;

/// The WebSocket close code a window gets when another window with the token took its seat (one
/// seat, one window). It is the socket's own frame, not a message: a window closed with it stops
/// asking for the seat, where any other close makes it come back and resume.
pub const CLOSE_REPLACED: u16 = 4001;

/// The run's language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    /// English.
    En,
    /// Russian.
    Ru,
}

/// Messages from the table to the window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HostMessage {
    /// The first message on every connection: which wire, which run, whose seat.
    Hello {
        /// The wire's version; a window built for another refuses the table.
        wire: u32,
        /// The wire's hash; a window built against another refuses the table.
        hash: String,
        /// The table's last event `seq` when this window connected: the window has caught up once
        /// it has drawn this one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        seq: Option<u64>,
        /// The run's id.
        run: String,
        /// The run's language.
        language: Language,
        /// The human's character's handle.
        handle: String,
        /// The adventure's title in the run's language; empty when it has none.
        title: String,
        /// How the seat names each party character, by handle, in the run's language.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        names: Option<BTreeMap<String, String>>,
    },
    /// One table event, numbered from 1 in the order the seat was shown it.
    Event {
        /// The event's number.
        seq: u64,
        /// The event as the table made it for the human's viewer.
        event: TableEvent,
    },
    /// The table waits on the human: one prompt, answered by an `intent` with this id.
    Ask {
        /// The ask's id: `a1`, `a2`, … per table.
        id: String,
        /// What is asked.
        prompt: HumanPrompt,
    },
    /// Who the table waits on, or nothing named. Sent again whenever a wait starts or ends.
    Busy {
        /// The line to show: that of the wait in `lands`, or of the newest one when none lands;
        /// absent clears it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on: Option<String>,
        /// Everyone the table waits on who is thinking now, each once, in the order they began: a
        /// companion's handle, or `dm` for the Narrator, as a `narration` names its speaker. A
        /// foe is never named: the Narrator plays it. Empty when nobody is, and from a table
        /// older than this field.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        who: Vec<String>,
        /// The one in `who` whose words or deed the story is waiting for: the companion who has
        /// the floor or the turn, or the Narrator about to tell. Absent while everyone in `who`
        /// thinks to themselves (whether to speak up, whether to react, what to remember).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lands: Option<String>,
    },
    /// The narration as it is written, or cleared.
    Preview {
        /// The text so far; absent clears it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// Suggestions for the open ask: a call started, its rows, or none. At an `explore` ask they
    /// are three different moves for the human's character; at a `book` ask, the answers to the
    /// clerk's question.
    Suggest {
        /// Where the suggestions are.
        state: SuggestState,
        /// The rows, with `state: rows`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rows: Option<Vec<String>>,
    },
    /// The narration of the lines shown failed: show held lines as they are.
    Unnarrated {},
    /// The table is answering a command the human typed, or is done.
    Answering {
        /// `true` while it answers.
        on: bool,
    },
    /// A message the table would not take, and why; the open ask stays open.
    Refused {
        /// Why, in plain words.
        why: String,
    },
}

/// Where the suggestions for the open ask are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SuggestState {
    /// A call for suggestions started.
    Waiting,
    /// The rows are here.
    Rows,
    /// There are none.
    None,
}

/// Messages from the window to the table. Input: anything else is refused.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum PageMessage {
    /// The answer to the open ask with this id.
    Intent {
        /// The open ask's id.
        id: String,
        /// The human's answer.
        intent: PlayerIntent,
        /// What became of the suggestions this ask was sent, whatever the answer is. Absent when
        /// it was sent none, or the window doesn't say. For the run's record only: no agent ever
        /// learns that a line was suggested.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        suggestions: Option<SuggestionsMet>,
    },
    /// After a reload or a dropped socket: every event after `seq` again, with each ask and
    /// `unnarrated` in its place, then what stands now. `seq` 0 is the whole run.
    Resume {
        /// The last event the window has.
        seq: u64,
    },
    /// A command with no ask open: the table stops between decisions.
    Command {
        /// Only `quit`.
        name: PageCommand,
    },
    /// The player chose the Narrator's voice in the app's Settings. Sent before each
    /// `resume` and on each change, with or without an open ask; no answer comes back. It holds from the Narrator's
    /// next call on, and changes how things are told, never what happens.
    Voice {
        /// The voice.
        voice: NarratorVoice,
    },
    /// How the table's agents think, as the player set it in the app's Settings: the calls run on
    /// their own ChatGPT plan. Sent before `voice`, so before each `resume` too, and on each
    /// change, with or without an open ask; no answer comes back. The last one stands, and the
    /// whole of it: a field left out is the table's own choice again. An agent keeps the model and
    /// the effort its session began with, so a change holds from the next scene on.
    Minds {
        /// The Narrator's model: the `slug` of one the player's own sign-in lists. Up to 64
        /// letters, digits, `.`, `_`, `:` and `-`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        narrator_model: Option<String>,
        /// How hard every AI player thinks.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        players_effort: Option<PlayersEffort>,
    },
}

/// How hard the AI players think before they speak or act: the longer, the slower the round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PlayersEffort {
    /// The quickest.
    Low,
    /// In between.
    Medium,
    /// The longest.
    High,
}

/// The Narrator's voices (`bible/reference-narration.md`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum NarratorVoice {
    /// A witness with a good eye: the default.
    #[default]
    Plain,
    /// A storyteller who has heard this sort of story before.
    Fireside,
    /// An accomplice in the pleasures and indignities of the body.
    Appetite,
    /// A silver-tongued advocate.
    Defence,
    /// A delighted spectator with a taste for impossible odds.
    Dare,
}

/// The one command a window sends with no ask open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PageCommand {
    /// Stop the table.
    Quit,
}

/// What the human sends at an open ask (`PlayerIntent`, `game/src/table/types.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PlayerIntent {
    /// Words the human wrote: 1 to 2000 characters.
    Text {
        /// What the human wrote.
        text: String,
        /// The suggestion it started from, when it did.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        suggestion: Option<SuggestionUsed>,
    },
    /// An option of the list shown, numbered from 1.
    Option {
        /// The option's number.
        number: u32,
    },
    /// Back out of the open choice.
    Back {},
    /// Take or let pass the reaction offered.
    Reaction {
        /// `true` takes it.
        take: bool,
    },
    /// A command at the ask.
    Command {
        /// Which one.
        name: SeatCommand,
    },
}

/// The suggestion a written intent started from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SuggestionUsed {
    /// The suggestion's row, from 1.
    pub n: u32,
    /// Whether the human changed it before sending.
    pub edited: bool,
}

/// What the human did with the suggestions of the ask they answered: what only the window knows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SuggestionsMet {
    /// Whether the rows themselves, not only what stands while they are late, were on the screen.
    pub seen: bool,
    /// The rows tapped, from 1, in the order of the taps; empty when none was. A tap only fills
    /// the field, so what was sent may be another row or the human's own words.
    pub tapped: Vec<u32>,
}

/// The commands a human may give at an ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeatCommand {
    /// The character's sheet.
    Sheet,
    /// Where everyone is.
    Where,
    /// The party map.
    Map,
    /// The options again.
    Options,
    /// The log.
    Log,
    /// The model usage so far.
    Usage,
    /// Suggestions for the open ask.
    Suggest,
    /// Stop the table.
    Quit,
}
