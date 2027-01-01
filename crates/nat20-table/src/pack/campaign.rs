//! What the game reads from a living-world pack's `campaign.json` and its world (TS
//! `game/src/pack/campaign.ts`; M9, AGT-80): where the run starts, how many days it plays, and the
//! world's Russian names. A pack with no `campaign.json` plays its scenes in order.

use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde::Deserialize;
use serde_json::Value;

use super::read_json;

/// A living-world pack as the run needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignPack {
    /// The scene the run loads first: the start place's own scene, or the road scene.
    pub start_scene: String,
    /// The last game day the run plays; none means no limit.
    pub day_limit: Option<i64>,
    /// The game day the campaign starts on (`world.day`, default 1).
    pub start_day: i64,
}

/// What the run reads of `campaign.json` (TS `readCampaign`): each reader below takes only the
/// fields its TS twin reads, so a field it never reads can't fail it.
#[derive(Deserialize)]
struct CampaignFile {
    /// Kept as written: `null` is there, and refused, as TS refuses it.
    #[serde(default, deserialize_with = "super::present")]
    day_limit: Option<Value>,
    world: WorldBlock,
}

#[derive(Deserialize)]
struct WorldBlock {
    map: String,
    start: String,
    road_scene: Option<String>,
    #[serde(default, deserialize_with = "super::present")]
    day: Option<i64>,
    #[serde(default)]
    scenes: IndexMap<String, Value>,
}

/// Where a campaign plays: its map and start place.
#[derive(Deserialize)]
struct WorldRef {
    world: WorldAt,
}

#[derive(Deserialize)]
struct WorldAt {
    map: String,
    start: String,
}

#[derive(Deserialize)]
struct MapFile {
    places: Vec<MapPlace>,
}

#[derive(Deserialize)]
struct MapPlace {
    id: String,
    scene: Option<String>,
    name_ru: Option<String>,
    discovered: Option<bool>,
}

/// One person of a world's `npcs.json`, as far as names and lines go.
#[derive(Debug, Clone, Default, Deserialize)]
struct WorldNpc {
    id: String,
    name_ru: Option<String>,
}

#[derive(Default, Deserialize)]
struct NpcsFile {
    npcs: Vec<WorldNpc>,
    #[serde(default)]
    peoples: Vec<People>,
}

#[derive(Deserialize)]
struct People {
    id: String,
    name_ru: Option<String>,
}

/// A Russian name that is there: JavaScript's `undefined` and `""` are both falsy.
fn ru(name: &Option<String>) -> Option<&str> {
    name.as_deref().filter(|n| !n.is_empty())
}

fn read<T: for<'de> Deserialize<'de>>(file: &Path) -> Result<T, String> {
    read_json(file)
}

/// The world's `npcs.json`; no one when it has none.
fn world_npcs(world: &Path) -> Result<NpcsFile, String> {
    let file = world.join("npcs.json");
    if file.exists() {
        read(&file)
    } else {
        Ok(NpcsFile::default())
    }
}

/// The world folder of `map` for a pack: the pack's own `worlds/<map>`, else the shared one in
/// `$NAT20_WORLDS_DIR`, else under the content root of [`super::repo`] (CON-60), where the pack's
/// own checkout keeps it.
pub fn world_dir(pack: &Path, map: &str) -> PathBuf {
    world_dir_among(&worlds(), pack, map)
}

/// The shared worlds: `$NAT20_WORLDS_DIR`, else under the content root.
pub(crate) fn worlds() -> PathBuf {
    std::env::var_os(nat20_api_server::paths::WORLDS_DIR_VAR)
        .filter(|dir| !dir.is_empty())
        .map_or_else(|| super::studio().join("worlds"), PathBuf::from)
}

/// [`world_dir`], with the shared worlds under `worlds`.
pub(crate) fn world_dir_among(worlds: &Path, pack: &Path, map: &str) -> PathBuf {
    let own = pack.join("worlds").join(map);
    if own.join("map.json").exists() {
        own
    } else {
        worlds.join(map)
    }
}

fn campaign_file(pack: &Path) -> Option<PathBuf> {
    Some(pack.join("campaign.json")).filter(|f| f.exists())
}

/// The world folder a campaign pack plays in, and its start place; none without a campaign.
fn campaign_world(pack: &Path) -> Result<Option<(PathBuf, String)>, String> {
    let Some(file) = campaign_file(pack) else {
        return Ok(None);
    };
    let campaign: WorldRef = read(&file)?;
    Ok(Some((
        world_dir(pack, &campaign.world.map),
        campaign.world.start,
    )))
}

/// The world's Russian names for the Narrator's name line (AGT-38, AGT-85), each `id: name_ru`:
/// the place NPCs the pack doesn't list itself, the world's peoples, then every place on the map.
/// None for a pack without a campaign. World data, so only the Narrator's prompt gets them
/// (Rule 3).
pub fn world_names(pack: &Path) -> Result<Vec<String>, String> {
    let Some((world, _)) = campaign_world(pack)? else {
        return Ok(vec![]);
    };
    let file = world_npcs(&world)?;
    #[derive(Deserialize)]
    struct Own {
        #[serde(default)]
        npcs: Vec<OwnNpc>,
    }
    #[derive(Deserialize)]
    struct OwnNpc {
        id: String,
    }
    let own: Own = read(&pack.join("campaign.json"))?;
    let own: Vec<String> = own.npcs.into_iter().map(|n| n.id).collect();
    let mut names: Vec<String> = file
        .npcs
        .iter()
        .filter(|n| !own.contains(&n.id))
        .filter_map(|n| ru(&n.name_ru).map(|ru| format!("{}: {ru}", n.id)))
        .collect();
    names.extend(
        file.peoples
            .iter()
            .filter_map(|p| ru(&p.name_ru).map(|ru| format!("{}: {ru}", p.id))),
    );
    names.extend(place_names(&world, |_| true)?);
    Ok(names)
}

/// The Russian names of the places the party knows (discovered, or the start), `id: name_ru`.
pub fn known_place_names(pack: &Path) -> Result<Vec<String>, String> {
    let Some((world, start)) = campaign_world(pack)? else {
        return Ok(vec![]);
    };
    place_names(&world, |p| p.discovered == Some(true) || p.id == start)
}

fn place_names(world: &Path, keep: impl Fn(&MapPlace) -> bool) -> Result<Vec<String>, String> {
    let map: MapFile = read(&world.join("map.json"))?;
    Ok(map
        .places
        .iter()
        .filter(|p| keep(p))
        .filter_map(|p| ru(&p.name_ru).map(|ru| format!("{}: {ru}", p.id)))
        .collect())
}

/// Reads `<pack>/campaign.json`, or none when the pack has none.
pub fn read_campaign(pack: &Path) -> Result<Option<CampaignPack>, String> {
    let Some(file) = campaign_file(pack) else {
        return Ok(None);
    };
    let at = file.display();
    let campaign: CampaignFile = read(&file)?;
    let world = &campaign.world;
    let map: MapFile = read(&world_dir(pack, &world.map).join("map.json"))?;
    let Some(place) = map.places.iter().find(|p| p.id == world.start) else {
        return Err(format!(
            "{at}: the start place {} is not on the map {}",
            world.start, world.map
        ));
    };
    let day_limit = match &campaign.day_limit {
        None => None,
        // Any JSON number that is a whole number counts, as `Number.isInteger` counts it.
        Some(v) => match v.as_f64().filter(|d| d.fract() == 0.0 && *d >= 1.0) {
            Some(d) => Some(d as i64),
            None => return Err(format!("{at}: day_limit is a whole number of days from 1")),
        },
    };
    let start_day = world.day.unwrap_or(1);
    if let Some(limit) = day_limit.filter(|limit| *limit < start_day) {
        return Err(format!(
            "{at}: day_limit {limit} is before the start day {start_day}; it is the last day the run plays"
        ));
    }
    let own = world.scenes.get(&world.start).and_then(Value::as_str);
    let Some(start_scene) = own
        .map(String::from)
        .or_else(|| place.scene.clone())
        .or_else(|| world.road_scene.clone())
    else {
        return Err(format!(
            "{at}: the start place {} has no scene and the world no road_scene",
            world.start
        ));
    };
    Ok(Some(CampaignPack {
        start_scene,
        day_limit,
        start_day,
    }))
}

/// The name part of an NPC's Russian description: its capitalised words before any comma.
pub fn short_ru(name: &str) -> String {
    let head = name.split(',').next().unwrap_or_default();
    let words: Vec<&str> = head
        .split_whitespace()
        .filter(|w| {
            w.chars()
                .next()
                .is_some_and(|c| c.is_ascii_uppercase() || ('А'..='Я').contains(&c) || c == 'Ё')
        })
        .collect();
    if words.is_empty() {
        head.to_string()
    } else {
        words.join(" ")
    }
}

#[derive(Deserialize)]
struct Goods {
    goods: Vec<Good>,
}

#[derive(Deserialize)]
struct Good {
    id: String,
    name_ru: Option<String>,
}

fn world_goods(pack: &Path) -> Result<Vec<Good>, String> {
    let Some((world, _)) = campaign_world(pack)? else {
        return Ok(vec![]);
    };
    let file = world.join("goods.json");
    if !file.exists() {
        return Ok(vec![]);
    }
    Ok(read::<Goods>(&file)?.goods)
}

/// What a Russian seat calls the world's things (AGT-98): every place, each good (`good:<id>`),
/// each place NPC (`npc:<id>` and its bare id), each people (`people:<id>`).
pub fn world_seat_names(pack: &Path) -> Result<IndexMap<String, String>, String> {
    let mut names = IndexMap::new();
    let Some((world, _)) = campaign_world(pack)? else {
        return Ok(names);
    };
    let map: MapFile = read(&world.join("map.json"))?;
    for p in map.places {
        if let Some(ru) = p.name_ru.filter(|n| !n.is_empty()) {
            names.insert(p.id, ru);
        }
    }
    for g in world_goods(pack)? {
        if let Some(ru) = g.name_ru.filter(|n| !n.is_empty()) {
            names.insert(format!("good:{}", g.id), ru);
        }
    }
    let file = world_npcs(&world)?;
    for n in file.npcs {
        if let Some(ru) = n.name_ru.filter(|r| !r.is_empty()) {
            names.insert(format!("npc:{}", n.id), short_ru(&ru));
            names.insert(n.id, short_ru(&ru));
        }
    }
    for p in file.peoples {
        if let Some(ru) = p.name_ru.filter(|r| !r.is_empty()) {
            names.insert(format!("people:{}", p.id), ru);
        }
    }
    Ok(names)
}

/// The ids of the roster people `text` names, in roster order: a form matches only as a whole
/// word, in its own case (TS `table/mentions.ts`).
pub fn named_in<'a>(text: &str, roster: &'a [(String, Vec<String>)]) -> Vec<&'a str> {
    roster
        .iter()
        .filter(|(_, forms)| forms.iter().any(|form| whole_word(text, form)))
        .map(|(id, _)| id.as_str())
        .collect()
}

/// Whether `form` is in `text` with no letter or digit right before or after it.
fn whole_word(text: &str, form: &str) -> bool {
    if form.is_empty() {
        return false;
    }
    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    // Every start, as the regex tries them: a form may overlap itself (`x-x` in `ax-x-x`).
    text.char_indices().any(|(at, _)| {
        text[at..].starts_with(form)
            && !word(text[..at].chars().next_back())
            && !word(text[at + form.len()..].chars().next())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_counts_only_as_a_whole_word() {
        let roster = vec![
            (
                "osric".to_string(),
                vec!["Осрик".to_string(), "Осрика".to_string()],
            ),
            ("ilse".to_string(), vec!["Ilse".to_string()]),
        ];
        assert_eq!(named_in("Спроси Осрика.", &roster), ["osric"]);
        assert!(named_in("Осрикович", &roster).is_empty());
        assert_eq!(named_in("Ilse, and Осрик", &roster), ["osric", "ilse"]);
        assert!(named_in("ilse", &roster).is_empty(), "in its own case");
        let overlapping = vec![("x".to_string(), vec!["x-x".to_string()])];
        assert_eq!(named_in("ax-x-x", &overlapping), ["x"]);
    }

    #[test]
    fn the_short_russian_name_is_its_capitalised_words() {
        assert_eq!(
            short_ru("староста Осрик Хейл, хозяин мельницы"),
            "Осрик Хейл"
        );
        assert_eq!(short_ru("торговец"), "торговец");
    }
}
