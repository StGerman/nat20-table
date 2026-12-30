//! The engine's load of a pack seated by role (CON-153; rule S3 and §5 of
//! `docs/design/prologue-party-and-handoff-design.md`): once for each of the four routes, every
//! scene in order with the party already in the engine carried and those its header names joined,
//! the hero a level 1 hero of that route's trade.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use nat20_api_server::{paths, template};
use serde_json::{Value, json};

use super::super::company;
use super::super::read::PackText;
use super::{LoadReport, Table, new_session, place_stat_blocks, refusal};
use crate::made_hero::PartyByRole;

/// The trial heroes of one load: a level 1 build for each route's trade, in a folder of their
/// own that the engine reads for as long as this lives.
pub(crate) struct TrialHeroes {
    dir: PathBuf,
    /// Each route's trade with its hero's build id.
    ids: Vec<(&'static str, String)>,
    _read: paths::MoreBuilds,
}

impl TrialHeroes {
    /// Composes each route's hero from its trade's template, as the first species the book
    /// offers. The ids are this load's own: two loads in one process never share a build.
    pub(crate) fn stand(routes: &[(&'static str, PartyByRole)]) -> Result<Self, String> {
        static LOADS: AtomicU64 = AtomicU64::new(0);
        let load = LOADS.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "nat20-pack-load-heroes-{}-{load}",
            std::process::id()
        ));
        let species = template::read_species()?;
        let species = species
            .species
            .first()
            .ok_or("characters/templates/species.json lists no species")?;
        let mut ids = Vec::new();
        for (trade, _) in routes {
            let id = format!("pack_load_{load}_{trade}");
            let hero = template::compose(&template::read(trade)?, species, None, &id, "Hero")?;
            let folder = dir.join(&id);
            std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
            let text = serde_json::to_string_pretty(&hero).map_err(|e| e.to_string())?;
            std::fs::write(folder.join("build.json"), text)
                .map_err(|e| format!("{}: {e}", folder.display()))?;
            ids.push((*trade, id));
        }
        Ok(Self {
            _read: paths::also_builds_in(dir.clone()),
            dir,
            ids,
        })
    }

    pub(crate) fn of(&self, trade: &str) -> Option<&str> {
        let found = self.ids.iter().find(|(t, _)| *t == trade);
        found.map(|(_, id)| id.as_str())
    }
}

impl Drop for TrialHeroes {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Loads the pack once for each route. The scenes one route loaded are the report's; a route
/// the engine refuses is named with the one who left.
pub(super) fn run(
    table: &mut Table,
    pack: &PackText,
    characters: &Path,
    report: &mut LoadReport,
) -> Result<(), String> {
    let routes = company::routes();
    let heroes = TrialHeroes::stand(&routes)?;
    for (trade, route) in &routes {
        let hero = heroes.of(trade).unwrap_or_default();
        let loaded = route_load(table, pack, route, hero, characters, report)?;
        if report.loaded.is_empty() {
            report.loaded = loaded;
        }
    }
    Ok(())
}

/// One route: a new session, every scene in order, then the stat blocks beside the party. The
/// scenes it loaded.
fn route_load(
    table: &mut Table,
    pack: &PackText,
    route: &PartyByRole,
    hero: &str,
    characters: &Path,
    report: &mut LoadReport,
) -> Result<Vec<String>, String> {
    let adventure = &pack.adventure;
    new_session(table, adventure, false)?;
    let mut party: Vec<&str> = Vec::new();
    let mut loaded = Vec::new();
    for scene in &adventure.scenes {
        let header = pack.text_scenes.get(&scene.id).map(|s| &s.header);
        let company = header
            .and_then(|h| h.company.as_deref())
            .unwrap_or_default();
        let standing = company::standing(company, route);
        let mut join: Vec<Value> = Vec::new();
        for who in standing.iter().filter(|w| !party.contains(w)) {
            let build = if *who == route.left {
                hero.to_string()
            } else {
                company::companion_build(characters, who)?.0
            };
            join.push(json!({"handle": who, "pregen": build}));
        }
        let mut load = json!({"cmd": "load_scene", "scene_id": scene.id});
        if !party.is_empty() {
            load["party"] = json!(party);
        }
        if !join.is_empty() {
            load["join"] = json!(join);
        }
        let answer = table.dm(load)?;
        if answer["ok"] != true {
            report.problems.push(format!(
                "the engine refused scene {} on the route where {} left: {}",
                scene.id,
                route.left,
                refusal(&answer)
            ));
            return Ok(loaded);
        }
        party = standing;
        loaded.push(scene.id.clone());
    }
    place_stat_blocks(table, adventure, &party, report)?;
    Ok(loaded)
}
