//! The scene file: the scenario data one scene of an adventure declares.
//!
//! The engine reads scene files from its data directory when the DM calls `load_scene{scene_id}`;
//! the DM agent reads the same files to know which checks, anchors, encounters and spawns exist.
//! Both use these types, exported as their own schema (`generated/nat20-scene.schema.json`).
//!
//! A scene file is DM-only data (CLAUDE.md Rule 3): DCs, surrender conditions, flags and spawns
//! never reach a player view. `contract/protocol.md` §2 says which parts the engine serves today
//! and what it checks when a scene loads.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    Ability, Binding, Coins, DamageType, EndCombatReason, Handle, Light, PointFt, Side, Skill,
};

/// One scene: where it happens, who is there, and what the engine resolves in it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SceneFile {
    /// Scene id, a plain name of letters, digits, `-` and `_`. Must match the file name.
    pub id: String,
    /// What the scene is, for the DM and for humans reading the file.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// The terrain file under `maps/`, without `.obj`. Omitted: `flat_arena`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<String>,
    /// Named landmarks creatures are placed at and move to.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anchors: Vec<Anchor>,
    /// Creatures this scene places when it loads, besides any carried in.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub creatures: Vec<SceneCreature>,
    /// Anchor ids where creatures carried in by `load_scene{party}` are placed, in the order the
    /// party lists them. An anchor may repeat, and the last one takes every creature past the
    /// list: a creature whose anchor is taken, by the party before it or by a creature the scene
    /// places, stands in the first free space beside it, two abreast and 5 feet apart. Empty for a
    /// scene that takes no party.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub party_start: Vec<String>,
    /// Checks the DM can ask for by id with `request_check{check:{kind:"scenario"}}`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<ScenarioCheck>,
    /// Hazards a check's consequence can set off.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hazards: Vec<Hazard>,
    /// Fights the DM can start by id with `start_combat`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub encounters: Vec<Encounter>,
    /// Creatures that join later, on a trigger or when the DM calls `spawn`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spawns: Vec<Spawn>,
    /// Deeds the world remembers when this scene loads, in snake_case, by the party carried in
    /// with `load_scene{party}`: for an outcome every way into the scene shares (the Silent
    /// Mill's `wenna_saved` on the walk home). Each is written once, as any deed is; with no
    /// world, nothing is written. DM-only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_load: Vec<String>,
    /// The deeds that keep `on_load` from being written: when the world remembers any of them,
    /// none of `on_load` is (the Mill's `wenna_saved`, when Wenna died in the cellar). DM-only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_load_unless: Vec<String>,
    /// The person, by `npc` id, who must have come with the party for `on_load` to be written
    /// (API-128): nobody is remembered as saved whom the party left behind. Absent: it is
    /// written whoever came. DM-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_load_with: Option<String>,
    /// The ways this scene can end that earn story XP (API-79, own-hero design §6.3): the DM
    /// names one with `end_scene` when the story reaches it, and the engine gives the XP the
    /// file states. The DM picks a written ending and never sets an amount. DM-only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub endings: Vec<SceneEnding>,
    /// The light over the whole place while the scene is loaded (API-80, own-hero design §5):
    /// absent is Bright Light. A light a creature carries brightens it around them. Public.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light: Option<Light>,
    /// The variants of who stands here (API-98): one to three plain ids, written by the pack's
    /// generator from a text scene's header. When the scene loads the engine rolls which one
    /// this visit has and names it in `scene_stands`; who stands in it is the table's text, and
    /// the engine places nobody for it. Empty for a scene with one way to be met. DM-only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stands: Vec<String>,
}

/// One written end of a scene: its story XP and the deed it writes (API-79).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SceneEnding {
    /// Ending id, unique in the scene, e.g. `off_the_island`.
    pub id: String,
    /// Experience Points each party character in the scene gains, 1 to 1000.
    pub xp: u32,
    /// The deed it writes, in snake_case, by the party in the scene; with no world, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remember: Option<String>,
}

/// A named landmark, e.g. the mill gate. Everyone in the scene may see anchors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    /// Anchor id, unique in the scene, e.g. `mill_gate`.
    pub id: String,
    /// What the characters call it, e.g. "the mill gate".
    pub name: String,
    /// Where it is, in feet. The engine places creatures on the ground below this point.
    pub position_ft: PointFt,
}

/// One creature a scene or a spawn places: exactly one of `pregen` or `monster`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SceneCreature {
    /// The creature's handle, unique in the scene and its spawns. `dm` is reserved.
    pub handle: Handle,
    /// A pregenerated character id, e.g. `fighter_l2`. Set this or `monster`, not both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pregen: Option<String>,
    /// A stat block id in the core registry's `monsters/`. A short id such as `goblin_warrior`
    /// means `nat20_core::monster.goblin_warrior`; a namespaced id such as
    /// `nat20_demo::monster.mill_rat` names a block in another registry namespace as it
    /// stands. Set this or `pregen`, not both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monster: Option<String>,
    /// Which side of a fight it is on.
    pub side: Side,
    /// Who decides for it.
    pub control: Control,
    /// Where it is placed.
    pub at: Placement,
    /// Coin and items it carries beyond a pregen's own equipment and money, taken by `loot`
    /// once it falls or surrenders. Players never see it before then (protocol §5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carries: Option<Carries>,
    /// The person of the story this creature is, in snake_case (`gritch`): the same id wherever
    /// the person appears. Its death writes the deed `killed_<npc>` by the one who dealt the last
    /// blow (API-57, as a card fight's NPC does). Never on a party creature. DM-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub npc: Option<String>,
    /// A scripted creature that holds its place: it attacks what comes within its reach or range
    /// and never walks to an enemy out of it (decision 0174). DM-only: no view carries it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stays: bool,
    /// How hurt it already is when the party meets it (API-124). Only for a creature with a
    /// stat block, never on the party's side. When it is healed and has an `npc`, the deed
    /// `healed_<npc>` is written by the healer, and a later scene places it whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hurt: Option<Hurt>,
    /// What already ties it up when the party meets it, and who tied it, by the handle of
    /// another creature of the scene (API-126). Only for a creature with a stat block, never on
    /// the party's side. It is untied or gets loose as anyone tied in play is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bound: Option<Binding>,
    /// The person, by `npc` id, who must have come with the party for this creature to be placed
    /// (API-128). Its own `npc` is allowed: then it is here only when they came. DM-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<String>,
}

/// How hurt a creature is when a scene places it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hurt {
    /// Its Hit Points, at least 1 and below its maximum.
    pub hp: u32,
    /// What is wrong with it. Everyone sees it.
    pub injury: Injury,
}

/// An injury a scene can give a creature it places. Nothing in the rules lays one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Injury {
    /// A broken leg, until it is healed to its maximum: its Speed is halved.
    BrokenLeg,
    /// An illness: it has the Poisoned condition until something ends that (Lay On Hands' cure, a
    /// Lesser Restoration). Hit Points alone don't cure it (API-125).
    Sick,
}

/// What a creature carries for `loot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Carries {
    /// Its coins.
    #[serde(default)]
    pub coins: Coins,
    /// Its items.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<CarriedItem>,
}

/// Some of one item a creature carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CarriedItem {
    /// The item's id, as on a sheet (`potion_of_healing`).
    pub item: String,
    /// How many.
    pub quantity: u32,
}

/// Who decides for a creature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Control {
    /// The API client decides: an agent or the human.
    Client,
    /// The engine's scripted monster policy decides.
    Scripted,
}

/// Where a creature is placed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Placement {
    /// At one of the scene's anchors.
    Anchor {
        /// Anchor id from this scene.
        anchor: String,
    },
    /// At an exact point.
    Point {
        /// The point, in feet.
        point: PointFt,
    },
}

/// A check the scenario defines: what is tested, its DC, and what follows from the result.
/// The engine rolls it at most once per scene (decision D3, Milestone 3 spec).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScenarioCheck {
    /// Check id, unique in the scene, e.g. `reeve_insight`.
    pub id: String,
    /// The skill check or saving throw rolled.
    pub test: CheckTest,
    /// The Difficulty Class, 1 to 30. DM-only.
    pub dc: u8,
    /// What the engine does when the check succeeds, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_success: Vec<Consequence>,
    /// What the engine does when the check fails, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_failure: Vec<Consequence>,
}

/// What a scenario check tests.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CheckTest {
    /// An ability check with a skill, e.g. Wisdom (Insight).
    Skill {
        /// The skill; its ability is the SRD default.
        skill: Skill,
    },
    /// A saving throw.
    Save {
        /// The ability the save uses.
        ability: Ability,
    },
}

/// A hazard: a saving throw the engine rolls for the creature that set it off.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hazard {
    /// Hazard id, unique in the scene, e.g. `snare`.
    pub id: String,
    /// The save the creature makes.
    pub save: HazardSave,
    /// What happens on a failed save, in order. A hazard cannot set off another hazard.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_failure: Vec<Consequence>,
    /// What happens on a successful save, in order. A hazard cannot set off another hazard.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_success: Vec<Consequence>,
}

/// The saving throw a hazard calls for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HazardSave {
    /// The ability the save uses.
    pub ability: Ability,
    /// The Difficulty Class, 1 to 30. DM-only.
    pub dc: u8,
}

/// Something the engine does after a check or a hazard save. Story-only effects ("the reeve
/// mentions the debt") stay in the DM's notes, not here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Consequence {
    /// Sets a session flag. Flags persist across scenes and are DM-only.
    Flag {
        /// The flag's name, e.g. `party_ambushes`.
        flag: String,
    },
    /// Sets off a hazard of this scene for the same creature.
    Hazard {
        /// Hazard id from this scene.
        hazard_id: String,
    },
    /// The engine rolls damage and applies it to the same creature.
    Damage {
        /// Dice in `NdM` or `NdM+K` form, e.g. `1d6`; M is 4, 6, 8, 10, 12, 20 or 100.
        dice: String,
        /// The damage type.
        damage_type: DamageType,
    },
    /// The world remembers a deed by the creature that rolled the check (API-57). Only under a
    /// check, never a hazard. With no world to write into, nothing is written or logged.
    Remember {
        /// The deed id, in snake_case.
        deed: String,
    },
}

/// A fight the scene declares. The engine takes its participants, surprise and surrender rules
/// from here, not from the DM.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Encounter {
    /// Encounter id, unique in the scene, e.g. `yard_fight`.
    pub id: String,
    /// Every creature in the fight. A handle not defined in the scene must be carried in with
    /// the party, so it is allowed only in a scene with a `party_start`.
    pub participants: Vec<Handle>,
    /// Who is surprised, and when (decision D4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surprise: Option<Surprise>,
    /// When the DM may end the fight with `end_combat{reason:"surrender"}` (decision D5). DM-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surrender: Option<SurrenderCondition>,
    /// Other early ends `end_combat` accepts for this fight: `scenario` or `fled`. Surrender is
    /// governed by `surrender`, so it is not listed here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub end_reasons: Vec<EndCombatReason>,
    /// What the world remembers when the fight ends with the party the winner (API-57): the
    /// first rule whose `when` holds writes its deed, and no later rule does. Nothing is written
    /// when the party loses, or when the world already remembers any deed these rules name, so
    /// a fight fought again keeps its first outcome. `by` is the party-side participants in the
    /// order listed here, downed ones included. DM-only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_end: Vec<EndRule>,
}

/// One rule of an encounter's `on_end`: when it holds, and the deed it writes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EndRule {
    /// When the rule holds.
    pub when: EndWhen,
    /// The deed id it writes, in snake_case.
    pub remember: String,
}

/// When an `on_end` rule holds. Every rule but `agreed` needs the party to have won.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EndWhen {
    /// At least one of `yielded` is in the party's hands alive: it gave up in this fight, by
    /// `stand_down{yield}` or `end_combat{surrender}`, however the rest of it ended, or the
    /// fight's surrender condition names it and it lies knocked out. Each handle must be a
    /// participant.
    Surrender {
        /// The creatures whose surrender counts. A scene file must name at least one; in a
        /// `start_fight`, none means any surrender counts (API-65).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        yielded: Vec<Handle>,
    },
    /// At least one of `who` got away: it ran in this fight, by `stand_down{run}` or
    /// `end_combat{fled}`, however the rest of it ended (API-131).
    Ran {
        /// The creatures whose flight counts, each a participant; none means any of them.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        who: Vec<Handle>,
    },
    /// The two sides came to terms: `end_combat{truce}` with `why` (API-131). Nobody wins.
    Agreed {},
    /// The party won, and nobody gave up or ran in this fight (API-131).
    Won {},
}

/// A surprise rule: the named side rolls initiative with Disadvantage when the flag is set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Surprise {
    /// The session flag that makes the surprise happen, e.g. `party_ambushes`.
    pub when_flag: String,
    /// The side that is surprised.
    pub surprised: Side,
}

/// The condition under which some creatures of a fight may surrender. The engine evaluates it
/// after every turn; the DM decides whether to call the surrender while it holds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SurrenderCondition {
    /// The creatures that surrender together, e.g. the goblins.
    pub creatures: Vec<Handle>,
    /// The condition holds when any of these does.
    pub any_of: Vec<SurrenderTrigger>,
}

/// One way a surrender condition can hold, counted over its `creatures`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SurrenderTrigger {
    /// Their current Hit Points together are at most this fraction of their maximum.
    HpFractionAtMost {
        /// Above 0 and below 1, e.g. `0.25`.
        fraction: f32,
    },
    /// At most this many of them are still conscious.
    StandingAtMost {
        /// The number of conscious creatures.
        count: u32,
    },
    /// This creature is at 0 Hit Points or dead.
    LeaderDown {
        /// The leader's handle.
        handle: Handle,
    },
}

/// Creatures that join the scene later.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spawn {
    /// Spawn id, unique in the scene, e.g. `rats`.
    pub id: String,
    /// The creatures placed. Their handles are unique across the scene.
    pub creatures: Vec<SceneCreature>,
    /// What places them.
    pub when: SpawnWhen,
}

/// What places a spawn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SpawnWhen {
    /// The DM calls `spawn{spawn_id}`.
    Dm,
    /// The engine places them when a fight starts in this scene while this session flag is set,
    /// and they join that fight.
    Flag {
        /// The session flag, e.g. `boss_warned`.
        flag: String,
    },
    /// The engine places them when a fight in this scene reaches this round, unless `unless`
    /// holds then, and they join that fight with their own initiative. A spawn cancelled at its
    /// round is not placed later, in any fight of the scene.
    Round {
        /// The round, 1 or later.
        round: u32,
        /// A state that cancels the spawn when it holds at that round.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unless: Option<SpawnUnless>,
    },
}

/// A state that cancels a round spawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SpawnUnless {
    /// Any party creature is Bloodied (half Hit Points or fewer) or down.
    AnyPartyBloodied,
}
