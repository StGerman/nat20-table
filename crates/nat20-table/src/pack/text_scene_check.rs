//! What the pack check holds a text scene to (TS `game/src/pack/text-scene-check.ts`; MAP-45,
//! design `docs/design/text-scenes-design.md` §5 item 2). A scene file's `bad_scene` checked
//! handles, anchors and encounters before play; a text scene keeps only what can be read without
//! a model: its header's shape ([`super::text_scene`]), every id in backticks being something the
//! pack or its world really has, and every header deed being read somewhere.

use std::collections::BTreeSet;
use std::path::Path;

use indexmap::IndexMap;
use serde_json::Value;

use super::adventure::Adventure;
use super::campaign::world_dir;
use super::deeds::{deed_kinds, json_files, pack_map, packs_on, world_sources};
use super::json::Json;
use super::read_json;
use super::text_scene::{TextScene, backticked};

/// The Narrator's tools a scene's text may name in backticks.
const TOOLS: [&str; 11] = [
    "place_creature",
    "start_fight",
    "becomes",
    "remember",
    "request_check",
    "offer_surrender",
    "end_combat",
    "short_rest",
    "load_scene",
    "give",
    "pass_time",
];

/// Calls `visit` on every object in a JSON value, outermost first.
fn walk(value: &Value, visit: &mut dyn FnMut(&serde_json::Map<String, Value>)) {
    match value {
        Value::Array(items) => items.iter().for_each(|v| walk(v, visit)),
        Value::Object(map) => {
            visit(map);
            map.values().for_each(|v| walk(v, visit));
        }
        _ => {}
    }
}

/// A string, or the strings of a list.
fn strings(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::String(s)) => vec![s.clone()],
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect(),
        _ => vec![],
    }
}

/// The deeds something reads on the pack's world: a card's or a choice's `if` and `unless`, a
/// person's `remembers`, a place picture's `when`; in the world's files and in the decks of every
/// pack on its map. A pack on no world has its own deck alone.
fn deeds_read(dir: &Path) -> Result<BTreeSet<String>, String> {
    let map = pack_map(dir)?;
    let packs = match &map {
        Some(map) => packs_on(dir, map)?,
        None => vec![dir.to_path_buf()],
    };
    let mut files = Vec::new();
    for p in &packs {
        files.extend(json_files(&p.join("deck"))?);
    }
    if let Some(world) = map.map(|m| world_dir(dir, &m)) {
        files.extend(json_files(&world.join("deck"))?);
        files.extend(json_files(&world.join("places"))?);
        files.push(world.join("npcs.json"));
    }
    let mut read = BTreeSet::new();
    for file in files.iter().filter(|f| f.exists()) {
        walk(&read_json(file)?, &mut |o| {
            for key in ["if", "unless", "when"] {
                read.extend(strings(o.get(key)));
            }
            if let Some(Value::Array(lines)) = o.get("remembers") {
                for line in lines {
                    read.extend(strings(line.get("deed")));
                }
            }
        });
    }
    Ok(read)
}

/// The flags and check ids the pack's scene files and text headers declare.
fn flags_and_checks(
    dir: &Path,
    text_scenes: &IndexMap<String, TextScene>,
) -> Result<BTreeSet<String>, String> {
    let mut ids = BTreeSet::new();
    let from = |value: &Value, ids: &mut BTreeSet<String>| {
        walk(value, &mut |o| {
            if o.get("kind").and_then(Value::as_str) == Some("flag")
                && let Some(flag) = o.get("flag").and_then(Value::as_str)
            {
                ids.insert(flag.to_string());
            }
            if let Some(flag) = o.get("when_flag").and_then(Value::as_str) {
                ids.insert(flag.to_string());
            }
        });
    };
    for file in json_files(&dir.join("scenes"))? {
        let scene: Value = read_json(&file)?;
        from(&scene, &mut ids);
        for check in scene["checks"].as_array().into_iter().flatten() {
            if let Some(id) = check["id"].as_str() {
                ids.insert(id.to_string());
            }
        }
    }
    for scene in text_scenes.values() {
        let checks = Json::Array(
            scene
                .header
                .checks
                .iter()
                .map(|c| Json::Object(c.clone()))
                .collect(),
        );
        from(&checks.to_value(), &mut ids);
    }
    Ok(ids)
}

/// The anchor ids of a place record; none when there is no record (the place rules say so), an
/// error when it is there and does not read.
fn place_anchors(world: Option<&Path>, place: &str) -> Result<Vec<String>, String> {
    let Some(file) = world
        .map(|w| w.join("places").join(format!("{place}.json")))
        .filter(|f| f.exists())
    else {
        return Ok(vec![]);
    };
    let record: Value = read_json(&file)?;
    Ok(record["anchors"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a["id"].as_str().map(String::from))
        .collect())
}

/// What is wrong with the pack's text scenes, beyond their headers' shape.
pub fn text_scene_problems(
    dir: &Path,
    adventure: &Adventure,
    text_scenes: &IndexMap<String, TextScene>,
    world: Option<&Path>,
) -> Result<Vec<String>, String> {
    if text_scenes.is_empty() {
        return Ok(vec![]);
    }
    let mut problems = Vec::new();
    if adventure.stat_blocks.is_empty() {
        let ids: Vec<&str> = text_scenes.keys().map(String::as_str).collect();
        problems.push(format!(
            "{}: a text scene is stood by the Narrator, and the pack lists no stat_blocks to stand it with",
            ids.join(", ")
        ));
    }
    let written = deed_kinds(&world_sources(dir)?);
    let read = deeds_read(dir)?;
    let mut shared: BTreeSet<String> = TOOLS.iter().map(|t| t.to_string()).collect();
    shared.extend(adventure.stat_blocks.iter().map(|s| s.id.clone()));
    shared.extend(adventure.npcs.iter().map(|n| n.id.clone()));
    shared.extend(adventure.scenes.iter().map(|s| s.id.clone()));
    shared.extend(adventure.party.iter().map(|p| p.handle.clone()));
    shared.extend(flags_and_checks(dir, text_scenes)?);
    shared.extend(written.outcomes);
    shared.extend(written.markers);
    for scene in text_scenes.values() {
        let anchors = place_anchors(world, &scene.header.place)?;
        for id in backticked(&scene.prose) {
            if !shared.contains(&id) && !anchors.contains(&id) {
                problems.push(format!(
                    "scenes/{}.md names `{id}`, which is no creature-list entry, anchor of {}, person, scene, check, flag or deed",
                    scene.id, scene.header.place
                ));
            }
        }
        // Every deed the header writes: its fight's rules, and what its typed checks remember.
        let mut deeds: Vec<String> = scene
            .header
            .on_end
            .iter()
            .map(|r| r.remember.clone())
            .collect();
        for check in &scene.header.checks {
            walk(&Json::Object(check.clone()).to_value(), &mut |o| {
                if o.get("kind").and_then(Value::as_str) == Some("remember")
                    && let Some(deed) = o.get("deed").and_then(Value::as_str)
                {
                    deeds.push(deed.to_string());
                }
            });
        }
        let mut seen = BTreeSet::new();
        for deed in deeds {
            if seen.insert(deed.clone()) && !read.contains(&deed) {
                problems.push(format!(
                    "scenes/{}.md writes the deed {deed}, which nothing reads",
                    scene.id
                ));
            }
        }
    }
    Ok(problems)
}
