//! The trace of a turn an agent thought on the player's device (CON-128): what the table itself
//! hears of it on the agent wire. It knows the wake it sent, each tool call it ran, how the turn
//! ended and what the runtime says it cost. The model's own calls stay on the device, so they are
//! one generation here, with the turn's tokens; a turn thought in this process is traced whole by
//! its session instead.

use std::sync::{Mutex, PoisonError};

use nat20_runtime::{
    Outcome, Pack, TracedCall, TracedTool, TracedTurn, UsageRecord, iso, now_ms, wake_name,
};
use nat20_seat_contract::TurnFailure;
use serde_json::json;

use crate::referee::{TurnEnd, WakeSpec};

/// Now, in epoch milliseconds.
pub fn now() -> i64 {
    now_ms() as i64
}

/// A turn a device is thinking, as the table has heard it so far.
pub struct HeardTurn {
    /// The turn as it was sent, with nothing of its end.
    sent: TracedTurn,
    tools: Mutex<Vec<TracedTool>>,
}

impl HeardTurn {
    /// The wake `spec`, written as the device writes it from `pack`; with the agent's instructions
    /// when it is its session's `first`. None for an agent or a briefing the pack can't write: the
    /// device fails that wake.
    pub fn new(pack: &Pack, spec: &WakeSpec, first: bool) -> Option<Self> {
        let config = &pack.setup(&spec.agent)?.config;
        let (model, effort) = spec
            .mind
            .as_ref()
            .map_or((&config.model, &config.effort), |m| (&m.model, &m.effort));
        let started = now();
        let purpose = wake_name(spec.kind);
        let sent = TracedTurn {
            role: config.role.clone(),
            seat: spec.agent.clone(),
            purpose: purpose.clone(),
            system_prompt: first.then(|| config.system_prompt.clone()),
            message: pack.briefing().render(&spec.context).ok()?,
            final_text: String::new(),
            started,
            ended: started,
            usage: unsaid(&spec.agent, model, effort, purpose),
            calls: Vec::new(),
            tools: Vec::new(),
        };
        Some(HeardTurn {
            sent,
            tools: Mutex::default(),
        })
    }

    /// The table ran one of its calls.
    pub fn called(&self, tool: TracedTool) {
        self.tools
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(tool);
    }

    /// The whole turn, once it is over: how it ended, and its usage when the runtime said it. A
    /// turn with none, as when its device went away, is still traced. One the table ended is
    /// cancelled even if its runtime had finished it; one that had made its move stays drained.
    pub fn over(&self, end: TurnEnd, usage: Option<UsageRecord>) -> TracedTurn {
        let mut turn = self.sent.clone();
        turn.ended = now();
        turn.tools
            .clone_from(&self.tools.lock().unwrap_or_else(PoisonError::into_inner));
        let (outcome, text) = match end {
            TurnEnd::Done(text) => (Outcome::Ok, text),
            TurnEnd::Failed {
                failure, detail, ..
            } => (outcome_of(failure), detail),
            TurnEnd::Cancelled => (Outcome::Cancelled, String::new()),
            TurnEnd::Interrupted => (Outcome::Cancelled, "the device went away".into()),
        };
        turn.final_text = text;
        match usage {
            Some(mut usage) => {
                if outcome == Outcome::Cancelled && usage.outcome == Outcome::Ok {
                    usage.outcome = outcome;
                }
                turn.calls = vec![model_part(&turn, &usage)];
                turn.usage = usage;
            }
            None => {
                turn.usage.outcome = outcome;
                turn.usage.wall_ms = u64::try_from(turn.ended - turn.started).unwrap_or(0);
                turn.usage.at = iso(turn.ended);
            }
        }
        turn
    }
}

/// The model's part of the turn, its calls together: the wire says their tokens as one sum.
fn model_part(turn: &TracedTurn, usage: &UsageRecord) -> TracedCall {
    TracedCall {
        model: usage.model.clone(),
        started: turn.started,
        ended: turn.ended,
        first_token: usage
            .ttft_ms
            .and_then(|ms| i64::try_from(ms).ok())
            .map(|ms| turn.started + ms),
        input: usage.input_tokens,
        cache_read: usage.cache_read_tokens,
        cache_write: usage.cache_write_tokens,
        output: usage.output_tokens,
        usd: usage.api_equivalent_usd,
        content: vec![json!({"type": "output_text", "text": turn.final_text})],
    }
}

fn outcome_of(failure: TurnFailure) -> Outcome {
    match failure {
        TurnFailure::BudgetSpent => Outcome::Timeout,
        TurnFailure::PlanLimit => Outcome::Limit,
        TurnFailure::Stopped => Outcome::Cancelled,
        TurnFailure::SignedOut | TurnFailure::PlanNotEligible | TurnFailure::ModelError => {
            Outcome::Failed
        }
    }
}

/// The record of a turn whose runtime has not said its own.
fn unsaid(agent: &str, model: &str, effort: &str, purpose: String) -> UsageRecord {
    UsageRecord {
        agent: agent.into(),
        model: model.into(),
        effort: effort.into(),
        purpose,
        session_turn: 0,
        outcome: Outcome::Ok,
        input_tokens: 0,
        cache_read_tokens: 0,
        cache_write_tokens: 0,
        output_tokens: 0,
        api_calls: 0,
        wall_ms: 0,
        ttft_ms: None,
        api_equivalent_usd: 0.0,
        tools: Vec::new(),
        calls: None,
        tool_ms: None,
        settled_early: None,
        waited_ms: None,
        at: String::new(),
    }
}
