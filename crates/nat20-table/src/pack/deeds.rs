//! Outcome deeds and markers (TS `game/src/play/deeds.ts`; design `docs/design/m13-system-design.md`
//! §4.2 rule 9, AGT-104), read from pack data. A deed `d` is an outcome if, at some source that
//! writes it, another outcome of that source writes at least one deed and does not write `d`;
//! otherwise it is a marker. A card's outcomes are its choices and each check branch under them; a
//! scene check's are its success and its failure; a fight's are its `on_end` rules; a text
//! scene's written endings are the ways out of it. A death deed
//! (`killed_<npc>`) is no alternative to them, so it is never a source here and stays a marker
//! until something writes a counterpart.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use nat20_api_contract::SceneEnding;
use serde_json::Value;

use super::campaign::world_dir;
use super::read::read_text_scenes;
use super::read_json;

/// One place that writes deeds, with the deeds each of its outcomes writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeedSource {
    /// `card <id>`, `check <scene>/<id>`, `fight <scene>/<id>`, `ending <scene>` or
    /// `death <where>`.
    pub source: String,
    /// The deeds of each outcome.
    pub outcomes: Vec<BTreeSet<String>>,
}

/// Every deed the sources write, sorted (rule 9).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeedKinds {
    /// Deeds one outcome writes and another does not.
    pub outcomes: BTreeSet<String>,
    /// The rest.
    pub markers: BTreeSet<String>,
}

/// The `.json` files of `dir`, by name; none when there is nothing there. A path there that is
/// no readable folder is an error, as Node's `readdirSync` throws.
pub(crate) fn json_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    if !dir.exists() {
        return Ok(vec![]);
    }
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    Ok(files)
}

fn list(value: Option<&Value>) -> &[Value] {
    value.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

fn text(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// Every set of deeds a list of effects can write: one per way through its checks.
pub fn effect_outcomes(effects: &[Value]) -> Vec<BTreeSet<String>> {
    let mut paths = vec![BTreeSet::new()];
    for e in effects {
        match e.get("do").and_then(Value::as_str) {
            Some("remember") => {
                if let Some(deed) = text(e.get("deed")) {
                    for p in &mut paths {
                        p.insert(deed.to_string());
                    }
                }
            }
            Some("check") => {
                let branches: Vec<BTreeSet<String>> = effect_outcomes(list(e.get("success")))
                    .into_iter()
                    .chain(effect_outcomes(list(e.get("failure"))))
                    .collect();
                paths = paths
                    .iter()
                    .flat_map(|p| branches.iter().map(move |b| p.union(b).cloned().collect()))
                    .collect();
            }
            _ => {}
        }
    }
    paths
}

/// The death deeds a list of effects can write: `killed_<npc>` for each named monster of a fight.
fn effect_deaths(effects: &[Value]) -> Vec<String> {
    effects
        .iter()
        .flat_map(|e| {
            let fight = if e.get("do").and_then(Value::as_str) == Some("fight") {
                list(e.get("monsters"))
                    .iter()
                    .filter_map(|m| text(m.get("npc")).map(|npc| format!("killed_{npc}")))
                    .collect()
            } else {
                vec![]
            };
            fight
                .into_iter()
                .chain(effect_deaths(list(e.get("success"))))
                .chain(effect_deaths(list(e.get("failure"))))
        })
        .collect()
}

/// A death deed as a source of its own: one outcome, so it is a marker (rule 9).
fn death(deed: String, at: &str) -> DeedSource {
    DeedSource {
        source: format!("death {at}"),
        outcomes: vec![BTreeSet::from([deed])],
    }
}

/// The world map a pack plays on: its campaign's `world.map`, or its adventure's `site.map`.
pub fn pack_map(pack: &Path) -> Result<Option<String>, String> {
    let map = |file: PathBuf, key: &str| -> Result<Option<String>, String> {
        let json: Value = read_json(&file)?;
        Ok(json[key]["map"].as_str().map(String::from))
    };
    let campaign = pack.join("campaign.json");
    if campaign.exists() {
        return map(campaign, "world");
    }
    let adventure = pack.join("adventure.json");
    if adventure.exists() {
        return map(adventure, "site");
    }
    Ok(None)
}

/// The sources of one deck folder.
pub(crate) fn deck_sources(dir: &Path) -> Result<Vec<DeedSource>, String> {
    let mut out = Vec::new();
    for file in json_files(&dir.join("deck"))? {
        let deck: Value = read_json(&file)?;
        let cards = deck["cards"]
            .as_array()
            .ok_or_else(|| format!("{}: no cards list", file.display()))?;
        for card in cards {
            let id = card["id"].as_str().unwrap_or_default();
            let choices = list(card.get("choices"));
            out.push(DeedSource {
                source: format!("card {id}"),
                outcomes: choices
                    .iter()
                    .flat_map(|c| effect_outcomes(list(c.get("effects"))))
                    .collect(),
            });
            for deed in choices
                .iter()
                .flat_map(|c| effect_deaths(list(c.get("effects"))))
            {
                out.push(death(deed, &format!("card {id}")));
            }
        }
    }
    Ok(out)
}

/// The deeds a list of scene consequences remembers.
fn remembered(consequences: Option<&Value>) -> BTreeSet<String> {
    list(consequences)
        .iter()
        .filter(|c| c["kind"] == "remember")
        .filter_map(|c| text(c.get("deed")).map(String::from))
        .collect()
}

/// A scene's written endings (API-79) as one source, each a way out. None when no ending writes a
/// deed.
fn ending_source(scene: &str, endings: &[SceneEnding]) -> Option<DeedSource> {
    endings
        .iter()
        .any(|e| e.remember.is_some())
        .then(|| DeedSource {
            source: format!("ending {scene}"),
            outcomes: endings
                .iter()
                .map(|e| e.remember.iter().cloned().collect())
                .collect(),
        })
}

/// The sources of a pack's scenes: its checks, its fights and its loading.
pub(crate) fn scene_sources(pack: &Path) -> Result<Vec<DeedSource>, String> {
    let mut out = Vec::new();
    let text_scenes = read_text_scenes(pack)?;
    for file in json_files(&pack.join("scenes"))? {
        let scene = file
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let s: Value = read_json(&file)?;
        let spawned = list(s.get("spawns"))
            .iter()
            .flat_map(|sp| list(sp.get("creatures")));
        for npc in list(s.get("creatures"))
            .iter()
            .chain(spawned)
            .filter_map(|c| text(c.get("npc")))
        {
            out.push(death(format!("killed_{npc}"), &format!("{scene}/{npc}")));
        }
        for c in list(s.get("checks")) {
            let id = c["id"].as_str().unwrap_or_default();
            out.push(DeedSource {
                source: format!("check {scene}/{id}"),
                outcomes: vec![
                    remembered(c.get("on_success")),
                    remembered(c.get("on_failure")),
                ],
            });
        }
        // What the scene's loading writes: one outcome, so each is a marker (rule 9).
        let loaded: BTreeSet<String> = list(s.get("on_load"))
            .iter()
            .filter_map(|d| d.as_str().map(String::from))
            .collect();
        if !loaded.is_empty() {
            out.push(DeedSource {
                source: format!("load {scene}"),
                outcomes: vec![loaded],
            });
        }
        // A text scene's file is written from its header, which is read below.
        if !text_scenes.contains_key(&scene) {
            let written: Vec<SceneEnding> = list(s.get("endings"))
                .iter()
                .map(|e| serde_json::from_value(e.clone()))
                .collect::<Result<_, _>>()
                .map_err(|e| format!("{}: endings: {e}", file.display()))?;
            out.extend(ending_source(&scene, &written));
        }
        for e in list(s.get("encounters")) {
            let rules = list(e.get("on_end"));
            if rules.is_empty() {
                continue;
            }
            let id = e["id"].as_str().unwrap_or_default();
            out.push(DeedSource {
                source: format!("fight {scene}/{id}"),
                outcomes: rules
                    .iter()
                    .map(|r| {
                        r["remember"]
                            .as_str()
                            .map(String::from)
                            .into_iter()
                            .collect()
                    })
                    .collect(),
            });
        }
    }
    // A text scene's deeds are in its header (MAP-45): its fight's rules, its people and its
    // written endings.
    for scene in text_scenes.values() {
        for npc in &scene.header.here {
            out.push(death(
                format!("killed_{npc}"),
                &format!("{}/{npc}", scene.id),
            ));
        }
        if !scene.header.on_end.is_empty() {
            out.push(DeedSource {
                source: format!("fight {}", scene.id),
                outcomes: scene
                    .header
                    .on_end
                    .iter()
                    .map(|r| BTreeSet::from([r.remember.clone()]))
                    .collect(),
            });
        }
        out.extend(ending_source(&scene.id, &scene.header.endings));
    }
    Ok(out)
}

/// The packs beside `pack` (its sibling folders, `pack` among them) that play on `map`, by name.
pub(crate) fn packs_on(pack: &Path, map: &str) -> Result<Vec<PathBuf>, String> {
    let root = lexical(&std::path::absolute(pack).map_err(|e| format!("{}: {e}", pack.display()))?)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let mut packs = Vec::new();
    for entry in std::fs::read_dir(&root).map_err(|e| format!("{}: {e}", root.display()))? {
        let dir = entry.map_err(|e| e.to_string())?.path();
        if pack_map(&dir)?.as_deref() == Some(map) {
            packs.push(dir);
        }
    }
    packs.sort();
    Ok(packs)
}

/// Every deed source on the world `pack` plays on: the world's deck, and the decks and scenes of
/// every pack beside `pack` on that map, `pack` included; a pack on no world has its own alone.
pub fn world_sources(pack: &Path) -> Result<Vec<DeedSource>, String> {
    let Some(map) = pack_map(pack)? else {
        let mut out = deck_sources(pack)?;
        out.extend(scene_sources(pack)?);
        return Ok(out);
    };
    let mut out = deck_sources(&world_dir(pack, &map))?;
    for p in packs_on(pack, &map)? {
        out.extend(deck_sources(&p)?);
        out.extend(scene_sources(&p)?);
    }
    Ok(out)
}

/// Sorts every deed the sources write into outcomes and markers (rule 9).
pub fn deed_kinds(sources: &[DeedSource]) -> DeedKinds {
    let mut kinds = DeedKinds::default();
    let mut written = BTreeSet::new();
    for DeedSource { outcomes: ways, .. } in sources {
        for way in ways {
            for d in way {
                written.insert(d.clone());
                if ways
                    .iter()
                    .any(|other| !other.is_empty() && !other.contains(d))
                {
                    kinds.outcomes.insert(d.clone());
                }
            }
        }
    }
    kinds.markers = written.difference(&kinds.outcomes).cloned().collect();
    kinds
}

/// `path` with `.` and `..` worked out on the text alone, as Node's `path.resolve` does.
fn lexical(path: &Path) -> PathBuf {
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_pack_named_through_dot_dot_finds_its_real_siblings() {
        let mill = lexical(&crate::pack::studio().join("scenarios/the_silent_mill"));
        let map = pack_map(&mill).unwrap().expect("the Mill plays on a map");
        let plain = packs_on(&mill, &map).unwrap();
        let roundabout = packs_on(&mill.join("scenes").join(".."), &map).unwrap();
        assert!(plain.contains(&mill));
        assert_eq!(roundabout, plain);
    }

    #[test]
    fn a_check_splits_the_ways_and_a_choice_that_writes_nothing_counts() {
        let effects = json!([
            {"do": "remember", "deed": "met_toll"},
            {"do": "check", "success": [{"do": "remember", "deed": "paid_less"}], "failure": []}
        ]);
        let ways = effect_outcomes(effects.as_array().unwrap());
        assert_eq!(ways.len(), 2);
        let kinds = deed_kinds(&[DeedSource {
            source: "card toll".into(),
            outcomes: ways,
        }]);
        assert_eq!(kinds.outcomes, BTreeSet::from(["paid_less".to_string()]));
        assert_eq!(kinds.markers, BTreeSet::from(["met_toll".to_string()]));
    }

    /// A scene that ends in talk writes its deeds as a fight does: each ending is a way out, so
    /// two that remember different things are outcomes, and one alone is a marker (MAP-71).
    #[test]
    fn a_scenes_endings_are_its_ways_out() {
        let ending = |id: &str, deed: Option<&str>| SceneEnding {
            id: id.into(),
            xp: 50,
            remember: deed.map(String::from),
        };
        let signed = ending("signed", Some("signed_off"));
        let left = ending("left", None);
        let caged = ending("caged", Some("caged_the_keeper"));
        let both = ending_source("hold", &[signed.clone(), caged, left.clone()]).expect("a source");
        assert_eq!(both.source, "ending hold");
        let kinds = deed_kinds(&[both]);
        let deeds = ["caged_the_keeper", "signed_off"].map(String::from);
        assert_eq!(kinds.outcomes, BTreeSet::from(deeds));
        let alone = ending_source("hold", &[signed, left.clone()]).expect("a source");
        assert!(deed_kinds(&[alone]).markers.contains("signed_off"));
        assert_eq!(ending_source("hold", &[left]), None);
    }

    /// A scene that is no text lists its endings in its own file, and the index reads them there
    /// (MAP-94).
    #[test]
    fn a_scene_files_endings_are_its_ways_out() {
        let dir = std::env::temp_dir().join(format!("file-endings-{}", std::process::id()));
        let scenes = dir.join("scenes");
        std::fs::create_dir_all(&scenes).expect("the scenes");
        let scene = json!({"id": "green", "endings": [
            {"id": "paid", "xp": 50, "remember": "took_the_pay"},
            {"id": "gave", "xp": 50, "remember": "gave_it_away"},
        ]});
        std::fs::write(scenes.join("green.json"), scene.to_string()).expect("the scene");
        std::fs::write(dir.join("adventure.json"), "{\"scenes\": []}").expect("a pack");
        let sources = scene_sources(&dir).expect("the sources");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].source, "ending green");
        assert_eq!(deed_kinds(&sources).outcomes.len(), 2);
    }

    #[test]
    fn a_death_is_a_marker() {
        let fight = json!([{"do": "fight", "monsters": [{"npc": "osric"}, {}]}]);
        let deaths = effect_deaths(fight.as_array().unwrap());
        assert_eq!(deaths, ["killed_osric"]);
        let kinds = deed_kinds(&[death(deaths[0].clone(), "card x")]);
        assert!(kinds.markers.contains("killed_osric"));
    }
}
