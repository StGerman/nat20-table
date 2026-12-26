//! `things/lines.json` against the pinned core's registry (things design §10, rule T4): the
//! table reads the file, and only this crate may list what core has. No code here, only the test.

use std::collections::BTreeSet;

use serde_json::Value;

use nat20_core::components::items::{
    equipment::slots::SlotProvider,
    inventory::{ItemContainer, ItemInstance},
};
use nat20_core::registry::registry::{ActionsRegistry, ItemsRegistry};

use super::super::use_registry_overlay;
use super::ground::stat_block_only;

/// The file's kinds.
const KINDS: [&str; 15] = [
    "weapon",
    "armour",
    "shield",
    "potion",
    "light",
    "tool",
    "instrument",
    "game",
    "ammunition",
    "focus",
    "worn",
    "wand",
    "scroll",
    "flask",
    "plain",
];

fn file() -> Value {
    serde_json::from_str(include_str!("../../../../../things/lines.json"))
        .expect("things/lines.json is JSON")
}

/// The text at `path`, or none when it is absent or empty.
fn text<'a>(v: &'a Value, path: &str) -> Option<&'a str> {
    v.pointer(path)
        .and_then(Value::as_str)
        .filter(|t| !t.trim().is_empty())
}

/// What is wrong with an entry or a family: a name missing, or a line in one language only.
fn half_written(id: &str, entry: &Value) -> Vec<String> {
    let mut wrong = Vec::new();
    for name in ["/ru/name", "/en/name"] {
        if text(entry, name).is_none() {
            wrong.push(format!("{id}: no {name}"));
        }
    }
    if text(entry, "/ru/line").is_some() != text(entry, "/en/line").is_some() {
        wrong.push(format!("{id}: a line in one language only"));
    }
    wrong
}

/// What the item does by itself: whether it has a use of its own, and whether it does anything
/// at all (a use, an effect, charges, attunement).
fn does(item: &ItemInstance) -> (bool, bool) {
    let base = item.item();
    let used = match item {
        ItemInstance::Consumable(_) => true,
        ItemInstance::Equipment(equipment) => !equipment.actions.is_empty(),
        _ => false,
    } || !base.spells.is_empty();
    let anything =
        used || !item.effects().is_empty() || base.charges.is_some() || base.attunement.is_some();
    (used, anything)
}

/// The charges the item's cheapest use takes, or none for a thing that spends none.
fn takes(item: &ItemInstance) -> Option<u32> {
    let acts = match item {
        ItemInstance::Equipment(equipment) => equipment.actions.as_slice(),
        _ => &[],
    };
    let acts = acts
        .iter()
        .filter_map(|id| ActionsRegistry::get(id)?.item_charges);
    let spells = item.item().spells.iter().map(|s| s.charges);
    acts.chain(spells).filter(|n| *n > 0).min()
}

/// Every entry names an item core has, whole in both languages, at core's rarity; a thing that
/// does something says so in a line of its own, and one with a use names the move that uses it.
#[test]
fn every_entry_is_whole_and_names_a_thing_core_has() {
    use_registry_overlay();
    let file = file();
    let things = file["things"].as_object().expect("things");
    let moves = file["moves"].as_object().expect("moves");
    let mut wrong = Vec::new();
    let mut seen = BTreeSet::new();
    for id in ItemsRegistry::keys() {
        let word = id.id().strip_prefix("item.").unwrap_or(id.id());
        let (Some(entry), Some(item)) = (things.get(word), ItemsRegistry::get(id)) else {
            continue;
        };
        seen.insert(word);
        wrong.extend(half_written(word, entry));
        if !text(entry, "/kind").is_some_and(|k| KINDS.contains(&k)) {
            wrong.push(format!("{word}: kind {}", entry["kind"]));
        }
        let rarity = serde_json::to_value(&item.item().rarity).expect("a rarity");
        let written = text(entry, "/rarity").unwrap_or("common");
        if rarity != written {
            wrong.push(format!("{word}: rarity {written}, core's is {rarity}"));
        }
        let (used, anything) = does(item);
        if anything && text(entry, "/ru/line").is_none() {
            wrong.push(format!("{word}: does something and has no line of its own"));
        }
        let on = match item {
            ItemInstance::Weapon(_) | ItemInstance::Shield(_) => Some("wield"),
            _ if !item.valid_slots().is_empty() => Some("wear"),
            _ => None,
        };
        if text(entry, "/on") != on {
            wrong.push(format!("{word}: on {}, core's is {on:?}", entry["on"]));
        }
        let last = item.item().charges.as_ref().and_then(|c| {
            if c.destroyed_with_last_charge {
                Some("ends")
            } else if c.last_charge_destroyed_on.is_some() {
                Some("crumbles")
            } else if c.regain_at_dawn.is_none() {
                Some("fades")
            } else {
                None
            }
        });
        if text(entry, "/last") != last {
            wrong.push(format!(
                "{word}: last {}, core's is {last:?}",
                entry["last"]
            ));
        }
        let cheapest = takes(item).filter(|n| *n > 1);
        if entry["takes"].as_u64() != cheapest.map(u64::from) {
            wrong.push(format!(
                "{word}: takes {}, core's cheapest use takes {cheapest:?}",
                entry["takes"]
            ));
        }
        let using = text(entry, "/use");
        if using.is_some() != used || using.is_some_and(|m| !moves.contains_key(m)) {
            wrong.push(format!("{word}: use {using:?}, core has one: {used}"));
        }
    }
    wrong.extend(
        things
            .keys()
            .filter(|id| !seen.contains(id.as_str()))
            .map(|id| format!("{id}: core has no such item")),
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every family, state line and move is written in both languages, and a family's members are used
/// as it says.
#[test]
fn every_family_state_and_move_is_whole() {
    use_registry_overlay();
    let file = file();
    let mut wrong = Vec::new();
    for (id, family) in file["families"].as_object().expect("families") {
        wrong.extend(half_written(id, family));
        let member = |word: &str| match (text(family, "/prefix"), text(family, "/suffix")) {
            (Some(prefix), _) => word.starts_with(prefix),
            (None, Some(suffix)) => word.ends_with(suffix),
            (None, None) => false,
        };
        let mut members = 0;
        for key in ItemsRegistry::keys() {
            let word = key.id().strip_prefix("item.").unwrap_or(key.id());
            if !member(word) || file["things"].get(word).is_some() {
                continue;
            }
            members += 1;
            let used = ItemsRegistry::get(key).is_some_and(|item| does(item).0);
            if used != text(family, "/use").is_some() {
                wrong.push(format!("{word}: the family {id} says otherwise of its use"));
            }
        }
        if members == 0 {
            wrong.push(format!("{id}: a family of none"));
        }
    }
    for (id, state) in file["states"].as_object().expect("states") {
        if text(state, "/ru").is_none() || text(state, "/en").is_none() {
            wrong.push(format!("state {id}"));
        }
    }
    for (id, a_move) in file["moves"].as_object().expect("moves") {
        for path in ["/ru/line", "/ru/says", "/en/line", "/en/says"] {
            if text(a_move, path).is_none() {
                wrong.push(format!("move {id}: no {path}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every thing core has is in the file, by its own entry or its family's, a stat block's own parts
/// aside (API-95). A pin that brings a new item brings its name and line in the same PR.
#[test]
fn every_thing_core_has_is_named_and_lined() {
    use_registry_overlay();
    let file = file();
    let things = file["things"].as_object().expect("things");
    let families = file["families"].as_object().expect("families");
    let of_a_family = |word: &str| {
        families.values().any(|f| {
            let rest = match (text(f, "/prefix"), text(f, "/suffix")) {
                (Some(prefix), _) => word.strip_prefix(prefix),
                (None, Some(suffix)) => word.strip_suffix(suffix),
                (None, None) => None,
            };
            // A family with a kind is named by a spell; the others by a thing in the file.
            rest.is_some_and(|rest| text(f, "/kind").is_some() || things.contains_key(rest))
        })
    };
    let mut missing: Vec<&str> = ItemsRegistry::keys()
        .filter(|id| !stat_block_only(id))
        .map(|id| id.id().strip_prefix("item.").unwrap_or(id.id()))
        .filter(|word| !things.contains_key(*word) && !of_a_family(word))
        .collect();
    missing.sort_unstable();
    assert!(
        missing.is_empty(),
        "no entry in things/lines.json: {missing:?}"
    );
}
