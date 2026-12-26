//! What `nat20-dev audit` and `nat20-dev digest` read of a run folder the Rust table writes: an
//! all-AI game on a model that only answers in words stops on its step limit, the roll audit and
//! the leak scan pass it, and its engine log replays in Dina's digest without diverging.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use nat20_devkit::{audit, digest};
use nat20_runtime::{Outcome, UsageRecord};
use nat20_table::{
    agent_wire::AgentWire,
    live::{LiveOptions, cast, play},
    responses::{CallItem, FakeTransport, ScriptedAnswer},
};
use serde_json::json;
use tokio_util::sync::CancellationToken;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The run's `usage.jsonl` holds the agents' turns, the cached tokens apart from the rest.
fn usage_is_written(dir: &Path) {
    let written = std::fs::read_to_string(dir.join("usage.jsonl")).expect("usage.jsonl");
    let turns: Vec<UsageRecord> = written
        .lines()
        .map(|line| serde_json::from_str(line).expect("a usage record"))
        .collect();
    assert!(turns.iter().any(|t| t.agent == "dm"), "{written}");
    for turn in turns.iter().filter(|t| t.outcome == Outcome::Ok) {
        assert_eq!(turn.cache_read_tokens, 8 * turn.api_calls);
        assert_eq!(turn.input_tokens, 2 * turn.api_calls);
        assert_eq!(turn.output_tokens, 2 * turn.api_calls);
    }
}

/// Plays `adventure` all AI for three steps on a quiet model, then audits and digests its folder.
async fn played_and_checked(adventure: &str) {
    let dir = std::env::temp_dir().join(format!("nat20-dev-{adventure}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let item = json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "All is quiet."}]});
    let fake = Arc::new(FakeTransport::new(move |_, _| ScriptedAnswer {
        events: vec![CallItem::Data(
            json!({"type": "response.completed", "response": {
                "model": "gpt-6.1-terra",
                "output": [item.clone()],
                "usage": {"input_tokens": 10, "input_tokens_details": {"cached_tokens": 8},
                    "output_tokens": 2, "total_tokens": 12},
            }})
            .to_string(),
        )],
        end: None,
    }));
    let options = LiveOptions {
        max_steps: 3,
        time_limit: Duration::ZERO,
        seed: Some(1),
        ..LiveOptions::for_seat(false)
    };
    let cast = cast(&repo(), adventure, false).expect("the cast");
    let agents = AgentWire::here(fake);
    tokio::time::timeout(
        Duration::from_secs(120),
        play(cast, options, &dir, agents, None, CancellationToken::new()),
    )
    .await
    .expect("the run ends")
    .expect("the run");
    usage_is_written(&dir);
    let pack = nat20_table::pack::studio_of(&repo())
        .join("scenarios")
        .join(adventure);
    let audited = audit(Ok(&pack), &dir).expect("the audit reads the folder");
    assert!(audited.passed, "{:#?}", audited.lines);
    let digested = digest(&pack, &dir).expect("the digest reads the folder");
    assert!(digested.passed, "{:#?}", digested.lines);
    let written = std::fs::read_to_string(dir.join(nat20_devkit::DIGEST)).expect("the digest");
    let run: serde_json::Value =
        serde_json::from_str(written.lines().next().expect("the run line")).expect("JSON");
    assert!(
        run["requests_replayed"].as_u64().is_some_and(|n| n > 1),
        "the engine log replays: {run}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rust_mill_run_passes_the_audit_and_digests() {
    played_and_checked("the_silent_mill").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rust_campaign_run_passes_the_audit_and_digests() {
    played_and_checked("fair_in_wend").await;
}
