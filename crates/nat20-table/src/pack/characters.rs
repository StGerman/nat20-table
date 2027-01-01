//! The characters anyone may play (MAP-47, characters design §6.1 to §6.3, decision 0116):
//! `characters/<id>/` holds `build.json` (what the engine builds) and `character.md`, a header of
//! who they are to everyone and the card an AI player plays them by. A world's `world.json` names
//! its default table: who sits, in seat order, and whose seat is the human's.
//!
//! A pack no longer lists its party: [`party_records`] writes the records the skeleton's
//! `party[]` held from the world's table and the characters' headers, so every reader of
//! [`super::adventure::PartyMember`] reads what it read before.

use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde::Deserialize;
use serde_json::Value;

use super::campaign::world_dir_among;
use super::deeds::pack_map;
use super::json::Json;
use super::read_json;
use super::text_scene::split;

/// The folder the characters live in: where the engine reads their builds.
/// Absolute, so a card's path reads the same from any pack folder.
pub fn characters_dir() -> PathBuf {
    let dir = nat20_api_server::paths::pregens_dir();
    std::path::absolute(&dir).unwrap_or(dir)
}

/// What `character.md`'s header says, everyone's to see (Rule 3: a player view).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    /// The name, the build's `name` too.
    pub name: String,
    /// The one Russian form the agents write in a Russian run (AGT-38).
    pub name_ru: Option<String>,
    /// Every form of the name, for the name matcher.
    #[serde(default)]
    pub names: Vec<String>,
    /// How the table refers to the character; none for a character the human plays their own way.
    pub pronouns: Option<String>,
    /// What anyone sees, in English.
    pub look: Option<String>,
    /// What anyone sees, in Russian.
    pub look_ru: Option<String>,
    /// What they have sworn, in their own words, never the name of an oath (AGT-188).
    pub oath: Option<String>,
    /// The same words in Russian.
    pub oath_ru: Option<String>,
}

/// One character's folder, read.
#[derive(Debug, Clone, PartialEq)]
pub struct Character {
    /// The folder's name, the character's handle at the table.
    pub id: String,
    /// `character.md`.
    pub file: PathBuf,
    /// Its header.
    pub header: Header,
    /// The card below the header, whole: the AI player's prompt and its route notes
    /// ([`super::company::route_notes`]).
    pub card: String,
    /// `build.json`'s `id` and `name`, when it reads.
    pub build: Option<(String, String)>,
}

/// The card of a `character.md` as a player's prompt holds it: the text below its header (all of
/// it when it has none), without the notes it keeps for a route ([`super::company`], rule S7: a
/// table with no made hero holds neither).
pub fn card_of(text: &str) -> String {
    super::company::without_route_notes(&card_of_whole(text))
}

/// The card of a `character.md` whole, its route notes too.
pub fn card_of_whole(text: &str) -> String {
    split(text)
        .map_or(text, |(_, body)| body)
        .trim_start()
        .to_string()
}

/// Reads `characters/<id>/`: a companion in the checkout's characters folder, else a hero the
/// arrivals book saved in the player's (`NAT20_CHARACTERS_DIR`, CON-92).
pub fn read_character(id: &str) -> Result<Character, String> {
    let companions = characters_dir();
    if companions.join(id).is_dir() {
        return read_character_in(&companions, id);
    }
    let made = made_dir();
    if made.join(id).is_dir() {
        return read_character_in(&made, id);
    }
    read_character_in(&companions, id)
}

/// Reads the made hero `id` from the player's characters folder (`NAT20_CHARACTERS_DIR`,
/// CON-92), beside the build [`nat20_api_server::paths::find_build`] finds, never a companion of
/// the same folder name.
pub fn read_made(id: &str) -> Result<Character, String> {
    read_character_in(&made_dir(), id)
}

/// The player's characters folder, absolute: the card path a party record carries is read from
/// the adventure's folder, so a relative `NAT20_CHARACTERS_DIR` would miss it.
pub fn made_dir() -> PathBuf {
    let dir = nat20_api_server::paths::characters_dir();
    std::path::absolute(&dir).unwrap_or(dir)
}

pub(crate) fn read_character_in(root: &Path, id: &str) -> Result<Character, String> {
    let dir = root.join(id);
    let file = dir.join("character.md");
    let text = std::fs::read_to_string(&file)
        .map_err(|e| format!("character {id}: {}: {e}", file.display()))?;
    let Some((head, body)) = split(&text) else {
        return Err(format!(
            "characters/{id}/character.md has no header between --- lines"
        ));
    };
    let yaml = yaml_rust2::YamlLoader::load_from_str(head)
        .map_err(|e| format!("characters/{id}/character.md: its header is not YAML: {e}"))?;
    let raw = yaml.first().map_or(Json::Null, Json::from_yaml);
    let header: Header = super::from_json(&raw, "(header)")
        .map_err(|e| format!("characters/{id}/character.md {e}"))?;
    let build = read_json::<Value>(&dir.join("build.json"))
        .ok()
        .and_then(|b| {
            Some((
                b["id"].as_str()?.to_string(),
                b["name"].as_str()?.to_string(),
            ))
        });
    Ok(Character {
        id: id.to_string(),
        file,
        header,
        card: body.trim_start().to_string(),
        build,
    })
}

/// A world's default table (characters design §6.3).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    /// Who sits, in seat order.
    pub party: Vec<String>,
    /// Whose seat is the human's.
    pub human: Option<String>,
    /// A seat another character takes (CON-92): the seat's handle to the character who sits in
    /// it, whose header the table reads (a made hero in a companion's seat). Never in a world file.
    #[serde(skip)]
    pub stands_in: std::collections::BTreeMap<String, String>,
}

impl Table {
    /// The companion whose seat a made hero took: the one who left the company (rule O1 of
    /// `docs/design/prologue-party-and-handoff-design.md`).
    pub fn left(&self) -> Option<&str> {
        self.stands_in.keys().next().map(String::as_str)
    }
}

#[derive(Deserialize)]
struct WorldFile {
    table: Table,
}

/// The default table of the pack's world, from `worlds/<map>/world.json`; none for a pack on no
/// world, or a world with no such file.
pub fn world_table(pack: &Path) -> Result<Option<Table>, String> {
    world_table_among(&super::campaign::worlds(), pack)
}

/// [`world_table`], with the shared worlds under `worlds`.
pub(crate) fn world_table_among(worlds: &Path, pack: &Path) -> Result<Option<Table>, String> {
    let Some(map) = pack_map(pack)? else {
        return Ok(None);
    };
    let file = world_dir_among(worlds, pack, &map).join("world.json");
    if !file.exists() {
        return Ok(None);
    }
    Ok(Some(read_json::<WorldFile>(&file)?.table))
}

/// The skeleton's `party[]` records as the table seats them: each character's header, its card
/// file, and its seat.
pub fn party_records(table: &Table) -> Result<Vec<Json>, String> {
    table
        .party
        .iter()
        .map(|id| {
            let c = match table.stands_in.get(id) {
                Some(hero) => read_made(hero)?,
                None => read_character(id)?,
            };
            let mut record = IndexMap::new();
            let mut put = |key: &str, value: Option<Json>| {
                if let Some(value) = value {
                    record.insert(key.to_string(), value);
                }
            };
            let text = |s: &str| Json::String(s.to_string());
            put("handle", Some(text(id)));
            let seat = if table.human.as_deref() == Some(id) {
                "human"
            } else {
                "ai"
            };
            put("seat", Some(text(seat)));
            put("card", Some(text(&c.file.to_string_lossy())));
            // A made hero's header has a name and no other names (CON-92).
            let names = if c.header.names.is_empty() {
                vec![c.header.name.clone()]
            } else {
                c.header.names.clone()
            };
            put(
                "names",
                Some(Json::Array(names.iter().map(|n| text(n)).collect())),
            );
            put("pronouns", c.header.pronouns.as_deref().map(text));
            put("name_ru", c.header.name_ru.as_deref().map(text));
            put("look", c.header.look.as_deref().map(text));
            put("look_ru", c.header.look_ru.as_deref().map(text));
            put("oath", c.header.oath.as_deref().map(text));
            put("oath_ru", c.header.oath_ru.as_deref().map(text));
            Ok(Json::Object(record))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_is_the_text_below_the_header() {
        assert_eq!(
            card_of("---\nname: A\n---\n\n# A\n\nBody.\n"),
            "# A\n\nBody.\n"
        );
        assert_eq!(card_of("# A\n"), "# A\n");
    }

    #[test]
    fn the_four_read_and_their_names_are_their_builds() {
        for id in ["bren", "torva", "kit", "maren", "ilsa"] {
            let c = read_character(id).unwrap();
            let (_, name) = c.build.clone().expect("a build");
            assert_eq!(c.header.name, name, "{id}");
            assert!(c.card.starts_with(&format!("# {name}")), "{id}");
            // Each is played as a person on the route where they left (party design O1).
            assert!(c.header.pronouns.is_some(), "{id}");
        }
    }
}
