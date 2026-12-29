//! What a player's view must never carry (`contract/protocol.md` §5), as a scan over any JSON a
//! player was given. The `visibility` CI job runs it over every response a fixture step gives a
//! player viewer; the game's leak scan (`nat20-duel`, M6 step 6) runs it over everything a player
//! agent and the human's seat were given. One list, so the two can't drift apart.
//!
//! A leak is: another creature's HP, max HP, temp HP or AC, or what its features have shown it
//! (`revealed`); a creature's type, immunities, resistances or vulnerabilities anywhere else; any roll target (`against`, `dc`,
//! `dc_source`) or roll modifiers; scenario data (`flags`, `checks`, `encounters`,
//! `surrender_available`, `surrendering`, `spawns`, `known_ids`) or the reasons behind Advantage
//! (`advantage_sources`); a DM-only or another owner's event, or a scenario event kind
//! (`check_resolved`, `flag_set`, `hazard_triggered`, `spawned`) whatever its visibility; a
//! `recharge` roll in any view; another
//! creature's `hit_points` event; a margin note's trigger (`when`, `show`, `over`, `shows`) or
//! `check`; whose spell a mark is (`by` or `effect` on an entry of `marks` or on a `mark_…` event);
//! an AC or DC number in free text. A place picture's `shows` is its caption, which the
//! seat is given with the picture, and is no leak.

use serde_json::Value;

/// Keys no player view carries, whoever they describe.
pub const HIDDEN_KEYS: &[&str] = &[
    "against",
    "dc",
    "dc_source",
    "flags",
    "checks",
    "encounters",
    "surrender_available",
    "surrendering",
    "spawns",
    "known_ids",
    "advantage_sources",
    // An illusion the DM has not placed yet, with whose it is (protocol §4.24).
    "unplaced_illusions",
    // What a creature carries before it is looted (AGT-78): scene and placement data only.
    "carries",
    // The living world (API-41): a road's deck zone, an NPC owner's route, and whether a place
    // is discovered are DM data; a player's world holds discovered places only.
    "zone",
    "route",
    "discovered",
    // The customs a card choice keeps or breaks (API-55): the DM narrates who reacts.
    "keeps",
    "breaks",
    // The deeds a card reads and the forewarned choice the scout opened (AGT-91): DM data.
    "reads",
    "forewarned",
    // Who is on a card and who it names (API-58), and who saw whom and which deed (API-59,
    // decision 0077): a player reads a person's lines, never the deed, its `by`, day or
    // contract. A deed's `saw` sits under `deeds`; `saw` alone is the scout's look (API-54).
    // `by` alone is no leak: a deed's `by` always sits beside its `deed`, a sighting's under
    // `seen`, and who laid a condition (`condition_added.by`, `condition_sources`, CON-71) is
    // public.
    "cast",
    "tells",
    "seen",
    "heard_by",
    "deeds",
    "deed",
    // A margin note's trigger and what checks it (decision 0104): a player reads the lines.
    "when",
    "check",
    "show",
    "over",
    "shows",
];

/// Keys a player view carries only for the viewer's own creature.
pub const OWNER_KEYS: &[&str] = &["hp", "hp_max", "temp_hp", "ac", "revealed"];

/// What a stat block says a creature is and is hurt by (CON-113, rule T3 of the new trades'
/// design): a player reads it only in `revealed`, on the sheet of the hero who learned it.
pub const NATURE_KEYS: &[&str] = &[
    "creature_type",
    "immunities",
    "condition_immunities",
    "resistances",
    "vulnerabilities",
];

/// Event kinds that are scenario bookkeeping, never shown to a player whatever their visibility.
pub const SCENARIO_EVENT_KINDS: &[&str] = &[
    "check_resolved",
    "flag_set",
    "hazard_triggered",
    "spawned",
    "creature_placed",
];

/// Every leak of hidden data in `value` as seen by the player of creature `viewer`; empty when
/// clean. Each entry names the JSON path and what leaked.
pub fn json_leaks(viewer: &str, value: &Value) -> Vec<String> {
    let mut found = Vec::new();
    scan(viewer, value, "$", &mut found);
    found
}

/// True when `text` carries a number right after "AC" or "DC", as in "vs AC 15" or "DC 12".
pub fn names_a_target_number(text: &str) -> bool {
    ["AC ", "DC "].iter().any(|word| {
        text.match_indices(word).any(|(at, _)| {
            let before = text[..at].chars().next_back();
            let after = text[at + word.len()..].chars().next();
            !before.is_some_and(char::is_alphanumeric) && after.is_some_and(|c| c.is_ascii_digit())
        })
    })
}

/// True for the `shows` of a place picture (the seat's `place.picture`): what the picture shows,
/// given to the seat with it. Only a margin note's `shows` is hidden.
fn is_picture_caption(path: &str, key: &str) -> bool {
    key == "shows" && path.ends_with(".picture")
}

/// Whose illusion a mark is (protocol §4.24, rule K8): never on a mark a player is shown, nor on
/// an event about one.
fn whose_mark(path: &str, map: &serde_json::Map<String, Value>) -> Vec<String> {
    let shown = path
        .rsplit_once('[')
        .is_some_and(|(list, _)| list.ends_with(".marks"));
    let told = map
        .get("kind")
        .and_then(Value::as_str)
        .is_some_and(|kind| kind.starts_with("mark_"));
    if !shown && !told {
        return Vec::new();
    }
    ["by", "effect"]
        .iter()
        .filter(|key| map.contains_key(**key))
        .map(|key| format!("{path}.{key} of a mark"))
        .collect()
}

fn scan(viewer: &str, node: &Value, path: &str, found: &mut Vec<String>) {
    match node {
        Value::Object(map) => {
            let handle = map.get("handle").and_then(Value::as_str);
            if let Some(handle) = handle.filter(|handle| *handle != viewer) {
                for hidden in OWNER_KEYS {
                    if map.contains_key(*hidden) {
                        found.push(format!("{path}.{hidden} of {handle}"));
                    }
                }
            }
            for hidden in HIDDEN_KEYS {
                if map.contains_key(*hidden) && !is_picture_caption(path, hidden) {
                    found.push(format!("{path}.{hidden}"));
                }
            }
            found.extend(whose_mark(path, map));
            for hidden in NATURE_KEYS {
                if map.contains_key(*hidden) && !path.contains(".revealed[") {
                    found.push(format!("{path}.{hidden}"));
                }
            }
            if let Some(view) = map.get("view").and_then(Value::as_str) {
                if view != "player" {
                    found.push(format!("{path}.view is {view:?}"));
                }
                // Whether a monster's Recharge action is back is stat-block data (CON-71), and the
                // charges an item regains are on its owner's sheet (API-94).
                if let Some(kind @ ("recharge" | "item_recharge")) =
                    map.get("kind").and_then(Value::as_str)
                {
                    found.push(format!("{path} is a {kind} roll"));
                }
                if map.contains_key("modifiers") {
                    found.push(format!("{path}.modifiers"));
                }
            }
            if let Some(visibility) = map.get("visibility") {
                let scope = visibility.get("scope").and_then(Value::as_str);
                let owner = visibility.get("handle").and_then(Value::as_str);
                // Whoever laid an effect hears of it, and of nothing else of another's (CON-112).
                let laid = visibility.get("also").and_then(Value::as_str) == Some(viewer)
                    && matches!(
                        map.get("kind").and_then(Value::as_str),
                        Some("effect_started" | "effect_ended")
                    );
                if scope == Some("dm") || (scope == Some("owner") && owner != Some(viewer) && !laid)
                {
                    found.push(format!("{path} has visibility {visibility}"));
                }
            }
            let kind = map.get("kind").and_then(Value::as_str);
            if let Some(kind) = kind.filter(|kind| SCENARIO_EVENT_KINDS.contains(kind)) {
                found.push(format!("{path} is a {kind} event"));
            }
            if kind == Some("hit_points")
                && map.get("target").and_then(Value::as_str) != Some(viewer)
            {
                found.push(format!("{path} is another creature's hit_points event"));
            }
            for (key, value) in map {
                scan(viewer, value, &format!("{path}.{key}"), found);
            }
        }
        Value::Array(items) => {
            for (index, value) in items.iter().enumerate() {
                scan(viewer, value, &format!("{path}[{index}]"), found);
            }
        }
        Value::String(text) if names_a_target_number(text) => {
            found.push(format!("{path} names a target number: {text:?}"));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn target_numbers_in_text_are_recognised() {
        assert!(names_a_target_number("Bren hits: 18 vs AC 15."));
        assert!(names_a_target_number("DC 12 Wisdom (Perception)"));
        assert!(!names_a_target_number("Bren hits the goblin for 7 damage."));
        assert!(!names_a_target_number("ABC 12"));
    }

    #[test]
    fn a_place_pictures_caption_passes_and_a_margin_notes_shows_leaks() {
        let place =
            json!({"place": {"picture": {"art": "places/wend/mill.png", "shows": "The mill"}}});
        assert!(json_leaks("bren", &place).is_empty());
        let note = json!({"notes": [{"lines": ["Wolves"], "shows": true}]});
        assert_eq!(json_leaks("bren", &note), ["$.notes[0].shows"]);
    }

    /// Whoever laid an effect may hear of it; `also` opens no other event (CON-112).
    #[test]
    fn an_effects_layer_hears_of_it_and_of_nothing_else() {
        let event = |kind: &str| json!({"kind": kind, "target": "goblin", "visibility": {"scope": "owner", "handle": "goblin", "also": "bren"}});
        assert!(json_leaks("bren", &event("effect_started")).is_empty());
        assert!(json_leaks("bren", &event("effect_ended")).is_empty());
        assert_eq!(json_leaks("maren", &event("effect_ended")).len(), 1);
        assert_eq!(json_leaks("bren", &event("attuned")).len(), 1);
    }

    #[test]
    fn own_numbers_pass_and_other_creatures_numbers_leak() {
        let own = json!({"handle": "bren", "hp": 12, "ac": 19});
        assert!(json_leaks("bren", &own).is_empty());
        let other = json!({"others": [{"handle": "goblin_1", "hp": 7}]});
        assert_eq!(json_leaks("bren", &other), ["$.others[0].hp of goblin_1"]);
    }

    /// A foe's illusion reads as what it pretends to be (protocol §4.24).
    #[test]
    fn whose_illusion_a_mark_is_leaks() {
        let marks = |mark: Value| json!({"state": {"marks": [mark]}});
        let seen = json!({"handle": "squeal", "name": "a squeal", "noticed": []});
        assert!(json_leaks("bren", &marks(seen)).is_empty());
        let full = json!({"handle": "squeal", "by": "kit", "effect": "spell/minor_illusion"});
        assert_eq!(
            json_leaks("bren", &marks(full)),
            [
                "$.state.marks[0].by of a mark",
                "$.state.marks[0].effect of a mark"
            ]
        );
        let told = json!({"kind": "mark_laid", "mark": "squeal", "by": "kit"});
        assert_eq!(json_leaks("bren", &told), ["$.by of a mark"]);
    }

    /// What a hunter learned of a quarry stands on the hunter's own sheet and nowhere else.
    #[test]
    fn what_was_revealed_is_its_knowers_own() {
        let sheet = json!({"handle": "reed", "revealed": [{"about": "skeleton", "immunities": ["poison"]}]});
        assert!(json_leaks("reed", &sheet).is_empty());
        assert_eq!(json_leaks("bren", &sheet), ["$.revealed of reed"]);
        let seen = json!({"others": [{"handle": "skeleton", "vulnerabilities": ["bludgeoning"]}]});
        assert_eq!(json_leaks("reed", &seen), ["$.others[0].vulnerabilities"]);
    }
}
