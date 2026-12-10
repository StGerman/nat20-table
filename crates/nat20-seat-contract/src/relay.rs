//! The relay wire (CON-34, decision 0105; TS `game/src/relay-wire/messages.ts`): the table hands
//! each model call to the player's device, which adds its own ChatGPT token, posts it and streams
//! every SSE payload back verbatim. No message has a field that could carry a token, a plan name or
//! a usage figure.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The relay wire's version: bumped on any change to a message, with the hash.
pub const RELAY_VERSION: u32 = 1;

/// A relay closed because another device took its place (one relay per table).
pub const CLOSE_RELAY_REPLACED: u16 = 4001;

/// A relay that did not open with a good `hello` in time, or sent what the wire has no word for.
pub const CLOSE_RELAY_REFUSED: u16 = 4400;

/// What the device sends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum DeviceMessage {
    /// A relay is here and signed in, built against this wire.
    Hello {
        /// The wire's version.
        wire: u32,
        /// The wire's hash: 64 lowercase hex digits.
        hash: String,
    },
    /// No token, or its refresh failed: the device dropped the calls it held, and the table waits
    /// for a sign-in on the phone; the device says `hello` again once signed in.
    SignedOut {},
    /// One SSE `data:` payload of a call, verbatim.
    Event {
        /// The call's id: `c1`, `c2`, … per table.
        id: String,
        /// The payload, at most 4,000,000 characters.
        data: String,
    },
    /// The call ended.
    Done {
        /// The call's id.
        id: String,
        /// The HTTP status, 0 for no answer.
        status: u16,
        /// The error's `code`, when there was one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<String>,
    },
}

/// What the table sends.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TableMessage {
    /// The `hello` was good: the device is the table's relay now.
    Welcome {},
    /// POST this body as it is to `/v1/responses`, adding only `Authorization`.
    Call {
        /// The call's id.
        id: String,
        /// The request body.
        body: serde_json::Map<String, serde_json::Value>,
    },
    /// Abort that call; nothing more is sent for it.
    Cancel {
        /// The call's id.
        id: String,
    },
}
