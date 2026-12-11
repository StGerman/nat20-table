//! A scenario pack's skeleton, `adventure.json` or `campaign.json` (TS `game/src/pack/adventure.ts`;
//! M6 spec §4, decision 0031): what can break the game, typed and checked; everything else is
//! Markdown prose the Narrator reads as written. The engine never reads this file, so its type
//! lives here, not in a contract crate.
//!
//! [`parse`] reads it the way the TS schema does: unknown fields are refused, lists and maps left
//! out are empty, and the rules the schema adds to its shape ([`problems`]) are checked after.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use super::json::Json;
use super::place::{AnchorUsed, Spot};

/// The skeleton versions this game reads. A format change adds one and keeps reading the old.
pub const FORMAT_VERSIONS: [i64; 2] = [1, 2];

/// The first format with `stat_blocks` (API-33, AGT-24): a pack of format 1 may not list them.
pub const STAT_BLOCKS_SINCE: i64 = 2;

/// The first format whose DM gets `steal` and `loot` beside `give` (ITM-6, MAP-37).
pub const GOODS_SINCE: i64 = 2;

/// The sections of a personality card (CHR-5), each a `## ` heading under the card's `# Name`.
pub const CARD_SECTIONS: [&str; 6] = [
    "Goal",
    "Temperament",
    "Quirk",
    "With the party",
    "Voice",
    "Talk and silence",
];

/// A scenario pack's skeleton, after its text scenes and people are filled in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adventure {
    /// For editors: the path or URL of the schema.
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    /// A note for people editing the file.
    #[serde(rename = "_comment", default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The skeleton format, one of [`FORMAT_VERSIONS`].
    pub format_version: i64,
    /// The pack's id.
    pub id: String,
    /// Its title.
    pub title: String,
    /// The title a Russian run's seat shows (MAP-19).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_ru: Option<String>,
    /// The pack's licence.
    pub licence: String,
    /// Who to credit.
    pub credit: String,
    /// Adventure-wide prose files.
    pub prose: Vec<String>,
    /// Setting text the Narrator reads; paths may leave the pack.
    #[serde(default)]
    pub lore: Vec<String>,
    /// The party, in seat order.
    pub party: Vec<PartyMember>,
    /// Named NPCs.
    #[serde(default)]
    pub npcs: Vec<Npc>,
    /// How a Russian run says the pack's hard words (AGT-85), in the file's order.
    #[serde(default)]
    pub glossary_ru: IndexMap<String, String>,
    /// What a Russian seat calls each scene anchor (AGT-98).
    #[serde(default)]
    pub anchors_ru: IndexMap<String, String>,
    /// One glyph per creature kind for the turn-order line (AGT-67).
    #[serde(default)]
    pub glyphs: IndexMap<String, String>,
    /// The only creatures the Narrator may place beyond the scene files (format 2 on).
    #[serde(default)]
    pub stat_blocks: Vec<StatBlock>,
    /// The scenes, in play order.
    pub scenes: Vec<Scene>,
    /// A campaign's world block (MAP-7), as written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world: Option<IndexMap<String, Json>>,
    /// A living-world pack only: the last game day a run plays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_limit: Option<i64>,
    /// `adventure.json` only (ENG-44): the world map and place a pack with no campaign plays at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<Site>,
}

/// Where a pack with no campaign is played (ENG-44, decision 0075).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    /// The world map.
    pub map: String,
    /// The place on it whose `pack_slot` is this pack.
    pub place: String,
}

/// One party member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartyMember {
    /// A note for people editing the file.
    #[serde(rename = "_comment", default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The character's creature handle in the first scene's file.
    pub handle: String,
    /// Who plays it by default.
    pub seat: SeatKind,
    /// Its personality card (CHR-5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<String>,
    /// Every form of the character's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<Vec<String>>,
    /// How the table refers to the character.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pronouns: Option<String>,
    /// The one Russian form the agents write in a Russian run (AGT-38).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_ru: Option<String>,
    /// How the others see the character, in one line (MAP-24).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// `look` in a Russian run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look_ru: Option<String>,
}

/// Who plays a party member by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeatKind {
    /// The human.
    Human,
    /// An AI player agent.
    Ai,
}

/// A named NPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Npc {
    /// A note for people editing the file.
    #[serde(rename = "_comment", default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The NPC's id.
    pub id: String,
    /// The person's record in the world's people file (MAP-38); equals `id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    /// What the characters call them; only without `person`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What a Russian run calls them; only without `person`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_ru: Option<String>,
    /// Every form of their name the story may use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<Vec<String>>,
    /// Who they are.
    pub prose: String,
    /// An entry of `stat_blocks` they fight as (format 2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stat_block: Option<String>,
    /// The scene and handle the NPC has when it is also an engine creature.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creatures: Option<Vec<NpcCreature>>,
}

/// A scene creature an NPC may be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NpcCreature {
    /// A scene id of this skeleton.
    pub scene: String,
    /// A creature in that scene's file.
    pub handle: String,
}

/// A creature the Narrator may bring in (API-33, AGT-24).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatBlock {
    /// A note for people editing the file.
    #[serde(rename = "_comment", default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// What the Narrator names in `place_creature`.
    pub id: String,
    /// A stat block id in the engine's registry.
    pub monster: String,
    /// Which side of a fight it is on.
    #[serde(default)]
    pub side: Side,
    /// What the table calls the creature instead of the stat block's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Coin and items each such creature carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carries: Option<Carries>,
}

/// A side of a fight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// Against the party.
    #[default]
    Hostile,
    /// Neither.
    Neutral,
    /// Beside the party.
    Party,
}

/// What a placed creature carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Carries {
    /// Its coins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coins: Option<Coins>,
    /// Its items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<Carried>>,
}

/// Coins by kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coins {
    /// Copper.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cp: Option<u64>,
    /// Silver.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sp: Option<u64>,
    /// Electrum.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ep: Option<u64>,
    /// Gold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gp: Option<u64>,
    /// Platinum.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pp: Option<u64>,
}

/// An item carried, and how many.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Carried {
    /// An item id as on a sheet.
    pub item: String,
    /// How many, at least 1.
    pub quantity: u64,
}

/// Which engine check fits which player intent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckHint {
    /// A note for people editing the file.
    #[serde(rename = "_comment", default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// A check id in the scene's file.
    pub check: String,
    /// The kind of thing a character says or does that this check answers.
    pub intent: String,
}

/// A fight the scene holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EncounterHint {
    /// A note for people editing the file.
    #[serde(rename = "_comment", default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// An encounter id in the scene's file.
    pub encounter: String,
    /// What starts it.
    pub when: String,
}

/// A way out of a scene.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exit {
    /// A note for people editing the file.
    #[serde(rename = "_comment", default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The scene it loads.
    pub to: String,
    /// What ends the scene this way.
    pub when: String,
    /// Who goes along.
    pub carry: Carry,
}

/// Who goes along through an exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Carry {
    /// The party.
    Party,
    /// The party and any creature that surrendered to it.
    PartyAndCaptives,
}

/// What kind of beat a scene is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Beat {
    /// Talk.
    Social,
    /// Looking around.
    Exploration,
    /// A fight.
    Fight,
    /// Telling.
    #[default]
    Narrative,
}

/// The rest a scene offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rest {
    /// A Short Rest.
    Short,
}

/// One scene, in play order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    /// A note for people editing the file.
    #[serde(rename = "_comment", default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The engine scene id.
    pub id: String,
    /// Its title.
    pub title: String,
    /// The title a Russian run's seat shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_ru: Option<String>,
    /// Its beat.
    pub beat: Beat,
    /// The scene's share of the run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_minutes: Option<i64>,
    /// Its prose file.
    pub prose: String,
    /// NPCs present, by id.
    #[serde(default)]
    pub npcs: Vec<String>,
    /// The scene's place (MAP-39).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The place anchors this scene shows.
    #[serde(default)]
    pub anchors_used: Vec<AnchorUsed>,
    /// Start points of this scene's own.
    #[serde(default)]
    pub spots: Vec<Spot>,
    /// Check hints.
    #[serde(default)]
    pub checks: Vec<CheckHint>,
    /// Encounter hints.
    #[serde(default)]
    pub encounters: Vec<EncounterHint>,
    /// A Short Rest offered here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rest: Option<Rest>,
    /// Its ways out; empty for the last scene.
    pub exits: Vec<Exit>,
}

/// Reads a skeleton, its text scenes already filled in: the fields' shape first, then the rules
/// the schema adds to it. Each fault is `path: message`, the path in the TS schema's dotted form
/// (`npcs.0.name`), or `(root)`.
pub fn parse(raw: &Json) -> Result<Adventure, Vec<String>> {
    let adventure: Adventure = super::from_json(raw, "(root)").map_err(|f| vec![f])?;
    let faults = problems(&adventure);
    if faults.is_empty() {
        Ok(adventure)
    } else {
        Err(faults)
    }
}

/// Whether `text` is a plain name, as the engine's ids are: letters, digits, `_` and `-`.
pub fn plain_id(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// The rules the TS schema adds to the fields' shape.
pub fn problems(a: &Adventure) -> Vec<String> {
    let mut out = Vec::new();
    let mut id = |at: String, text: &str| {
        if !plain_id(text) {
            out.push(format!("{at}: a plain name: letters, digits, _ and -"));
        }
    };
    id("id".into(), &a.id);
    for (i, p) in a.party.iter().enumerate() {
        id(format!("party.{i}.handle"), &p.handle);
    }
    for (i, n) in a.npcs.iter().enumerate() {
        id(format!("npcs.{i}.id"), &n.id);
        if let Some(person) = &n.person {
            id(format!("npcs.{i}.person"), person);
        }
        if let Some(block) = &n.stat_block {
            id(format!("npcs.{i}.stat_block"), block);
        }
        for (j, c) in n.creatures.iter().flatten().enumerate() {
            id(format!("npcs.{i}.creatures.{j}.scene"), &c.scene);
            id(format!("npcs.{i}.creatures.{j}.handle"), &c.handle);
        }
    }
    for (i, s) in a.stat_blocks.iter().enumerate() {
        id(format!("stat_blocks.{i}.id"), &s.id);
        for (j, c) in s
            .carries
            .iter()
            .flat_map(|c| c.items.iter().flatten())
            .enumerate()
        {
            id(format!("stat_blocks.{i}.carries.items.{j}.item"), &c.item);
        }
    }
    for (i, s) in a.scenes.iter().enumerate() {
        id(format!("scenes.{i}.id"), &s.id);
        for (j, n) in s.npcs.iter().enumerate() {
            id(format!("scenes.{i}.npcs.{j}"), n);
        }
        if let Some(place) = &s.place {
            id(format!("scenes.{i}.place"), place);
        }
        for (j, c) in s.checks.iter().enumerate() {
            id(format!("scenes.{i}.checks.{j}.check"), &c.check);
        }
        for (j, e) in s.encounters.iter().enumerate() {
            id(format!("scenes.{i}.encounters.{j}.encounter"), &e.encounter);
        }
        for (j, e) in s.exits.iter().enumerate() {
            id(format!("scenes.{i}.exits.{j}.to"), &e.to);
        }
    }
    if let Some(site) = &a.site {
        id("site.map".into(), &site.map);
        id("site.place".into(), &site.place);
    }
    let mut fault = |at: String, message: &str| out.push(format!("{at}: {message}"));
    let mut some = |at: String, text: &str| {
        if text.is_empty() {
            fault(at, "empty");
        }
    };
    some("title".into(), &a.title);
    some("licence".into(), &a.licence);
    some("credit".into(), &a.credit);
    if let Some(t) = &a.title_ru {
        some("title_ru".into(), t);
    }
    for (i, p) in a.prose.iter().chain(&a.lore).enumerate() {
        some(format!("prose.{i}"), p);
    }
    for (i, s) in a.scenes.iter().enumerate() {
        some(format!("scenes.{i}.title"), &s.title);
        some(format!("scenes.{i}.prose"), &s.prose);
    }
    for (i, n) in a.npcs.iter().enumerate() {
        some(format!("npcs.{i}.prose"), &n.prose);
    }
    for (key, value) in a.glossary_ru.iter().chain(&a.anchors_ru).chain(&a.glyphs) {
        some(key.clone(), key);
        some(key.clone(), value);
    }
    let mut fault = |at: String, message: &str| out.push(format!("{at}: {message}"));
    if a.party.is_empty() {
        fault("party".into(), "at least one member");
    }
    if a.scenes.is_empty() {
        fault("scenes".into(), "at least one scene");
    }
    for (i, s) in a.scenes.iter().enumerate() {
        if s.target_minutes.is_some_and(|m| m < 1) {
            fault(
                format!("scenes.{i}.target_minutes"),
                "a whole number from 1",
            );
        }
    }
    if a.day_limit.is_some_and(|d| d < 1) {
        fault("day_limit".into(), "a whole number from 1");
    }
    for (i, s) in a.stat_blocks.iter().enumerate() {
        if s.monster.is_empty() {
            fault(format!("stat_blocks.{i}.monster"), "empty");
        }
        if s.name
            .as_ref()
            .is_some_and(|n| n.is_empty() || n.chars().count() > 40)
        {
            fault(format!("stat_blocks.{i}.name"), "1 to 40 characters");
        }
        for (j, c) in s
            .carries
            .iter()
            .flat_map(|c| c.items.iter().flatten())
            .enumerate()
        {
            if c.quantity == 0 {
                fault(
                    format!("stat_blocks.{i}.carries.items.{j}.quantity"),
                    "at least 1",
                );
            }
        }
    }
    for (i, n) in a.npcs.iter().enumerate() {
        if n.person.is_none() && n.name.is_none() {
            fault(
                format!("npcs.{i}.name"),
                "an NPC with no person needs a name",
            );
        }
        if n.person.is_some() && (n.name.is_some() || n.name_ru.is_some()) {
            fault(
                format!("npcs.{i}.person"),
                "an NPC with a person takes its name and name_ru from the record",
            );
        }
        if n.person.as_ref().is_some_and(|p| *p != n.id) {
            fault(format!("npcs.{i}.person"), "person must equal the NPC's id");
        }
    }
    for (i, s) in a.scenes.iter().enumerate() {
        for (j, u) in s.anchors_used.iter().enumerate() {
            out.extend(u.problems(&format!("scenes.{i}.anchors_used.{j}")));
        }
        for (j, spot) in s.spots.iter().enumerate() {
            out.extend(spot.problems(&format!("scenes.{i}.spots.{j}")));
        }
    }
    out
}

/// The declined forms of a Russian name among `names` (AGT-85), as ` (Брена, Брену, Бреном)`:
/// the forms that share the name's stem and are Cyrillic only. Empty when there are none.
fn declined(name: &str, names: &[String]) -> String {
    let stem = name
        .strip_suffix(|c: char| "аяоеёыиуюй".contains(c))
        .unwrap_or(name);
    let forms: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|form| {
            *form != name
                && form.starts_with(stem)
                && !form.is_empty()
                && form.chars().all(cyrillic)
        })
        .collect();
    if forms.is_empty() {
        String::new()
    } else {
        format!(" ({})", forms.join(", "))
    }
}

/// Whether a character is of the Cyrillic script (`\p{Script=Cyrillic}`).
fn cyrillic(c: char) -> bool {
    matches!(c as u32,
        0x0400..=0x052F | 0x1C80..=0x1C8F | 0x1D2B | 0x1D78 | 0x2DE0..=0x2DFF | 0xA640..=0xA69F
        | 0xFE2E..=0xFE2F | 0x1E030..=0x1E08F)
}

/// The pack's canonical Russian names (AGT-38): party members by handle, then the NPCs by id when
/// `npcs` is set. NPCs are scenario data, so a player's prompt gets the party's names alone
/// (Rule 3).
pub fn russian_names(adventure: &Adventure, npcs: bool) -> Vec<String> {
    let party = adventure.party.iter().filter_map(|p| {
        p.name_ru.as_ref().map(|ru| {
            format!(
                "{}: {ru}{}",
                p.handle,
                declined(ru, p.names.as_deref().unwrap_or_default())
            )
        })
    });
    let others = adventure
        .npcs
        .iter()
        .filter(|_| npcs)
        .filter_map(|n| n.name_ru.as_ref().map(|ru| format!("{}: {ru}", n.id)));
    party.chain(others).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declined_forms_share_the_stem_and_script() {
        let names = ["Брен", "Брена", "Брену", "Бреном", "Bren", "Брен-2"].map(String::from);
        assert_eq!(declined("Брен", &names), " (Брена, Брену, Бреном)");
        let names = ["Ильза", "Ильзы", "Ильса"].map(String::from);
        assert_eq!(declined("Ильза", &names), " (Ильзы)");
        assert_eq!(declined("Ильза", &[]), "");
    }

    #[test]
    fn the_skeleton_rules_name_their_path() {
        let raw: Json = serde_json::from_value(serde_json::json!({
            "format_version": 2, "id": "p", "title": "P", "licence": "CC-BY-4.0", "credit": "us",
            "prose": [], "party": [{"handle": "bren", "seat": "human"}],
            "npcs": [{"id": "osric", "person": "hale", "name": "Osric", "prose": "o.md"}],
            "scenes": [{"id": "s1", "title": "S", "beat": "social", "prose": "s.md", "exits": []}]
        }))
        .unwrap();
        let faults = parse(&raw).unwrap_err();
        assert!(
            faults.contains(
                &"npcs.0.person: an NPC with a person takes its name and name_ru from the record"
                    .into()
            )
        );
        assert!(faults.contains(&"npcs.0.person: person must equal the NPC's id".into()));
        let unknown: Json = serde_json::from_str(r#"{"format_version": 1, "odd": 1}"#).unwrap();
        let faults = parse(&unknown).unwrap_err();
        assert!(
            faults[0].starts_with("odd: unknown field `odd`"),
            "{faults:?}"
        );
    }
}
