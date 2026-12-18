// DEPRECATED(CON-60): once CON-60's design says whether nat20-studio's CI keeps it (decision
// 0127), drop all but `lexical`, which `pack/deeds.rs` still reads paths with (move it there
// first): a pack that does not load fails at load (F21 dropped by Stas, 2026-12-11).
//! The pack check (TS `game/src/pack/check.ts`; M6 spec §4, decision 0031, MAP-4): what can break
//! the game in a scenario pack is caught before anyone plays it. It reads the pack as
//! [`super::read`] does, checks every file and id it names, and then has an in-process engine
//! load every scene in order with the party carried in.
//!
//! Where it differs from the TS check: a JSON file that does not parse is reported in
//! `serde_json`'s words, and a skeleton field of the wrong type in `serde`'s, not in zod's; the
//! engine runs in this process (CON-47), so there is no `hello` and no engine binary to name.

use std::collections::{BTreeSet, HashMap};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

use indexmap::IndexMap;
use nat20_api_contract::{Request, Response};
use nat20_api_server::Engine;
use serde::Serialize;
use serde_json::{Value, json};
use unicode_segmentation::UnicodeSegmentation;

use super::adventure::{
    self, Adventure, CARD_SECTIONS, CARD_SPEAKS, FORMAT_VERSIONS, STAT_BLOCKS_SINCE,
};
use super::campaign::{goods_without_ru, read_campaign, roster_problems, seat_cards, world_dir};
use super::json::Json;
use super::places::{pack_place_problems, scene_places};
use super::read::{pack_world, skeleton_file, with_people, world_people};
use super::text_scene::{self, TextScene};
use super::text_scene_check::text_scene_problems;

/// What the check found in one pack.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PackReport {
    /// The pack folder, as it was named.
    pub pack: String,
    /// The pack's title, once its skeleton reads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Scenes the engine loaded, in order.
    pub loaded: Vec<String>,
    /// What is wrong with it.
    pub problems: Vec<String>,
    /// What the engine warns of and never refuses (MAP-11): its deck's `deck: ` lines.
    pub warnings: Vec<String>,
}

/// The ids a scene file declares, read as plain JSON: the engine checks the rest when it loads.
#[derive(Default)]
struct SceneIds {
    checks: BTreeSet<String>,
    encounters: BTreeSet<String>,
    /// Its creatures and its spawns' creatures: their side, by handle.
    creatures: IndexMap<String, Option<String>>,
    /// The stat block id of each creature it places or spawns, by handle.
    monsters: IndexMap<String, String>,
    /// The person of the story each creature is, by handle, where it names one (API-57).
    npcs: IndexMap<String, String>,
    party_starts: usize,
}

fn scene_ids(file: &Path) -> Result<SceneIds, String> {
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let scene: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut ids = SceneIds::default();
    let spawned = list(&scene["spawns"])
        .iter()
        .flat_map(|s| list(&s["creatures"]))
        .collect::<Vec<_>>();
    for c in list(&scene["creatures"]).iter().chain(&spawned) {
        let handle = c["handle"].as_str().unwrap_or_default().to_string();
        ids.creatures
            .insert(handle.clone(), c["side"].as_str().map(String::from));
        if let Some(monster) = c["monster"].as_str() {
            ids.monsters.insert(handle.clone(), monster.into());
        }
        if let Some(npc) = c["npc"].as_str() {
            ids.npcs.insert(handle, npc.into());
        }
    }
    let id_of = |v: &Value| v["id"].as_str().unwrap_or_default().to_string();
    ids.checks = list(&scene["checks"]).iter().map(id_of).collect();
    ids.encounters = list(&scene["encounters"]).iter().map(id_of).collect();
    ids.party_starts = list(&scene["party_start"]).len();
    Ok(ids)
}

/// Each id listed more than once, in the order of its second listing.
fn duplicates(ids: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (i, id) in ids.iter().enumerate() {
        if ids.iter().position(|x| x == id) != Some(i) && !out.iter().any(|o| o == id) {
            out.push((*id).to_string());
        }
    }
    out
}

/// `path` with `.` and `..` worked out on the text alone, as Node's `path.resolve` does.
pub(crate) fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// A stat block id as the seat names a kind it never saw: `goblin_warrior` as `Goblin Warrior`.
fn kind_name(monster: &str) -> String {
    let last = monster.rsplit(['.', ':']).next().unwrap_or(monster);
    last.split('_')
        .map(|w| {
            let mut chars = w.chars();
            chars.next().map_or_else(String::new, |c| {
                c.to_uppercase().chain(chars).collect::<String>()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The headings of a card file: each line `## <heading>`.
fn headings(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("##"))
        .filter(|rest| rest.starts_with(' '))
        .map(|rest| rest.trim_start_matches(' ').trim_end().to_string())
        .filter(|heading| !heading.is_empty())
        .collect()
}

/// An I/O error as Node names it (`ENOTDIR`, `EISDIR`, `EACCES`, `ENOENT`), as the TS check
/// reports it; any other in Rust's words.
fn node_code(e: &std::io::Error) -> String {
    use std::io::ErrorKind;
    match e.kind() {
        ErrorKind::NotADirectory => "ENOTDIR".into(),
        ErrorKind::IsADirectory => "EISDIR".into(),
        ErrorKind::PermissionDenied => "EACCES".into(),
        ErrorKind::NotFound => "ENOENT".into(),
        _ => e.to_string(),
    }
}

/// The text of a non-empty Russian field.
fn ru(text: Option<&str>) -> bool {
    text.is_some_and(|t| !t.trim().is_empty())
}

/// Checks the pack in `dir`: the skeleton against its rules and `format_version`, every file it
/// names, every id it names against the pack's scene files, and then that the engine loads every
/// scene in order with the party carried in.
pub fn check_pack(dir: &Path) -> PackReport {
    let mut report = PackReport {
        pack: dir.display().to_string(),
        ..PackReport::default()
    };
    let skeleton = skeleton_file(dir);
    let name = skeleton
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if !skeleton.exists() {
        report
            .problems
            .push("no adventure.json or campaign.json".into());
        return report;
    }
    let raw: Json = match std::fs::read_to_string(&skeleton)
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
    {
        Ok(raw) => raw,
        Err(e) => {
            report.problems.push(format!("{name} is not JSON: {e}"));
            return report;
        }
    };
    // A scene listed by its id alone is text (MAP-45): its entry is filled in from its header.
    let expanded = text_scene::expand(dir, &raw);
    if !expanded.problems.is_empty() {
        report.problems.extend(expanded.problems);
        return report;
    }
    let parsed = match adventure::parse(&expanded.raw) {
        Ok(parsed) => parsed,
        Err(faults) => {
            report
                .problems
                .extend(faults.into_iter().map(|f| format!("{name} {f}")));
            return report;
        }
    };
    let people_and_pack = world_people(dir, &parsed)
        .and_then(|people| with_people(dir, parsed).map(|adventure| (people, adventure)));
    let (people, adventure) = match people_and_pack {
        Ok(read) => read,
        Err(e) => {
            report
                .problems
                .push(format!("the world's people file does not read: {e}"));
            return report;
        }
    };
    report.title = Some(adventure.title.clone());
    let mut problems = Vec::new();
    if !static_checks(
        dir,
        &name,
        &adventure,
        &expanded.scenes,
        &people,
        &mut problems,
    ) {
        report.problems = problems;
        return report;
    }
    let ids = scene_checks(dir, &adventure, &expanded.scenes, &people, &mut problems);
    if !problems.is_empty() {
        report.problems = problems;
        return report;
    }
    engine_checks(dir, &name, &adventure, &ids, &mut report);
    report
}

/// The checks of the skeleton and the files it names; false when the format is one this game
/// doesn't read, which stops the check.
fn static_checks(
    dir: &Path,
    name: &str,
    adventure: &Adventure,
    text_scenes: &IndexMap<String, TextScene>,
    people: &IndexMap<String, super::read::PersonRecord>,
    problems: &mut Vec<String>,
) -> bool {
    let mut problem = |text: String| problems.push(text);
    // A living-world pack (MAP-7): its world lives in campaign.json, and its scenes are joined by the road.
    let campaign = name == "campaign.json";
    if campaign && adventure.world.is_none() {
        problem("campaign.json has no world block".into());
    }
    if !campaign && (adventure.world.is_some() || adventure.day_limit.is_some_and(|d| d != 0)) {
        problem("world and day_limit belong in campaign.json, not adventure.json".into());
    }
    // A pack with no campaign joins a world at its site (ENG-44): the place is on the map, and its
    // pack_slot is this pack's, so no other pack's place is borrowed.
    if campaign && adventure.site.is_some() {
        problem(
            "site belongs in adventure.json; a campaign names its world in its world block".into(),
        );
    }
    if let Some(site) = adventure.site.as_ref().filter(|_| !campaign) {
        let (map, place) = (&site.map, &site.place);
        let map_file = world_dir(dir, map).join("map.json");
        if !map_file.exists() {
            problem(format!("site: there is no world map {map}"));
        } else {
            let read = std::fs::read_to_string(&map_file)
                .map_err(|e| e.to_string())
                .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()));
            match read {
                Err(e) => problem(format!("site: the world map {map} does not read: {e}")),
                Ok(read) => match read["places"].as_array() {
                    None => problem(format!("site: the world map {map} has no places list")),
                    Some(places) => match places.iter().find(|p| p["id"] == place.as_str()) {
                        None => problem(format!("site: the world map {map} has no place {place}")),
                        Some(found) if found["pack_slot"] != adventure.id.as_str() => {
                            problem(format!(
                                "site: place {place} has pack_slot {}, not {}",
                                found["pack_slot"].as_str().unwrap_or("none"),
                                adventure.id
                            ))
                        }
                        Some(_) => {}
                    },
                },
            }
        }
    }
    if !FORMAT_VERSIONS.contains(&adventure.format_version) {
        let known: Vec<String> = FORMAT_VERSIONS.iter().map(i64::to_string).collect();
        problem(format!(
            "format_version {} is not one this game reads ({})",
            adventure.format_version,
            known.join(", ")
        ));
        return false;
    }
    if !adventure.stat_blocks.is_empty() && adventure.format_version < STAT_BLOCKS_SINCE {
        problem(format!(
            "stat_blocks needs format_version {STAT_BLOCKS_SINCE} or later"
        ));
    }
    files_checks(dir, adventure, &mut problem);
    character_checks(dir, adventure, &mut problem);
    if campaign {
        russian_checks(dir, adventure, &mut problem);
    }
    // A turn-order glyph is one grapheme (AGT-67).
    for (key, glyph) in adventure.glyphs.iter().filter(|(k, _)| *k != "_comment") {
        if glyph.graphemes(true).count() != 1 {
            let quoted = serde_json::to_string(glyph).unwrap_or_default();
            problem(format!("glyphs {key}: {quoted} is not one glyph"));
        }
    }
    // Every id it names.
    let lists: [(&str, Vec<&str>); 4] = [
        (
            "scene",
            adventure.scenes.iter().map(|s| s.id.as_str()).collect(),
        ),
        (
            "npc",
            adventure.npcs.iter().map(|n| n.id.as_str()).collect(),
        ),
        (
            "party handle",
            adventure.party.iter().map(|p| p.handle.as_str()).collect(),
        ),
        (
            "stat block entry",
            adventure
                .stat_blocks
                .iter()
                .map(|s| s.id.as_str())
                .collect(),
        ),
    ];
    for (what, list) in lists {
        for id in duplicates(&list) {
            problem(format!("{what} {id} is listed twice"));
        }
    }
    // The world's place records (MAP-39): every scene stands in one, and its file's anchors come from it.
    let world = pack_world(dir, adventure);
    let names: BTreeSet<String> = people.keys().cloned().collect();
    let scenes = scene_places(adventure, text_scenes);
    for text in pack_place_problems(dir, world.as_deref(), &scenes, &names) {
        problem(text);
    }
    match text_scene_problems(dir, adventure, text_scenes, world.as_deref()) {
        Ok(found) => found.into_iter().for_each(&mut problem),
        Err(e) => problem(format!("the world's places can't be read: {e}")),
    }
    true
}

/// Characters design §6.7 item 1 (MAP-47): every character the world's table seats has a build
/// and a header whose `name` is the build's (its card's sections are checked with the other
/// cards), and the pack's first scene builds each seat from that character's build.
fn character_checks(dir: &Path, adventure: &Adventure, problem: &mut impl FnMut(String)) {
    character_checks_in(
        &super::characters::characters_dir(),
        dir,
        adventure,
        problem,
    );
}

fn character_checks_in(
    root: &Path,
    dir: &Path,
    adventure: &Adventure,
    problem: &mut impl FnMut(String),
) {
    let seated: Vec<&str> = adventure
        .party
        .iter()
        .filter(|p| {
            p.card
                .as_deref()
                .is_some_and(|c| Path::new(c).is_absolute())
        })
        .map(|p| p.handle.as_str())
        .collect();
    if seated.is_empty() {
        return;
    }
    let first = adventure
        .scenes
        .first()
        .map(|s| dir.join("scenes").join(format!("{}.json", s.id)));
    let scene: Option<serde_json::Value> = first.and_then(|f| super::read_json(&f).ok());
    for id in seated {
        let c = match super::characters::read_character_in(root, id) {
            Ok(c) => c,
            Err(e) => {
                problem(e);
                continue;
            }
        };
        let Some((build_id, build_name)) = c.build else {
            problem(format!("characters/{id} has no build.json that reads"));
            continue;
        };
        if c.header.name != build_name {
            problem(format!(
                "characters/{id}: the header names {}, the build {build_name}",
                c.header.name
            ));
        }
        // The first scene builds the seat from this character's build, or it has no class.
        let Some(scene) = &scene else { continue };
        let creature = scene["creatures"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|cr| cr["handle"] == id);
        match creature.map(|cr| cr["pregen"].as_str()) {
            None => problem(format!(
                "the first scene places no {id}, whom the table seats"
            )),
            Some(None) => problem(format!(
                "the first scene builds {id} from no pregen, and characters/{id} is {build_id}"
            )),
            Some(Some(pregen)) if pregen != build_id => problem(format!(
                "the first scene builds {id} from {pregen}, and characters/{id} is {build_id}"
            )),
            Some(Some(_)) => {}
        }
    }
}

/// Every file the skeleton names: inside the pack (lore may be outside), there, and readable; and
/// every party card with every section.
fn files_checks(dir: &Path, adventure: &Adventure, problem: &mut impl FnMut(String)) {
    let own: Vec<&String> = adventure
        .prose
        .iter()
        .chain(
            // A card under `characters/` is the character's, not the pack's (MAP-47).
            adventure
                .party
                .iter()
                .filter_map(|p| p.card.as_ref())
                .filter(|c| !Path::new(c.as_str()).is_absolute()),
        )
        .chain(adventure.npcs.iter().map(|n| &n.prose))
        .chain(adventure.scenes.iter().map(|s| &s.prose))
        .collect();
    let base = lexical(&std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf()));
    let root = std::fs::canonicalize(dir).unwrap_or_else(|_| base.clone());
    for file in &own {
        let full = lexical(&base.join(file));
        if Path::new(file).is_absolute() || !full.starts_with(&base) {
            problem(format!("{file} is outside the pack; only lore may be"));
        } else if let Ok(real) = std::fs::canonicalize(&full)
            && !real.starts_with(&root)
        {
            // A link inside the pack to a file outside it doesn't travel with the folder either.
            problem(format!("{file} links outside the pack; only lore may be"));
        }
    }
    // Each one is read here, as the game reads it: the engine never reads this text.
    for file in own.iter().copied().chain(&adventure.lore) {
        let full = lexical(&base.join(file));
        if !full.exists() {
            problem(format!("{file} is named but missing"));
        } else if let Err(e) = std::fs::read(&full) {
            problem(format!("{file} can't be read as a file: {}", node_code(&e)));
        }
    }
    for member in &adventure.party {
        if member.seat == adventure::SeatKind::Ai && member.card.is_none() {
            problem(format!(
                "party {} has an AI seat and no card",
                member.handle
            ));
        }
        // Any character may be played by an AI, so every card has every section, the human's too.
        let Some(card) = member.card.as_ref() else {
            continue;
        };
        let text = match std::fs::read(lexical(&base.join(card))) {
            Ok(text) => text,
            // A relative card was reported above; a character's own card (absolute) is read only
            // here, and the game reads it at the seat, so a missing one fails the check.
            Err(e) if Path::new(card.as_str()).is_absolute() => {
                problem(format!("{card} can't be read: {}", node_code(&e)));
                continue;
            }
            Err(_) => continue,
        };
        let found = headings(&super::characters::card_of(&String::from_utf8_lossy(&text)));
        for section in CARD_SECTIONS {
            if !found.contains(section) {
                problem(format!("{card} has no \"## {section}\" section"));
            }
        }
        match CARD_SPEAKS
            .iter()
            .filter(|section| found.contains(**section))
            .count()
        {
            1 => {}
            0 => problem(format!(
                "{card} has neither a \"## What I play for\" nor a \"## Talk and silence\" section"
            )),
            _ => problem(format!(
                "{card} has both \"## What I play for\" and \"## Talk and silence\": keep one"
            )),
        }
    }
    // A Russian run's one name for a character is one the table's name matcher knows (AGT-38).
    for member in &adventure.party {
        if let Some(name_ru) = member.name_ru.as_ref().filter(|n| !n.is_empty())
            && !member.names.iter().flatten().any(|n| n == name_ru)
        {
            problem(format!(
                "party {}: name_ru {name_ru} is not among its names",
                member.handle
            ));
        }
    }
}

/// A road pack reads in Russian too (MAP-19, decision 0067): every card and choice it can draw,
/// each good of its world, and its titles; and its names you can click (MAP-24, rule N2).
fn russian_checks(dir: &Path, adventure: &Adventure, problem: &mut impl FnMut(String)) {
    match seat_cards(dir) {
        Ok(cards) => {
            for (id, card) in cards {
                if !ru(card.text_ru.as_deref()) {
                    problem(format!("card {id}: no text_ru"));
                }
                for (choice, text) in &card.choices {
                    if !ru(text.as_deref()) {
                        problem(format!("card {id}, choice {choice}: no text_ru"));
                    }
                }
            }
        }
        Err(e) => problem(format!("a deck file can't be read: {e}")),
    }
    match goods_without_ru(dir) {
        Ok(goods) => goods
            .into_iter()
            .for_each(|id| problem(format!("good {id}: no name_ru"))),
        Err(e) => problem(format!("the world's goods can't be read: {e}")),
    }
    match roster_problems(dir) {
        Ok(found) => found.into_iter().for_each(&mut *problem),
        Err(e) => problem(format!("the roster or a deck can't be read: {e}")),
    }
    if !ru(adventure.title_ru.as_deref()) {
        problem("no title_ru".into());
    }
    for scene in &adventure.scenes {
        if !ru(scene.title_ru.as_deref()) {
            problem(format!("scene {}: no title_ru", scene.id));
        }
    }
}

/// Every id the skeleton names against the pack's scene files, and the world's people; the ids
/// each scene file declares, by scene.
fn scene_checks(
    dir: &Path,
    adventure: &Adventure,
    text_scenes: &IndexMap<String, TextScene>,
    people: &IndexMap<String, super::read::PersonRecord>,
    problems: &mut Vec<String>,
) -> HashMap<String, SceneIds> {
    let mut problem = |text: String| problems.push(text);
    let campaign = skeleton_file(dir).ends_with("campaign.json");
    let scene_list: Vec<&str> = adventure.scenes.iter().map(|s| s.id.as_str()).collect();
    let scenes_dir = dir.join("scenes");
    let mut files: Vec<String> = Vec::new();
    if scenes_dir.exists() {
        match std::fs::read_dir(&scenes_dir) {
            Ok(entries) => {
                files = entries
                    .filter_map(|e| e.ok())
                    .filter_map(|e| {
                        let name = e.file_name().to_string_lossy().into_owned();
                        name.strip_suffix(".json").map(String::from)
                    })
                    .collect();
                files.sort();
            }
            Err(e) => problem(format!(
                "scenes can't be read as a folder: {}",
                node_code(&e)
            )),
        }
    }
    for orphan in files.iter().filter(|f| !scene_list.contains(&f.as_str())) {
        problem(format!(
            "scenes/{orphan}.json is in no scene of the skeleton"
        ));
    }
    let mut ids = HashMap::new();
    for id in &scene_list {
        let file = scenes_dir.join(format!("{id}.json"));
        if !file.exists() {
            problem(format!("scene {id} has no scenes/{id}.json"));
            continue;
        }
        match scene_ids(&file) {
            Ok(found) => {
                ids.insert(id.to_string(), found);
            }
            Err(e) => problem(format!("scenes/{id}.json is not JSON: {e}")),
        }
    }
    let npc_ids: BTreeSet<&str> = adventure.npcs.iter().map(|n| n.id.as_str()).collect();
    let party = &adventure.party;
    for (index, scene) in adventure.scenes.iter().enumerate() {
        let declared = ids.get(&scene.id);
        let id = &scene.id;
        for npc in scene.npcs.iter().filter(|n| !npc_ids.contains(n.as_str())) {
            problem(format!(
                "scene {id} lists npc {npc}, which the skeleton doesn't"
            ));
        }
        for exit in scene
            .exits
            .iter()
            .filter(|e| !scene_list.contains(&e.to.as_str()))
        {
            problem(format!(
                "scene {id} exits to {}, which the skeleton doesn't list",
                exit.to
            ));
        }
        let last = index == adventure.scenes.len() - 1;
        // A text scene's ways out are sentences, and its share of the run is optional (MAP-45).
        let text = text_scenes.contains_key(id);
        if !text && scene.target_minutes.is_none() {
            problem(format!("scene {id}: no target_minutes"));
        }
        if !campaign && last && !scene.exits.is_empty() {
            problem(format!("scene {id} is the last and has exits"));
        }
        if !campaign && !last && !text && scene.exits.is_empty() {
            problem(format!("scene {id} has no exit"));
        }
        let Some(declared) = declared else {
            continue;
        };
        for hint in scene
            .checks
            .iter()
            .filter(|h| !declared.checks.contains(&h.check))
        {
            problem(format!(
                "scene {id} names check {}, which its file doesn't declare",
                hint.check
            ));
        }
        for hint in scene
            .encounters
            .iter()
            .filter(|h| !declared.encounters.contains(&h.encounter))
        {
            problem(format!(
                "scene {id} names encounter {}, which its file doesn't declare",
                hint.encounter
            ));
        }
        // A scene creature's person of the story is one the skeleton lists (ENG-44).
        for (handle, npc) in &declared.npcs {
            if !npc_ids.contains(npc.as_str()) {
                problem(format!(
                    "scene {id}: {handle} is npc {npc}, which the skeleton doesn't list"
                ));
            }
        }
        if index == 0 {
            for member in party {
                if declared
                    .creatures
                    .get(&member.handle)
                    .cloned()
                    .flatten()
                    .as_deref()
                    != Some("party")
                {
                    problem(format!(
                        "the first scene doesn't place party member {}",
                        member.handle
                    ));
                }
            }
        } else if !text && declared.party_starts < party.len() {
            problem(format!(
                "scene {id} has {} party_start anchors for a party of {}",
                declared.party_starts,
                party.len()
            ));
        }
    }
    // The people of the pack's world (MAP-38): a pack's person is one the world records, and every
    // record's portrait is a file in the world's portraits folder.
    let world = pack_world(dir, adventure);
    for npc in &adventure.npcs {
        let Some(person) = &npc.person else { continue };
        if world.is_none() {
            problem(format!(
                "npc {} names person {person}, and the pack plays in no world",
                npc.id
            ));
        } else if !people.contains_key(person) {
            problem(format!(
                "npc {} names person {person}, whom the world's people file doesn't record",
                npc.id
            ));
        }
    }
    if let Some(world) = &world {
        for person in people.values() {
            let Some(portrait) = &person.portrait else {
                continue;
            };
            let plain = portrait.strip_suffix(".jpg").is_some_and(|stem| {
                !stem.is_empty()
                    && stem.bytes().all(|b| {
                        b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-'
                    })
            });
            if !plain {
                let quoted = serde_json::to_string(portrait).unwrap_or_default();
                problem(format!(
                    "person {}'s portrait {quoted} is not a plain .jpg file name",
                    person.id
                ));
            } else if !world.join("portraits").join(portrait).exists() {
                problem(format!(
                    "person {}'s portrait portraits/{portrait} is missing",
                    person.id
                ));
            }
        }
    }
    let entries: BTreeSet<&str> = adventure
        .stat_blocks
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    for npc in &adventure.npcs {
        if let Some(block) = npc
            .stat_block
            .as_ref()
            .filter(|b| !entries.contains(b.as_str()))
        {
            problem(format!(
                "npc {} names stat block entry {block}, which stat_blocks doesn't list",
                npc.id
            ));
        }
        for link in npc.creatures.iter().flatten() {
            if !scene_list.contains(&link.scene.as_str()) {
                problem(format!(
                    "npc {} names scene {}, which the skeleton doesn't list",
                    npc.id, link.scene
                ));
            } else if let Some(declared) = ids.get(&link.scene)
                && !declared.creatures.contains_key(&link.handle)
            {
                problem(format!(
                    "npc {} names {}, which scene {} doesn't place",
                    npc.id, link.handle, link.scene
                ));
            }
        }
    }
    ids
}

/// One engine in this process, its requests numbered.
struct Table {
    engine: Engine,
    next: u64,
}

impl Table {
    /// Sends one DM command, given as its JSON fields; the response as JSON.
    fn dm(&mut self, command: Value) -> Result<Value, String> {
        self.next += 1;
        let mut request =
            json!({"v": 1, "id": format!("pack-check-{}", self.next), "viewer": "dm"});
        if let (Value::Object(r), Value::Object(c)) = (&mut request, command) {
            r.extend(c);
        }
        // A command the wire types refuse is refused like any other, as the engine refuses the
        // TS check's raw line, so the check goes on.
        let request: Request = match serde_json::from_value(request) {
            Ok(request) => request,
            Err(e) => return Ok(json!({"ok": false, "error": {"message": e.to_string()}})),
        };
        let response: Response = self.engine.call(request).map_err(|e| e.to_string())?;
        serde_json::to_value(response).map_err(|e| e.to_string())
    }

    /// The DM's view of the creatures in play; none when the engine does not give it.
    fn creatures(&mut self) -> Result<Vec<Value>, String> {
        let r = self.dm(json!({"cmd": "get_state"}))?;
        let state = &r["result"]["state"];
        let ok = r["ok"] == true && r["result"]["cmd"] == "get_state" && state["view"] == "dm";
        Ok(if ok {
            state["creatures"].as_array().cloned().unwrap_or_default()
        } else {
            vec![]
        })
    }
}

/// The error message of a refused response.
fn refusal(r: &Value) -> String {
    r["error"]["message"]
        .as_str()
        .unwrap_or("undefined")
        .to_string()
}

/// Every scene loads in order with the party carried in; a campaign starts; every stat block
/// entry places; every glyph key is drawn. The deck's warnings are kept.
fn engine_checks(
    dir: &Path,
    name: &str,
    adventure: &Adventure,
    ids: &HashMap<String, SceneIds>,
    report: &mut PackReport,
) {
    let warnings = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&warnings);
    // Line by line, as the TS check splits the engine's stderr.
    let sink = Box::new(move |message: &str| {
        for warning in message.split('\n').filter_map(|l| l.strip_prefix("deck: ")) {
            if let Ok(mut kept) = into.lock() {
                kept.push(warning.to_string());
            }
        }
    });
    let data = std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf());
    let result = Engine::spawn_with_log("pack-check", data, sink)
        .map_err(|e| e.to_string())
        .and_then(|engine| {
            let mut table = Table { engine, next: 0 };
            run_engine(&mut table, dir, name, adventure, ids, report)
        });
    if let Err(e) = result {
        report
            .problems
            .push(format!("the engine didn't start on the pack: {e}"));
    }
    if let Ok(kept) = warnings.lock() {
        report.warnings.extend(kept.iter().cloned());
    }
}

fn run_engine(
    table: &mut Table,
    dir: &Path,
    name: &str,
    adventure: &Adventure,
    ids: &HashMap<String, SceneIds>,
    report: &mut PackReport,
) -> Result<(), String> {
    let campaign = name == "campaign.json";
    let mut session = json!({"cmd": "new_session", "seed": 1});
    if let Some(site) = adventure.site.as_ref().filter(|_| !campaign) {
        session["site"] = serde_json::to_value(site).map_err(|e| e.to_string())?;
    }
    let started = table.dm(session)?;
    if started["ok"] != true || started["result"]["cmd"] != "new_session" {
        return Err(format!(
            "the engine refused a new session: {}",
            refusal(&started)
        ));
    }
    let party: Vec<&str> = adventure.party.iter().map(|p| p.handle.as_str()).collect();
    // The creature kinds the scenes place, as the seat names them: what a glyph key may be. A kind
    // the engine shows on a scene's load is read from it; one that only ever arrives later (a
    // spawn) is named from its stat block id, goblin_warrior as Goblin Warrior.
    let mut kinds: BTreeSet<String> = BTreeSet::new();
    let mut named: BTreeSet<String> = BTreeSet::new();
    let none = IndexMap::new();
    for (index, scene) in adventure.scenes.iter().enumerate() {
        let mut load = json!({"cmd": "load_scene", "scene_id": scene.id});
        if index > 0 {
            load["party"] = json!(party);
        }
        let loaded = table.dm(load)?;
        if loaded["ok"] != true {
            report.problems.push(format!(
                "the engine refused scene {}: {}",
                scene.id,
                refusal(&loaded)
            ));
            break;
        }
        report.loaded.push(scene.id.clone());
        let monsters = ids.get(&scene.id).map_or(&none, |d| &d.monsters);
        for c in table.creatures()? {
            if let Some(kind) = c["name"].as_str() {
                kinds.insert(kind.to_string());
            }
            if let Some(monster) = c["handle"].as_str().and_then(|h| monsters.get(h)) {
                named.insert(monster.clone());
            }
        }
    }
    let all_loaded = report.loaded.len() == adventure.scenes.len();
    // A living-world pack's campaign starts where the run starts it, on its start place's scene:
    // the engine checks the world, its deck, NPCs and every scene a journey can load (MAP-6, MAP-7).
    if campaign && all_loaded {
        // A start the table can't resolve still goes to the engine from the first scene, so the
        // engine says what is wrong with the campaign.
        let start = read_campaign(dir)
            .ok()
            .flatten()
            .map_or_else(|| adventure.scenes[0].id.clone(), |c| c.start_scene);
        let first = table.dm(json!({"cmd": "load_scene", "scene_id": start}))?;
        let started = if first["ok"] == true {
            table.dm(json!({"cmd": "start_campaign", "party": party}))?
        } else {
            first
        };
        if started["ok"] != true {
            report.problems.push(format!(
                "the engine refused the campaign: {}",
                refusal(&started)
            ));
        }
    }
    let placed: BTreeSet<&String> = ids.values().flat_map(|d| d.monsters.values()).collect();
    for monster in placed {
        if !named.contains(monster) {
            kinds.insert(kind_name(monster));
        }
    }
    // Every stat_blocks entry places, beside the party in the last scene: the engine knows the stat
    // block, the side and every item it carries (API-33). The next load would clear them.
    if all_loaded && !adventure.stat_blocks.is_empty() {
        let near = table
            .creatures()?
            .into_iter()
            .find(|c| c["handle"].as_str().is_some_and(|h| party.contains(&h)))
            .map(|c| c["position_ft"].clone());
        // A spot with no room says nothing about the entry: the next spot around the party is
        // tried, and an entry that finds room at none of them is a problem too. Offsets on the
        // ground, east-west and north-south (`z_ft` is up).
        let spots = [
            (30.0, 0.0),
            (-30.0, 0.0),
            (0.0, 30.0),
            (0.0, -30.0),
            (60.0, 0.0),
            (-60.0, 0.0),
        ];
        if let Some(near) = near {
            let at = |axis: &str| near[axis].as_f64().unwrap_or_default();
            for (i, entry) in adventure.stat_blocks.iter().enumerate() {
                let mut refused = Some("no spot near the party had room for it".to_string());
                for (dx, dy) in spots {
                    let mut place = json!({
                        "cmd": "place_creature",
                        "handle": format!("pack_check_{}", i + 1),
                        "monster": entry.monster,
                        "side": entry.side,
                        "at": {"kind": "point", "point": {
                            "x_ft": at("x_ft") + dx, "y_ft": at("y_ft") + dy, "z_ft": at("z_ft")
                        }},
                    });
                    // The authored name goes too: the engine checks it as the DM tool will send it.
                    if let Some(name) = &entry.name {
                        place["name"] = json!(name);
                    }
                    if let Some(carries) = &entry.carries {
                        place["carries"] =
                            serde_json::to_value(carries).map_err(|e| e.to_string())?;
                    }
                    let placed = table.dm(place)?;
                    if placed["ok"] != true && placed["error"]["reason"] == "no_room" {
                        continue;
                    }
                    // TS `placed.error?.message`: a refusal with no message is none.
                    refused = if placed["ok"] == true {
                        None
                    } else {
                        placed["error"]["message"].as_str().map(String::from)
                    };
                    break;
                }
                if let Some(refused) = refused {
                    report.problems.push(format!(
                        "stat_blocks {}: the engine refused it: {refused}",
                        entry.id
                    ));
                }
            }
        }
    }
    for entry in &adventure.stat_blocks {
        kinds.insert(kind_name(&entry.monster));
        if let Some(name) = &entry.name {
            kinds.insert(name.clone());
        }
    }
    // A glyph key that is no party handle and no kind any scene places would never be drawn (AGT-67).
    if all_loaded {
        let known: Vec<&str> = kinds.iter().map(String::as_str).collect();
        for key in adventure.glyphs.keys().filter(|k| *k != "_comment") {
            if !party.contains(&key.as_str()) && !kinds.contains(key) {
                report.problems.push(format!(
                    "glyphs {key}: no party handle, and no creature kind a scene places ({})",
                    known.join(", ")
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    /// Characters design §6.7 item 1 (MAP-47): a planted character fails each part.
    #[test]
    fn a_planted_character_fails_each_part_of_item_one() {
        let mill = crate::pack::studio().join("scenarios/the_silent_mill");
        let raw: crate::pack::json::Json =
            serde_json::from_str(&std::fs::read_to_string(mill.join("adventure.json")).unwrap())
                .unwrap();
        let mut adventure =
            crate::pack::adventure::parse(&crate::pack::text_scene::expand(&mill, &raw).raw)
                .unwrap();
        let root = std::env::temp_dir().join(format!("nat20-planted-{}", std::process::id()));
        let plant = |id: &str, header_name: &str, build: Option<(&str, &str)>, card: &str| {
            let dir = root.join(id);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("character.md"),
                format!("---\nname: {header_name}\n---\n\n{card}"),
            )
            .unwrap();
            if let Some((bid, name)) = build {
                std::fs::write(
                    dir.join("build.json"),
                    format!(r#"{{"id": "{bid}", "name": "{name}"}}"#),
                )
                .unwrap();
            }
        };
        let full = "# X\n\n## Goal\n## Temperament\n## Quirk\n## With the party\n## Voice\n## Talk and silence\n## Voice in Russian\n";
        plant("bren", "Bren", Some(("fighter_l2", "Bren")), full);
        // An archetype's section stands in for "Talk and silence" (AGT-186).
        plant(
            "torva",
            "Torva",
            None,
            &full.replace("## Talk and silence", "## What I play for"),
        );
        // Both sections at once are two rules for one voice.
        plant(
            "maren",
            "Marian",
            Some(("cleric_l2", "Maren")),
            &format!("{full}## What I play for\n"),
        );
        plant("ilsa", "Ilsa", Some(("barbarian_l2", "Ilsa")), "# Ilsa\n");
        for member in &mut adventure.party {
            member.card = Some(
                root.join(&member.handle)
                    .join("character.md")
                    .to_string_lossy()
                    .into_owned(),
            );
        }
        let mut found = Vec::new();
        character_checks_in(&root, &mill, &adventure, &mut |p| found.push(p));
        files_checks(&mill, &adventure, &mut |p| found.push(p));
        let has = |needle: &str| found.iter().any(|p| p.contains(needle));
        assert!(has("characters/torva has no build.json"), "{found:#?}");
        assert!(
            has("characters/maren: the header names Marian, the build Maren"),
            "{found:#?}"
        );
        assert!(
            has("builds ilsa from wizard_l2, and characters/ilsa is barbarian_l2"),
            "{found:#?}"
        );
        assert!(has("has no \"## Goal\" section"), "{found:#?}");
        assert!(
            has("ilsa") && has("has neither a \"## What I play for\" nor"),
            "{found:#?}"
        );
        assert!(
            !found
                .iter()
                .any(|p| p.contains("torva") && p.contains("neither")),
            "{found:#?}"
        );
        assert!(has("maren") && has("keep one"), "{found:#?}");
        assert!(!found.iter().any(|p| p.contains("bren")), "{found:#?}");

        // A character's own card that is gone fails the check, as it would fail the seat.
        let missing = root.join("nobody").join("character.md");
        adventure.party[0].card = Some(missing.to_string_lossy().into_owned());
        let mut found = Vec::new();
        files_checks(&mill, &adventure, &mut |p| found.push(p));
        assert!(
            found
                .iter()
                .any(|p| p.contains("nobody") && p.contains("can't be read")),
            "{found:#?}"
        );

        // A seat the first scene builds from no pregen, or doesn't place, is refused too.
        let pack = root.join("pack");
        std::fs::create_dir_all(pack.join("scenes")).unwrap();
        let first = &adventure.scenes[0].id;
        let mut scene: serde_json::Value =
            crate::pack::read_json(&mill.join("scenes").join(format!("{first}.json"))).unwrap();
        let creatures = scene["creatures"].as_array_mut().unwrap();
        let bren = creatures
            .iter_mut()
            .find(|c| c["handle"] == "bren")
            .unwrap();
        bren.as_object_mut().unwrap().remove("pregen");
        bren["monster"] = serde_json::json!("commoner");
        creatures.retain(|c| c["handle"] != "maren");
        std::fs::write(
            pack.join("scenes").join(format!("{first}.json")),
            scene.to_string(),
        )
        .unwrap();
        let mut found = Vec::new();
        character_checks_in(&root, &pack, &adventure, &mut |p| found.push(p));
        let has = |needle: &str| found.iter().any(|p| p.contains(needle));
        assert!(has("builds bren from no pregen"), "{found:#?}");
        assert!(has("places no maren"), "{found:#?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    use super::*;

    #[test]
    fn a_kind_is_named_from_its_stat_block_id() {
        assert_eq!(kind_name("goblin_warrior"), "Goblin Warrior");
        assert_eq!(kind_name("nat20_demo::giant_rat"), "Giant Rat");
        assert_eq!(kind_name("srd.wolf"), "Wolf");
    }

    #[test]
    fn duplicates_come_in_the_order_of_their_second_listing() {
        assert_eq!(duplicates(&["a", "b", "b", "a", "a"]), ["b", "a"]);
    }

    #[test]
    fn a_card_heading_is_a_line_of_two_hashes_and_a_space() {
        let found = headings("# Card\n## Goal  \n##Voice\n###  Quirk\n##   With the party\r\n");
        assert_eq!(
            found,
            BTreeSet::from(["Goal".to_string(), "With the party".to_string()])
        );
    }

    #[test]
    fn a_path_is_worked_out_on_its_text() {
        assert_eq!(lexical(Path::new("/a/b/../c/./d")), PathBuf::from("/a/c/d"));
    }
}
