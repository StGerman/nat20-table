//! The agent runtime (CON-98, design `docs/design/agents-on-device-design.md` §1): an agent's turns
//! over a streamed `POST /v1/responses`. One crate for the server, the Mac and the phone, so it
//! names no engine, no table and no HTTP client: whoever runs it brings the [`Transport`] that
//! makes a call and the [`ToolSet`] that runs one.
//!
//! rig's `AgentRun` steps a turn (decision 0123) and rig's Responses wire writes and reads each
//! call; every call carries the whole history with `store: false`. Every body goes out with its
//! object keys in code-point order (Stas, 2026-12-11).
//!
//! - [`BriefingTemplates`]: a wake's facts written into the briefing the model reads.
//! - [`Pack`]: the table's prompt pack, which every request is written from (CON-97).
//! - [`AgentRuntime`]: a table's agents, woken over the agent wire (CON-96).
//! - [`SessionHandle`]: one agent's session, its turns in order.
//! - [`Transport`]: where a call goes; [`FakeTransport`] answers from a script.
//! - [`RelayHandle`], [`RelayTransport`]: the calls handed to the app that holds the player's
//!   sign-in, over the relay wire; [`wires`]: the versions and hashes this build speaks.
//! - [`TableLine`]: a phone's way to its table from any network, over iroh (decision 0142).
//! - [`UsageRecord`], [`UsageLog`]: what a turn cost and how long it took; [`TracedTurn`]: all of
//!   it, for a trace.

mod agents;
mod body;
mod briefing;
mod cache;
mod clock;
mod line;
mod names;
mod pack;
mod relay;
mod session;
mod shelf;
mod socket;
pub mod template;
mod traced;
mod transport;
mod usage;
mod wire;
pub mod wires;
mod writing;

pub use agents::{AgentRuntime, AgentSetup, LinkEnd, error_of_failure, wake_name};
pub use body::{FunctionTool, RETRY_DELAYS_MS, STOP_CODES, TurnError, error_of, retryable};
pub use briefing::BriefingTemplates;
pub use clock::{iso, now_iso, now_ms};
pub use line::{
    ALPN, Answer, Heard, LineError, NoLine, NotAnAddress, TableAddress, TableLine, TableWindow,
    Ways,
};
pub use pack::{Pack, PackBytes, PackSource, can_read, pack_id};
pub use relay::{Call, RelayHandle, RelayState, RelayTransport};
pub use session::{
    Checkpoint, Cut, Keeper, NOT_RUN, SessionConfig, SessionHandle, ToolResult, ToolSet,
    ToolsFuture, TurnResult, UsageSink, out_of_time, outcome_of, turn_clock,
};
pub use shelf::Shelf;
pub use socket::{OUTBOX, Outbox, Outgoing};
pub use traced::{TracedCall, TracedTool, TracedTurn, TurnTraces};
pub use transport::{
    CallEnd, CallItem, FakeTransport, ResponsesCall, ScriptedAnswer, SharedTransport, Transport,
    call_pair, ended_call, streamed,
};
pub use usage::{
    ApiCallTiming, Outcome, UsageLog, UsageRecord, api_equivalent_usd, outcome_name, priced,
};
pub use wire::{SESSION_HEADERS, session_of};
pub use writing::{Written, so_far, whole_sentences};

/// A fresh id no one can guess: 16 random bytes as 32 lowercase hex digits.
pub fn fresh() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("the OS gives random bytes");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
