//! What one run of an agent cost and how long it took (M6 spec §7, M10 S1): the runtime says it on
//! the agent wire, and the table writes it as a line of the run's `usage.jsonl`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How a turn ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TurnOutcome {
    /// With its result.
    Ok,
    /// Past its timeout.
    Timeout,
    /// Called off.
    Cancelled,
    /// Failed.
    Failed,
    /// Stopped at the plan's limit.
    Limit,
    /// A settled-early turn whose drain was cut at the turn's limit.
    Drained,
}

/// One API call of a turn (M10 S1): offsets in ms from sending the message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ApiCallTiming {
    /// 1 for the turn's first call.
    pub n: u64,
    /// When it started.
    pub started_ms: u64,
    /// The first call's time to first token, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_token_ms: Option<u64>,
    /// When its last content block came.
    pub ended_ms: u64,
    /// The tools it used; none for a closing call.
    pub tools: Vec<String>,
    /// Time inside our tool handlers for this call.
    pub tool_ms: u64,
}

/// One turn's record, a line of `usage.jsonl`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct UsageRecord {
    /// The seat the agent plays: `dm` or a character handle.
    pub agent: String,
    /// The model that answered, as the API reported it.
    pub model: String,
    /// The reasoning effort.
    pub effort: String,
    /// What the turn was for, such as `combat_turn` or `narration`.
    pub purpose: String,
    /// 1 for the first turn of a session (cold cache), counting up.
    pub session_turn: u64,
    /// How the turn ended.
    pub outcome: TurnOutcome,
    /// Input tokens not read from the cache.
    pub input_tokens: u64,
    /// Input tokens read from the cache.
    pub cache_read_tokens: u64,
    /// Input tokens written to the cache.
    pub cache_write_tokens: u64,
    /// Output tokens.
    pub output_tokens: u64,
    /// API calls the turn made.
    pub api_calls: u64,
    /// Time from sending the message to the turn's result.
    pub wall_ms: u64,
    /// Time to the first token of the first API call, when known.
    pub ttft_ms: Option<u64>,
    /// API list price of the tokens, in US dollars (reference only, decision 0036).
    pub api_equivalent_usd: f64,
    /// The tools the agent called during the turn, in order.
    pub tools: Vec<String>,
    /// Each API call of the turn, in order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calls: Option<Vec<ApiCallTiming>>,
    /// Time inside our tool handlers in the turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_ms: Option<u64>,
    /// A settling tool ended the turn before its result (decision 0053).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settled_early: Option<bool>,
    /// For a settled-early turn: how long the table waited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waited_ms: Option<u64>,
    /// When it was written.
    pub at: String,
}
