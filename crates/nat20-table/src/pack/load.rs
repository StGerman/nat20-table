//! `pack load` (CON-60; design `docs/design/studio-content-root-design.md` §2): a pack loads the
//! way the table loads it, and the engine loads every scene in order with the party carried in.
//! What it reports is what breaks a game: a pack the table's reader refuses, a file a record names
//! that is not there, and an engine refusal. The pack check's other rules went with F21 (Stas,
//! 2026-12-11; decision 0124): a pack that does not load fails at load. nat20-studio's CI runs it
//! with no model.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use indexmap::IndexMap;
use nat20_api_contract::{Request, Response};
use nat20_api_server::Engine;
use nat20_api_server::adapter::game::check_ground_item;
use serde::Serialize;
use serde_json::{Value, json};

use super::adventure::Adventure;
use super::campaign::read_campaign;
use super::company;
use super::places::{pack_place_problems, scene_places};
use super::read::{PackText, pack_world, read_pack, skeleton_file, world_people};
use super::text_scene::{Blocks, TextScene, backticked, file_of};

/// What the load found in one pack.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LoadReport {
    /// The pack folder, as it was named.
    pub pack: String,
    /// The pack's title, once it reads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Scenes the engine loaded, in order.
    pub loaded: Vec<String>,
    /// What breaks a game: the reader's or the engine's refusals, and missing files.
    pub problems: Vec<String>,
    /// What the engine warns of and never refuses (MAP-11): its deck's `deck: ` lines.
    pub warnings: Vec<String>,
}

/// Loads the pack in `dir`: the table's reader, the files its records name, then the engine.
pub fn load_pack(dir: &Path) -> LoadReport {
    load_pack_with(dir, &super::characters::characters_dir())
}

/// [`load_pack`], the companions' cards and builds read in `characters`: a pack seated by role
/// is checked against them ([`company::problems`]).
pub(crate) fn load_pack_with(dir: &Path, characters: &Path) -> LoadReport {
    let mut report = LoadReport {
        pack: dir.display().to_string(),
        ..LoadReport::default()
    };
    let pack = match read_pack(dir) {
        Ok(pack) => pack,
        Err(e) => {
            report.problems.push(format!("the pack does not read: {e}"));
            return report;
        }
    };
    report.title = Some(pack.adventure.title.clone());
    report.problems = file_problems(&pack);
    report.problems.extend(matters_problems(&pack.adventure));
    report.problems.extend(company::problems(&pack, characters));
    let by_role = company::seated_by_role(&pack.text_scenes);
    if !by_role {
        seated_characters(dir, &pack.adventure, &mut report.problems);
    }
    // The table reads each seat's card before play (`live.rs`); one that is missing stops it.
    for seat in &pack.adventure.party {
        if let Some(card) = &seat.card
            && let Err(e) = std::fs::read_to_string(dir.join(card))
        {
            report.problems.push(format!(
                "party {}'s card {card} does not read: {e}",
                seat.handle
            ));
        }
    }
    if !skeleton_file(dir).ends_with("campaign.json") {
        let text: Vec<&str> = pack.text_scenes.keys().map(String::as_str).collect();
        report
            .problems
            .extend(route_problems(&pack.adventure, &text));
    }
    if report.problems.is_empty() {
        engine_load(&pack, by_role.then_some(characters), &mut report);
    }
    report
}

/// Every scene says what in it is worth having and for whom (rule R6 of
/// `docs/design/trust-the-narrator-design.md`): the line by which the Narrator carries it to where
/// the party went.
fn matters_problems(adventure: &Adventure) -> Vec<String> {
    let silent = adventure.scenes.iter().filter(|s| s.matters.is_none());
    silent
        .map(|s| {
            format!(
                "scene {} has no matters: one line on what in it is worth having, and for whom",
                s.id
            )
        })
        .collect()
}

/// Every way through the skeleton goes on to its end (MAP-64). Every exit names a scene of the
/// skeleton; a scene with no exit is the last one, or a text scene (`text`), whose ways out are
/// in its text. A scene loads once a run (`DmTools::load_scene`), so a route that comes to a
/// scene whose every exit leads back to a scene it played is stuck there: the Mill's back door
/// once came to the storeroom after the cellar, and its one exit was the cellar. Each stuck scene
/// is named once, with the first route that strands the party in it.
pub fn route_problems(adventure: &Adventure, text: &[&str]) -> Vec<String> {
    fn walk<'a>(
        adventure: &'a Adventure,
        route: &mut Vec<&'a str>,
        stuck: &mut indexmap::IndexMap<&'a str, String>,
    ) {
        let Some(&at) = route.last() else { return };
        let Some(scene) = adventure.scenes.iter().find(|s| s.id == at) else {
            return;
        };
        let open: Vec<&str> = scene
            .exits
            .iter()
            .map(|e| e.to.as_str())
            .filter(|to| !route.contains(to))
            .collect();
        if open.is_empty() && !scene.exits.is_empty() {
            stuck.entry(at).or_insert_with(|| route.join(" → "));
            return;
        }
        for to in open {
            route.push(to);
            walk(adventure, route, stuck);
            route.pop();
        }
    }
    let Some(first) = adventure.scenes.first() else {
        return Vec::new();
    };
    let last = adventure.scenes.last().map(|s| s.id.as_str());
    let mut problems = Vec::new();
    for scene in &adventure.scenes {
        for exit in &scene.exits {
            if !adventure.scenes.iter().any(|s| s.id == exit.to) {
                problems.push(format!(
                    "scene {} has an exit to {}, which is no scene of the skeleton",
                    scene.id, exit.to
                ));
            }
        }
        if scene.exits.is_empty()
            && Some(scene.id.as_str()) != last
            && !text.contains(&scene.id.as_str())
        {
            problems.push(format!(
                "scene {} has no exit and is not the last scene: end_adventure waits for {}",
                scene.id,
                last.unwrap_or_default()
            ));
        }
    }
    if !problems.is_empty() {
        return problems;
    }
    let mut stuck = indexmap::IndexMap::new();
    walk(adventure, &mut vec![first.id.as_str()], &mut stuck);
    problems.extend(stuck.into_iter().map(|(scene, route)| {
        format!(
            "scene {scene} has no way on along the route {route}: a scene loads once a run, and its every exit leads to a scene played already"
        )
    }));
    problems
}

/// Every person an NPC names is in the world's people file, and every file a record names is
/// there and servable: a person's portrait, a place's pictures and plans, and the rest of the
/// world's place rules (MAP-39), whose refusals would break a scene at the table.
fn file_problems(pack: &PackText) -> Vec<String> {
    let (dir, adventure) = (pack.dir.as_path(), &pack.adventure);
    let mut problems = Vec::new();
    let world = pack_world(dir, adventure);
    let people = match world_people(dir, adventure) {
        Ok(people) => people,
        Err(e) => return vec![format!("the world's people file does not read: {e}")],
    };
    for npc in &adventure.npcs {
        let Some(person) = &npc.person else { continue };
        if world.is_none() {
            problems.push(format!(
                "npc {} names person {person}, and the pack plays in no world",
                npc.id
            ));
        } else if !people.contains_key(person) {
            problems.push(format!(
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
            // The art route serves only a plain lowercase `.jpg` name (`art.rs`).
            let plain = portrait.strip_suffix(".jpg").is_some_and(|stem| {
                !stem.is_empty()
                    && stem.bytes().all(|b| {
                        b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-'
                    })
            });
            if !plain {
                let quoted = serde_json::to_string(portrait).unwrap_or_default();
                problems.push(format!(
                    "person {}'s portrait {quoted} is not a plain .jpg file name",
                    person.id
                ));
            } else if !world.join("portraits").join(portrait).is_file() {
                problems.push(format!(
                    "person {}'s portrait portraits/{portrait} is missing",
                    person.id
                ));
            }
        }
    }
    let names = people.keys().cloned().collect();
    problems.extend(
        pack.text_scenes
            .values()
            .flat_map(|scene| variant_problems(adventure, scene)),
    );
    problems.extend(person_problems(adventure, &pack.text_scenes));
    problems.extend(find_problems(&pack.text_scenes));
    let scenes = scene_places(adventure, &pack.text_scenes);
    problems.extend(pack_place_problems(dir, world.as_deref(), &scenes, &names));
    problems
}

/// Everybody who stands at a text scene's opening has a `stat_block` of the pack's list: without one the
/// Narrator stands them as whatever entry it picks, with that creature's Hit Points (MAP-71).
fn person_problems(adventure: &Adventure, scenes: &IndexMap<String, TextScene>) -> Vec<String> {
    let listed = |entry: &str| adventure.stat_blocks.iter().any(|b| b.id == entry);
    let has_block = |person: &String| {
        let npc = adventure.npcs.iter().find(|n| n.id == *person);
        npc.and_then(|n| n.stat_block.as_deref())
            .is_some_and(listed)
    };
    let without: BTreeSet<&String> = scenes
        .values()
        .flat_map(|s| &s.header.here)
        .filter(|p| !has_block(p))
        .collect();
    let said = |p| {
        format!(
            "npc {p} stands at a scene's opening and names no entry of the pack's stat_blocks as stat_block"
        )
    };
    without.into_iter().map(said).collect()
}

/// Every find of a text scene is a thing the engine can lay on the ground (MAP-73).
fn find_problems(scenes: &IndexMap<String, TextScene>) -> Vec<String> {
    let mut out = Vec::new();
    for scene in scenes.values() {
        for find in &scene.header.finds {
            if let Err(why) = check_ground_item(&find.item) {
                out.push(format!("{} finds {}: {why}", file_of(&scene.id), find.item));
            }
        }
    }
    out
}

/// A scene's variants against the pack's creature list (API-98, rule V1): each entry a variant
/// stands is in `stat_blocks`, and the prose names, in backticks, no other entry: not in a
/// variant's part, where it would be a third kind, and none at all outside those parts, where the
/// Narrator would read it on every visit. The entry of a person of `here` or `later` is free.
fn variant_problems(adventure: &Adventure, scene: &TextScene) -> Vec<String> {
    let header = &scene.header;
    if header.stands.is_empty() {
        return Vec::new();
    }
    let listed = |entry: &str| adventure.stat_blocks.iter().any(|b| b.id == entry);
    let of_person = |entry: &str| {
        adventure.npcs.iter().any(|n| {
            n.stat_block.as_deref() == Some(entry)
                && (header.here.contains(&n.id) || header.later.contains(&n.id))
        })
    };
    let at = file_of(&scene.id);
    let mut out = Vec::new();
    for (variant, entries) in &header.stands {
        for entry in entries.iter().filter(|e| !listed(e)) {
            out.push(format!(
                "{at} stands.{variant}: {entry} is no entry of the pack's stat_blocks"
            ));
        }
    }
    let strays = |prose: &str, entries: &[String]| -> Vec<String> {
        backticked(prose)
            .into_iter()
            .filter(|id| listed(id) && !entries.contains(id) && !of_person(id))
            .collect()
    };
    let blocks = Blocks::of(&scene.prose);
    for (variant, part) in &blocks.variants {
        let entries = header.stands.get(variant).map_or(&[][..], Vec::as_slice);
        for entry in strays(part, entries) {
            out.push(format!(
                "{at}: the part of {variant} names {entry}, which stands.{variant} does not list"
            ));
        }
    }
    for entry in strays(&blocks.rest, &[]) {
        out.push(format!(
            "{at} names {entry} outside its variants' parts, so every visit would have it"
        ));
    }
    out
}

/// Every character the world's table seats (a card given as an absolute path, MAP-47) has a
/// build that reads, and the pack's first scene builds that seat from it: else the table can't
/// cast the seat (characters design §6.7 item 1).
fn seated_characters(dir: &Path, adventure: &Adventure, problems: &mut Vec<String>) {
    let root = super::characters::characters_dir();
    let seated = adventure.party.iter().filter(|p| {
        p.card
            .as_deref()
            .is_some_and(|c| Path::new(c).is_absolute())
    });
    let first: Option<Value> = adventure
        .scenes
        .first()
        .and_then(|s| super::read_json(&dir.join("scenes").join(format!("{}.json", s.id))).ok());
    for seat in seated {
        let id = seat.handle.as_str();
        let build_id = match super::characters::read_character_in(&root, id) {
            Ok(c) => match c.build {
                Some((build_id, _)) => build_id,
                None => {
                    problems.push(format!("characters/{id} has no build.json that reads"));
                    continue;
                }
            },
            Err(e) => {
                problems.push(e);
                continue;
            }
        };
        let Some(scene) = &first else { continue };
        let creature = scene["creatures"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| c["handle"] == id);
        match creature.map(|c| c["pregen"].as_str()) {
            None => problems.push(format!(
                "the first scene places no {id}, whom the table seats"
            )),
            Some(pregen) if pregen != Some(build_id.as_str()) => problems.push(format!(
                "the first scene builds {id} from {}, and characters/{id} is {build_id}",
                pregen.unwrap_or("no pregen")
            )),
            Some(_) => {}
        }
    }
}

/// The engine of one load: DM commands as JSON, answers as JSON.
struct Table {
    engine: Engine,
    next: u64,
}

impl Table {
    /// Sends one DM command, given as its JSON fields; a command the wire types refuse is refused
    /// like any other.
    fn dm(&mut self, command: Value) -> Result<Value, String> {
        self.next += 1;
        let mut request = json!({"v": 1, "id": format!("pack-load-{}", self.next), "viewer": "dm"});
        if let (Value::Object(r), Value::Object(c)) = (&mut request, command) {
            r.extend(c);
        }
        let request: Request = match serde_json::from_value(request) {
            Ok(request) => request,
            Err(e) => return Ok(json!({"ok": false, "error": {"message": e.to_string()}})),
        };
        let response: Response = self.engine.call(request).map_err(|e| e.to_string())?;
        serde_json::to_value(response).map_err(|e| e.to_string())
    }

    /// Where the first party member stands; none when the engine does not say.
    fn party_spot(&mut self, party: &[&str]) -> Result<Option<Value>, String> {
        let r = self.dm(json!({"cmd": "get_state"}))?;
        if r["ok"] != true || r["result"]["state"]["view"] != "dm" {
            return Err(format!("the engine refused its state: {}", refusal(&r)));
        }
        Ok(r["result"]["state"]["creatures"]
            .as_array()
            .and_then(|all| {
                all.iter()
                    .find(|c| c["handle"].as_str().is_some_and(|h| party.contains(&h)))
            })
            .map(|c| c["position_ft"].clone()))
    }
}

/// The error message of a refused response.
fn refusal(r: &Value) -> String {
    r["error"]["message"]
        .as_str()
        .unwrap_or("undefined")
        .to_string()
}

/// Every scene loads in order with the party carried in, or in a pack seated by role with the
/// party each route joins ([`routes`]); a campaign starts; every stat block entry places. The
/// deck's warnings are kept.
fn engine_load(pack: &PackText, by_role: Option<&Path>, report: &mut LoadReport) {
    let (dir, adventure) = (pack.dir.as_path(), &pack.adventure);
    let warnings = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&warnings);
    let sink = Box::new(move |message: &str| {
        for warning in message.split('\n').filter_map(|l| l.strip_prefix("deck: ")) {
            if let Ok(mut kept) = into.lock() {
                kept.push(warning.to_string());
            }
        }
    });
    let data = std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf());
    let result = Engine::spawn_with_log("pack-load", data, sink)
        .map_err(|e| e.to_string())
        .and_then(|engine| {
            let table = &mut Table { engine, next: 0 };
            match by_role {
                Some(characters) => routes::run(table, pack, characters, report),
                None => run(table, dir, adventure, report),
            }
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

/// Starts the load's session, at the pack's site when it has one and no campaign.
fn new_session(table: &mut Table, adventure: &Adventure, campaign: bool) -> Result<(), String> {
    let mut session = json!({"cmd": "new_session", "seed": 1});
    if let Some(site) = adventure.site.as_ref().filter(|_| !campaign) {
        session["site"] = serde_json::to_value(site).map_err(|e| e.to_string())?;
    }
    let started = table.dm(session)?;
    if started["ok"] != true {
        return Err(format!(
            "the engine refused a new session: {}",
            refusal(&started)
        ));
    }
    Ok(())
}

fn run(
    table: &mut Table,
    dir: &Path,
    adventure: &Adventure,
    report: &mut LoadReport,
) -> Result<(), String> {
    let campaign = skeleton_file(dir).ends_with("campaign.json");
    new_session(table, adventure, campaign)?;
    let party: Vec<&str> = adventure.party.iter().map(|p| p.handle.as_str()).collect();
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
            return Ok(());
        }
        report.loaded.push(scene.id.clone());
    }
    // A living-world pack's campaign starts on its start place's scene: the engine checks the
    // world, its deck, its NPCs and every scene a journey can load (MAP-6, MAP-7).
    if campaign {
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
    place_stat_blocks(table, adventure, &party, report)
}

/// Every `stat_blocks` entry places beside the party in the last scene loaded: the engine knows
/// its stat block, side and every item it carries (API-33). A spot with no room says nothing
/// about the entry, so the next one around the party is tried.
fn place_stat_blocks(
    table: &mut Table,
    adventure: &Adventure,
    party: &[&str],
    report: &mut LoadReport,
) -> Result<(), String> {
    if adventure.stat_blocks.is_empty() {
        return Ok(());
    }
    let Some(near) = table.party_spot(party)? else {
        report.problems.push(
            "stat_blocks: no party member stands in the last scene to place them beside".into(),
        );
        return Ok(());
    };
    let at = |axis: &str| near[axis].as_f64().unwrap_or_default();
    let spots = [
        (30.0, 0.0),
        (-30.0, 0.0),
        (0.0, 30.0),
        (0.0, -30.0),
        (60.0, 0.0),
        (-60.0, 0.0),
    ];
    for (i, entry) in adventure.stat_blocks.iter().enumerate() {
        let mut refused = Some("no spot near the party had room for it".to_string());
        for (dx, dy) in spots {
            let mut place = json!({
                "cmd": "place_creature",
                "handle": format!("pack_load_{}", i + 1),
                "monster": entry.monster,
                "side": entry.side,
                "at": {"kind": "point", "point": {
                    "x_ft": at("x_ft") + dx, "y_ft": at("y_ft") + dy, "z_ft": at("z_ft")
                }},
            });
            if let Some(name) = &entry.name {
                place["name"] = json!(name);
            }
            if let Some(carries) = &entry.carries {
                place["carries"] = serde_json::to_value(carries).map_err(|e| e.to_string())?;
            }
            if let Some(hurt) = &entry.hurt {
                place["hurt"] = json!(hurt);
            }
            let placed = table.dm(place)?;
            if placed["ok"] != true && placed["error"]["reason"] == "no_room" {
                continue;
            }
            refused = (placed["ok"] != true).then(|| refusal(&placed));
            break;
        }
        if let Some(refused) = refused {
            report.problems.push(format!(
                "stat_blocks {}: the engine refused it: {refused}",
                entry.id
            ));
        }
    }
    Ok(())
}

mod routes;

#[cfg(test)]
pub(crate) use routes::TrialHeroes;

#[cfg(test)]
mod tests {
    use super::*;

    /// Every pack in the content root loads, with no problem.
    #[test]
    fn every_pack_loads() {
        let scenarios = crate::pack::studio().join("scenarios");
        let mut packs: Vec<_> = std::fs::read_dir(&scenarios)
            .expect("scenarios/")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect();
        packs.sort();
        assert!(!packs.is_empty());
        for pack in packs {
            let report = load_pack(&pack);
            assert!(report.problems.is_empty(), "{report:#?}");
            assert!(report.warnings.is_empty(), "{report:#?}");
            assert!(!report.loaded.is_empty(), "{report:#?}");
        }
    }

    /// A copy of the Mill in the temp folder whose yard is a text scene of two variants, with
    /// `yard` in place of the header's `stands` and the prose; what loading it finds.
    fn mill_with_yard(name: &str, yard: &str) -> LoadReport {
        let root =
            std::env::temp_dir().join(format!("nat20-variants-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("scenarios/the_silent_mill");
        let studio = crate::pack::studio();
        copy(&studio.join("scenarios/the_silent_mill"), &dir);
        for folder in ["lore", "worlds"] {
            std::os::unix::fs::symlink(studio.join(folder), root.join(folder)).expect("linked");
        }
        let file = dir.join("adventure.json");
        let mut mill: Value = crate::pack::read_json(&file).expect("the Mill");
        mill["format_version"] = json!(2);
        mill["stat_blocks"] = json!([
            {"id": "grey_wolf", "monster": "wolf"},
            {"id": "hill_goblin", "monster": "goblin_warrior"},
            {"id": "cellar_rat", "monster": "giant_rat"},
        ]);
        let scenes = mill["scenes"].as_array_mut().expect("the scenes");
        let at = scenes.iter().position(|s| s["id"] == "s3_mill_yard");
        scenes[at.expect("the yard")] = json!({"id": "s3_mill_yard"});
        std::fs::write(&file, mill.to_string()).expect("the skeleton");
        let text = format!(
            "---\nplace: mill_yard\ntitle: The mill yard\nmatters: Snitt, alive.\nlater: [snitt]\n{yard}"
        );
        std::fs::write(dir.join("scenes/s3_mill_yard.md"), text).expect("the yard");
        if let Ok(adventure) = crate::pack::read::read_skeleton(&dir) {
            let world = pack_world(&dir, &adventure).expect("the world");
            let text = crate::pack::read::read_text_scenes(&dir).expect("the yard reads");
            crate::pack::places::write_pack_places(&dir, &world, &scene_places(&adventure, &text))
                .expect("the scene files");
        }
        let report = load_pack(&dir);
        std::fs::remove_dir_all(&root).expect("removed");
        report
    }

    fn copy(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).expect("the folder");
        for entry in std::fs::read_dir(from).expect("the pack") {
            let entry = entry.expect("a file").path();
            let to = to.join(entry.file_name().expect("a name"));
            if entry.is_dir() {
                copy(&entry, &to);
            } else {
                std::fs::copy(&entry, &to).expect("copied");
            }
        }
    }

    /// A find is an item the engine can lay, at an anchor of the scene's place (MAP-73).
    #[test]
    fn a_find_names_a_thing_and_an_anchor_that_are_there() {
        let yard = |finds: &str| format!("finds: [{finds}]\n---\n\nA kennel.\n");
        let good = mill_with_yard("find", &yard("{ item: hat_of_disguise, at: kennel }"));
        assert_eq!(good.problems, Vec::<String>::new());
        assert!(
            good.loaded.contains(&"s3_mill_yard".to_string()),
            "{good:?}"
        );
        let bad = mill_with_yard(
            "no-find",
            &yard("{ item: hat_of_lies, at: kennel }, { item: wolf_bite, at: moon }"),
        );
        assert_eq!(
            bad.problems,
            [
                "scenes/s3_mill_yard.md finds hat_of_lies: There is no item hat_of_lies.",
                "scenes/s3_mill_yard.md finds wolf_bite: wolf_bite is part of a creature's stat block, not a thing that can lie on the ground.",
                "scene s3_mill_yard has a find at moon, which place mill_yard doesn't have",
            ]
        );
    }

    /// A pack with a scene of two variants loads, the engine rolling between them (API-98).
    #[test]
    fn a_scene_with_variants_loads() {
        let report = mill_with_yard(
            "good",
            "stands:\n  wolves: [grey_wolf]\n  band: [hill_goblin, grey_wolf]\n---\n\n**Who is here: wolves**\n\nTwo wolves (`grey_wolf`).\n\n**Who is here: band**\n\nA goblin (`hill_goblin`) and a wolf (`grey_wolf`).\n",
        );
        assert_eq!(report.problems, Vec::<String>::new());
        assert!(report.loaded.contains(&"s3_mill_yard".to_string()));
    }

    /// Rule V1 against the pack's creature list, and the reader's own refusal through the load.
    #[test]
    fn a_variant_names_only_what_it_lists_and_the_pack_has() {
        let report = mill_with_yard(
            "stray",
            "stands:\n  wolves: [grey_wolf, bear]\n---\n\nA rat (`cellar_rat`) runs by.\n\n**Who is here: wolves**\n\nWolves (`grey_wolf`) and a goblin (`hill_goblin`).\n",
        );
        assert_eq!(
            report.problems,
            [
                "scenes/s3_mill_yard.md stands.wolves: bear is no entry of the pack's stat_blocks",
                "scenes/s3_mill_yard.md: the part of wolves names hill_goblin, which stands.wolves does not list",
                "scenes/s3_mill_yard.md names cellar_rat outside its variants' parts, so every visit would have it",
            ]
        );
        let report = mill_with_yard(
            "third",
            "stands:\n  all: [grey_wolf, hill_goblin, cellar_rat]\n---\n\n**Who is here: all**\n\nAll.\n",
        );
        assert_eq!(
            report.problems,
            [
                "the pack does not read: scenes/s3_mill_yard.md stands.all: 3 kinds of creature, and 2 is the most"
            ]
        );
    }

    /// The Yellow Flag as it was first played (MAP-71): its girl named no stat block, so the
    /// Narrator stood her as a weretiger.
    #[test]
    fn a_person_who_stands_at_an_opening_has_a_stat_block() {
        let dir = crate::pack::studio().join("scenarios/the_yellow_flag");
        let mut adventure = crate::pack::read::read_skeleton(&dir).expect("the quest reads");
        let scenes = crate::pack::read::read_text_scenes(&dir).expect("its scenes read");
        assert_eq!(person_problems(&adventure, &scenes), Vec::<String>::new());
        let girl = adventure.npcs.iter_mut().find(|n| n.id == "loras_girl");
        girl.expect("the girl").stat_block = None;
        assert_eq!(
            person_problems(&adventure, &scenes),
            [
                "npc loras_girl stands at a scene's opening and names no entry of the pack's stat_blocks as stat_block"
            ]
        );
    }

    /// The Mill as it stood on 2026-12-19 (MAP-64): its back door went road, cellar, yard,
    /// storeroom, and the storeroom's one exit was the cellar. The route check names it; with
    /// the storeroom's way home after the cellar, every route goes on to the end.
    #[test]
    fn a_route_that_comes_back_to_a_played_scene_is_stuck() {
        let pack = crate::pack::studio().join("scenarios/the_silent_mill");
        let mut adventure = crate::pack::read::read_skeleton(&pack).expect("the Mill reads");
        assert_eq!(route_problems(&adventure, &[]), Vec::<String>::new());
        let storeroom = adventure
            .scenes
            .iter_mut()
            .find(|s| s.id == "s4_captured_goblin")
            .expect("the storeroom");
        storeroom.exits.retain(|e| e.to == "s5_mill_cellar");
        assert_eq!(
            route_problems(&adventure, &[]),
            vec![
                "scene s4_captured_goblin has no way on along the route s1_village_green → s2_mill_road → s5_mill_cellar → s3_mill_yard → s4_captured_goblin: a scene loads once a run, and its every exit leads to a scene played already"
            ]
        );
    }

    /// A scene that doesn't say what matters in it is named (MAP-105).
    #[test]
    fn a_scene_says_what_matters_in_it() {
        let pack = crate::pack::studio().join("scenarios/the_silent_mill");
        let mut adventure = crate::pack::read::read_skeleton(&pack).expect("the Mill reads");
        assert_eq!(matters_problems(&adventure), Vec::<String>::new());
        adventure.scenes[1].matters = None;
        assert_eq!(
            matters_problems(&adventure),
            [
                "scene s2_mill_road has no matters: one line on what in it is worth having, and for whom"
            ]
        );
    }

    /// An exit to a scene the skeleton doesn't have, and a scene with no exit that is not the
    /// last, are named before any route is walked (Copilot on table #869).
    #[test]
    fn a_lost_exit_and_a_dead_end_are_named() {
        let pack = crate::pack::studio().join("scenarios/the_silent_mill");
        let mut adventure = crate::pack::read::read_skeleton(&pack).expect("the Mill reads");
        let storeroom = adventure
            .scenes
            .iter_mut()
            .find(|s| s.id == "s4_captured_goblin")
            .expect("the storeroom");
        storeroom.exits.retain(|e| e.to == "s6_wrap_up");
        storeroom.exits[0].to = "s6_wrapup".into();
        assert_eq!(
            route_problems(&adventure, &[]),
            vec![
                "scene s4_captured_goblin has an exit to s6_wrapup, which is no scene of the skeleton"
            ]
        );
        let storeroom = adventure
            .scenes
            .iter_mut()
            .find(|s| s.id == "s4_captured_goblin")
            .expect("the storeroom");
        storeroom.exits.clear();
        let dead_end = "scene s4_captured_goblin has no exit and is not the last scene: end_adventure waits for s6_wrap_up";
        assert_eq!(route_problems(&adventure, &[]), vec![dead_end]);
        // A text scene's ways out are in its text.
        assert_eq!(
            route_problems(&adventure, &["s4_captured_goblin"]),
            Vec::<String>::new()
        );
    }

    /// A pack whose skeleton is missing does not read, and says so.
    #[test]
    fn a_pack_that_does_not_read_says_so() {
        let dir = std::env::temp_dir().join(format!("nat20-pack-load-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let report = load_pack(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(report.problems[0].starts_with("the pack does not read"));
    }
}
