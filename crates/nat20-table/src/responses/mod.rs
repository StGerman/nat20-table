//! The Responses session (CON-50, design rust-table-design §7.3; on rig since CON-94, decision
//! 0123): each agent's turns over a streamed `POST /v1/responses`. rig's `AgentRun` steps a turn and
//! rig's Responses wire writes and reads each call; every call carries the whole history with
//! `store: false`, and a [`Transport`] decides where it is made (the player's phone through the
//! relay, this Mac with a developer's token, a script, a recording). Every body goes out with its
//! object keys in code-point order (Stas, 2026-12-11).

mod body;
mod direct;
mod record;
mod session;
mod transport;
mod wire;
mod writing;

pub use crate::relay::CallItem;
pub use body::{FunctionTool, RETRY_DELAYS_MS, STOP_CODES, TurnError, error_of, retryable};
pub use direct::{DirectTransport, SIGN_IN_FIX, TokenFile, expired, read_token_file, reset_of};
pub use record::{
    RecordedCall, RecordingTransport, ReplayReport, ReplayTransport, read_recording, replay_line,
    request_key, request_key_text,
};
pub use session::{
    NOT_RUN, SessionConfig, SessionHandle, ToolResult, ToolSet, ToolsFuture, TurnResult, outcome_of,
};
#[cfg(test)]
pub(crate) use transport::call_pair;
pub use transport::{
    CallEnd, FakeTransport, RelayTransport, ResponsesCall, ScriptedAnswer, SharedTransport,
    Transport, ended_call,
};
pub use writing::{Written, so_far, whole_sentences};
