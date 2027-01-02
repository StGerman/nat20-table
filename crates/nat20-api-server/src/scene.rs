//! Scene files: reading them from the data directory and checking what their schema can't say
//! (ids that refer to each other, dice, DCs). The format is the contract's [`SceneFile`].
//!
//! A scene that fails any check here answers `bad_scene` and changes nothing.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use nat20_api_contract::{
    ApiError, Consequence, Encounter, EndCombatReason, EndWhen, ErrorCode, Hazard, Placement,
    PointFt, ScenarioCheck, SceneCreature, SceneFile, Side, SurrenderTrigger,
};

use crate::{
    adapter::{monster, pregen},
    errors::error,
};

/// The terrain a scene uses when it names none.
pub const DEFAULT_MAP: &str = "flat_arena";

/// The most variants a scene may have (API-98, rule V1 of
/// `docs/design/tier-one-in-the-world-design.md`).
pub const MAX_VARIANTS: usize = 3;

/// Reads `data_dir/scenes/<scene_id>.json` and checks it.
pub fn read(data_dir: &Path, scene_id: &str) -> Result<SceneFile, ApiError> {
    if !is_plain_name(scene_id) {
        return Err(error(
            ErrorCode::BadRequest,
            "scene_id must be a plain name of letters, digits, - and _.",
        ));
    }
    let path = data_dir.join("scenes").join(format!("{scene_id}.json"));
    let text = std::fs::read_to_string(&path).map_err(|_| {
        error(
            ErrorCode::BadScene,
            format!("There is no scene {scene_id}."),
        )
    })?;
    let scene: SceneFile = serde_json::from_str(&text).map_err(|e| {
        error(
            ErrorCode::BadScene,
            format!("Scene {scene_id} is not valid: {e}."),
        )
    })?;
    if scene.id != scene_id {
        return Err(error(
            ErrorCode::BadScene,
            format!("Scene file {scene_id} declares the id {}.", scene.id),
        ));
    }
    check(&scene)?;
    Ok(scene)
}

/// Checks the cross-references and values a scene's schema can't express.
pub fn check(scene: &SceneFile) -> Result<(), ApiError> {
    check_deeds_and_endings(scene)?;
    check_map(scene)?;
    unique_ids("variant", scene.stands.iter().map(String::as_str).collect())?;
    if scene.stands.len() > MAX_VARIANTS {
        return refused(format!(
            "The scene stands {} variants; {MAX_VARIANTS} is the most.",
            scene.stands.len()
        ));
    }

    let anchors = unique_ids(
        "anchor",
        scene.anchors.iter().map(|a| a.id.as_str()).collect(),
    )?;
    let hazards = unique_ids(
        "hazard",
        scene.hazards.iter().map(|h| h.id.as_str()).collect(),
    )?;
    unique_ids(
        "check",
        scene.checks.iter().map(|c| c.id.as_str()).collect(),
    )?;
    unique_ids(
        "encounter",
        scene.encounters.iter().map(|e| e.id.as_str()).collect(),
    )?;
    unique_ids(
        "spawn",
        scene.spawns.iter().map(|s| s.id.as_str()).collect(),
    )?;
    for anchor in &scene.party_start {
        if !anchors.contains(anchor) {
            return refused(format!("party_start names the unknown anchor {anchor}."));
        }
    }

    let handles = check_creatures(scene, &anchors)?;
    check_bound(scene)?;

    for check in &scene.checks {
        check_dc(&check.id, check.dc)?;
        for consequence in check.on_success.iter().chain(&check.on_failure) {
            check_consequence(consequence, &hazards, true)?;
        }
    }
    for hazard in &scene.hazards {
        check_dc(&hazard.id, hazard.save.dc)?;
        for consequence in hazard.on_success.iter().chain(&hazard.on_failure) {
            check_consequence(consequence, &hazards, false)?;
        }
    }

    check_encounters(scene, &handles)
}

/// Somebody already tied up (API-126) is one of the scene's own creatures, and so is whoever
/// tied them.
fn check_bound(scene: &SceneFile) -> Result<(), ApiError> {
    if let Some(spawn) = scene.spawns.iter().find(|s| {
        let mut placed = s.creatures.iter();
        placed.any(|c| c.bound.is_some())
    }) {
        return refused(format!("The spawn {} places somebody tied up.", spawn.id));
    }
    for c in &scene.creatures {
        let Some(by) = c.bound.as_ref().and_then(|b| b.by.as_ref()) else {
            continue;
        };
        if *by == c.handle || !scene.creatures.iter().any(|o| o.handle == *by) {
            return refused(format!(
                "{} is tied up by {}, who is not another creature of the scene.",
                c.handle.0, by.0
            ));
        }
    }
    Ok(())
}

fn refused<T>(message: String) -> Result<T, ApiError> {
    Err(error(ErrorCode::BadScene, message))
}

/// The ids of one kind: plain names, each used once.
fn unique_ids(what: &str, ids: Vec<&str>) -> Result<HashSet<String>, ApiError> {
    let mut seen = HashSet::new();
    for id in ids {
        if !is_plain_name(id) {
            return refused(format!(
                "The {what} id {id:?} must be a plain name of letters, digits, - and _."
            ));
        }
        if !seen.insert(id.to_owned()) {
            return refused(format!("The {what} id {id} is used twice."));
        }
    }
    Ok(seen)
}

/// The deeds the scene's loading writes and its written endings (API-79).
fn check_deeds_and_endings(scene: &SceneFile) -> Result<(), ApiError> {
    // What the scene's loading writes: each deed once, named as any scene deed is.
    let mut loaded = HashSet::new();
    for deed in &scene.on_load {
        check_deed(deed)?;
        if !loaded.insert(deed.as_str()) {
            return refused(format!("The scene's on_load names the deed {deed} twice."));
        }
    }
    if let Some(who) = &scene.on_load_with
        && !is_snake_case(who)
    {
        return refused(format!("on_load_with {who:?} must be in snake_case."));
    }
    for deed in &scene.on_load_unless {
        check_deed(deed)?;
    }

    // The written endings (API-79): plain ids, once each; story XP 1 to 1000; a deed as any.
    let mut endings = HashSet::new();
    for ending in &scene.endings {
        if !is_plain_name(&ending.id) || !endings.insert(ending.id.as_str()) {
            return refused(format!(
                "The ending id {:?} must be a plain name, used once.",
                ending.id
            ));
        }
        if !(1..=1000).contains(&ending.xp) {
            return refused(format!(
                "The ending {} gives {} XP; story XP is 1 to 1000.",
                ending.id, ending.xp
            ));
        }
        if let Some(deed) = &ending.remember {
            check_deed(deed)?;
        }
    }
    Ok(())
}

fn check_map(scene: &SceneFile) -> Result<(), ApiError> {
    if let Some(map) = &scene.map
        && !is_plain_name(map)
    {
        return refused(format!("The map {map:?} must be a plain name."));
    }
    if !map_path(scene.map.as_deref()).is_file() {
        return refused(format!(
            "There is no map {}.",
            scene.map.as_deref().unwrap_or(DEFAULT_MAP)
        ));
    }
    Ok(())
}

/// The creatures placed on load and by spawns, and when each spawn comes. Returns every handle.
fn check_creatures(
    scene: &SceneFile,
    anchors: &HashSet<String>,
) -> Result<HashSet<String>, ApiError> {
    // Creatures placed on load and by spawns share one handle space.
    let all_creatures = scene
        .creatures
        .iter()
        .chain(scene.spawns.iter().flat_map(|s| s.creatures.iter()));
    let mut handles = HashSet::new();
    for creature in all_creatures {
        check_creature(creature, anchors)?;
        if !handles.insert(creature.handle.0.clone()) {
            return refused(format!("The handle {} is used twice.", creature.handle.0));
        }
    }
    for spawn in &scene.spawns {
        if spawn.creatures.is_empty() {
            return refused(format!("Spawn {} places no creature.", spawn.id));
        }
        if let nat20_api_contract::SpawnWhen::Flag { flag } = &spawn.when {
            check_flag(flag)?;
        }
        if let nat20_api_contract::SpawnWhen::Round { round: 0, .. } = &spawn.when {
            return refused(format!(
                "Spawn {} names round 0; rounds start at 1.",
                spawn.id
            ));
        }
    }
    Ok(handles)
}

/// Every encounter's participants, surprise and terms. A participant the scene doesn't define has
/// to arrive with the party.
fn check_encounters(scene: &SceneFile, handles: &HashSet<String>) -> Result<(), ApiError> {
    for encounter in &scene.encounters {
        let id = &encounter.id;
        if encounter.participants.is_empty() {
            return refused(format!("Encounter {id} has no participants."));
        }
        let mut seen = HashSet::new();
        for handle in &encounter.participants {
            check_handle(&handle.0)?;
            if !seen.insert(&handle.0) {
                return refused(format!("Encounter {id} lists {} twice.", handle.0));
            }
            if !handles.contains(&handle.0) && scene.party_start.is_empty() {
                return refused(format!(
                    "Encounter {id} names {}, which the scene doesn't define and no party is carried into (no party_start).",
                    handle.0
                ));
            }
        }
        if let Some(surprise) = &encounter.surprise {
            check_flag(&surprise.when_flag)?;
        }
        if let Some(problem) = encounter_terms_problem(encounter, false) {
            return refused(problem);
        }
    }
    Ok(())
}

/// What is wrong with an encounter's surrender condition, `on_end` rules or early ends, if
/// anything. A scene file's encounter fails its load on one (`bad_scene`); a `start_fight`'s
/// terms fail the command (`bad_request`, API-65). There (`own`) a surrender rule may name no
/// creature, and so count any surrender, and may stand without a surrender condition, where it
/// never holds: the rules come from the scene's header and the condition from the DM.
pub(crate) fn encounter_terms_problem(encounter: &Encounter, own: bool) -> Option<String> {
    let id = &encounter.id;
    if let Some(surrender) = &encounter.surrender {
        if surrender.creatures.is_empty() || surrender.any_of.is_empty() {
            return Some(format!(
                "Encounter {id}: a surrender condition needs creatures and at least one trigger."
            ));
        }
        for handle in &surrender.creatures {
            if !encounter.participants.contains(handle) {
                return Some(format!(
                    "Encounter {id}: {} can surrender but is not a participant.",
                    handle.0
                ));
            }
        }
        for trigger in &surrender.any_of {
            match trigger {
                SurrenderTrigger::HpFractionAtMost { fraction }
                    if !(*fraction > 0.0 && *fraction < 1.0) =>
                {
                    return Some(format!(
                        "Encounter {id}: hp_fraction_at_most must be above 0 and below 1, not {fraction}."
                    ));
                }
                SurrenderTrigger::LeaderDown { handle }
                    if !surrender.creatures.contains(handle) =>
                {
                    return Some(format!(
                        "Encounter {id}: the leader {} is not one of the creatures that surrender.",
                        handle.0
                    ));
                }
                _ => {}
            }
        }
    }
    // What the fight's end writes (API-57): each deed once, and a surrender rule only where
    // the fight can end in surrender, counting creatures that can surrender.
    let mut deeds = HashSet::new();
    for rule in &encounter.on_end {
        if let Err(e) = check_deed(&rule.remember) {
            return Some(e.message);
        }
        if !deeds.insert(rule.remember.as_str()) {
            return Some(format!(
                "Encounter {id}'s on_end names the deed {} twice.",
                rule.remember
            ));
        }
        if let EndWhen::Surrender { yielded } = &rule.when {
            let Some(surrender) = &encounter.surrender else {
                if own {
                    continue;
                }
                return Some(format!(
                    "Encounter {id}'s on_end has a surrender rule, but the fight declares no surrender condition."
                ));
            };
            if yielded.is_empty() && !own {
                return Some(format!(
                    "Encounter {id}'s on_end surrender rule names no creature."
                ));
            }
            for handle in yielded {
                if !surrender.creatures.contains(handle) {
                    return Some(format!(
                        "Encounter {id}'s on_end counts {} yielding, which is not one of the creatures that surrender.",
                        handle.0
                    ));
                }
            }
        }
    }
    let mut reasons = HashSet::new();
    for reason in &encounter.end_reasons {
        if *reason == EndCombatReason::Surrender {
            return Some(format!(
                "Encounter {id} lists surrender in end_reasons; declare a surrender condition instead."
            ));
        }
        if *reason == EndCombatReason::Truce {
            return Some(format!(
                "Encounter {id} lists truce in end_reasons; every fight may end in a truce."
            ));
        }
        if !reasons.insert(format!("{reason:?}")) {
            return Some(format!("Encounter {id} lists an end reason twice."));
        }
    }
    None
}

/// Where a creature goes, in feet. The scene has been checked, so an anchor always exists.
pub fn position(scene: &SceneFile, at: &Placement) -> PointFt {
    match at {
        Placement::Point { point } => *point,
        Placement::Anchor { anchor } => {
            scene
                .anchors
                .iter()
                .find(|a| a.id == *anchor)
                .expect("anchors are checked when the scene is read")
                .position_ft
        }
    }
}

/// The way into a scene with no `party_start`, for a party that comes back to it (API-128): the
/// anchor nearest to where its file first stood the party.
pub fn way_back(scene: &SceneFile) -> Vec<String> {
    let ours = scene.creatures.iter().find(|c| c.side == Side::Party);
    let Some(stood) = ours.map(|c| position(scene, &c.at)) else {
        return Vec::new();
    };
    let far = |a: &nat20_api_contract::Anchor| {
        (a.position_ft.x_ft - stood.x_ft).hypot(a.position_ft.y_ft - stood.y_ft)
    };
    let near = scene
        .anchors
        .iter()
        .min_by(|a, b| far(a).total_cmp(&far(b)));
    near.map(|a| a.id.clone()).into_iter().collect()
}

/// Two creatures nearer than this, middle to middle on the ground, stand in one space, in feet.
const ONE_SPACE_FT: f32 = 2.5;
/// How many spaces beside an anchor are tried for one creature before it stands on the anchor.
const SPACES_TRIED: usize = 64;

/// Where the first `count` creatures of a party coming into `scene` stand, in party order
/// (API-123): each at its `party_start` anchor, the last one for every creature past the list.
/// Two bodies on one point hide each other from every line of sight, so a creature stands on
/// its anchor only when that space is free, of the party before it and of every creature the
/// scene places; otherwise in the first free space beside it, two abreast and 5 feet apart:
/// east, south, both, and on south. Empty in a scene that takes no party.
pub fn party_spots(scene: &SceneFile, count: usize) -> Vec<PointFt> {
    let Some(last) = scene.party_start.len().checked_sub(1) else {
        return Vec::new();
    };
    let mut taken: Vec<PointFt> = scene
        .creatures
        .iter()
        .map(|c| position(scene, &c.at))
        .collect();
    let free = |taken: &[PointFt], p: PointFt| {
        taken
            .iter()
            .all(|t| (t.x_ft - p.x_ft).hypot(t.y_ft - p.y_ft) >= ONE_SPACE_FT)
    };
    let mut spots = Vec::with_capacity(count);
    for index in 0..count {
        let anchor = Placement::Anchor {
            anchor: scene.party_start[index.min(last)].clone(),
        };
        let at = position(scene, &anchor);
        let spot = (0..SPACES_TRIED)
            .map(|space| PointFt {
                x_ft: at.x_ft + 5.0 * (space % 2) as f32,
                y_ft: at.y_ft - 5.0 * (space / 2) as f32,
                z_ft: at.z_ft,
            })
            .find(|p| free(&taken, *p))
            .unwrap_or(at);
        taken.push(spot);
        spots.push(spot);
    }
    spots
}

/// The terrain file for a scene's `map`.
/// Maps live in `maps/` at the repository root, shared with the rest of our content, unless
/// `NAT20_MAPS_DIR` names another directory ([`crate::paths`]).
pub fn map_path(map: Option<&str>) -> PathBuf {
    crate::paths::maps_dir().join(format!("{}.obj", map.unwrap_or(DEFAULT_MAP)))
}

fn check_creature(creature: &SceneCreature, anchors: &HashSet<String>) -> Result<(), ApiError> {
    let handle = &creature.handle.0;
    check_handle(handle)?;
    match (&creature.pregen, &creature.monster) {
        (Some(pregen), None) => {
            pregen::read(pregen).map_err(|m| error(ErrorCode::BadScene, m))?;
        }
        (None, Some(monster)) => {
            monster::check(monster).map_err(|m| error(ErrorCode::BadScene, m))?;
        }
        _ => {
            return Err(error(
                ErrorCode::BadScene,
                format!("{handle} needs exactly one of pregen or monster."),
            ));
        }
    }
    if let Placement::Anchor { anchor } = &creature.at
        && !anchors.contains(anchor)
    {
        return Err(error(
            ErrorCode::BadScene,
            format!("{handle} is placed at the unknown anchor {anchor}."),
        ));
    }
    if creature.hurt.is_some() && (creature.monster.is_none() || creature.side == Side::Party) {
        return Err(error(
            ErrorCode::BadScene,
            format!("{handle} can be hurt only with a stat block and off the party's side."),
        ));
    }
    if creature.bound.is_some() && (creature.monster.is_none() || creature.side == Side::Party) {
        return Err(error(
            ErrorCode::BadScene,
            format!("{handle} can be tied up only with a stat block and off the party's side."),
        ));
    }
    if let Some(with) = creature.with.as_ref().filter(|w| !is_snake_case(w)) {
        return Err(error(
            ErrorCode::BadScene,
            format!("{handle}'s with {with:?} must be in snake_case."),
        ));
    }
    if let Some(npc) = &creature.npc {
        if !is_snake_case(npc) {
            return Err(error(
                ErrorCode::BadScene,
                format!("{handle}'s npc {npc:?} must be in snake_case."),
            ));
        }
        if creature.side == Side::Party {
            return Err(error(
                ErrorCode::BadScene,
                format!("{handle} is on the party's side, so it cannot be an npc ({npc})."),
            ));
        }
    }
    Ok(())
}

/// Adds the checks of a `carried` scene, and the hazards they set off, to a scene's own
/// (API-129). Of two checks with one id the scene's own stays: it is the same question, asked
/// once.
pub(crate) fn take_in(
    checks: &mut Vec<ScenarioCheck>,
    hazards: &mut Vec<Hazard>,
    carried: &SceneFile,
) {
    for check in &carried.checks {
        if !checks.iter().any(|c| c.id == check.id) {
            checks.push(check.clone());
        }
    }
    for hazard in &carried.hazards {
        if !hazards.iter().any(|h| h.id == hazard.id) {
            hazards.push(hazard.clone());
        }
    }
}

/// Whether both scenes have a hazard of one id that isn't the same hazard: a carried check would
/// set off the wrong one.
pub(crate) fn hazards_differ(here: &[Hazard], carried: &SceneFile) -> bool {
    let differs = |h: &&Hazard| here.iter().any(|own| own.id == h.id && own != *h);
    carried.hazards.iter().any(|h| differs(&h))
}

/// A deed id a scene writes: snake_case, as a card's `remember` (ENG-33), and never `scouted`,
/// which holds for one draw only (API-54).
fn check_deed(deed: &str) -> Result<(), ApiError> {
    if is_snake_case(deed) && deed != "scouted" {
        Ok(())
    } else {
        Err(error(
            ErrorCode::BadScene,
            format!("The deed {deed:?} must be in snake_case, and not scouted."),
        ))
    }
}

pub(crate) fn is_snake_case(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// A handle is a plain name and not `dm`, whether the scene defines the creature or it is
/// carried in, so a reference that could never resolve is refused up front.
fn check_handle(handle: &str) -> Result<(), ApiError> {
    if !is_creature_handle(handle) {
        return Err(error(
            ErrorCode::BadScene,
            format!("{handle:?} cannot be a creature handle."),
        ));
    }
    Ok(())
}

fn check_consequence(
    consequence: &Consequence,
    hazards: &HashSet<String>,
    may_set_off_hazard: bool,
) -> Result<(), ApiError> {
    match consequence {
        Consequence::Flag { flag } => check_flag(flag),
        Consequence::Hazard { hazard_id } if !may_set_off_hazard => Err(error(
            ErrorCode::BadScene,
            format!("A hazard cannot set off another hazard ({hazard_id})."),
        )),
        Consequence::Hazard { hazard_id } if !hazards.contains(hazard_id) => Err(error(
            ErrorCode::BadScene,
            format!("A consequence names the unknown hazard {hazard_id}."),
        )),
        Consequence::Hazard { .. } => Ok(()),
        Consequence::Damage { dice, .. } if parse_dice(dice).is_none() => Err(error(
            ErrorCode::BadScene,
            format!(
                "The damage dice {dice:?} must look like 1d6 or 2d8+2, with a d4, d6, d8, d10, d12, d20 or d100."
            ),
        )),
        Consequence::Damage { .. } => Ok(()),
        Consequence::Remember { deed } if !may_set_off_hazard => Err(error(
            ErrorCode::BadScene,
            format!("A hazard cannot write a deed ({deed}); only a check can."),
        )),
        Consequence::Remember { deed } => check_deed(deed),
    }
}

fn check_flag(flag: &str) -> Result<(), ApiError> {
    if is_plain_name(flag) {
        Ok(())
    } else {
        Err(error(
            ErrorCode::BadScene,
            format!("The flag {flag:?} must be a plain name of letters, digits, - and _."),
        ))
    }
}

fn check_dc(id: &str, dc: u8) -> Result<(), ApiError> {
    if (1..=30).contains(&dc) {
        Ok(())
    } else {
        Err(error(
            ErrorCode::BadScene,
            format!("{id} has DC {dc}; a DC is 1 to 30."),
        ))
    }
}

/// `NdM` or `NdM+K`: count 1 to 20, a die the engine rolls (d4, d6, d8, d10, d12, d20 or
/// d100), bonus 0 to 100.
pub fn parse_dice(dice: &str) -> Option<(u32, u32, u32)> {
    let (count, rest) = dice.split_once('d')?;
    let (size, bonus) = match rest.split_once('+') {
        Some((size, bonus)) => (size, bonus),
        None => (rest, "0"),
    };
    let number = |s: &str| -> Option<u32> {
        if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        s.parse().ok()
    };
    let (count, size, bonus) = (number(count)?, number(size)?, number(bonus)?);
    ((1..=20).contains(&count) && [4, 6, 8, 10, 12, 20, 100].contains(&size) && bonus <= 100)
        .then_some((count, size, bonus))
}

/// A name a creature may take as its handle: a plain name that is neither the DM viewer `dm`
/// nor `world`, the ledger's account outside the table (decision 0057), so a creature's ledger
/// entries can never be posted to the world.
pub(crate) fn is_creature_handle(handle: &str) -> bool {
    !matches!(handle, "dm" | "world") && is_plain_name(handle)
}

pub(crate) fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data")
    }

    /// `dm` and `world` are never a creature's handle: one is the DM viewer, the other the
    /// ledger's account outside the table, which a creature's entries would be posted to.
    #[test]
    fn dm_and_world_are_reserved_handles() {
        for reserved in ["dm", "world"] {
            assert!(!is_creature_handle(reserved));
            assert!(check_handle(reserved).is_err());
        }
        assert!(is_creature_handle("worldly_wren"));
        assert!(!is_creature_handle("npc:wren"));
    }

    /// The scenes round-trip through the contract type without losing anything.
    #[test]
    fn shipped_scenes_round_trip() {
        for entry in std::fs::read_dir(data_dir().join("scenes")).unwrap() {
            let path = entry.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap();
            let value: serde_json::Value = serde_json::from_str(&text).unwrap();
            let scene: SceneFile = serde_json::from_value(value.clone()).unwrap();
            assert_eq!(
                serde_json::to_value(&scene).unwrap(),
                value,
                "{}",
                path.display()
            );
        }
    }

    #[test]
    fn dice() {
        assert_eq!(parse_dice("1d6"), Some((1, 6, 0)));
        assert_eq!(parse_dice("2d8+2"), Some((2, 8, 2)));
        for bad in [
            "d6", "1d", "1d6+", "1d6-1", "0d6", "1d1", "1d3", "21d6", "1 d6", "1d6+x",
        ] {
            assert_eq!(parse_dice(bad), None, "{bad}");
        }
    }

    /// Rule V1 in the engine: up to three variants, each a plain id used once (API-98).
    #[test]
    fn a_scene_has_three_variants_at_most() {
        let with = |stands: &[&str]| {
            let mut scene = base();
            scene["stands"] = serde_json::json!(stands);
            check(&serde_json::from_value(scene).unwrap())
        };
        assert!(with(&["wolves"]).is_ok());
        assert!(with(&["wolves", "goblins", "nobody"]).is_ok());
        for bad in [&["a", "b", "c", "d"][..], &["a", "a"], &["a b"]] {
            assert!(with(bad).is_err(), "{bad:?}");
        }
    }

    /// Somebody tied up at the start was tied by another creature of the scene (API-126).
    #[test]
    fn whoever_tied_them_stands_in_the_scene() {
        let with = |by: serde_json::Value, side: &str| {
            let mut scene = base();
            scene["creatures"][1]["side"] = side.into();
            scene["creatures"][1]["bound"] = serde_json::json!({"by": by, "with": "rope"});
            check(&serde_json::from_value(scene).unwrap())
        };
        assert!(with("bren".into(), "neutral").is_ok());
        assert!(with(serde_json::Value::Null, "neutral").is_ok());
        assert!(with("goblin".into(), "neutral").is_err());
        assert!(with("nobody".into(), "neutral").is_err());
        assert!(with("bren".into(), "party").is_err());
    }

    fn base() -> serde_json::Value {
        serde_json::json!({
            "id": "t",
            "anchors": [{"id": "gate", "name": "the gate", "position_ft": {"x_ft": 0, "y_ft": 0, "z_ft": 0}}],
            "creatures": [
                {"handle": "bren", "pregen": "fighter_l2", "side": "party", "control": "client", "at": {"kind": "anchor", "anchor": "gate"}},
                {"handle": "goblin", "monster": "goblin_warrior", "side": "hostile", "control": "scripted", "at": {"kind": "point", "point": {"x_ft": 5, "y_ft": 0, "z_ft": 0}}}
            ],
            "checks": [{"id": "look", "test": {"kind": "skill", "skill": "perception"}, "dc": 12,
                        "on_failure": [{"kind": "hazard", "hazard_id": "snare"}]}],
            "hazards": [{"id": "snare", "save": {"ability": "dexterity", "dc": 12},
                         "on_failure": [{"kind": "damage", "dice": "1d6", "damage_type": "piercing"}]}],
            "encounters": [{"id": "fight", "participants": ["bren", "goblin"],
                            "surrender": {"creatures": ["goblin"], "any_of": [{"kind": "standing_at_most", "count": 0}]}}],
            "spawns": [{"id": "more", "when": {"kind": "dm"}, "creatures": [
                {"handle": "goblin_2", "monster": "goblin_warrior", "side": "hostile", "control": "scripted", "at": {"kind": "anchor", "anchor": "gate"}}
            ]}]
        })
    }

    fn check_value(value: serde_json::Value) -> Result<(), String> {
        let scene: SceneFile = serde_json::from_value(value).map_err(|e| e.to_string())?;
        check(&scene).map_err(|e| {
            assert_eq!(e.code, ErrorCode::BadScene);
            e.message
        })
    }

    #[test]
    fn the_base_scene_is_valid() {
        check_value(base()).unwrap();
    }

    /// A scene that writes deeds the right way passes (API-57).
    #[test]
    fn scene_deeds_are_valid() {
        let mut scene = base();
        scene["checks"][0]["on_success"] =
            serde_json::json!([{"kind": "remember", "deed": "saw_the_snare"}]);
        scene["creatures"][1]["npc"] = "grak".into();
        scene["encounters"][0]["on_end"] = serde_json::json!([
            {"when": {"kind": "surrender", "yielded": ["goblin"]}, "remember": "grak_yielded"},
            {"when": {"kind": "won"}, "remember": "fought_to_the_end"}
        ]);
        check_value(scene).unwrap();
    }

    /// A surrender rule that names nobody, or stands with no surrender condition, fails a scene
    /// file and passes as a `start_fight`'s terms (API-65).
    #[test]
    fn a_fights_own_terms_may_leave_the_yielded_out() {
        let mut scene = base();
        scene["encounters"][0]["on_end"] = serde_json::json!([
            {"when": {"kind": "surrender"}, "remember": "grak_yielded"},
            {"when": {"kind": "won"}, "remember": "fought_to_the_end"}
        ]);
        let message = check_value(scene.clone()).unwrap_err();
        assert!(message.contains("names no creature"), "{message}");
        let mut encounter: Encounter =
            serde_json::from_value(scene["encounters"][0].clone()).unwrap();
        assert_eq!(encounter_terms_problem(&encounter, true), None);
        encounter.surrender = None;
        assert!(
            encounter_terms_problem(&encounter, false)
                .unwrap()
                .contains("declares no surrender condition")
        );
        assert_eq!(encounter_terms_problem(&encounter, true), None);
    }

    type Case = (&'static str, fn(&mut serde_json::Value), &'static str);

    /// Each broken scene is refused with a sentence naming what is wrong.
    fn assert_refused(cases: &[Case]) {
        for (name, edit, expected) in cases {
            let mut scene = base();
            edit(&mut scene);
            let message = check_value(scene).expect_err(name);
            assert!(message.contains(expected), "{name}: {message}");
        }
    }

    #[test]
    fn a_broken_reference_or_number_is_refused() {
        assert_refused(&[
            (
                "unknown anchor",
                |s| s["creatures"][0]["at"]["anchor"] = "moon".into(),
                "unknown anchor moon",
            ),
            (
                "duplicate handle",
                |s| s["spawns"][0]["creatures"][0]["handle"] = "goblin".into(),
                "handle goblin is used twice",
            ),
            (
                "unknown hazard",
                |s| s["checks"][0]["on_failure"][0]["hazard_id"] = "pit".into(),
                "unknown hazard pit",
            ),
            (
                "hazard chain",
                |s| {
                    s["hazards"][0]["on_failure"][0] =
                        serde_json::json!({"kind": "hazard", "hazard_id": "snare"})
                },
                "cannot set off another hazard",
            ),
            (
                "bad dice",
                |s| s["hazards"][0]["on_failure"][0]["dice"] = "1d".into(),
                "must look like 1d6",
            ),
            (
                "dc 0",
                |s| s["checks"][0]["dc"] = 0.into(),
                "a DC is 1 to 30",
            ),
            (
                "dc 31",
                |s| s["hazards"][0]["save"]["dc"] = 31.into(),
                "a DC is 1 to 30",
            ),
            (
                "party_start anchor",
                |s| s["party_start"] = serde_json::json!(["moon"]),
                "unknown anchor moon",
            ),
            (
                "duplicate check",
                |s| {
                    let check = s["checks"][0].clone();
                    s["checks"].as_array_mut().unwrap().push(check);
                },
                "check id look is used twice",
            ),
            (
                "round 0",
                |s| s["spawns"][0]["when"] = serde_json::json!({"kind": "round", "round": 0}),
                "round 0",
            ),
            ("unknown map", |s| s["map"] = "moon".into(), "no map moon"),
            (
                "flag name",
                |s| {
                    s["checks"][0]["on_success"] =
                        serde_json::json!([{"kind": "flag", "flag": "a b"}])
                },
                "flag \"a b\"",
            ),
        ]);
    }

    #[test]
    fn a_broken_encounter_is_refused() {
        assert_refused(&[
            (
                "unknown participant",
                |s| s["encounters"][0]["participants"][1] = "lia".into(),
                "names lia",
            ),
            (
                "surrenderer not in fight",
                |s| s["encounters"][0]["surrender"]["creatures"][0] = "goblin_2".into(),
                "not a participant",
            ),
            (
                "fraction 1",
                |s| {
                    s["encounters"][0]["surrender"]["any_of"][0] =
                        serde_json::json!({"kind": "hp_fraction_at_most", "fraction": 1.0})
                },
                "above 0 and below 1",
            ),
            (
                "leader not surrendering",
                |s| {
                    s["encounters"][0]["surrender"]["any_of"][0] =
                        serde_json::json!({"kind": "leader_down", "handle": "bren"})
                },
                "the leader bren",
            ),
            (
                "surrender as end reason",
                |s| s["encounters"][0]["end_reasons"] = serde_json::json!(["surrender"]),
                "declare a surrender condition",
            ),
            (
                "truce as end reason",
                |s| s["encounters"][0]["end_reasons"] = serde_json::json!(["truce"]),
                "every fight may end in a truce",
            ),
            (
                "on_end deed twice",
                |s| {
                    s["encounters"][0]["on_end"] = serde_json::json!([
                        {"when": {"kind": "surrender", "yielded": ["goblin"]}, "remember": "spared"},
                        {"when": {"kind": "won"}, "remember": "spared"}
                    ])
                },
                "names the deed spared twice",
            ),
            (
                "on_end deed grammar",
                |s| {
                    s["encounters"][0]["on_end"] =
                        serde_json::json!([{"when": {"kind": "won"}, "remember": ""}])
                },
                "must be in snake_case",
            ),
            (
                "surrender rule without a condition",
                |s| {
                    s["encounters"][0]
                        .as_object_mut()
                        .unwrap()
                        .remove("surrender");
                    s["encounters"][0]["on_end"] = serde_json::json!([
                        {"when": {"kind": "surrender", "yielded": ["goblin"]}, "remember": "spared"}
                    ])
                },
                "declares no surrender condition",
            ),
            (
                "yielded not among those who surrender",
                |s| {
                    s["encounters"][0]["on_end"] = serde_json::json!([
                        {"when": {"kind": "surrender", "yielded": ["bren"]}, "remember": "spared"}
                    ])
                },
                "counts bren yielding",
            ),
            (
                "yielded empty",
                |s| {
                    s["encounters"][0]["on_end"] = serde_json::json!([
                        {"when": {"kind": "surrender", "yielded": []}, "remember": "spared"}
                    ])
                },
                "names no creature",
            ),
        ]);
    }

    #[test]
    fn a_broken_creature_is_refused() {
        assert_refused(&[
            (
                "both sources",
                |s| s["creatures"][0]["monster"] = "goblin_warrior".into(),
                "exactly one of pregen or monster",
            ),
            (
                "unknown pregen",
                |s| s["creatures"][0]["pregen"] = "wizard_l9".into(),
                "no pregen wizard_l9",
            ),
            (
                "unknown monster",
                |s| s["creatures"][1]["monster"] = "dragon".into(),
                "Stat block dragon",
            ),
            (
                "npc grammar",
                |s| s["creatures"][1]["npc"] = "Grak".into(),
                "npc \"Grak\" must be in snake_case",
            ),
            (
                "npc on the party",
                |s| s["creatures"][0]["npc"] = "bren".into(),
                "cannot be an npc",
            ),
        ]);
    }

    /// Scene deeds (API-57, design §4.2 rule 4).
    #[test]
    fn a_broken_deed_is_refused() {
        assert_refused(&[
            (
                "deed grammar",
                |s| {
                    s["checks"][0]["on_success"] =
                        serde_json::json!([{"kind": "remember", "deed": "Saw-It"}])
                },
                "deed \"Saw-It\" must be in snake_case",
            ),
            (
                "scouted is no deed",
                |s| {
                    s["checks"][0]["on_success"] =
                        serde_json::json!([{"kind": "remember", "deed": "scouted"}])
                },
                "and not scouted",
            ),
            (
                "remember on a hazard",
                |s| {
                    s["hazards"][0]["on_success"] =
                        serde_json::json!([{"kind": "remember", "deed": "dodged"}])
                },
                "A hazard cannot write a deed",
            ),
        ]);
    }

    /// A party of four coming to one anchor stands in four spaces, and in none a creature of the
    /// scene holds: here the goblin's, 5 feet east of the gate (API-123).
    #[test]
    fn a_party_at_one_anchor_stands_apart() {
        let mut scene = base();
        scene["creatures"].as_array_mut().unwrap().remove(0);
        scene["encounters"][0]["participants"] = serde_json::json!(["goblin"]);
        let none: SceneFile = serde_json::from_value(scene.clone()).unwrap();
        assert!(party_spots(&none, 4).is_empty());
        scene["party_start"] = serde_json::json!(["gate"]);
        let scene: SceneFile = serde_json::from_value(scene).unwrap();
        let spots: Vec<(f32, f32)> = party_spots(&scene, 4)
            .iter()
            .map(|p| (p.x_ft, p.y_ft))
            .collect();
        assert_eq!(spots, [(0.0, 0.0), (0.0, -5.0), (5.0, -5.0), (0.0, -10.0)]);
    }

    /// A participant the scene doesn't define is fine once a party can be carried in.
    #[test]
    fn carried_participants_need_a_party_start() {
        let mut scene = base();
        scene["encounters"][0]["participants"][0] = "lia".into();
        assert!(check_value(scene.clone()).is_err());
        scene["party_start"] = serde_json::json!(["gate"]);
        check_value(scene).unwrap();
    }

    /// A carried participant still has to be a handle that could exist.
    #[test]
    fn carried_participants_must_be_valid_handles() {
        for bad in ["dm", "", "a/b"] {
            let mut scene = base();
            scene["party_start"] = serde_json::json!(["gate"]);
            scene["encounters"][0]["participants"][0] = bad.into();
            let message = check_value(scene).expect_err(bad);
            assert!(
                message.contains("cannot be a creature handle"),
                "{bad}: {message}"
            );
        }
    }

    /// Unknown fields are refused, so a typo can't silently drop a rule.
    #[test]
    fn unknown_fields_are_refused() {
        let mut scene = base();
        scene["checks"][0]["dcc"] = 12.into();
        assert!(
            check_value(scene)
                .unwrap_err()
                .contains("unknown field `dcc`")
        );
    }
}
