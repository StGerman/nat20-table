//! The agent wire (CON-96, decision 0140, design `docs/design/agents-on-device-design.md` §3 to
//! §5): the table, the referee, wakes the agents that think on the player's device; the device's
//! runtime makes every model call with the player's own ChatGPT sign-in and sends back the tool
//! calls the model made, which the table checks against the wake's capability and runs once
//! through its operation journal. It replaces the relay wire, where the table wrote every request.
//!
//! The table writes no model text on this wire: a wake names its kind, the engine events it is
//! about, what it tells the agent as typed lines ([`BriefingLine`]) and the tools it may call, and
//! the runtime writes the briefing from the prompt pack. No message has a field that could carry a
//! token, a plan name or a model request.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{BriefingLine, PackVersions, UsageRecord};

/// The agent wire's version: bumped on any change to a message, with the hash.
pub const AGENT_VERSION: u32 = 5;

/// A runtime closed because another device runs the table's agents now.
pub const CLOSE_AGENTS_REPLACED: u16 = 4001;

/// A runtime that did not open with a good `hello` in time, sent what the wire has no word for, or
/// left what the table sent it unread.
pub const CLOSE_AGENTS_REFUSED: u16 = 4400;

/// A runtime built against another version of the wire, or too old for the table's prompt pack: the
/// app needs an update before it can run this table's agents.
pub const CLOSE_AGENTS_OUTDATED: u16 = 4426;

/// What the device's agent runtime sends. Every message after `hello` carries the epoch the
/// table's `welcome` gave it; one with an older epoch is answered `stale` and changes nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum RuntimeMessage {
    /// A runtime is here, built against this wire. Saying it takes the table over: the table
    /// raises its epoch, and every later message of the device before it is answered `stale`.
    Hello {
        /// The wire's version.
        wire: u32,
        /// The wire's hash: 64 lowercase hex digits.
        hash: String,
        /// The newest prompt pack it can use.
        pack: PackVersions,
        /// The agents' sessions this device holds. An agent whose session now is not among them
        /// begins a new one with its next wake.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        sessions: Vec<HeldSession>,
        /// The open wakes this device holds a checkpoint of and can resume. Every other open
        /// wake is interrupted and its agent gets a `scene_reset`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        checkpoints: Vec<String>,
    },
    /// The tool calls one model response made, in its order: the table runs them one by one, in
    /// that order, and answers them together with `tool_results`.
    ToolCalls {
        /// The epoch.
        epoch: u64,
        /// The wake they belong to.
        wake: String,
        /// The calls.
        calls: Vec<AgentToolCall>,
    },
    /// The model is writing a call of a tool the table reads early (the Narrator's `narrate`): what
    /// it has of the arguments so far. A sign of what comes and no call: the call itself comes with
    /// `tool_calls` once it is whole, or never, when the reply fails or starts over.
    Writing {
        /// The epoch.
        epoch: u64,
        /// The wake.
        wake: String,
        /// The tool.
        name: String,
        /// The tools the same reply called before it; none of them has run yet.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        after: Vec<String>,
        /// Its arguments from their start: JSON cut anywhere, at most 64,000 characters.
        arguments: String,
    },
    /// The agent's run ended: the runtime has finished draining the wake. Whether the agent's move
    /// counted is the table's settlement, said with each tool result, never this.
    TurnDone {
        /// The epoch.
        epoch: u64,
        /// The wake.
        wake: String,
        /// The run's last text; empty when the run ended on its tools.
        text: String,
    },
    /// The agent's run ended without finishing.
    TurnFailed {
        /// The epoch.
        epoch: u64,
        /// The wake.
        wake: String,
        /// Why.
        failure: TurnFailure,
        /// Whether waking the agent again could get further.
        retryable: bool,
        /// What happened, in the runtime's own words, for the run's log: at most 500 characters,
        /// never a request, a reply or a token.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        detail: String,
    },
    /// The runtime stopped the wake the table cancelled; nothing more comes for it.
    Cancelled {
        /// The epoch.
        epoch: u64,
        /// The wake.
        wake: String,
    },
    /// Whether the agents wait on the device now: `held` while it is signed out, offline or still
    /// getting the prompt pack. No wake's time runs meanwhile. Not held until said.
    Held {
        /// The epoch.
        epoch: u64,
        /// Whether the calls wait.
        held: bool,
    },
    /// What one run cost and how long it took, once it is over: for the run's records only. The
    /// device may leave it out, and nothing waits for it.
    Usage {
        /// The epoch.
        epoch: u64,
        /// The record.
        record: Box<UsageRecord>,
    },
}

/// An agent's session a device holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HeldSession {
    /// The agent.
    pub agent: String,
    /// The session's number, as its wakes said it.
    pub session: u64,
}

/// One tool call the model made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AgentToolCall {
    /// The call's number within its wake, from 1. Sent again with the same tool and arguments
    /// (after a reconnect, from a checkpoint, from another device), it is answered from the
    /// journal and never runs twice.
    pub op: u64,
    /// The tool's name.
    pub name: String,
    /// The model's arguments, verbatim: a JSON object as text, at most 64,000 characters.
    pub arguments: String,
}

/// Why an agent's run ended without finishing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TurnFailure {
    /// No sign-in on the device, or its refresh failed.
    SignedOut,
    /// The player's plan is out of model calls for now.
    PlanLimit,
    /// The player's plan can't be used to play.
    PlanNotEligible,
    /// The model answered with an error, or nothing, after the runtime's retries.
    ModelError,
    /// The run reached the time the wake gave it.
    BudgetSpent,
    /// The runtime stopped the run itself: the app went to the background or closed.
    Stopped,
}

/// What an agent's session thinks with instead of its pack entry's model and effort.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AgentMind {
    /// The model.
    pub model: String,
    /// How hard the model thinks: the table's name for it, as the pack's.
    pub effort: String,
}

/// What the table sends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RefereeMessage {
    /// The `hello` was good: this device runs the table's agents now.
    Welcome {
        /// The epoch every later message of this device carries.
        epoch: u64,
        /// The table's prompt pack: the sha256 of what `GET /table/{id}/pack/{pack}` answers, 64
        /// lowercase hex digits. The same for the game's whole life.
        pack: String,
    },
    /// Wake an agent: run it until its tools are done.
    Wake {
        /// The wake's id: `w1`, `w2`, … per table.
        wake: String,
        /// Who: `dm` for the Narrator, `clerk` for the clerk of the arrivals book, else the AI
        /// player's handle.
        agent: String,
        /// The agent's session the wake belongs to. The runtime keeps an agent's history within one
        /// session; a number it doesn't hold begins a new one, and `context` then opens with what
        /// the agent is to know.
        session: u64,
        /// What the session thinks with, when the player chose it: the same on every wake of a
        /// session. Absent: the model and effort of the agent's entry in the pack.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mind: Option<AgentMind>,
        /// What for.
        kind: WakeKind,
        /// The table's revision the wake was opened at.
        revision: u64,
        /// The engine events it is about, by their `seq`: the device already has them.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        events: Vec<u64>,
        /// What the wake tells the agent, in order: facts, which the runtime writes into the
        /// briefing from the prompt pack's templates.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        context: Vec<BriefingLine>,
        /// The tools this wake may call; any other is refused.
        tools: Vec<String>,
        /// How many tool calls it may make.
        budget: u32,
        /// How long the run may take, in milliseconds from now, time with the calls held not
        /// counted. The table waits a little longer, then cancels the wake.
        deadline_ms: u64,
    },
    /// The answers to one `tool_calls`, in its order.
    ToolResults {
        /// The wake.
        wake: String,
        /// One per call.
        results: Vec<AgentToolResult>,
    },
    /// Stop the wake: its later calls are refused. The runtime answers `cancelled`.
    Cancel {
        /// The wake.
        wake: String,
    },
    /// The device holds a checkpoint of this open wake: every call the table committed for it, in
    /// op order. The runtime goes on from its checkpoint with these, and sends again any call
    /// it sent that has no result here.
    Resumed {
        /// The wake.
        wake: String,
        /// Its committed calls.
        results: Vec<AgentToolResult>,
    },
    /// The device had no checkpoint of this open wake: it is interrupted, what it committed stands,
    /// and the agent starts its scene's sessions afresh. A new `wake` for the agent follows.
    SceneReset {
        /// The interrupted wake.
        wake: String,
        /// Its agent.
        agent: String,
        /// What the interrupted wake committed, in op order.
        committed: Vec<AgentToolResult>,
    },
    /// The message carried an epoch older than the table's: another device runs the agents now.
    Stale {
        /// The table's epoch.
        epoch: u64,
    },
}

/// The wake's kind: the same name means the Narrator's wake when `agent` is `dm`, else a player's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WakeKind {
    /// The Narrator: a scene was loaded, open it.
    SceneOpen,
    /// The Narrator: the human acted out of combat, with the AI players' declarations after it.
    TableTurn,
    /// The Narrator: the human typed free text on their combat turn, map it to decisions.
    MapCombat,
    /// The Narrator: new engine events to narrate.
    Narrate,
    /// The Narrator: the human answered a surrender offer in words.
    SurrenderWords,
    /// The Narrator: a held hero's turn, whose body it plays.
    Drive,
    /// The Narrator: a fight ended.
    CombatOver,
    /// The Narrator: a draw offered two or three road cards.
    Pick,
    /// The Narrator: a player's own words on the road card waiting.
    CardWords,
    /// The Narrator: the journey is over, suggest road cards. The suggester: the story stands
    /// before the human, write three moves their character could make (AGT-181).
    Suggest,
    /// A player: its combat turn.
    CombatTurn,
    /// A player: a reaction it may take.
    Reaction,
    /// A player: out of combat, before anyone has the floor, raise a hand or pass.
    Hand,
    /// A player: out of combat, with the floor, at most one declaration.
    Declare,
    /// A player: the Narrator granted it one of its own options out of combat.
    Granted,
    /// A player: in a fight, not on its turn, one line or pass.
    Bark,
    /// The Narrator: the road moved on. A player: the Narrator proposed a road step it drives.
    Road,
    /// The Narrator: a road card came with no pick. A player: a road card waits for its word.
    Card,
    /// The scene's summary, the Narrator's or a player's.
    Summary,
    /// The clerk of the arrivals book: his turn at the book (CON-129).
    Book,
}

/// The table's answer to one tool call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AgentToolResult {
    /// The call's op.
    pub op: u64,
    /// The table's revision after it: the revision the agent sees now.
    pub revision: u64,
    /// What the tool says to the model.
    pub text: String,
    /// The tool failed or the call was refused.
    pub is_error: bool,
    /// The settlement: this result makes the agent's move count as this (a combined decision
    /// settles as `end_turn`). Left out when it settles nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settles_as: Option<String>,
    /// Why the table did not run the call. Left out when it ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<CallRefusal>,
}

/// Why the table did not run a tool call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CallRefusal {
    /// The wake may not call this tool.
    NotAllowed,
    /// The wake's budget of calls is spent.
    BudgetSpent,
    /// The wake's deadline passed.
    Expired,
    /// The arguments are not a JSON object, or are too long.
    BadArguments,
    /// The op was sent before with another tool or other arguments.
    OtherCall,
    /// The wake is over: done, cancelled or interrupted, or never opened.
    WakeEnded,
}
