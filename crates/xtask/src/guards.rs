// DEPRECATED(CON-56): drop; the TS parity test it serves goes with the TS table, and byte-equal
// output with it (N02 dropped by Stas, 2026-12-11).
//! `cargo run -p xtask -- guards < calls.json`: the text guards as `nat20_table::guards` runs
//! them, for `game/test/guards-parity.test.ts` (CON-53). Each call is
//! `{"fn": "packIds", "args": {"pack": <dir>}}`, `{"fn": "hasNumber", "args": {"texts": [...]}}`,
//! or `{"fn": "narrationGuard" | "speechGuard", "args": {"pack": <dir>, "language": "en" | "ru",
//! "known": [<roll ids>], "texts": [...]}}`, the guard built once from the pack's ids and run on
//! every text. The output is the list of their results: the ids sorted, each text's refusal or
//! `null`.

use std::collections::HashSet;
use std::io::Read;
use std::path::Path;

use nat20_table::guards;
use serde::Deserialize;
use serde_json::{Map, Value, json};

#[derive(Deserialize)]
struct Call {
    #[serde(rename = "fn")]
    name: String,
    #[serde(default)]
    args: Map<String, Value>,
}

#[derive(Deserialize)]
struct Args {
    #[serde(default)]
    pack: Option<String>,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    known: Vec<String>,
    #[serde(default)]
    texts: Vec<String>,
}

/// Runs `guards`.
pub fn run(root: &Path) {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .unwrap_or_else(|e| fail(&format!("read stdin: {e}")));
    let calls: Vec<Call> =
        serde_json::from_str(&input).unwrap_or_else(|e| fail(&format!("read calls: {e}")));
    let out: Vec<Value> = calls.into_iter().map(|c| call(root, c)).collect();
    println!("{}", Value::Array(out));
}

fn call(root: &Path, call: Call) -> Value {
    let a: Args = serde_json::from_value(Value::Object(call.args))
        .unwrap_or_else(|e| fail(&format!("{}: {e}", call.name)));
    let ids = || {
        let pack = a.pack.as_deref().unwrap_or_else(|| fail("no pack"));
        guards::pack_ids(&root.join(pack)).unwrap_or_else(|e| fail(&e))
    };
    let russian = a.language.as_deref() == Some("ru");
    let run = |guard: guards::TextGuard| -> Value {
        json!(a.texts.iter().map(|t| guard(t)).collect::<Vec<_>>())
    };
    match call.name.as_str() {
        "packIds" => {
            let ids = ids();
            let sorted = |set: HashSet<String>| {
                let mut v: Vec<String> = set.into_iter().collect();
                v.sort();
                v
            };
            json!({"dmOnly": sorted(ids.dm_only), "shown": sorted(ids.shown)})
        }
        "hasNumber" => json!(
            a.texts
                .iter()
                .map(|t| guards::has_number(t))
                .collect::<Vec<_>>()
        ),
        "narrationGuard" => {
            let known: HashSet<String> = a.known.iter().cloned().collect();
            run(guards::narration_guard(
                ids(),
                move |id| known.contains(id),
                russian,
            ))
        }
        "speechGuard" => {
            let ids = ids();
            run(guards::speech_guard(ids.shown, russian, Some(ids.dm_only)))
        }
        other => fail(&format!("no guard {other}")),
    }
}

fn fail(why: &str) -> ! {
    eprintln!("xtask guards: {why}");
    std::process::exit(1);
}
