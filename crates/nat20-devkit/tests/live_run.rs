//! What `nat20-dev audit` and `nat20-dev digest` read of a run folder the Rust table writes: an
//! all-AI game on a model that only answers in words stops on its step limit, the roll audit and
//! the leak scan pass it, and its engine log replays in Dina's digest without diverging.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use nat20_devkit::{audit, digest, suggestions};
use nat20_runtime::{
    CallItem, FakeTransport, OUTBOX, Outcome, Outgoing, ScriptedAnswer, UsageRecord,
};
use nat20_seat_contract::Language;
use nat20_table::{
    agent_wire::AgentWire,
    live::{LiveOptions, cast, play},
    seat::{SeatConfig, SeatHandle},
    suggest::{Suggestion, instructions},
};
use serde_json::{Value, json};
use tokio::sync::mpsc;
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

/// A model that writes `rows` for the suggester and "All is quiet." for everyone else.
fn quiet_model(rows: &'static str) -> Arc<FakeTransport> {
    Arc::new(FakeTransport::new(move |body, _| {
        // The suggester's message ends so, whatever its prompt says.
        let suggests = body["input"]
            .to_string()
            .contains("The table waits for the player's words.");
        let text = if suggests { rows } else { "All is quiet." };
        let item = json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": text}]});
        ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {
                    "model": "gpt-6.1-terra",
                    "output": [item],
                    "usage": {"input_tokens": 10, "input_tokens_details": {"cached_tokens": 8},
                        "output_tokens": 2, "total_tokens": 12},
                }})
                .to_string(),
            )],
            end: None,
        }
    }))
}

/// Plays `adventure` all AI for three steps on a quiet model, then audits and digests its folder.
async fn played_and_checked(adventure: &str) {
    let dir = std::env::temp_dir().join(format!("nat20-dev-{adventure}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let fake = quiet_model("");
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

/// The Mill's seat with a player who sends the second row they are offered, then quits.
async fn a_player_who_takes_a_row() -> SeatHandle {
    let config = SeatConfig {
        run: "r".into(),
        language: Language::En,
        handle: "bren".into(),
        title: String::new(),
        names: None,
        tape: None,
    };
    let seat = SeatHandle::spawn(config, CancellationToken::new());
    let (out, mut window) = mpsc::channel(OUTBOX);
    seat.connect(1, out).await;
    // The Narrator waits for the player's voice before the first words.
    let voice = json!({"type": "voice", "voice": "plain"});
    seat.frame(1, voice.to_string()).await;
    let player = seat.clone();
    tokio::spawn(async move {
        let (mut ask, mut sent) = (String::new(), false);
        while let Some(message) = window.recv().await {
            let Outgoing::Text(text) = message else {
                continue;
            };
            let message: Value = serde_json::from_str(&text).expect("a message");
            let intent = match message["type"].as_str() {
                Some("ask") => {
                    ask = message["id"].as_str().expect("an id").to_owned();
                    if !sent {
                        continue;
                    }
                    json!({"kind": "command", "name": "quit"})
                }
                Some("suggest") if message["state"] == "rows" && !sent => {
                    sent = true;
                    json!({"kind": "text", "text": message["rows"][1],
                        "suggestion": {"n": 2, "edited": false}})
                }
                _ => continue,
            };
            let answer = json!({"type": "intent", "id": ask, "intent": intent,
                "suggestions": {"seen": true, "tapped": [2]}});
            player.frame(1, answer.to_string()).await;
        }
    });
    seat
}

/// A phone's table suggests moves (AGT-181): its run folder says what was offered and what was
/// sent, holds what the suggester read, and the leak scan reads that too.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_human_s_mill_run_suggests_moves_and_passes_the_audit() {
    let dir = std::env::temp_dir().join(format!("nat20-dev-moves-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let fake = quiet_model("Look over the wheel\nAsk who saw him last\nHang back and listen");
    let options = LiveOptions {
        max_steps: 6,
        time_limit: Duration::ZERO,
        seed: Some(1),
        ..LiveOptions::for_seat(true)
    };
    let cast = cast(&repo(), "the_silent_mill", true).expect("the cast");
    let seat = a_player_who_takes_a_row().await;
    let game = play(
        cast,
        options,
        &dir,
        AgentWire::here(fake),
        Some(seat),
        CancellationToken::new(),
    );
    tokio::time::timeout(Duration::from_secs(50), game)
        .await
        .expect("the run ends")
        .expect("the run");
    let lines = |file: &str| -> Vec<Value> {
        let text = std::fs::read_to_string(dir.join(file)).expect(file);
        text.lines()
            .map(|line| serde_json::from_str(line).expect("JSON"))
            .collect()
    };
    let first: Suggestion =
        serde_json::from_value(lines("suggestions.jsonl").remove(0)).expect("a record");
    assert_eq!(first.scene.as_deref(), Some("s1_village_green"));
    assert_eq!((first.seen, first.tapped), (Some(true), Some(vec![2])));
    assert_eq!(first.sent["text"], "Ask who saw him last");
    let mut read = lines("inputs.jsonl");
    read.retain(|input| input["seat"] == "suggest:bren");
    let prompt = std::fs::read_to_string(repo().join("prompts/suggest.md")).expect("the prompt");
    let told = instructions(&prompt).expect("the instructions");
    assert_eq!(read[0]["text"], told);
    assert_eq!(read[1]["ask"], first.ask);
    let message = read[1]["text"].as_str().expect("a message");
    assert!(message.contains("Who Bren is, from the character's card:"));
    // `nat20-dev suggestions` finds the question's message and the prompt to ask it again with.
    let asked = suggestions::read(&dir).expect("the record");
    assert_eq!(asked.questions[0].message.as_deref(), Some(message));
    assert_eq!(asked.prompt.as_deref(), read[0]["text"].as_str());
    let pack = nat20_table::pack::studio_of(&repo()).join("scenarios/the_silent_mill");
    let audited = audit(Ok(&pack), &dir).expect("the audit reads the folder");
    assert!(audited.passed, "{:#?}", audited.lines);
    let _ = std::fs::remove_dir_all(&dir);
}
