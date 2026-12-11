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
    #[serde(
        rename = "$schema",
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub schema: Option<String>,
    /// A note for people editing the file.
    #[serde(
        rename = "_comment",
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub comment: Option<String>,
    /// The skeleton format, one of [`FORMAT_VERSIONS`].
    #[serde(deserialize_with = "whole")]
    pub format_version: i64,
    /// The pack's id.
    pub id: String,
    /// Its title.
    pub title: String,
    /// The title a Russian run's seat shows (MAP-19).
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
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
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub world: Option<IndexMap<String, Json>>,
    /// A living-world pack only: the last game day a run plays.
    #[serde(
        default,
        deserialize_with = "whole_or_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub day_limit: Option<i64>,
    /// `adventure.json` only (ENG-44): the world map and place a pack with no campaign plays at.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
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
    #[serde(
        rename = "_comment",
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub comment: Option<String>,
    /// The character's creature handle in the first scene's file.
    pub handle: String,
    /// Who plays it by default.
    pub seat: SeatKind,
    /// Its personality card (CHR-5).
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub card: Option<String>,
    /// Every form of the character's name.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub names: Option<Vec<String>>,
    /// How the table refers to the character.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub pronouns: Option<String>,
    /// The one Russian form the agents write in a Russian run (AGT-38).
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub name_ru: Option<String>,
    /// How the others see the character, in one line (MAP-24).
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub look: Option<String>,
    /// `look` in a Russian run.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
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
    #[serde(
        rename = "_comment",
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub comment: Option<String>,
    /// The NPC's id.
    pub id: String,
    /// The person's record in the world's people file (MAP-38); equals `id`.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub person: Option<String>,
    /// What the characters call them; only without `person`.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// What a Russian run calls them; only without `person`.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub name_ru: Option<String>,
    /// Every form of their name the story may use.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub names: Option<Vec<String>>,
    /// Who they are.
    pub prose: String,
    /// An entry of `stat_blocks` they fight as (format 2).
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub stat_block: Option<String>,
    /// The scene and handle the NPC has when it is also an engine creature.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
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
    #[serde(
        rename = "_comment",
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub comment: Option<String>,
    /// What the Narrator names in `place_creature`.
    pub id: String,
    /// A stat block id in the engine's registry.
    pub monster: String,
    /// Which side of a fight it is on.
    #[serde(default)]
    pub side: Side,
    /// What the table calls the creature instead of the stat block's name.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    /// Coin and items each such creature carries.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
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
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub coins: Option<Coins>,
    /// Its items.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub items: Option<Vec<Carried>>,
}

/// Coins by kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coins {
    /// Copper.
    #[serde(
        default,
        deserialize_with = "count_or_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub cp: Option<u64>,
    /// Silver.
    #[serde(
        default,
        deserialize_with = "count_or_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub sp: Option<u64>,
    /// Electrum.
    #[serde(
        default,
        deserialize_with = "count_or_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub ep: Option<u64>,
    /// Gold.
    #[serde(
        default,
        deserialize_with = "count_or_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub gp: Option<u64>,
    /// Platinum.
    #[serde(
        default,
        deserialize_with = "count_or_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub pp: Option<u64>,
}

/// An item carried, and how many.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Carried {
    /// An item id as on a sheet.
    pub item: String,
    /// How many, at least 1.
    #[serde(deserialize_with = "count")]
    pub quantity: u64,
}

/// Which engine check fits which player intent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckHint {
    /// A note for people editing the file.
    #[serde(
        rename = "_comment",
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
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
    #[serde(
        rename = "_comment",
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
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
    #[serde(
        rename = "_comment",
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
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
    #[serde(
        rename = "_comment",
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub comment: Option<String>,
    /// The engine scene id.
    pub id: String,
    /// Its title.
    pub title: String,
    /// The title a Russian run's seat shows.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub title_ru: Option<String>,
    /// Its beat.
    pub beat: Beat,
    /// The scene's share of the run.
    #[serde(
        default,
        deserialize_with = "whole_or_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_minutes: Option<i64>,
    /// Its prose file.
    pub prose: String,
    /// NPCs present, by id.
    #[serde(default)]
    pub npcs: Vec<String>,
    /// The scene's place (MAP-39).
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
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
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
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

/// The faults found so far, each `path: message`.
#[derive(Default)]
struct Faults(Vec<String>);

impl Faults {
    fn fault(&mut self, at: impl std::fmt::Display, message: &str) {
        self.0.push(format!("{at}: {message}"));
    }

    /// An id that must be a plain name.
    fn id(&mut self, at: impl std::fmt::Display, text: &str) {
        if !plain_id(text) {
            self.fault(at, "a plain name: letters, digits, _ and -");
        }
    }

    /// A string that may not be empty (zod's `.min(1)`).
    fn some(&mut self, at: impl std::fmt::Display, text: &str) {
        if text.is_empty() {
            self.fault(at, "empty");
        }
    }

    /// An optional string that, when there, may not be empty.
    fn maybe(&mut self, at: impl std::fmt::Display, text: &Option<String>) {
        if let Some(text) = text {
            self.some(at, text);
        }
    }

    /// A list of strings none of which may be empty.
    fn each(&mut self, at: &str, texts: &[String]) {
        for (i, text) in texts.iter().enumerate() {
            self.some(format!("{at}.{i}"), text);
        }
    }

    /// A map whose keys and values may not be empty.
    fn map(&mut self, at: &str, map: &IndexMap<String, String>) {
        for (key, value) in map {
            self.some(format!("{at}.{key}"), key);
            self.some(format!("{at}.{key}"), value);
        }
    }
}

// DEPRECATED(CON-56): drop: a pack that does not load fails at load (F21 dropped by Stas,
// 2026-12-11).
/// The rules the TS schema adds to the fields' shape: plain ids, strings that may not be empty,
/// numbers in range, and the NPC rules.
pub fn problems(a: &Adventure) -> Vec<String> {
    let mut f = Faults::default();
    f.id("id", &a.id);
    f.some("title", &a.title);
    f.maybe("title_ru", &a.title_ru);
    f.some("licence", &a.licence);
    f.some("credit", &a.credit);
    f.each("prose", &a.prose);
    f.each("lore", &a.lore);
    f.map("glossary_ru", &a.glossary_ru);
    f.map("anchors_ru", &a.anchors_ru);
    f.map("glyphs", &a.glyphs);
    if a.party.is_empty() {
        f.fault("party", "at least one member");
    }
    for (i, p) in a.party.iter().enumerate() {
        let at = format!("party.{i}");
        f.id(format!("{at}.handle"), &p.handle);
        f.maybe(format!("{at}.card"), &p.card);
        f.each(
            &format!("{at}.names"),
            p.names.as_deref().unwrap_or_default(),
        );
        f.maybe(format!("{at}.pronouns"), &p.pronouns);
        f.maybe(format!("{at}.name_ru"), &p.name_ru);
        f.maybe(format!("{at}.look"), &p.look);
        f.maybe(format!("{at}.look_ru"), &p.look_ru);
    }
    for (i, n) in a.npcs.iter().enumerate() {
        let at = format!("npcs.{i}");
        f.id(format!("{at}.id"), &n.id);
        if let Some(person) = &n.person {
            f.id(format!("{at}.person"), person);
        }
        f.maybe(format!("{at}.name"), &n.name);
        f.maybe(format!("{at}.name_ru"), &n.name_ru);
        f.each(
            &format!("{at}.names"),
            n.names.as_deref().unwrap_or_default(),
        );
        f.some(format!("{at}.prose"), &n.prose);
        if let Some(block) = &n.stat_block {
            f.id(format!("{at}.stat_block"), block);
        }
        for (j, c) in n.creatures.iter().flatten().enumerate() {
            f.id(format!("{at}.creatures.{j}.scene"), &c.scene);
            f.id(format!("{at}.creatures.{j}.handle"), &c.handle);
        }
        if n.person.is_none() && n.name.is_none() {
            f.fault(format!("{at}.name"), "an NPC with no person needs a name");
        }
        if n.person.is_some() && (n.name.is_some() || n.name_ru.is_some()) {
            f.fault(
                format!("{at}.person"),
                "an NPC with a person takes its name and name_ru from the record",
            );
        }
        if n.person.as_ref().is_some_and(|p| *p != n.id) {
            f.fault(format!("{at}.person"), "person must equal the NPC's id");
        }
    }
    for (i, s) in a.stat_blocks.iter().enumerate() {
        let at = format!("stat_blocks.{i}");
        f.id(format!("{at}.id"), &s.id);
        f.some(format!("{at}.monster"), &s.monster);
        if s.name
            .as_ref()
            .is_some_and(|n| n.is_empty() || n.chars().count() > 40)
        {
            f.fault(format!("{at}.name"), "1 to 40 characters");
        }
        for (j, c) in s
            .carries
            .iter()
            .flat_map(|c| c.items.iter().flatten())
            .enumerate()
        {
            f.id(format!("{at}.carries.items.{j}.item"), &c.item);
            if c.quantity == 0 {
                f.fault(format!("{at}.carries.items.{j}.quantity"), "at least 1");
            }
        }
    }
    if a.scenes.is_empty() {
        f.fault("scenes", "at least one scene");
    }
    for (i, s) in a.scenes.iter().enumerate() {
        let at = format!("scenes.{i}");
        f.id(format!("{at}.id"), &s.id);
        f.some(format!("{at}.title"), &s.title);
        f.maybe(format!("{at}.title_ru"), &s.title_ru);
        if s.target_minutes.is_some_and(|m| m < 1) {
            f.fault(format!("{at}.target_minutes"), "a whole number from 1");
        }
        f.some(format!("{at}.prose"), &s.prose);
        for (j, n) in s.npcs.iter().enumerate() {
            f.id(format!("{at}.npcs.{j}"), n);
        }
        if let Some(place) = &s.place {
            f.id(format!("{at}.place"), place);
        }
        for (j, u) in s.anchors_used.iter().enumerate() {
            f.0.extend(u.problems(&format!("{at}.anchors_used.{j}")));
        }
        for (j, spot) in s.spots.iter().enumerate() {
            f.0.extend(spot.problems(&format!("{at}.spots.{j}")));
        }
        for (j, c) in s.checks.iter().enumerate() {
            f.id(format!("{at}.checks.{j}.check"), &c.check);
            f.some(format!("{at}.checks.{j}.intent"), &c.intent);
        }
        for (j, e) in s.encounters.iter().enumerate() {
            f.id(format!("{at}.encounters.{j}.encounter"), &e.encounter);
            f.some(format!("{at}.encounters.{j}.when"), &e.when);
        }
        for (j, e) in s.exits.iter().enumerate() {
            f.id(format!("{at}.exits.{j}.to"), &e.to);
            f.some(format!("{at}.exits.{j}.when"), &e.when);
        }
    }
    if a.day_limit.is_some_and(|d| d < 1) {
        f.fault("day_limit", "a whole number from 1");
    }
    if let Some(site) = &a.site {
        f.id("site.map", &site.map);
        f.id("site.place", &site.place);
    }
    f.0
}

// DEPRECATED(CON-56): drop `whole` and `count`: JavaScript's Number.isInteger rule only kept TS's
// answers (N02 dropped by Stas, 2026-12-11).
/// A whole number, written as an integer or as a float with nothing after the point
/// (`Number.isInteger` counts `2.0` as whole, and so does zod's `.int()`).
pub(crate) fn whole<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<i64, D::Error> {
    let number = f64::deserialize(reader)?;
    if number.fract() == 0.0 && number.abs() < 9_007_199_254_740_992.0 {
        Ok(number as i64)
    } else {
        Err(serde::de::Error::custom(format!(
            "{number} is not a whole number"
        )))
    }
}

/// A count: a [`whole`] number, not below zero (zod's `.int().nonnegative()`), so `2.0` reads as 2.
pub(crate) fn count<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<u64, D::Error> {
    let number = whole(reader)?;
    u64::try_from(number).map_err(|_| serde::de::Error::custom(format!("{number} is below zero")))
}

/// [`count`], for a field that may be left out (`null` refused).
pub(crate) fn count_or_none<'de, D: serde::Deserializer<'de>>(
    reader: D,
) -> Result<Option<u64>, D::Error> {
    count(reader).map(Some)
}

/// [`whole`], for a field that may be left out.
pub(crate) fn whole_or_none<'de, D: serde::Deserializer<'de>>(
    reader: D,
) -> Result<Option<i64>, D::Error> {
    whole(reader).map(Some)
}

// DEPRECATED(CON-56): drop with `russian_names`: one language in the table's code (F08 dropped by
// Stas, 2026-12-11).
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
        let floats: Json = serde_json::from_value(serde_json::json!({
            "format_version": 2.0, "id": "p", "title": "P", "licence": "CC-BY-4.0", "credit": "us",
            "prose": ["a.md"], "lore": [""], "party": [{"handle": "bren", "seat": "human", "name_ru": ""}],
            "scenes": [{"id": "s1", "title": "S", "beat": "social", "prose": "s.md", "target_minutes": 10.0,
                        "checks": [{"check": "c", "intent": ""}], "exits": []}]
        }))
        .unwrap();
        assert_eq!(
            parse(&floats).unwrap_err(),
            [
                "lore.0: empty",
                "party.0.name_ru: empty",
                "scenes.0.checks.0.intent: empty"
            ],
            "2.0 and 10.0 are whole numbers, as zod's .int() reads them"
        );
        let carried: Json = serde_json::from_value(serde_json::json!({
            "format_version": 2, "id": "p", "title": "P", "licence": "CC-BY-4.0", "credit": "us",
            "prose": ["a.md"], "party": [{"handle": "bren", "seat": "human"}],
            "stat_blocks": [{"id": "osric", "monster": "bandit",
                             "carries": {"coins": {"sp": 2.0}, "items": [{"item": "potion_of_healing", "quantity": 1.0}]}}],
            "scenes": [{"id": "s1", "title": "S", "beat": "social", "prose": "s.md", "exits": []}]
        }))
        .unwrap();
        let read = parse(&carried)
            .expect("2.0 coins and a 1.0 quantity are whole, as zod's .int() reads them");
        let carries = read.stat_blocks[0].carries.as_ref().unwrap();
        assert_eq!(carries.coins.as_ref().unwrap().sp, Some(2));
        assert_eq!(carries.items.as_ref().unwrap()[0].quantity, 1);
        let mut halves = carried.clone();
        if let Json::Object(root) = &mut halves {
            let text = serde_json::to_string(&root["stat_blocks"])
                .unwrap()
                .replace("2.0", "2.5");
            root.insert("stat_blocks".into(), serde_json::from_str(&text).unwrap());
        }
        assert!(parse(&halves).unwrap_err()[0].contains("2.5 is not a whole number"));
        let null: Json = serde_json::from_str(&serde_json::to_string(&carried).unwrap().replacen(
            r#""id":"p""#,
            r#""id":"p","title_ru":null"#,
            1,
        ))
        .unwrap();
        let faults = parse(&null).unwrap_err();
        assert!(
            faults[0].starts_with("title_ru: invalid type: null"),
            "{faults:?}"
        );
        let unknown: Json = serde_json::from_str(r#"{"format_version": 1, "odd": 1}"#).unwrap();
        let faults = parse(&unknown).unwrap_err();
        assert!(
            faults[0].starts_with("odd: unknown field `odd`"),
            "{faults:?}"
        );
    }
}
