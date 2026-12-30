//! The roster: the party saved at the end of one game session and carried into the next
//! (API-45, protocol §4.15). The engine writes it with `save_roster` and reads it back with
//! `new_session{roster}`; the game loop keeps it in a file and records its sha256.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Coins, Handle, PregenItem};

/// The roster's format version this contract writes and reads.
pub const ROSTER_FORMAT: u32 = 2;

/// A party saved between game sessions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Roster {
    /// Format version, 2 (API-51). Another is refused: a format 1 roster was saved before the
    /// world kept its memory apart from the contract, and is not converted.
    pub format: u32,
    /// The party's characters, in party order.
    pub characters: Vec<RosterCharacter>,
    /// The world as the engine left it: the clock, where the caravan is, its wagons and cargo,
    /// the places discovered, the deck. Absent when neither a campaign nor a site session
    /// (`new_session.site`) ran. Opaque to clients: give it back unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world: Option<RosterWorld>,
    /// The party and the world as they stood when the contract under way, or the last one,
    /// began (API-51): the roster that `start_campaign` started it from. A client plays that
    /// contract again from its start with a roster of these characters and this world,
    /// `format` as above and no `contract_start`. Absent when no campaign ran. Opaque like
    /// `world`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_start: Option<RosterStart>,
}

/// The party and the world at a contract's start (API-51).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RosterStart {
    /// The characters, in party order, as the contract found them.
    pub characters: Vec<RosterCharacter>,
    /// The world the contract took up; absent when it started a new world.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world: Option<RosterWorld>,
}

/// The world part of a roster.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RosterWorld {
    /// The world map's id, e.g. `wend`. A campaign on another map starts fresh. One on this
    /// map whose saved escort contract is done keeps the world's memory and starts its own
    /// contract (ENG-37).
    pub map: String,
    /// The world's state, as the engine wrote it: `{memory, contract}` (API-51), the part that
    /// outlives a contract and the part the next one rebuilds; `contract` is absent when a site
    /// session saved it (ENG-44), and the next campaign on this map takes up the memory.
    pub state: serde_json::Value,
}

/// A place in a world where a pack with no campaign is played (ENG-44).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Site {
    /// The world map's id, e.g. `wend`.
    pub map: String,
    /// A place id on that map, e.g. `pells_mill`: where the party is left when the session ends.
    pub place: String,
}

/// What a session left in the middle hands to the one that goes on with it, beside its roster
/// (CON-149).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Resume {
    /// The scene flags set in it, as the DM's state listed them.
    #[serde(default)]
    pub flags: Vec<String>,
    /// The party's dead who lie in the scene the session was left in, as the DM's state listed
    /// them: each is built in the first scene loaded and is dead there. A roster's own `dead`
    /// (API-122) leaves a character out of every scene; this list says whose body is in this
    /// one. A roster saved before API-122 does not say who died, and without this they stand
    /// up again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dead: Vec<Handle>,
}

/// One character as it left a game session: a pregen with a history. Hit Points are not kept;
/// the next session starts after a Long Rest, for the living.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RosterCharacter {
    /// Its handle, which a scene's pregen creature of the same handle takes on.
    pub handle: Handle,
    /// The pregen file it was built from.
    pub pregen: String,
    /// Character level.
    pub level: u8,
    /// Experience Points.
    pub xp: u32,
    /// The answers given in play to the level-up choices past the pregen's level.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<RosterChoice>,
    /// What it carries, equipped items with their slot.
    pub equipment: Vec<PregenItem>,
    /// The items it is attuned to, by full item id as in `equipment` (protocol §4.15). Only those
    /// it still has.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attuned: Vec<String>,
    /// The charges spent of the items it has, by full item id. An item not listed is full.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub charges_spent: Vec<ChargesSpent>,
    /// The spells it has cast since the last dawn from the items it has that cast each of theirs
    /// once a day (the Helm of Telepathy). An item not listed can cast all of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cast_today: Vec<CastToday>,
    /// The coins in its purse.
    pub purse: Coins,
    /// Exhaustion level, 0 to 6.
    #[serde(default)]
    pub exhaustion: u8,
    /// How many of those levels malnutrition caused: a Long Rest can't remove them until it
    /// eats a full day's food.
    #[serde(default)]
    pub malnutrition: u8,
    /// Days in a row it has eaten nothing.
    #[serde(default)]
    pub days_without_food: u32,
    /// Whether it is dead (API-122, protocol §4.15). The roster keeps a dead character with what
    /// it had, and no scene of a later session builds it: its seat is left out. Left out when it
    /// is alive, so a roster saved before this reads as all alive.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dead: bool,
}

/// The charges spent of one item (SRD 5.2.1, Charges).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChargesSpent {
    /// The full item id, as in `equipment`.
    pub item: String,
    /// Charges spent and not regained yet.
    pub spent: u32,
}

/// The spells cast from one item since the last dawn, each of which it casts once a day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CastToday {
    /// The full item id, as in `equipment`.
    pub item: String,
    /// The full spell ids, which it can't cast again until dawn.
    pub spells: Vec<String>,
}

/// One level-up choice answered in play.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RosterChoice {
    /// The level it was made at.
    pub level: u8,
    /// The prompt's id, e.g. `choice.spells` or `choice.skills`.
    pub prompt_id: String,
    /// The option ids picked, as `level_up` listed them.
    pub picks: Vec<String>,
}
