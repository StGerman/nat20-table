//! What each agent turn cost and how long it took (TS `game/src/usage.ts`; M6 spec §7, M10 S1):
//! one record a turn, one JSON line each in the run's `usage.jsonl`, and the API-equivalent price
//! of its tokens. The run report reads these lines whichever table wrote them, so the record keeps
//! the TS field names and order. The phase summary stays in the TS report until the cutover.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// How a turn ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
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

impl Outcome {
    /// Its name in the record.
    pub fn as_str(self) -> &'static str {
        match self {
            Outcome::Ok => "ok",
            Outcome::Timeout => "timeout",
            Outcome::Cancelled => "cancelled",
            Outcome::Failed => "failed",
            Outcome::Limit => "limit",
            Outcome::Drained => "drained",
        }
    }
}

/// One API call of a turn (M10 S1): offsets in ms from sending the message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    pub outcome: Outcome,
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
    /// API list price of the tokens, in US dollars (reference only, decision 0036); written as
    /// JS writes it (`0`, not `0.0`; `0.000001`, not `1e-6`).
    #[serde(serialize_with = "js_number")]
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

// DEPRECATED(CON-56): drop: JavaScript number output (N02 dropped by Stas, 2026-12-11).
fn js_number<S: serde::Serializer>(value: &f64, s: S) -> Result<S::Ok, S::Error> {
    if !value.is_finite() {
        // `JSON.stringify(NaN)`.
        return s.serialize_unit();
    }
    let text = crate::pack::places::js_float(*value);
    serde_json::value::RawValue::from_string(text)
        .map_err(serde::ser::Error::custom)?
        .serialize(s)
}

/// API list prices per million tokens (M6 spec §7): input, output, cache read. Cache writes cost
/// 1.25 times input.
const PRICES: [(&str, f64, f64, f64); 5] = [
    ("claude-opus-5-5", 4.0, 20.0, 0.2),
    ("claude-sonnet-5-5", 2.0, 10.0, 0.2),
    ("claude-haiku-5-5", 0.1, 0.5, 0.01),
    // The player's ChatGPT plan pays (decision 0091): listed so a run may name it.
    ("gpt-6.1-terra", 0.0, 0.0, 0.0),
    // For a Narrator bench against terra (AGT-166): the same plan pays.
    ("gpt-6.2-sol", 0.0, 0.0, 0.0),
];

/// Whether the price table lists `model`: a run's settings refuse one it doesn't.
pub fn priced(model: &str) -> bool {
    PRICES.iter().any(|(id, ..)| model.starts_with(id))
}

/// The API-equivalent price of a turn's tokens, to a millionth of a dollar; 0 for a model the
/// table doesn't list.
pub fn api_equivalent_usd(
    model: &str,
    input: u64,
    cache_read: u64,
    cache_write: u64,
    output: u64,
) -> f64 {
    let Some((_, i, o, r)) = PRICES.iter().find(|(id, ..)| model.starts_with(id)) else {
        return 0.0;
    };
    let tokens = |n: u64| n as f64;
    let usd = (tokens(input) * i
        + tokens(cache_write) * i * 1.25
        + tokens(cache_read) * r
        + tokens(output) * o)
        / 1_000_000.0;
    (usd * 1_000_000.0).round() / 1_000_000.0
}

/// Appends usage records to a file, one JSON line each.
#[derive(Debug, Default)]
pub struct UsageLog {
    /// Every record so far.
    pub records: Vec<UsageRecord>,
    file: Option<PathBuf>,
}

impl UsageLog {
    /// A log that writes to `file`, created at once with its folder, so a run folder always has
    /// one even with no model call; none keeps the records in memory only.
    pub fn new(file: Option<&Path>) -> Result<Self, String> {
        if let Some(file) = file {
            if let Some(dir) = file.parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            append(file, "")?;
        }
        Ok(Self {
            records: Vec::new(),
            file: file.map(Path::to_path_buf),
        })
    }

    /// Adds one record, and its line to the file.
    /// The record is kept even when its line can't be written, as in TS.
    pub fn add(&mut self, record: UsageRecord) -> Result<(), String> {
        self.records.push(record);
        let Some(file) = &self.file else {
            return Ok(());
        };
        let line = serde_json::to_string(&self.records[self.records.len() - 1])
            .map_err(|e| e.to_string())?;
        append(file, &format!("{line}\n"))
    }
}

fn append(file: &Path, text: &str) -> Result<(), String> {
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| format!("{}: {e}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turn_is_priced_by_the_table_and_rounded_to_a_millionth() {
        assert_eq!(
            api_equivalent_usd("claude-sonnet-5-5-20261001", 1_000, 2_000, 400, 100),
            0.0044
        );
        assert_eq!(api_equivalent_usd("gpt-6.1-terra", 1_000, 0, 0, 100), 0.0);
        assert_eq!(api_equivalent_usd("someone-else", 1_000, 0, 0, 100), 0.0);
        assert!(priced("gpt-6.2-sol") && !priced("gpt-4"));
    }

    #[test]
    fn a_price_and_a_settled_turn_are_written_as_ts_writes_them() {
        let line = r#"{"agent":"dm","model":"m","effort":"low","purpose":"turn","session_turn":2,"outcome":"ok","input_tokens":1,"cache_read_tokens":0,"cache_write_tokens":0,"output_tokens":2,"api_calls":1,"wall_ms":5,"ttft_ms":3,"api_equivalent_usd":0.000001,"tools":["narrate"],"tool_ms":1,"settled_early":true,"waited_ms":4,"at":""}"#;
        let record: UsageRecord = serde_json::from_str(line).unwrap();
        assert_eq!(serde_json::to_string(&record).unwrap(), line);
    }

    #[test]
    fn a_record_is_a_line_with_the_ts_names() {
        let line = r#"{"agent":"ilsa","model":"m","effort":"low","purpose":"turn","session_turn":1,"outcome":"ok","input_tokens":1,"cache_read_tokens":0,"cache_write_tokens":0,"output_tokens":2,"api_calls":1,"wall_ms":5,"ttft_ms":null,"api_equivalent_usd":0,"tools":[],"at":""}"#;
        let record: UsageRecord = serde_json::from_str(line).unwrap();
        assert_eq!(serde_json::to_string(&record).unwrap(), line);
        let dir = std::env::temp_dir().join(format!("usage-log-{}", std::process::id()));
        let file = dir.join("run/usage.jsonl");
        let mut log = UsageLog::new(Some(&file)).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "", "made at once");
        log.add(record).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), format!("{line}\n"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
