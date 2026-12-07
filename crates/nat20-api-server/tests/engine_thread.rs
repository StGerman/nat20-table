//! The engine called in process on its own thread (CON-47): a fixture driven through [`Engine`]
//! gives the fixture's responses, and two games on two threads at once keep their own dice.

use std::{fs, path::PathBuf, thread};

use nat20_api_contract::{CONTRACT_VERSION, Request};
use nat20_api_server::{Engine, adapter, server::SCHEMA_SHA256};
use serde_json::Value;

/// The `(request, expected response)` pairs of one fixture, placeholders filled in.
fn fixture(name: &str) -> Vec<(Request, Value)> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../contract/fixtures")
        .join(format!("{name}.jsonl"));
    fs::read_to_string(&path)
        .unwrap()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let step: Value = serde_json::from_str(line).unwrap();
            let request = serde_json::from_value(step["request"].clone()).unwrap();
            let expected = step["response"]
                .to_string()
                .replace("$SCHEMA_SHA256", SCHEMA_SHA256.trim())
                .replace("$ENGINE_REV", adapter::engine_rev())
                .replace("$CONTRACT_VERSION", CONTRACT_VERSION);
            (request, serde_json::from_str(&expected).unwrap())
        })
        .collect()
}

/// Drives a fixture through its own engine thread and checks every response.
fn replay(name: &str) {
    let engine = Engine::spawn(name).unwrap();
    for (index, (request, expected)) in fixture(name).into_iter().enumerate() {
        let response = engine.call(request).unwrap();
        assert_eq!(
            serde_json::to_value(&response).unwrap(),
            expected,
            "{name}:{}: response differs",
            index + 1
        );
    }
}

#[test]
fn a_fixture_replays_through_the_engine_thread() {
    replay("duel");
}

#[test]
fn two_games_at_once_keep_their_own_dice() {
    // Each thread seeds its own generator: run together, both still give the seeded rolls.
    let games: Vec<_> = (0..2).map(|_| thread::spawn(|| replay("duel"))).collect();
    for game in games {
        game.join().unwrap();
    }
}

#[test]
fn a_repeated_request_id_runs_once() {
    let engine = Engine::spawn("idempotent").unwrap();
    let (request, _) = fixture("duel").remove(0);
    let first = engine.call(request.clone()).unwrap();
    let again = engine.call(request).unwrap();
    assert_eq!(first, again);
}

#[test]
fn a_replayed_request_leaves_the_head_where_the_game_is() {
    // Copilot on table #642: the head an error answer keeps comes from the server, so a replayed
    // id (which answers a stored, older response) cannot move it back.
    let mut server = nat20_api_server::Server::new();
    let steps = fixture("duel");
    for (request, _) in steps.iter().take(3) {
        server.handle(request.clone());
    }
    let now = server.head();
    let replayed = server.handle(steps[0].0.clone());
    assert!(replayed.log_head < now.0);
    assert_eq!(server.head(), now);
}
