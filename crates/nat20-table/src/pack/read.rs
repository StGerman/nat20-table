//! A scenario pack as the Narrator reads it (TS `game/src/pack/read.ts`; M6 spec §3.2, §4): the
//! skeleton and every prose file in one text for its system prompt. Nothing here reaches a player:
//! the pack is DM-only.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use super::{
    adventure::{self, Adventure},
    campaign::{world_dir, world_names},
    json::Json,
    read_json,
    text_scene::{self, TextScene},
};

/// A pack read whole.
#[derive(Debug, Clone)]
pub struct PackText {
    /// The pack's folder.
    pub dir: PathBuf,
    /// Its skeleton, text scenes and people filled in.
    pub adventure: Adventure,
    /// The whole pack in play order: skeleton, adventure prose, lore, scenes, NPCs.
    pub text: String,
    /// The pack's scenes that are text (MAP-45), by id, in play order.
    pub text_scenes: IndexMap<String, TextScene>,
    /// Whether a scene of the pack that is no text lists written endings in its file (MAP-94).
    pub file_endings: bool,
    /// Who each scene has only when they come along with the party (API-128): its file's
    /// `on_load_with` and its creatures' `with`.
    pub come_along: HashMap<String, Vec<String>>,
    /// The world's people's and places' Russian names, `id: name`; empty outside a campaign.
    pub place_names: Vec<String>,
}

/// The pack's skeleton file: `campaign.json` in a living-world pack, else `adventure.json`.
pub fn skeleton_file(dir: &Path) -> PathBuf {
    let campaign = dir.join("campaign.json");
    if campaign.exists() {
        campaign
    } else {
        dir.join("adventure.json")
    }
}

/// One person of a world's people file, as a pack's NPC entry reads it (MAP-38).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonRecord {
    /// Their id.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their Russian name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_ru: Option<String>,
    /// Every form of their name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<Vec<String>>,
    /// How they look.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// `look` in Russian.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look_ru: Option<String>,
    /// Their portrait's file name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portrait: Option<String>,
}

/// The world a pack plays in: its campaign's map, else its site's (ENG-44); none for neither.
pub fn pack_world(dir: &Path, adventure: &Adventure) -> Option<PathBuf> {
    let map = adventure
        .world
        .as_ref()
        .and_then(|w| w.get("map"))
        .and_then(|m| m.as_str())
        .or(adventure.site.as_ref().map(|s| s.map.as_str()))?;
    Some(world_dir(dir, map))
}

/// The people file of the pack's world, by id; empty when there is none.
pub fn world_people(
    dir: &Path,
    adventure: &Adventure,
) -> Result<IndexMap<String, PersonRecord>, String> {
    let Some(file) = pack_world(dir, adventure)
        .map(|w| w.join("npcs.json"))
        .filter(|f| f.exists())
    else {
        return Ok(IndexMap::new());
    };
    // A missing or null list is no people, as `?? []` reads it.
    let people = read_json::<serde_json::Value>(&file)?
        .get("npcs")
        .filter(|n| !n.is_null())
        .cloned()
        .unwrap_or_else(|| serde_json::json!([]));
    let records: Vec<PersonRecord> = serde_json::from_value(people).map_err(|_| {
        format!(
            "{}: npcs is not a list of records with an id and a name",
            file.display()
        )
    })?;
    Ok(records.into_iter().map(|p| (p.id.clone(), p)).collect())
}

/// The skeleton with each NPC that names a `person` (MAP-38) given that record's name, Russian
/// name and name forms; the entry's own `names` follow the record's. An unknown person is left
/// as it is, for the load to report.
pub fn with_people(dir: &Path, mut adventure: Adventure) -> Result<Adventure, String> {
    if !adventure.npcs.iter().any(|n| n.person.is_some()) {
        return Ok(adventure);
    }
    let people = world_people(dir, &adventure)?;
    for npc in &mut adventure.npcs {
        let Some(record) = npc.person.as_ref().and_then(|p| people.get(p)) else {
            continue;
        };
        let mut names: Vec<String> = Vec::new();
        for form in record
            .names
            .iter()
            .flatten()
            .chain(npc.names.iter().flatten())
        {
            if !names.contains(form) {
                names.push(form.clone());
            }
        }
        npc.name = Some(record.name.clone());
        if let Some(ru) = record.name_ru.as_ref().filter(|r| !r.is_empty()) {
            npc.name_ru = Some(ru.clone());
        }
        if !names.is_empty() {
            npc.names = Some(names);
        }
    }
    Ok(adventure)
}

/// The skeleton as the game reads it: text scenes filled in, parsed, people filled in.
fn parse_skeleton(
    dir: &Path,
    raw: &Json,
    table: Option<&super::characters::Table>,
) -> Result<(Adventure, IndexMap<String, TextScene>), String> {
    let expanded = text_scene::expand_seated(dir, raw, table);
    if !expanded.problems.is_empty() {
        return Err(expanded.problems.join("\n"));
    }
    let adventure = adventure::parse(&expanded.raw).map_err(|faults| faults.join("\n"))?;
    let mut adventure = with_people(dir, adventure)?;
    if let Some(left) = who_left(table, &adventure)? {
        name_the_one_who_left(&mut adventure, &left.header);
    }
    Ok((adventure, expanded.scenes))
}

/// The character whose seat a made hero took at this table, read, where the pack has a person
/// with `role: left` to be them; none at any other table or in any other pack.
fn who_left(
    table: Option<&super::characters::Table>,
    adventure: &Adventure,
) -> Result<Option<super::characters::Character>, String> {
    if !adventure.npcs.iter().any(|npc| npc.role.is_some()) {
        return Ok(None);
    }
    let left = table.and_then(super::characters::Table::left);
    left.map(super::characters::read_character).transpose()
}

/// The pack's person with `role: left` is the companion who left (rule O1 of
/// `docs/design/prologue-party-and-handoff-design.md`): the entry has no name of its own, and
/// takes that character's name, Russian name and name forms.
pub(crate) fn name_the_one_who_left(adventure: &mut Adventure, left: &super::characters::Header) {
    let role = Some(super::company::NpcRole::Left);
    for npc in adventure.npcs.iter_mut().filter(|n| n.role == role) {
        npc.name = Some(left.name.clone());
        npc.name_ru = left.name_ru.clone();
        npc.names = (!left.names.is_empty()).then(|| left.names.clone());
    }
}

/// What the Narrator reads of the one who left above their prose: how the table refers to them
/// and what anyone sees.
fn left_lines(left: &super::characters::Header) -> Vec<String> {
    let pronouns = left.pronouns.as_deref().map(|p| format!(" ({p})"));
    let look = left.look.as_deref().map(|l| format!(" {l}"));
    vec![
        format!(
            "{}{}, who left the company this autumn.{}",
            left.name,
            pronouns.unwrap_or_default(),
            look.unwrap_or_default()
        ),
        String::new(),
    ]
}

/// The pack's skeleton, parsed, its text scenes and its people filled in.
pub fn read_skeleton(dir: &Path) -> Result<Adventure, String> {
    Ok(parse_skeleton(dir, &read_json::<Json>(&skeleton_file(dir))?, None)?.0)
}

/// The pack's scenes that are text (MAP-45), by id; empty when the pack has no skeleton.
pub fn read_text_scenes(dir: &Path) -> Result<IndexMap<String, TextScene>, String> {
    let file = skeleton_file(dir);
    if !file.exists() {
        return Ok(IndexMap::new());
    }
    Ok(text_scene::expand(dir, &read_json::<Json>(&file)?).scenes)
}

/// The world's party as the Narrator's prompt carries it, each without its AI player's card.
fn party_lines(adventure: &Adventure) -> Vec<String> {
    let party: Vec<serde_json::Value> = adventure
        .party
        .iter()
        .map(|p| {
            let mut v = serde_json::to_value(p).unwrap_or_default();
            if let Some(map) = v.as_object_mut() {
                map.remove("card");
            }
            v
        })
        .collect();
    vec![
        "## The party (the world's table, from `characters/`)".into(),
        String::new(),
        "```json".into(),
        serde_json::to_string_pretty(&party).unwrap_or_default(),
        "```".into(),
        String::new(),
    ]
}

/// What the table reads of the files of `adventure`'s scenes that are no text: whether one lists
/// written endings (MAP-94), and who each has only when they come along (API-128).
fn scene_files(
    dir: &Path,
    adventure: &Adventure,
    text_scenes: &IndexMap<String, TextScene>,
) -> Result<(bool, HashMap<String, Vec<String>>), String> {
    let (mut endings, mut come_along) = (false, HashMap::new());
    for scene in &adventure.scenes {
        let file = dir.join("scenes").join(format!("{}.json", scene.id));
        if text_scenes.contains_key(&scene.id) || !file.exists() {
            continue;
        }
        let json: serde_json::Value = read_json(&file)?;
        endings |= json["endings"].as_array().is_some_and(|e| !e.is_empty());
        let creatures = json["creatures"].as_array().into_iter().flatten();
        let with = creatures.map(|c| &c["with"]);
        let mut who: Vec<String> = std::iter::once(&json["on_load_with"])
            .chain(with)
            .filter_map(|w| w.as_str().map(str::to_string))
            .collect();
        who.sort();
        who.dedup();
        if !who.is_empty() {
            come_along.insert(scene.id.clone(), who);
        }
    }
    Ok((endings, come_along))
}

/// Reads the pack in `dir` whole, as the Narrator's prompt carries it.
pub fn read_pack(dir: &Path) -> Result<PackText, String> {
    read_pack_seated(dir, None)
}

/// [`read_pack`], its party the named table's instead of the world's (MAP-47).
pub fn read_pack_seated(
    dir: &Path,
    table: Option<&super::characters::Table>,
) -> Result<PackText, String> {
    let skeleton = skeleton_file(dir);
    let raw = std::fs::read_to_string(&skeleton).map_err(|e| {
        format!(
            "{}: {e}{}",
            skeleton.display(),
            nat20_api_server::paths::studio_missing_hint()
        )
    })?;
    let json: Json =
        serde_json::from_str(&raw).map_err(|e| format!("{}: {e}", skeleton.display()))?;
    let (adventure, text_scenes) = parse_skeleton(dir, &json, table)?;
    let file = |name: &str| -> Result<String, String> {
        let path = dir.join(name);
        std::fs::read_to_string(&path)
            .map(|t| t.trim().to_string())
            .map_err(|e| format!("{}: {e}", path.display()))
    };
    let name = skeleton
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut lines: Vec<String> = vec![
        format!("# {}", adventure.title),
        String::new(),
        format!("## The skeleton ({name})"),
        String::new(),
        "Scene order, exits, NPCs, which scene check fits which intent, and the prose each part points to."
            .into(),
        String::new(),
        "```json".into(),
        raw.trim().into(),
        "```".into(),
        String::new(),
    ];
    // The party is the world's table now (MAP-47): who sits, their names, pronouns and looks, as
    // the skeleton's `party[]` carried them; a card stays its AI player's.
    if !json
        .get("party")
        .is_some_and(|p| matches!(p, Json::Array(_)))
    {
        lines.extend(party_lines(&adventure));
    }
    lines.extend(["## The adventure".into(), String::new()]);
    for prose in &adventure.prose {
        lines.push(file(prose)?);
    }
    if !adventure.lore.is_empty() {
        lines.extend([String::new(), "## Lore".into(), String::new()]);
        for lore in &adventure.lore {
            lines.push(file(lore)?);
        }
    }
    lines.extend([String::new(), "## Scenes".into()]);
    for (i, scene) in adventure.scenes.iter().enumerate() {
        lines.extend([
            String::new(),
            format!("### Scene {}: {} ({})", i + 1, scene.title, scene.id),
            String::new(),
            if text_scenes.contains_key(&scene.id) {
                text_scene::told(&file(&scene.prose)?)
            } else {
                file(&scene.prose)?
            },
        ]);
    }
    lines.extend([String::new(), "## NPCs".into()]);
    let left = who_left(table, &adventure)?;
    for npc in &adventure.npcs {
        lines.extend([
            String::new(),
            format!(
                "### {} ({})",
                npc.name.as_deref().unwrap_or(&npc.id),
                npc.id
            ),
            String::new(),
        ]);
        if let Some(left) = left.as_ref().filter(|_| npc.role.is_some()) {
            lines.extend(left_lines(&left.header));
        }
        lines.push(file(&npc.prose)?);
    }
    let (file_endings, come_along) = scene_files(dir, &adventure, &text_scenes)?;
    Ok(PackText {
        dir: dir.to_path_buf(),
        text: lines.join("\n"),
        file_endings,
        come_along,
        place_names: world_names(dir)?,
        adventure,
        text_scenes,
    })
}
