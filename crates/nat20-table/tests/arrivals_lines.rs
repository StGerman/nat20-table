//! The arrivals book's written lines (AGT-182, own-hero design §4.1 to §4.8, exit row 4's data
//! half): every text in both languages, a Russian one in both genders where it differs, and every
//! "but" with its written objection.

use std::path::Path;

use serde_json::Value;

fn book() -> Value {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../arrivals/lines.json");
    serde_json::from_str(&std::fs::read_to_string(file).expect("lines.json")).expect("JSON")
}

/// A text is a string, or one form per pronoun: English he, she and they; Russian he and she.
fn text_ok(value: &Value, language: &str) -> bool {
    match value {
        Value::String(s) => !s.trim().is_empty(),
        Value::Object(forms) => {
            let wanted: &[&str] = if language == "en" {
                &["he", "she", "they"]
            } else {
                &["he", "she"]
            };
            wanted.iter().all(|k| {
                forms
                    .get(*k)
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.trim().is_empty())
            }) && forms
                .keys()
                .all(|k| ["he", "she", "they"].contains(&k.as_str()))
        }
        _ => false,
    }
}

/// Walks every `{en, ru}` pair; one marked `en_only` (the English "they") has no Russian.
fn check(value: &Value, at: &str, en_only: bool, faults: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            let en_only = en_only || map.get("en_only") == Some(&Value::Bool(true));
            if map.contains_key("en") || map.contains_key("ru") {
                if !map.get("en").is_some_and(|v| text_ok(v, "en")) {
                    faults.push(format!("{at}: en"));
                }
                if !en_only && !map.get("ru").is_some_and(|v| text_ok(v, "ru")) {
                    faults.push(format!("{at}: ru"));
                }
                return;
            }
            for (k, v) in map {
                check(v, &format!("{at}.{k}"), en_only, faults);
            }
        }
        Value::Array(list) => {
            for (i, v) in list.iter().enumerate() {
                check(v, &format!("{at}[{i}]"), en_only, faults);
            }
        }
        _ => {}
    }
}

#[test]
fn every_line_is_in_both_languages_and_both_genders() {
    let mut faults = Vec::new();
    check(&book(), "", false, &mut faults);
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn the_book_has_every_species_trade_origin_and_the_thirteen() {
    let b = book();
    let ids = |key: &str| -> Vec<String> {
        b[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                e["id"]
                    .as_str()
                    .map_or_else(|| e["n"].to_string(), str::to_string)
            })
            .collect()
    };
    assert_eq!(ids("species").len(), 13);
    assert_eq!(ids("trades"), ["fighter", "cleric", "wizard", "barbarian"]);
    assert_eq!(ids("origins").len(), 12);
    let thirteen = b["answers"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["thirteen"] == Value::Bool(true))
        .count();
    // The thirteen of §4.4 less the name, which is field 1's own line.
    assert_eq!(thirteen, 12);
    assert!(b["fields"][0]["line"]["objection"].is_object());
    let fields: Vec<&str> = b["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        fields,
        [
            "name",
            "pronoun",
            "species",
            "trade",
            "origin",
            "one_thing",
            "description"
        ]
    );
}

/// After every "but" the screen offers one written objection; a neutral answer has none (§4.3).
#[test]
fn every_but_has_its_objection() {
    let b = book();
    for key in ["species", "trades", "origins", "answers"] {
        for entry in b[key].as_array().unwrap() {
            let neutral = entry["kind"] == "neutral";
            assert_eq!(
                entry.get("objection").is_some(),
                !neutral,
                "{key} {}: a {} answer",
                entry["id"],
                entry["kind"]
            );
        }
    }
}
