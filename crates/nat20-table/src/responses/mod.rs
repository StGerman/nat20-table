//! How the table carries its agents' model calls (CON-50, design rust-table-design §7.3). The
//! sessions themselves are `nat20-runtime`'s (CON-98), named here with the transports only a table
//! has: the player's phone through the relay, this Mac with a developer's token, a recording and
//! its replay.

mod direct;
mod record;
mod relayed;

pub use direct::{DirectTransport, SIGN_IN_FIX, TokenFile, expired, read_token_file, reset_of};
pub use nat20_runtime::{
    AgentSetup, CallEnd, CallItem, FakeTransport, FunctionTool, NOT_RUN, RETRY_DELAYS_MS,
    ResponsesCall, STOP_CODES, ScriptedAnswer, SessionConfig, SessionHandle, SharedTransport,
    ToolResult, ToolSet, ToolsFuture, Transport, TurnError, TurnResult, Written, ended_call,
    error_of, outcome_of, retryable, so_far, whole_sentences,
};
pub use record::{
    RecordedCall, RecordingTransport, ReplayReport, ReplayTransport, read_recording, replay_line,
    request_key, request_key_text,
};
pub use relayed::RelayTransport;
