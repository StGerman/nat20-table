//! The typed seat wire takes every recorded seat tape as it was sent (CON-48, design
//! rust-table §7.2): each event and message parses into its type and gives back the same value,
//! with a missing field equal to `null` and numbers compared as numbers.

use std::path::{Path, PathBuf};

use nat20_seat_contract::{HostMessage, TableEvent};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The recorded tapes: the page's goldens and the seat fixtures.
fn tapes() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for (dir, suffix) in [
        ("contract/seat/goldens", ".tape.jsonl"),
        ("contract/seat", ".jsonl"),
    ] {
        for entry in std::fs::read_dir(root().join(dir)).expect("tape folder") {
            let path = entry.expect("entry").path();
            if path.to_string_lossy().ends_with(suffix) {
                out.push(path);
            }
        }
    }
    out.sort();
    assert!(out.len() >= 9, "the 7 goldens and the seat fixtures");
    out
}

/// The value with `null` fields dropped and every number as an `f64`.
fn normal(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k.clone(), normal(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(normal).collect()),
        Value::Number(n) => serde_json::json!(n.as_f64().expect("a finite number")),
        other => other.clone(),
    }
}

/// Parses `value` as `T` and checks it gives the same value back.
fn round_trip<T: Serialize + DeserializeOwned>(value: &Value, at: &str) {
    let typed: T = serde_json::from_value(value.clone())
        .unwrap_or_else(|error| panic!("{at}: {error}\n{value}"));
    // As the wire sends it: an `f32` prints as its shortest form, which `to_value` would widen.
    let sent = serde_json::to_string(&typed).expect("serializes");
    let back: Value = serde_json::from_str(&sent).expect("parses");
    assert_eq!(normal(&back), normal(value), "{at}: the value changed");
}

#[test]
fn every_recorded_event_and_message_round_trips() {
    let (mut events, mut messages) = (0, 0);
    for path in tapes() {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&path).expect("tape");
        for (index, raw) in text.lines().enumerate() {
            if raw.trim().is_empty() {
                continue;
            }
            let line: Value = serde_json::from_str(raw).expect("a JSON line");
            let at = format!("{name}:{}", index + 1);
            if let Some(event) = line.get("event") {
                round_trip::<TableEvent>(event, &at);
                events += 1;
            }
            for key in ["message", "host"] {
                if let Some(message) = line.get(key) {
                    round_trip::<HostMessage>(message, &at);
                    messages += 1;
                }
            }
        }
    }
    assert!(
        events > 400 && messages > 400,
        "{events} events, {messages} messages"
    );
}

/// The goldens are frozen since the TS page that wrote them left (CON-56), and the app is
/// checked against them: `cargo run -p xtask -- gen` stamps a changed wire hash into them, and
/// this test fails when that was not run, before nat20-app's next goldens pull would.
#[test]
fn the_frozen_goldens_carry_the_wires_the_contract_generates() {
    let read = |file: &str| -> Value {
        let text = std::fs::read_to_string(root().join(file)).expect(file);
        serde_json::from_str(&text).expect(file)
    };
    let wires = read("generated/nat20-seat.wires.json");
    let golden = read("contract/seat/goldens/wire.json");
    assert_eq!(
        (&golden["hash"], &golden["version"]),
        (&wires["seat"]["hash"], &wires["seat"]["version"]),
        "contract/seat/goldens/wire.json against generated/nat20-seat.wires.json (seat)"
    );
    assert_eq!(
        golden["relay"], wires["relay"],
        "contract/seat/goldens/wire.json against generated/nat20-seat.wires.json (relay)"
    );
    let mut seen = 0;
    for screens in std::fs::read_dir(root().join("contract/seat/goldens"))
        .expect("goldens")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.to_string_lossy().ends_with(".screens.jsonl"))
    {
        let text = std::fs::read_to_string(&screens).expect("screens");
        for (n, line) in text.lines().enumerate() {
            let at: Value = serde_json::from_str(line).expect("JSON");
            if let Some(hello) = at["screen"]["view"].get("hello") {
                assert_eq!(
                    (&hello["hash"], &hello["wire"]),
                    (&wires["seat"]["hash"], &wires["seat"]["version"]),
                    "{} line {}'s hello against generated/nat20-seat.wires.json",
                    screens.display(),
                    n + 1
                );
                seen += 1;
            }
        }
    }
    assert!(seen >= 7, "every screens file shows its hello");
    let mut opened = 0;
    for tape in tapes()
        .into_iter()
        .filter(|t| t.to_string_lossy().ends_with(".tape.jsonl"))
    {
        let text = std::fs::read_to_string(&tape).expect("tape");
        let first: Value =
            serde_json::from_str(text.lines().next().expect("a line")).expect("JSON");
        let hello = &first["message"];
        assert_eq!(
            hello["type"],
            "hello",
            "{} opens with hello",
            tape.display()
        );
        assert_eq!(
            (&hello["hash"], &hello["wire"]),
            (&wires["seat"]["hash"], &wires["seat"]["version"]),
            "{}'s hello against generated/nat20-seat.wires.json",
            tape.display()
        );
        opened += 1;
    }
    assert!(opened >= 7, "the 7 golden tapes");
}
