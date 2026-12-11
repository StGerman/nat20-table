//! The Responses session (TS `game/src/agents/responses/`; CON-50, design rust-table-design §7.3):
//! the table's own tool loop over a streamed `POST /v1/responses`. Every call carries the whole
//! history with `store: false`; a [`Transport`] decides where the call is made (the player's phone
//! through the relay, this Mac with a developer's token, a script, a recording). Every body goes out with its object keys in
//! code-point order on both tables (Stas, 2026-12-11): equal values are equal text up to how a
//! number is written (`1.0` against JS's `1`), which `game/test/responses-parity.test.ts` checks.

mod body;
mod direct;
mod record;
mod session;
mod stream;
mod transport;

pub use crate::relay::CallItem;
pub use body::{
    FunctionTool, RETRY_DELAYS_MS, STOP_CODES, TurnError, error_of, for_history, is_function_call,
    request_body, retryable, text_of,
};
pub use direct::{DirectTransport, SIGN_IN_FIX, TokenFile, expired, read_token_file, reset_of};
pub use record::{
    RecordedCall, RecordingTransport, ReplayReport, ReplayTransport, read_recording, replay_line,
    request_key, request_key_text,
};
pub use session::{
    NOT_RUN, SessionConfig, SessionHandle, ToolResult, ToolSet, ToolsFuture, TurnResult, outcome_of,
};
pub use stream::{ReadResponse, read_response};
pub use transport::{
    CallEnd, FakeTransport, RelayTransport, ResponsesCall, ScriptedAnswer, SharedTransport,
    Transport, ended_call,
};
