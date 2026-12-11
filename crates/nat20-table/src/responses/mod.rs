//! The Responses session (TS `game/src/agents/responses/`; CON-50, design rust-table-design §7.3):
//! the table's own tool loop over a streamed `POST /v1/responses`. Every call carries the whole
//! history with `store: false`; a [`Transport`] decides where the call is made (the player's phone
//! through the relay, a script, a recording). Every body goes out with its object keys sorted, on
//! both tables and the phone (Stas, 2026-12-11), so a body equal as values is equal as text.

mod body;
mod record;
mod session;
mod stream;
mod transport;

pub use crate::relay::CallItem;
pub use body::{
    FunctionTool, RETRY_DELAYS_MS, STOP_CODES, TurnError, error_of, for_history, is_function_call,
    request_body, retryable, text_of,
};
pub use record::{
    RecordedCall, RecordingTransport, ReplayReport, ReplayTransport, read_recording, replay_line,
    request_key, request_key_text,
};
pub use session::{
    SessionConfig, SessionHandle, ToolResult, ToolSet, ToolsFuture, TurnResult, outcome_of,
};
pub use stream::{ReadResponse, read_response};
pub use transport::{
    CallEnd, FakeTransport, RelayTransport, ResponsesCall, ScriptedAnswer, Transport, ended_call,
};
