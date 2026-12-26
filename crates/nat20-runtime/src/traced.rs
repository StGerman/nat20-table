//! A finished turn as a trace needs it: its prompt, its model calls and its tool calls. The runtime
//! hands it to whoever asked ([`TurnTraces`]); on the table that is Langfuse.

use serde_json::Value;

use crate::usage::UsageRecord;

/// A role's prompt and the version a run plays, which every model call of the turn links (AGT-152).
pub type PromptLink = (String, u64);

/// Who is told of each finished turn. Called from the session's own task: it hands the turn over
/// and returns at once.
pub trait TurnTraces: Send + Sync {
    /// One finished turn, with its role's prompt link.
    fn turn(&self, turn: TracedTurn, link: Option<PromptLink>);
}

/// One API call of a traced turn. Times are epoch milliseconds.
#[derive(Debug, Clone, PartialEq)]
pub struct TracedCall {
    /// The model that answered.
    pub model: String,
    /// When it started.
    pub started: i64,
    /// When it ended.
    pub ended: i64,
    /// Time of the first token, when known.
    pub first_token: Option<i64>,
    /// Input tokens not cached.
    pub input: u64,
    /// Input tokens read from the cache.
    pub cache_read: u64,
    /// Input tokens written to the cache.
    pub cache_write: u64,
    /// Output tokens.
    pub output: u64,
    /// Its API-equivalent price.
    pub usd: f64,
    /// Its content blocks as the API returned them.
    pub content: Vec<Value>,
}

/// One table tool call of a traced turn.
#[derive(Debug, Clone, PartialEq)]
pub struct TracedTool {
    /// The tool.
    pub name: String,
    /// The API call that asked for it, from 0.
    pub call: usize,
    /// When it started.
    pub started: i64,
    /// When it ended.
    pub ended: i64,
    /// Its arguments.
    pub input: Value,
    /// What the table answered.
    pub output: String,
    /// Whether the table refused it.
    pub refused: bool,
}

/// Everything a turn's trace is built from, gathered once the turn's record is written.
#[derive(Debug, Clone, PartialEq)]
pub struct TracedTurn {
    /// The session's role: `dm`, `player`, `suggest` or `describe`.
    pub role: Option<String>,
    /// The seat's own name, a value, never a key.
    pub seat: String,
    /// What the turn was for.
    pub purpose: String,
    /// The system prompt, on a session's first turn only.
    pub system_prompt: Option<String>,
    /// The message the turn answered.
    pub message: String,
    /// The turn's final text.
    pub final_text: String,
    /// When it started.
    pub started: i64,
    /// When it ended.
    pub ended: i64,
    /// Its usage record.
    pub usage: UsageRecord,
    /// Its API calls.
    pub calls: Vec<TracedCall>,
    /// Its tool calls.
    pub tools: Vec<TracedTool>,
}
