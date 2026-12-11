// DEPRECATED(CON-56): drop; the TS parity test it serves goes with the TS table, and byte-equal
// output with it (N02 dropped by Stas, 2026-12-11).
//! `cargo run -p xtask -- trace send < turns.json`: sends turns to Langfuse as the Rust table's
//! tracer does ([`nat20_table::tracing`], CON-51), with the `LANGFUSE_*` keys of the shell or
//! `.env`, then waits for them to go. `game/test/tracing-parity.test.ts` points the keys at its own
//! server and holds what arrives against what the TS tracer sends for the same turns. The input
//! is `{"run": {"sessionId", "tags"}, "turns": [{"turn": <TracedTurn>, "link": [name, version] |
//! null}]}`. It fails when a turn was not taken or the flush ran out of time.

use std::io::Read;
use std::time::Duration;

use nat20_table::tracing::{PromptLink, TraceRun, TracedTurn, tracer_from_env};
use serde::Deserialize;

#[derive(Deserialize)]
struct Input {
    run: TraceRun,
    turns: Vec<Turn>,
}

#[derive(Deserialize)]
struct Turn {
    turn: TracedTurn,
    link: Option<PromptLink>,
}

/// Runs `trace send`.
pub fn run(args: &[&str]) {
    if args != ["send"] {
        fail("usage: cargo run -p xtask -- trace send < turns.json", 2);
    }
    let mut text = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut text) {
        fail(&format!("trace send: stdin: {e}"), 2);
    }
    let input: Input =
        serde_json::from_str(&text).unwrap_or_else(|e| fail(&format!("trace send: {e}"), 2));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a tokio runtime");
    runtime.block_on(async {
        let Some(tracer) = tracer_from_env(input.run) else {
            fail("trace send: tracing is off (no LANGFUSE_* keys)", 1)
        };
        for Turn { turn, link } in input.turns {
            tracer.turn(turn, link);
        }
        let in_time = tracer.flush(Duration::from_secs(10)).await;
        if !in_time || tracer.failed() > 0 {
            fail(
                &format!(
                    "trace send: {} turns not taken, in time: {in_time}",
                    tracer.failed()
                ),
                1,
            );
        }
    });
}

fn fail(message: &str, code: i32) -> ! {
    eprintln!("{message}");
    std::process::exit(code)
}
