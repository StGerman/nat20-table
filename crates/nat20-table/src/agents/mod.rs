//! The table's agents and the human's seat as the loop drives them (TS `table/types.ts`): the DM,
//! the AI players and the seat each answer through a trait, so the loop plays the same with model
//! agents, scripted stand-ins (CON-54 PR 1) or a phone at the seat.

pub mod clerk;
pub mod dm;
mod dm_prompt;
pub mod language;
pub mod player;
pub(crate) mod prompt;
pub mod schema;

use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use nat20_api_contract::Handle;
use nat20_seat_contract::{
    BriefingLine, HumanPrompt, PlayerIntent, SuggestState, TableEvent, WakeKind,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::seat::{Answer, SeatHandle, Waits};
use crate::tools::{DmTools, PlayerTools};
use crate::transcript::DmWake;

/// A boxed future an agent or a seat answers with.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// What an agent's wake answers: its final text, if any.
pub type WakeResult = Result<Option<String>, WakeError>;

/// Why a wake gave no answer (TS's error classes in `errors.ts` and `EngineStopped`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WakeError {
    /// The wake ran out of time (`TurnTimeout`): the decision falls back.
    Timeout(String),
    /// The model call lost its connection (`ConnectionLost`): the decision falls back, and enough
    /// of them in a row stop the run as `offline`.
    Lost(String),
    /// The model is offline (`ModelOffline`): the run stops.
    Offline(String),
    /// The plan's usage limit (`UsageLimitReached`): the run stops.
    UsageLimit(String),
    /// The login expired (`LoginExpired`): the run stops.
    Login(String),
    /// The engine is gone, or a tool could not reach it: the run stops as a crash.
    Engine(String),
    /// Any other failure: the decision falls back.
    Failed(String),
}

impl WakeError {
    /// The error's own message.
    pub fn message(&self) -> &str {
        match self {
            WakeError::Timeout(m)
            | WakeError::Lost(m)
            | WakeError::Offline(m)
            | WakeError::UsageLimit(m)
            | WakeError::Login(m)
            | WakeError::Engine(m)
            | WakeError::Failed(m) => m,
        }
    }
}

/// A tool's `Err` is the engine's: it stops the run.
impl From<String> for WakeError {
    fn from(message: String) -> Self {
        WakeError::Engine(message)
    }
}

/// Why a player agent is woken (TS `PlayerWake`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayerWake {
    /// Its combat turn.
    CombatTurn,
    /// A reaction it may take.
    Reaction,
    /// Out of combat, before anyone has the floor: raise a hand or pass (party talk §4.3).
    Hand,
    /// Out of combat, with the floor: at most one declaration.
    Declare,
    /// The DM granted it one of its own options out of combat.
    Granted,
    /// In a fight, not on its turn: one line, or pass (party talk §5 R1).
    Bark,
    /// A scene is ending: sum it up.
    Summary,
    /// A road card waits for its word (AGT-80).
    Card,
    /// The DM proposed a road step and it drives the caravan (AGT-80).
    Road,
}

impl PlayerWake {
    /// The wake's name as TS writes it.
    pub fn name(self) -> &'static str {
        match self {
            PlayerWake::CombatTurn => "combat_turn",
            PlayerWake::Reaction => "reaction",
            PlayerWake::Hand => "hand",
            PlayerWake::Declare => "declare",
            PlayerWake::Granted => "granted",
            PlayerWake::Bark => "bark",
            PlayerWake::Summary => "summary",
            PlayerWake::Card => "card",
            PlayerWake::Road => "road",
        }
    }

    /// The wake on the agent wire.
    pub fn kind(self) -> WakeKind {
        match self {
            PlayerWake::CombatTurn => WakeKind::CombatTurn,
            PlayerWake::Reaction => WakeKind::Reaction,
            PlayerWake::Hand => WakeKind::Hand,
            PlayerWake::Declare => WakeKind::Declare,
            PlayerWake::Granted => WakeKind::Granted,
            PlayerWake::Bark => WakeKind::Bark,
            PlayerWake::Summary => WakeKind::Summary,
            PlayerWake::Card => WakeKind::Card,
            PlayerWake::Road => WakeKind::Road,
        }
    }

    /// Whether the story is waiting for what it says or does: it has the floor, the turn, a
    /// granted action or the road's word. In the other wakes it thinks to itself, and most end
    /// with nothing told.
    pub fn lands(self) -> bool {
        match self {
            PlayerWake::CombatTurn
            | PlayerWake::Declare
            | PlayerWake::Granted
            | PlayerWake::Card
            | PlayerWake::Road => true,
            PlayerWake::Reaction | PlayerWake::Hand | PlayerWake::Bark | PlayerWake::Summary => {
                false
            }
        }
    }
}

/// Whether the Narrator is about to tell the table something in this wake: all but its own notes
/// at a scene's end and the road cards it suggests at a journey's.
pub fn dm_wake_lands(wake: DmWake) -> bool {
    !matches!(wake, DmWake::Summary | DmWake::Suggest)
}

/// A DM wake's name as TS writes it.
pub fn dm_wake_name(wake: DmWake) -> &'static str {
    match wake {
        DmWake::SceneOpen => "scene_open",
        DmWake::TableTurn => "table_turn",
        DmWake::MapCombat => "map_combat",
        DmWake::Narrate => "narrate",
        DmWake::SurrenderWords => "surrender_words",
        DmWake::CombatOver => "combat_over",
        DmWake::Road => "road",
        DmWake::Pick => "pick",
        DmWake::Drive => "drive",
        DmWake::Card => "card",
        DmWake::CardWords => "card_words",
        DmWake::Suggest => "suggest",
        DmWake::Summary => "summary",
    }
}

/// A DM wake on the agent wire.
pub fn dm_wake_kind(wake: DmWake) -> WakeKind {
    match wake {
        DmWake::SceneOpen => WakeKind::SceneOpen,
        DmWake::TableTurn => WakeKind::TableTurn,
        DmWake::MapCombat => WakeKind::MapCombat,
        DmWake::Narrate => WakeKind::Narrate,
        DmWake::SurrenderWords => WakeKind::SurrenderWords,
        DmWake::CombatOver => WakeKind::CombatOver,
        DmWake::Road => WakeKind::Road,
        DmWake::Pick => WakeKind::Pick,
        DmWake::Drive => WakeKind::Drive,
        DmWake::Card => WakeKind::Card,
        DmWake::CardWords => WakeKind::CardWords,
        DmWake::Suggest => WakeKind::Suggest,
        DmWake::Summary => WakeKind::Summary,
    }
}

/// An AI player (spec §3.2): it acts only through its tools, bound to its own handle.
pub trait PlayerAgent: Send + Sync {
    /// Its character.
    fn handle(&self) -> &Handle;
    /// Whether it takes `bark` wakes in a fight (AGT-34).
    fn reacts(&self) -> bool {
        false
    }
    /// The actions whose summary its session has read (AGT-70); none for a scripted player.
    fn described(&self) -> Option<&Mutex<HashSet<String>>> {
        None
    }
    /// One wake: its final text, if any.
    fn wake<'a>(
        &'a self,
        wake: PlayerWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<PlayerTools>,
    ) -> BoxFuture<'a, WakeResult>;
    /// What it carries from one session to the next, for a save.
    fn kept(&self) -> Value {
        Value::Null
    }
    /// Takes back what a save kept of it.
    fn take_back(&self, _kept: Value) -> Result<(), String> {
        Ok(())
    }
    /// Ends the wake in flight, if any: its answer is no longer wanted.
    fn cancel(&self) {}
    /// A scene changed: start again from the summary (AGT-6).
    fn new_scene<'a>(&'a self, _summary: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(async {})
    }
    /// The run is over.
    fn close(&self) -> BoxFuture<'_, ()> {
        Box::pin(async {})
    }
}

/// The DM agent.
pub trait DmAgent: Send + Sync {
    /// One wake: its final text, if any.
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult>;
    /// What it carries from one session to the next, for a save.
    fn kept(&self) -> Value {
        Value::Null
    }
    /// Takes back what a save kept of it.
    fn take_back(&self, _kept: Value) -> Result<(), String> {
        Ok(())
    }
    /// A scene changed: start again from the summary (AGT-6).
    fn new_scene<'a>(&'a self, _summary: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(async {})
    }
    /// The run is over.
    fn close(&self) -> BoxFuture<'_, ()> {
        Box::pin(async {})
    }
}

/// An ask the human has not answered yet.
pub struct OpenAsk<'a> {
    /// Its id on the wire; empty at a seat with no wire.
    pub id: String,
    /// The answer, once it comes.
    pub answer: BoxFuture<'a, Answer>,
}

/// The human's seat (spec §3.4): a phone or browser window ([`SeatHandle`]), or a scripted seat.
pub trait Seat: Send + Sync {
    /// Shows one event.
    fn show(&self, event: TableEvent) -> BoxFuture<'_, ()>;
    /// Asks the human, and waits for the answer.
    fn ask(&self, prompt: HumanPrompt) -> BoxFuture<'_, PlayerIntent>;
    /// Asks the human and leaves the ask open, so the table can send what goes with it.
    fn ask_open(&self, prompt: HumanPrompt) -> BoxFuture<'_, OpenAsk<'_>> {
        Box::pin(async move {
            OpenAsk {
                id: String::new(),
                answer: Box::pin(async move { self.ask(prompt).await.into() }),
            }
        })
    }
    /// The suggested moves for the open ask: a call for them started, the rows, or none (AGT-181).
    fn suggest(&self, _state: SuggestState, _rows: Option<Vec<String>>) -> BoxFuture<'_, ()> {
        Box::pin(async {})
    }
    /// Who the table waits on while it isn't asking the human; the default once nobody is.
    fn busy(&self, _waits: Waits) -> BoxFuture<'_, ()> {
        Box::pin(async {})
    }
    /// The DM's narration as it is being written; `None` to clear.
    fn preview(&self, _text: Option<String>) -> BoxFuture<'_, ()> {
        Box::pin(async {})
    }
    /// The DM's narration of the lines shown failed: show them as they are.
    fn unnarrated(&self) -> BoxFuture<'_, ()> {
        Box::pin(async {})
    }
    /// The loop is answering a command the human typed, or is done with it.
    fn answering(&self, _on: bool) -> BoxFuture<'_, ()> {
        Box::pin(async {})
    }
    /// Returns once everything it was given is in its record.
    fn settled(&self) -> BoxFuture<'_, ()> {
        Box::pin(async {})
    }
}

impl Seat for SeatHandle {
    fn show(&self, event: TableEvent) -> BoxFuture<'_, ()> {
        Box::pin(SeatHandle::show(self, event))
    }

    fn ask(&self, prompt: HumanPrompt) -> BoxFuture<'_, PlayerIntent> {
        Box::pin(SeatHandle::ask(self, prompt))
    }

    fn ask_open(&self, prompt: HumanPrompt) -> BoxFuture<'_, OpenAsk<'_>> {
        Box::pin(async move {
            let asked = SeatHandle::ask_open(self, prompt).await;
            OpenAsk {
                id: asked.id().to_owned(),
                answer: Box::pin(asked.answer()),
            }
        })
    }

    fn suggest(&self, state: SuggestState, rows: Option<Vec<String>>) -> BoxFuture<'_, ()> {
        Box::pin(SeatHandle::suggest(self, state, rows))
    }

    fn busy(&self, waits: Waits) -> BoxFuture<'_, ()> {
        Box::pin(SeatHandle::busy(self, waits))
    }

    fn preview(&self, text: Option<String>) -> BoxFuture<'_, ()> {
        Box::pin(SeatHandle::preview(self, text))
    }

    fn unnarrated(&self) -> BoxFuture<'_, ()> {
        Box::pin(SeatHandle::unnarrated(self))
    }

    fn answering(&self, on: bool) -> BoxFuture<'_, ()> {
        Box::pin(SeatHandle::answering(self, on))
    }
    fn settled(&self) -> BoxFuture<'_, ()> {
        // The actor answers in order, so its tape holds all it was sent before.
        Box::pin(async move {
            self.status().await;
        })
    }
}
