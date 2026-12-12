//! `cargo run -p xtask -- check-breaking [--base <ref>]` (Rule 2; was `tools/codegen/check-breaking.mjs`):
//! fails when the generated schemas break their readers relative to a base revision, unless the
//! protocol major was bumped. Three schemas: the wire (`nat20-api.schema.json`, whose request side
//! is everything reachable from `Request`), the scene file (`nat20-scene.schema.json`) and the
//! pregen file (`nat20-pregen.schema.json`), both all input: the files are written against them.
//!
//! Breaking: a type, property, enum value or union variant removed; a type changed; an input-side
//! property newly required, or added as required to an object that already existed. Additions
//! pass. While the base contract version is a pre-release (`1.0.0-dev.N`), nothing is published
//! yet and breaking changes are reported but allowed; each still needs its CHANGELOG.md line.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use serde_json::{Map, Value};

/// Each schema: its file, its root type's name, and the type whose reachable types are input-side
/// (`None`: the whole schema).
const SCHEMAS: [(&str, &str, Option<&str>); 3] = [
    (
        "generated/nat20-api.schema.json",
        "Nat20Api",
        Some("Request"),
    ),
    ("generated/nat20-scene.schema.json", "SceneFile", None),
    ("generated/nat20-pregen.schema.json", "PregenFile", None),
];

/// What one schema node says at a path.
#[derive(Debug, Default)]
struct Fact {
    kind: String,
    values: Vec<Value>,
    required: bool,
}

/// What the check found: the exit code and the lines it printed.
#[derive(Debug, PartialEq, Eq)]
pub struct Verdict {
    pub code: u8,
    pub lines: Vec<String>,
}

/// Runs the check against `base`, reading the base side with `git show` from `root`.
pub fn run(root: &Path, base: &str) -> Verdict {
    let mut pairs = Vec::new();
    for (file, root_name, input) in SCHEMAS {
        let shown = Command::new("git")
            .args(["show", &format!("{base}:{file}")])
            .current_dir(root)
            .stderr(std::process::Stdio::null())
            .output();
        let base_text = match shown {
            Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).into_owned(),
            _ => {
                pairs.push(Err(format!(
                    "check-breaking: {base} has no {file}; nothing to compare."
                )));
                continue;
            }
        };
        let head_text = std::fs::read_to_string(root.join(file))
            .unwrap_or_else(|e| panic!("cannot read {file}: {e}"));
        let parse = |text: &str, side: &str| -> Value {
            serde_json::from_str(text).unwrap_or_else(|e| panic!("{side} {file} is not JSON: {e}"))
        };
        pairs.push(Ok((
            file,
            root_name,
            input,
            parse(&base_text, base),
            parse(&head_text, "the head's"),
        )));
    }
    compare(base, pairs)
}

type Pair<'a> = Result<(&'a str, &'a str, Option<&'a str>, Value, Value), String>;

/// The check over each schema's base and head, or the line saying the base has none.
fn compare(base_ref: &str, pairs: Vec<Pair<'_>>) -> Verdict {
    let mut lines = Vec::new();
    let mut problems = Vec::new();
    let mut first_base: Option<Value> = None;
    for pair in pairs {
        let (file, root_name, input, base, head) = match pair {
            Ok(pair) => pair,
            Err(line) => {
                lines.push(line);
                continue;
            }
        };
        if major(&head) > major(&base) {
            lines.push(format!(
                "check-breaking: protocol major {} -> {}; breaking changes allowed.",
                major(&base),
                major(&head)
            ));
            return Verdict { code: 0, lines };
        }
        let base_types = types(&base, root_name);
        let head_types = types(&head, root_name);
        let input_side: BTreeSet<String> = match input {
            Some(start) => reachable(&head, start),
            None => head_types.keys().cloned().collect(),
        };
        for (name, base_def) in &base_types {
            let Some(head_def) = head_types.get(name) else {
                problems.push(format!("{file} {name}: type removed"));
                continue;
            };
            let before = facts(base_def);
            let after = facts(head_def);
            for (path, was) in &before {
                let Some(now) = after.get(path) else {
                    problems.push(format!("{file} {name}{path}: removed"));
                    continue;
                };
                if was.kind != now.kind {
                    problems.push(format!(
                        "{file} {name}{path}: type changed {} -> {}",
                        was.kind, now.kind
                    ));
                }
                for value in &was.values {
                    if !now.values.contains(value) {
                        problems.push(format!("{file} {name}{path}: enum value {value} removed"));
                    }
                }
                if input_side.contains(name) && !was.required && now.required {
                    problems.push(format!(
                        "{file} {name}{path}: newly required in an input type"
                    ));
                }
            }
            if !input_side.contains(name) {
                continue;
            }
            for (path, now) in &after {
                let parent = match path.rfind('/') {
                    Some(0) | None => "/",
                    Some(at) => &path[..at],
                };
                if now.required && !before.contains_key(path) && before.contains_key(parent) {
                    problems.push(format!(
                        "{file} {name}{path}: new required field in an input type"
                    ));
                }
            }
        }
        first_base.get_or_insert(base);
    }
    let Some(base) = first_base else {
        return Verdict { code: 0, lines };
    };
    let version = base["x-nat20-protocol"]["version"].as_str().unwrap_or("");
    if !problems.is_empty() && version.contains('-') {
        lines.push(format!(
            "check-breaking: base is pre-release {version}; {} breaking change(s) allowed, each needs a CHANGELOG.md line:",
            problems.len()
        ));
        lines.extend(problems.iter().map(|p| format!("  - {p}")));
        return Verdict { code: 0, lines };
    }
    if !problems.is_empty() {
        lines.push(format!(
            "check-breaking: {} breaking change(s) vs {base_ref} without a major bump:",
            problems.len()
        ));
        lines.extend(problems.iter().map(|p| format!("  - {p}")));
        return Verdict { code: 1, lines };
    }
    lines.push(format!(
        "check-breaking: no breaking changes vs {base_ref}."
    ));
    Verdict { code: 0, lines }
}

fn major(schema: &Value) -> u64 {
    schema["x-nat20-protocol"]["major"].as_u64().unwrap_or(0)
}

fn defs(schema: &Value) -> Option<&Map<String, Value>> {
    schema.get("$defs").and_then(Value::as_object)
}

/// Names of every `$def` reachable from `start`: the input-side types, where a new required field
/// breaks senders.
fn reachable(schema: &Value, start: &str) -> BTreeSet<String> {
    fn visit(schema: &Value, node: &Value, seen: &mut BTreeSet<String>) {
        match node {
            Value::Array(items) => items.iter().for_each(|i| visit(schema, i, seen)),
            Value::Object(map) => {
                if let Some(Value::String(target)) = map.get("$ref") {
                    let name = target.replace("#/$defs/", "");
                    if seen.insert(name.clone())
                        && let Some(def) = defs(schema).and_then(|d| d.get(&name))
                    {
                        visit(schema, def, seen);
                    }
                }
                map.values().for_each(|v| visit(schema, v, seen));
            }
            _ => {}
        }
    }
    let mut seen = BTreeSet::new();
    if let Some(def) = defs(schema).and_then(|d| d.get(start)) {
        visit(schema, def, &mut seen);
    }
    seen.insert(start.to_owned());
    seen
}

/// A `oneOf`/`anyOf` entry's key: its constant, or its tag property's constant, else its target
/// or its position.
fn variant_key(entry: &Value, index: usize) -> String {
    let text = |v: &Value| match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    if let Some(value) = entry.get("const") {
        return format!("={}", text(value));
    }
    if let Some(props) = entry.get("properties").and_then(Value::as_object) {
        for (prop, sub) in props {
            if let Some(value) = sub.get("const") {
                return format!("{prop}={}", text(value));
            }
        }
    }
    if let Some(Value::String(target)) = entry.get("$ref") {
        return target.replace("#/$defs/", "");
    }
    format!("#{index}")
}

/// One `$def` flattened into facts by path.
fn facts(def: &Value) -> BTreeMap<String, Fact> {
    fn walk(def: &Value, path: &str, out: &mut BTreeMap<String, Fact>) {
        let Some(map) = def.as_object() else {
            return;
        };
        let kind = map
            .get("type")
            .or_else(|| map.get("$ref"))
            .cloned()
            .unwrap_or(Value::Null);
        let values = map
            .get("enum")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let here = if path.is_empty() { "/" } else { path };
        out.insert(
            here.to_owned(),
            Fact {
                kind: kind.to_string(),
                values,
                required: false,
            },
        );
        let required: BTreeSet<&str> = map
            .get("required")
            .and_then(Value::as_array)
            .map(|r| r.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        if let Some(props) = map.get("properties").and_then(Value::as_object) {
            for (prop, sub) in props {
                let at = format!("{path}/{prop}");
                walk(sub, &at, out);
                out.entry(at).or_default().required = required.contains(prop.as_str());
            }
        }
        for key in ["oneOf", "anyOf"] {
            if let Some(entries) = map.get(key).and_then(Value::as_array) {
                for (i, entry) in entries.iter().enumerate() {
                    walk(entry, &format!("{path}|{}", variant_key(entry, i)), out);
                }
            }
        }
        if let Some(items) = map.get("items") {
            walk(items, &format!("{path}[]"), out);
        }
    }
    let mut out = BTreeMap::new();
    walk(def, "", &mut out);
    out
}

/// Every named type in a schema, with the root object itself under its own name.
fn types(schema: &Value, root_name: &str) -> BTreeMap<String, Value> {
    let mut all: BTreeMap<String, Value> = defs(schema)
        .map(|d| d.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
        .unwrap_or_default();
    let mut root = schema.as_object().cloned().unwrap_or_default();
    for key in ["$defs", "$schema", "title", "x-nat20-protocol"] {
        root.remove(key);
    }
    all.insert(root_name.to_owned(), Value::Object(root));
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn schema(version: &str, major: u64, request: Value) -> Value {
        json!({
            "title": "Nat20Api",
            "x-nat20-protocol": { "major": major, "version": version },
            "$defs": {
                "Request": request,
                "Reply": { "type": "object", "properties": { "ok": { "type": "boolean" } } },
            },
        })
    }

    fn verdict(base: Value, head: Value) -> Verdict {
        compare(
            "origin/main",
            vec![Ok(("api.json", "Nat20Api", Some("Request"), base, head))],
        )
    }

    fn request(props: Value, required: &[&str]) -> Value {
        json!({ "type": "object", "properties": props, "required": required })
    }

    #[test]
    fn an_added_optional_field_passes() {
        let base = schema(
            "1.0.0",
            1,
            request(json!({ "a": { "type": "string" } }), &["a"]),
        );
        let head = schema(
            "1.0.0",
            1,
            request(
                json!({ "a": { "type": "string" }, "b": { "type": "string" } }),
                &["a"],
            ),
        );
        let v = verdict(base, head);
        assert_eq!(v.code, 0, "{:?}", v.lines);
        assert_eq!(
            v.lines,
            ["check-breaking: no breaking changes vs origin/main."]
        );
    }

    #[test]
    fn a_removed_field_a_changed_type_a_lost_enum_value_and_a_new_required_input_field_fail() {
        let base = schema(
            "1.0.0",
            1,
            request(
                json!({ "a": { "type": "string" }, "b": { "type": "string" }, "c": { "enum": ["x", "y"] } }),
                &[],
            ),
        );
        let head = schema(
            "1.0.0",
            1,
            request(
                json!({ "b": { "type": "integer" }, "c": { "enum": ["x"] }, "d": { "type": "string" } }),
                &["d"],
            ),
        );
        let v = verdict(base, head);
        assert_eq!(v.code, 1);
        let all = v.lines.join("\n");
        for wanted in [
            "Request/a: removed",
            "Request/b: type changed \"string\" -> \"integer\"",
            "Request/c: enum value \"y\" removed",
            "Request/d: new required field in an input type",
        ] {
            assert!(all.contains(wanted), "{wanted} missing from:\n{all}");
        }
    }

    #[test]
    fn a_new_required_field_outside_the_input_side_passes() {
        let mut base = schema("1.0.0", 1, request(json!({}), &[]));
        let mut head = base.clone();
        base["$defs"]["Reply"] =
            json!({ "type": "object", "properties": { "ok": { "type": "boolean" } } });
        head["$defs"]["Reply"] = json!({ "type": "object", "properties": { "ok": { "type": "boolean" }, "n": { "type": "integer" } }, "required": ["n"] });
        assert_eq!(verdict(base, head).code, 0);
    }

    #[test]
    fn a_pre_release_base_or_a_major_bump_allows_a_break() {
        let base = schema(
            "1.0.0-dev.3",
            1,
            request(json!({ "a": { "type": "string" } }), &[]),
        );
        let head = schema("1.0.0-dev.4", 1, request(json!({}), &[]));
        let v = verdict(base.clone(), head);
        assert_eq!(v.code, 0);
        assert!(v.lines[0].contains("pre-release 1.0.0-dev.3; 1 breaking change(s) allowed"));
        let bumped = schema("2.0.0", 2, request(json!({}), &[]));
        let mut released = base;
        released["x-nat20-protocol"]["version"] = json!("1.0.0");
        let v = verdict(released, bumped);
        assert_eq!(
            (v.code, v.lines[0].as_str()),
            (
                0,
                "check-breaking: protocol major 1 -> 2; breaking changes allowed."
            )
        );
    }

    #[test]
    fn a_removed_variant_is_found_by_its_tag() {
        let tagged = |kinds: &[&str]| json!({ "oneOf": kinds.iter().map(|k| json!({ "type": "object", "properties": { "kind": { "const": k } } })).collect::<Vec<_>>() });
        let base = schema("1.0.0", 1, tagged(&["a", "b"]));
        let head = schema("1.0.0", 1, tagged(&["b", "a"]));
        assert_eq!(
            verdict(base.clone(), head).code,
            0,
            "reordered variants pass"
        );
        let v = verdict(base, schema("1.0.0", 1, tagged(&["a"])));
        assert_eq!(v.code, 1);
        assert!(v.lines.join("\n").contains("Request|kind=b: removed"));
    }
}
