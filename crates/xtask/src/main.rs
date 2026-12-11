//! The repository's own tasks in Rust (design `docs/design/rust-table-design.md` §2, `xtask`).
//! Until the cutover, `npm run gen` calls it after the engine contract's steps.
//!
//! `cargo run -p xtask -- gen` writes, from `nat20-seat-contract`:
//! - `generated/nat20-seat.schema.json`: every message of the seat, relay and `/admin` wires;
//! - `generated/nat20-seat.wires.json`: each wire's version and hash, which `hello` carries and
//!   the app is built against (CON-48).

use std::path::{Path, PathBuf};

use nat20_seat_contract::{
    DeviceMessage, HostMessage, Nat20Seat, PageMessage, RELAY_VERSION, TableMessage, WIRE_VERSION,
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

fn main() {
    let task: Vec<String> = std::env::args().skip(1).collect();
    match task
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["gen"] => gen_all(&root()),
        _ => {
            eprintln!("usage: cargo run -p xtask -- gen");
            std::process::exit(2);
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn gen_all(root: &Path) {
    let mut bundle = schemars::schema_for!(Nat20Seat);
    bundle.insert("title".into(), "Nat20Seat".into());
    bundle.insert(
        "x-nat20-wires".into(),
        json!({ "seat": WIRE_VERSION, "relay": RELAY_VERSION }),
    );
    write(root, "generated/nat20-seat.schema.json", &pretty(&bundle));
    let wires = json!({
        "seat": { "version": WIRE_VERSION, "hash": hash(WIRE_VERSION, schemars::schema_for!(SeatWire)) },
        "relay": { "version": RELAY_VERSION, "hash": hash(RELAY_VERSION, schemars::schema_for!(RelayWire)) },
    });
    write(root, "generated/nat20-seat.wires.json", &pretty(&wires));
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
