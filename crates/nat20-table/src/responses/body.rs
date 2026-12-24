//! What a seat's tools are and how a Responses call can end (TS `tools.ts`, `errors.ts`): the
//! function tools, which calls are tried again, and the errors a turn fails with. The body itself is
//! rig's, in `wire`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::transport::CallEnd;

/// A function tool as the request carries it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FunctionTool {
    /// The tool's bare name (`narrate`), as the model calls it.
    pub name: String,
    /// What it does, for the model.
    pub description: String,
    /// Its input as JSON Schema.
    pub parameters: Value,
}

/// Waits before each try again after a server error, a rate limit or no answer: three more tries,
/// then the turn fails.
pub const RETRY_DELAYS_MS: [u64; 3] = [1000, 4000, 16000];

/// The codes that stop the run, with the status each is told as: the plan's window is spent, or the
/// plan cannot share.
pub const STOP_CODES: [(&str, u16); 2] = [
    ("subscription_sharing_usage_limit_exceeded", 429),
    ("subscription_sharing_user_not_eligible", 403),
];

/// The status a stop code is told as.
pub(crate) fn stop_status(code: &str) -> Option<u16> {
    STOP_CODES.iter().find(|(c, _)| *c == code).map(|(_, s)| *s)
}

/// Whether a call that ended so is worth sending again: no answer, a server error, or a rate limit
/// that is not the plan's.
pub fn retryable(end: &CallEnd) -> bool {
    if end.code.as_deref().and_then(stop_status).is_some() {
        return false;
    }
    end.status == 0 || end.status == 429 || end.status >= 500
}

/// Why a turn failed (TS `errors.ts`), each with the TS error's message word for word.
#[derive(Debug, Clone, PartialEq)]
pub enum TurnError {
    /// The caller cancelled the turn (`TurnCancelled`).
    Cancelled(String),
    /// The turn ran past its limit (`TurnTimeout`).
    Timeout(String),
    /// The sign-in is missing or expired (`LoginExpired`).
    LoginExpired(String),
    /// The plan's usage limit was reached (`UsageLimitReached`); its reset in Unix seconds.
    UsageLimit {
        /// When it resets, when the answer said.
        resets_at: Option<f64>,
        /// The message.
        message: String,
    },
    /// The plan cannot share its models (`PlanNotEligible`).
    PlanNotEligible,
    /// No answer after the tries again (`ConnectionLost`).
    ConnectionLost(String),
    /// Any other failure: a refused request, a closed session.
    Failed(String),
}

/// `PlanNotEligible`'s message.
const NOT_ELIGIBLE: &str = "This ChatGPT plan cannot be used to play. Sign in with a plan that can, then start the run again.";

/// `LoginExpired`'s fix when the transport names none: the phone's.
const PHONE_FIX: &str = "Sign in again in Fine Print on the phone, then start the run again.";

impl TurnError {
    /// The plan's usage limit, with TS's message.
    pub fn usage_limit(resets_at: Option<f64>) -> Self {
        let when = match resets_at {
            Some(at) if at != 0.0 && at.is_finite() => {
                let ms = (at * 1000.0).trunc() as i64;
                let iso = crate::tracing::iso(ms);
                format!("; it resets at {}", iso.trim_matches('"'))
            }
            _ => String::new(),
        };
        TurnError::UsageLimit {
            resets_at,
            message: format!("The ChatGPT plan's usage limit was reached{when}."),
        }
    }

    /// The sign-in failed, with TS's message.
    pub fn login_expired(why: &str, fix: Option<&str>) -> Self {
        TurnError::LoginExpired(format!(
            "The sign-in expired or is missing ({why}). {}",
            fix.unwrap_or(PHONE_FIX)
        ))
    }
}

impl std::fmt::Display for TurnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TurnError::Cancelled(m)
            | TurnError::Timeout(m)
            | TurnError::LoginExpired(m)
            | TurnError::ConnectionLost(m)
            | TurnError::Failed(m)
            | TurnError::UsageLimit { message: m, .. } => f.write_str(m),
            TurnError::PlanNotEligible => f.write_str(NOT_ELIGIBLE),
        }
    }
}

impl std::error::Error for TurnError {}

/// The error a turn fails with when its call ended so and is not tried again (TS `errorOf`).
pub fn error_of(agent: &str, end: &CallEnd, sign_in_fix: Option<&str>) -> TurnError {
    let code = end.code.as_deref();
    if end.status == 401 {
        let why = match code {
            Some(code) => format!("ChatGPT answered 401 {code}"),
            None => "ChatGPT answered 401".into(),
        };
        return TurnError::login_expired(&why, sign_in_fix);
    }
    if code == Some("subscription_sharing_usage_limit_exceeded") {
        return TurnError::usage_limit(end.resets_at);
    }
    if code == Some("subscription_sharing_user_not_eligible") {
        return TurnError::PlanNotEligible;
    }
    if end.status == 0 || end.status == 429 || end.status >= 500 {
        let status = if end.status == 0 {
            "no connection".to_string()
        } else {
            end.status.to_string()
        };
        return TurnError::ConnectionLost(format!("{agent}: no answer from the model ({status})"));
    }
    let code = code.map(|c| format!(" {c}")).unwrap_or_default();
    let message = end
        .message
        .as_deref()
        .filter(|m| !m.is_empty())
        .map(|m| format!(": {m}"))
        .unwrap_or_default();
    TurnError::Failed(format!(
        "{agent}: the model refused the request ({}{code}{message})",
        end.status
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn end(status: u16, code: Option<&str>) -> CallEnd {
        CallEnd {
            status,
            code: code.map(str::to_string),
            ..CallEnd::default()
        }
    }

    #[test]
    fn errors_read_as_ts_reads_them() {
        assert!(
            retryable(&end(0, None)) && retryable(&end(503, None)) && retryable(&end(429, None))
        );
        assert!(!retryable(&end(
            429,
            Some("subscription_sharing_usage_limit_exceeded")
        )));
        assert!(!retryable(&end(400, None)));
        assert_eq!(
            error_of("dm", &end(401, Some("token_expired")), None).to_string(),
            "The sign-in expired or is missing (ChatGPT answered 401 token_expired). Sign in again in Fine Print on the phone, then start the run again."
        );
        assert_eq!(
            error_of("dm", &end(0, None), None).to_string(),
            "dm: no answer from the model (no connection)"
        );
        let refused = CallEnd {
            status: 400,
            code: Some("bad".into()),
            message: Some("no".into()),
            resets_at: None,
        };
        assert_eq!(
            error_of("dm", &refused, None).to_string(),
            "dm: the model refused the request (400 bad: no)"
        );
        let limit = CallEnd {
            status: 429,
            code: Some("subscription_sharing_usage_limit_exceeded".into()),
            message: None,
            resets_at: Some(1_800_000_000.5),
        };
        assert_eq!(
            error_of("dm", &limit, None).to_string(),
            "The ChatGPT plan's usage limit was reached; it resets at 2027-01-15T08:00:00.500Z."
        );
        assert_eq!(
            error_of(
                "dm",
                &end(403, Some("subscription_sharing_user_not_eligible")),
                None
            ),
            TurnError::PlanNotEligible
        );
    }
}
