//! A scenario pack's skeleton, `adventure.json` or `campaign.json` (TS `game/src/pack/adventure.ts`;
//! M6 spec §4, decision 0031): what can break the game, typed and checked; everything else is
//! Markdown prose the Narrator reads as written. The engine never reads this file, so its type
//! lives here, not in a contract crate.
//!
//! [`parse`] reads it the way the TS schema does: unknown fields are refused, lists and maps left
//! out are empty, and the rules the schema adds to its shape ([`problems`]) are checked after.

use indexmap::IndexMap;
use nat20_seat_contract::SeatHour;
use serde::{Deserialize, Serialize};

use super::company::NpcRole;
use super::json::Json;
use super::place::{AnchorUsed, Spot};

/// The skeleton versions this game reads. A format change adds one and keeps reading the old.
pub const FORMAT_VERSIONS: [i64; 2] = [1, 2];

/// The first format with `stat_blocks` (API-33, AGT-24): a pack of format 1 may not list them.
pub const STAT_BLOCKS_SINCE: i64 = 2;

/// The first format whose DM gets `steal` and `loot` beside `give` (ITM-6, MAP-37).
pub const GOODS_SINCE: i64 = 2;

/// The sections of a personality card (CHR-5), each a `## ` heading under the card's `# Name`.
pub const CARD_SECTIONS: [&str; 5] = ["Goal", "Temperament", "Quirk", "With the party", "Voice"];

/// The sections that say when a card's player speaks and stays quiet: the archetype's
/// "What I play for" (`bible/player-archetypes.md`, AGT-186) or, on a card with no archetype,
/// "Talk and silence". A card has one of them.
pub const CARD_SPEAKS: [&str; 2] = ["What I play for", "Talk and silence"];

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
    /// The party, in seat order: the world's table and `characters/` when the file lists none
    /// (MAP-47, filled in by [`super::text_scene::expand`]).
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
        deserialize_with = "super::present",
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
    /// The pack that follows this one at the same table, by its id (CON-153; rule H3 of
    /// `docs/design/prologue-party-and-handoff-design.md`): a pack on this pack's map.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub then: Option<String>,
    /// Offers the pack to players of the cloud (CON-73, your-stories design §5): a pack without it
    /// opens from the command line only, so a draft is offered to nobody.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub offer: Option<Offered>,
}

/// How a pack is offered to a player who chooses a new story.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offered {
    /// Its place among the offered packs, from 1; two of the same number go by id.
    pub order: u32,
    /// One sentence about it.
    pub line: String,
    /// The same in Russian.
    pub line_ru: String,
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
    /// What the character has sworn, in their own words (AGT-188).
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub oath: Option<String>,
    /// `oath` in a Russian run.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub oath_ru: Option<String>,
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
    /// `left` for the companion who left the company (CON-153; rule O1 of
    /// `docs/design/prologue-party-and-handoff-design.md`): the entry has no name of its own, and
    /// the table gives it that character's.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub role: Option<NpcRole>,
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
    /// How hurt or ill each such creature already is, as a scene file's `hurt` (API-125).
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub hurt: Option<nat20_api_contract::Hurt>,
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
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub cp: Option<u64>,
    /// Silver.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub sp: Option<u64>,
    /// Electrum.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub ep: Option<u64>,
    /// Gold.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub gp: Option<u64>,
    /// Platinum.
    #[serde(
        default,
        deserialize_with = "super::present",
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
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_minutes: Option<i64>,
    /// What in the scene is worth having, and for whom (AGT-219): the Narrator's alone, one
    /// sentence.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub matters: Option<String>,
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
    /// The hour the scene plays at, for a run with no world clock (CON-159): `morning`, `day`,
    /// `evening` or `night`; absent is day. Where a clock runs, the clock says it.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub hour: Option<SeatHour>,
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
        f.member(&format!("party.{i}"), p);
    }
    for (i, n) in a.npcs.iter().enumerate() {
        f.npc(&format!("npcs.{i}"), n);
    }
    for (i, s) in a.stat_blocks.iter().enumerate() {
        f.stat_block(&format!("stat_blocks.{i}"), s);
    }
    if a.scenes.is_empty() {
        f.fault("scenes", "at least one scene");
    }
    for (i, s) in a.scenes.iter().enumerate() {
        f.scene(&format!("scenes.{i}"), s);
    }
    if a.day_limit.is_some_and(|d| d < 1) {
        f.fault("day_limit", "a whole number from 1");
    }
    if let Some(site) = &a.site {
        f.id("site.map", &site.map);
        f.id("site.place", &site.place);
    }
    if let Some(offer) = &a.offer {
        f.some("offer.line", &offer.line);
        f.some("offer.line_ru", &offer.line_ru);
    }
    if let Some(then) = &a.then {
        f.id("then", then);
        if *then == a.id {
            f.fault("then", "a pack is not followed by itself");
        }
    }
    f.0
}

/// The rules of the adventure's lists, one entry at a time; `at` is the entry's path.
impl Faults {
    fn member(&mut self, at: &str, p: &PartyMember) {
        self.id(format!("{at}.handle"), &p.handle);
        self.maybe(format!("{at}.card"), &p.card);
        self.each(
            &format!("{at}.names"),
            p.names.as_deref().unwrap_or_default(),
        );
        self.maybe(format!("{at}.pronouns"), &p.pronouns);
        self.maybe(format!("{at}.name_ru"), &p.name_ru);
        self.maybe(format!("{at}.look"), &p.look);
        self.maybe(format!("{at}.look_ru"), &p.look_ru);
        self.maybe(format!("{at}.oath"), &p.oath);
        self.maybe(format!("{at}.oath_ru"), &p.oath_ru);
    }

    fn npc(&mut self, at: &str, n: &Npc) {
        self.id(format!("{at}.id"), &n.id);
        if let Some(person) = &n.person {
            self.id(format!("{at}.person"), person);
        }
        self.maybe(format!("{at}.name"), &n.name);
        self.maybe(format!("{at}.name_ru"), &n.name_ru);
        self.each(
            &format!("{at}.names"),
            n.names.as_deref().unwrap_or_default(),
        );
        self.some(format!("{at}.prose"), &n.prose);
        if let Some(block) = &n.stat_block {
            self.id(format!("{at}.stat_block"), block);
        }
        for (j, c) in n.creatures.iter().flatten().enumerate() {
            self.id(format!("{at}.creatures.{j}.scene"), &c.scene);
            self.id(format!("{at}.creatures.{j}.handle"), &c.handle);
        }
        if n.role.is_some() {
            // The one who left (rule O1): the table reads who they are from that character.
            let own = n.person.is_some() || n.name.is_some() || n.name_ru.is_some();
            if own || n.names.is_some() {
                self.fault(
                    format!("{at}.role"),
                    "the one who left has no person, name, name_ru or names of its own",
                );
            }
        } else if n.person.is_none() && n.name.is_none() {
            self.fault(format!("{at}.name"), "an NPC with no person needs a name");
        }
        if n.person.is_some() && (n.name.is_some() || n.name_ru.is_some()) {
            self.fault(
                format!("{at}.person"),
                "an NPC with a person takes its name and name_ru from the record",
            );
        }
        if n.person.as_ref().is_some_and(|p| *p != n.id) {
            self.fault(format!("{at}.person"), "person must equal the NPC's id");
        }
    }

    fn stat_block(&mut self, at: &str, s: &StatBlock) {
        self.id(format!("{at}.id"), &s.id);
        self.some(format!("{at}.monster"), &s.monster);
        if s.name
            .as_ref()
            .is_some_and(|n| n.is_empty() || n.chars().count() > 40)
        {
            self.fault(format!("{at}.name"), "1 to 40 characters");
        }
        for (j, c) in s
            .carries
            .iter()
            .flat_map(|c| c.items.iter().flatten())
            .enumerate()
        {
            self.id(format!("{at}.carries.items.{j}.item"), &c.item);
            if c.quantity == 0 {
                self.fault(format!("{at}.carries.items.{j}.quantity"), "at least 1");
            }
        }
    }

    fn scene(&mut self, at: &str, s: &Scene) {
        self.id(format!("{at}.id"), &s.id);
        self.some(format!("{at}.title"), &s.title);
        self.maybe(format!("{at}.title_ru"), &s.title_ru);
        self.maybe(format!("{at}.matters"), &s.matters);
        if s.target_minutes.is_some_and(|m| m < 1) {
            self.fault(format!("{at}.target_minutes"), "a whole number from 1");
        }
        self.some(format!("{at}.prose"), &s.prose);
        for (j, n) in s.npcs.iter().enumerate() {
            self.id(format!("{at}.npcs.{j}"), n);
        }
        if let Some(place) = &s.place {
            self.id(format!("{at}.place"), place);
        }
        for (j, u) in s.anchors_used.iter().enumerate() {
            self.0.extend(u.problems(&format!("{at}.anchors_used.{j}")));
        }
        for (j, spot) in s.spots.iter().enumerate() {
            self.0.extend(spot.problems(&format!("{at}.spots.{j}")));
        }
        for (j, c) in s.checks.iter().enumerate() {
            self.id(format!("{at}.checks.{j}.check"), &c.check);
            self.some(format!("{at}.checks.{j}.intent"), &c.intent);
        }
        for (j, e) in s.encounters.iter().enumerate() {
            self.id(format!("{at}.encounters.{j}.encounter"), &e.encounter);
            self.some(format!("{at}.encounters.{j}.when"), &e.when);
        }
        for (j, e) in s.exits.iter().enumerate() {
            self.id(format!("{at}.exits.{j}.to"), &e.to);
            self.some(format!("{at}.exits.{j}.when"), &e.when);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let empties: Json = serde_json::from_value(serde_json::json!({
            "format_version": 2, "id": "p", "title": "P", "licence": "CC-BY-4.0", "credit": "us",
            "prose": ["a.md"], "lore": [""], "party": [{"handle": "bren", "seat": "human", "name_ru": ""}],
            "scenes": [{"id": "s1", "title": "S", "beat": "social", "prose": "s.md", "target_minutes": 10, "matters": "",
                        "checks": [{"check": "c", "intent": ""}], "exits": []}]
        }))
        .unwrap();
        assert_eq!(
            parse(&empties).unwrap_err(),
            [
                "lore.0: empty",
                "party.0.name_ru: empty",
                "scenes.0.matters: empty",
                "scenes.0.checks.0.intent: empty"
            ]
        );
        let floats: Json = serde_json::from_value(serde_json::json!({
            "format_version": 2.0, "id": "p", "title": "P", "licence": "CC-BY-4.0", "credit": "us",
            "prose": ["a.md"], "party": [{"handle": "bren", "seat": "human"}],
            "scenes": [{"id": "s1", "title": "S", "beat": "social", "prose": "s.md", "exits": []}]
        }))
        .unwrap();
        let faults = parse(&floats).unwrap_err();
        assert!(
            faults[0].starts_with("format_version: invalid type: floating point"),
            "a whole number is written as one: {faults:?}"
        );
        let carried: Json = serde_json::from_value(serde_json::json!({
            "format_version": 2, "id": "p", "title": "P", "licence": "CC-BY-4.0", "credit": "us",
            "prose": ["a.md"], "party": [{"handle": "bren", "seat": "human"}],
            "stat_blocks": [{"id": "osric", "monster": "bandit",
                             "carries": {"coins": {"sp": 2}, "items": [{"item": "potion_of_healing", "quantity": 1}]}}],
            "scenes": [{"id": "s1", "title": "S", "beat": "social", "prose": "s.md", "exits": []}]
        }))
        .unwrap();
        let read = parse(&carried).expect("coins and a quantity");
        let carries = read.stat_blocks[0].carries.as_ref().unwrap();
        assert_eq!(carries.coins.as_ref().unwrap().sp, Some(2));
        assert_eq!(carries.items.as_ref().unwrap()[0].quantity, 1);
        let mut halves = carried.clone();
        if let Json::Object(root) = &mut halves {
            let text = serde_json::to_string(&root["stat_blocks"])
                .unwrap()
                .replace(r#""sp":2"#, r#""sp":2.5"#);
            root.insert("stat_blocks".into(), serde_json::from_str(&text).unwrap());
        }
        assert!(parse(&halves).unwrap_err()[0].contains("invalid type: floating point"));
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
