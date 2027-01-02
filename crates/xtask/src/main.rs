//! The repository's own tasks in Rust (design `docs/design/rust-table-design.md` §2, `xtask`).
//!
//! `cargo run -p xtask -- gen` writes everything generated from the contract crates (Rule 1):
//! - from `nat20-api-contract`, the JSON Schema bundles of the engine wire, the scene file and the
//!   pregen file (`generated/nat20-api.schema.json`, `nat20-scene.schema.json`,
//!   `nat20-pregen.schema.json`) and the sha256 over the three (`nat20-api.schema.sha256`), which
//!   `hello` carries;
//! - from `nat20-seat-contract`, `generated/nat20-seat.schema.json` (every message of the seat,
//!   relay, agent, `/admin` and lobby wires), `generated/nat20-seat.wires.json` (each wire's version and hash,
//!   which `hello` carries and the app is built against, CON-48) and
//!   `generated/Wire.generated.swift` (the app's types for the seat wire, and both wires' versions
//!   and hashes, [`swift`]) and `generated/Admin.generated.swift` (the `/admin` wire's types, for
//!   the Mac's table launcher, CON-106), and `generated/Lobby.generated.swift` (the lobby's, for
//!   the app, CON-73);
//! - from `nat20-phone`, the Swift glue of the phone's library (`generated/phone/`, [`phone`]).
//!
//! `cargo run -p xtask -- check-breaking [--base <ref>]` holds the schemas against a base
//! revision (Rule 2, [`breaking`]); `cargo run -p xtask -- tasks [list|check|next …]` reads the
//! task list ([`tasks`]); `cargo run -p xtask -- studio [--check]` checks out the writers' content
//! at the commit `content.lock` names ([`studio`], CON-60); `cargo run -p xtask -- licences <file>`
//! writes down the licences inside the phone's library ([`licences`], CON-102).

mod breaking;
mod licences;
mod phone;
mod studio;
mod swift;
mod tasks;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use nat20_api_contract::{
    CONTRACT_VERSION, Nat20Api, PROTOCOL_MAJOR, PROTOCOL_NAME, PregenFile, SceneFile,
};

use nat20_seat_contract::{
    AGENT_VERSION, AgentPack, DeviceMessage, HostMessage, Nat20Seat, PageMessage, RELAY_VERSION,
    RefereeMessage, RuntimeMessage, TableMessage, WIRE_VERSION,
};
use schemars::{JsonSchema, Schema};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// What the seat wire's hash covers: both directions.
#[derive(JsonSchema)]
#[allow(dead_code)]
struct SeatWire {
    host: HostMessage,
    page: PageMessage,
}

/// What the relay wire's hash covers: both directions.
#[derive(JsonSchema)]
#[allow(dead_code)]
struct RelayWire {
    device: DeviceMessage,
    table: TableMessage,
}

/// What the agent wire's hash covers: both directions, and the prompt pack.
#[derive(JsonSchema)]
#[allow(dead_code)]
struct AgentWire {
    runtime: RuntimeMessage,
    referee: RefereeMessage,
    pack: AgentPack,
}

fn main() -> ExitCode {
    let task: Vec<String> = std::env::args().skip(1).collect();
    let task: Vec<&str> = task.iter().map(String::as_str).collect();
    match task.as_slice() {
        ["gen"] => {
            gen_all(&root());
            ExitCode::SUCCESS
        }
        ["check-breaking"] => report(breaking::run(&root(), "origin/main")),
        ["check-breaking", "--base", base] => report(breaking::run(&root(), base)),
        ["licences", out] => match licences::run(&root(), out) {
            Ok(()) => ExitCode::SUCCESS,
            Err(why) => {
                eprintln!("licences: {why}");
                ExitCode::FAILURE
            }
        },
        ["studio", rest @ ..] => {
            let out = studio::run(&root(), rest);
            out.lines.iter().for_each(|line| {
                if out.code == 0 {
                    println!("{line}")
                } else {
                    eprintln!("{line}")
                }
            });
            ExitCode::from(out.code)
        }
        ["tasks", rest @ ..] => {
            let out = tasks::run(&root(), rest);
            out.stdout.iter().for_each(|line| println!("{line}"));
            out.stderr.iter().for_each(|line| eprintln!("{line}"));
            ExitCode::from(out.code)
        }
        _ => {
            eprintln!(
                "usage: cargo run -p xtask -- gen | check-breaking [--base <ref>] | licences <file> | studio [--check] | tasks [list [--all] [<folder>] | check | next <PREFIX>]"
            );
            ExitCode::from(2)
        }
    }
}

fn report(verdict: breaking::Verdict) -> ExitCode {
    for line in &verdict.lines {
        if verdict.code == 0 {
            println!("{line}");
        } else {
            eprintln!("{line}");
        }
    }
    ExitCode::from(verdict.code)
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn gen_all(root: &Path) {
    // The engine wire, the scene file and the pregen file: one hash covers all three, in that
    // order, so `hello.schema_sha256` changes when any of them does.
    let mut digest = Sha256::new();
    for (file, title, mut schema) in [
        ("nat20-api", "Nat20Api", schemars::schema_for!(Nat20Api)),
        ("nat20-scene", "SceneFile", schemars::schema_for!(SceneFile)),
        (
            "nat20-pregen",
            "PregenFile",
            schemars::schema_for!(PregenFile),
        ),
    ] {
        schema.insert("title".into(), title.into());
        schema.insert(
            "x-nat20-protocol".into(),
            json!({ "name": PROTOCOL_NAME, "major": PROTOCOL_MAJOR, "version": CONTRACT_VERSION }),
        );
        let text = pretty(&schema);
        digest.update(&text);
        write(root, &format!("generated/{file}.schema.json"), &text);
    }
    let sha: String = digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    write(
        root,
        "generated/nat20-api.schema.sha256",
        &format!("{sha}\n"),
    );

    let mut bundle = schemars::schema_for!(Nat20Seat);
    bundle.insert("title".into(), "Nat20Seat".into());
    bundle.insert(
        "x-nat20-wires".into(),
        json!({ "seat": WIRE_VERSION, "relay": RELAY_VERSION, "agent": AGENT_VERSION }),
    );
    write(root, "generated/nat20-seat.schema.json", &pretty(&bundle));
    let mut wires = json!({
        "seat": { "version": WIRE_VERSION, "hash": hash(WIRE_VERSION, schemars::schema_for!(SeatWire)) },
        "relay": { "version": RELAY_VERSION, "hash": hash(RELAY_VERSION, schemars::schema_for!(RelayWire)) },
        "agent": { "version": AGENT_VERSION, "hash": hash(AGENT_VERSION, schemars::schema_for!(AgentWire)) },
    });
    let each = ["seat", "relay", "agent"].map(|wire| wires[wire]["hash"].as_str().expect("hash"));
    let cloud: String = Sha256::digest(each.concat())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    wires["cloud"] = json!(cloud);
    write(root, "generated/nat20-seat.wires.json", &pretty(&wires));
    let header = [
        "GENERATED by `cargo run -p xtask -- gen` from crates/nat20-seat-contract.",
        "Never edit by hand (CLAUDE.md Rule 1). The relay wire's messages stay the app's own; its version and hash are here.",
    ];
    let hash = |wire: &str| wires[wire]["hash"].as_str().expect("hash").to_owned();
    let constants = [
        "/// A `hello` with another version or hash is refused.".to_owned(),
        format!("public static let version = {WIRE_VERSION}"),
        format!("public static let hash = {:?}", hash("seat")),
        "/// The relay wire's, for the app's own relay messages.".to_owned(),
        format!("public static let relayVersion = {RELAY_VERSION}"),
        format!("public static let relayHash = {:?}", hash("relay")),
    ];
    let bundle = bundle.to_value();
    let swift = swift::emit(&bundle, &header, &constants).unwrap_or_else(|e| panic!("Swift: {e}"));
    write(root, "generated/Wire.generated.swift", &swift);
    let admin_header = [
        "GENERATED by `cargo run -p xtask -- gen` from crates/nat20-seat-contract.",
        "Never edit by hand (CLAUDE.md Rule 1). The `/admin` wire, for the Mac's table launcher (CON-106).",
    ];
    let admin = swift::Target {
        roots: &swift::ADMIN_ROOTS,
        name: "Admin",
        doc: "The table server's `/admin` wire (nat20-seat-contract), as the Mac's table launcher speaks it.",
    };
    let swift = swift::emit_target(&bundle, &admin, &admin_header, &[])
        .unwrap_or_else(|e| panic!("Swift (admin): {e}"));
    write(root, "generated/Admin.generated.swift", &swift);
    let lobby_header = [
        "GENERATED by `cargo run -p xtask -- gen` from crates/nat20-seat-contract.",
        "Never edit by hand (CLAUDE.md Rule 1). The lobby's routes, for the app (CON-73).",
    ];
    let lobby = swift::Target {
        roots: &swift::LOBBY_ROOTS,
        name: "Lobby",
        doc: "What the app and the lobby say to each other (nat20-seat-contract).",
    };
    let constants = [
        "/// The wires these types were made beside, as one id: what `POST /open` is told."
            .to_owned(),
        format!("public static let wires = {cloud:?}"),
    ];
    let swift = swift::emit_target(&bundle, &lobby, &lobby_header, &constants)
        .unwrap_or_else(|e| panic!("Swift (lobby): {e}"));
    write(root, "generated/Lobby.generated.swift", &swift);
    restamp_goldens(root, &wires);
    std::fs::create_dir_all(root.join("generated/phone")).expect("generated/ is writable");
    for (file, text) in phone::glue(root) {
        write(root, &format!("generated/phone/{file}"), &text);
    }
}

/// The app's golden tapes and screens (`contract/seat/goldens/`) were written by the TS page,
/// which left with CON-56, so nothing records them again. The wires `gen` just wrote are stamped
/// into them instead: `wire.json`'s hashes and versions, and the seat hash and version of every
/// `hello` in the tapes and screens. Whether the tapes' events and host messages still read under
/// the new types is `nat20-seat-contract`'s tapes test; the page's and the relay's messages are in
/// no tape, so a change there is stamped unchecked, and its PR says what it does to the app.
fn restamp_goldens(root: &Path, wires: &Value) {
    let dir = root.join("contract/seat/goldens");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("contract/seat/goldens/")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    let (seat_hash, seat_version) = (&wires["seat"]["hash"], &wires["seat"]["version"]);
    for path in files {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        let stamped = if name == "wire.json" {
            let golden = json!({
                "hash": seat_hash,
                "version": seat_version,
                "relay": { "hash": wires["relay"]["hash"], "version": wires["relay"]["version"] },
            });
            // The file's own key order: hash, version, relay.
            format!(
                "{{\n  \"hash\": {},\n  \"version\": {},\n  \"relay\": {{\n    \"hash\": {},\n    \"version\": {}\n  }}\n}}\n",
                golden["hash"],
                golden["version"],
                golden["relay"]["hash"],
                golden["relay"]["version"]
            )
        } else if name.ends_with(".jsonl") {
            let mut stale = std::collections::BTreeSet::new();
            for line in text.lines() {
                if let Ok(value) = serde_json::from_str::<Value>(line) {
                    hellos(&value, &mut stale);
                }
            }
            let mut stamped = text.clone();
            for (hash, version) in stale {
                stamped = stamped
                    .replace(
                        &format!("\"hash\":\"{hash}\""),
                        &format!("\"hash\":{seat_hash}"),
                    )
                    .replace(
                        &format!("\"wire\":{version}"),
                        &format!("\"wire\":{seat_version}"),
                    );
            }
            stamped
        } else {
            continue;
        };
        if stamped != text {
            println!(
                "{}: stamped with the seat wire's new hash or version",
                path.display()
            );
            std::fs::write(&path, stamped)
                .unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
        }
    }
}

/// Every `hello` in a golden line (a tape's message, a screen's `hello`): its hash and wire version.
fn hellos(value: &Value, out: &mut std::collections::BTreeSet<(String, String)>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                let is_hello = key == "hello" || inner.get("type").is_some_and(|t| t == "hello");
                if is_hello
                    && let (Some(Value::String(hash)), Some(wire)) =
                        (inner.get("hash"), inner.get("wire"))
                {
                    out.insert((hash.clone(), wire.to_string()));
                }
                hellos(inner, out);
            }
        }
        Value::Array(items) => items.iter().for_each(|v| hellos(v, out)),
        _ => {}
    }
}

fn pretty(value: &impl serde::Serialize) -> String {
    serde_json::to_string_pretty(value).expect("serializes") + "\n"
}

fn write(root: &Path, file: &str, text: &str) {
    std::fs::write(root.join(file), text).unwrap_or_else(|e| panic!("cannot write {file}: {e}"));
}

/// A wire's hash: the sha256 of its version and its schema, with every `description` and `title`
/// keyword taken out and keys sorted, so a changed field or type changes it and a changed doc comment
/// does not. The Rust names of the types are in it too (`$defs`, `$ref`), as are the order of
/// variants and of required fields: renaming or reordering a type in the crate changes the hash.
fn hash(version: u32, schema: Schema) -> String {
    let shape = shape(&json!({ "version": version, "schema": schema.to_value() }));
    let digest = Sha256::digest(serde_json::to_string(&shape).expect("serializes"));
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// A schema with its `description` and `title` keywords dropped and object keys sorted. Under
/// `properties` and `$defs` the keys are names, which stay, even a field named `title`.
fn shape(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<_> = map
                .keys()
                .filter(|k| *k != "description" && *k != "title")
                .collect();
            keys.sort();
            Value::Object(
                keys.into_iter()
                    .map(|k| {
                        let v = &map[k];
                        let v = match v {
                            Value::Object(named) if k == "properties" || k == "$defs" => {
                                let mut names: Vec<_> = named.keys().collect();
                                names.sort();
                                Value::Object(
                                    names
                                        .into_iter()
                                        .map(|n| (n.clone(), shape(&named[n])))
                                        .collect(),
                                )
                            }
                            _ => shape(v),
                        };
                        (k.clone(), v)
                    })
                    .collect(),
            )
        }
        Value::Array(items) => Value::Array(items.iter().map(shape).collect()),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_doc_comment_does_not_change_the_hash_and_a_field_does() {
        let base = json!({"type": "object", "properties": {"a": {"type": "string", "description": "one"}}});
        let reworded = json!({"type": "object", "properties": {"a": {"type": "string", "description": "two"}}});
        let changed = json!({"type": "object", "properties": {"b": {"type": "string"}}});
        let h = |v: Value| hash(1, Schema::try_from(v).unwrap());
        assert_eq!(h(base.clone()), h(reworded));
        assert_ne!(h(base.clone()), h(changed));
        assert_ne!(
            hash(1, Schema::try_from(base.clone()).unwrap()),
            hash(2, Schema::try_from(base).unwrap())
        );
    }

    #[test]
    fn a_field_named_title_is_in_the_hash() {
        let text = json!({"type": "object", "properties": {"title": {"type": "string"}}});
        let number = json!({"type": "object", "properties": {"title": {"type": "integer"}}});
        let h = |v: Value| hash(1, Schema::try_from(v).unwrap());
        assert_ne!(h(text), h(number));
    }
}
