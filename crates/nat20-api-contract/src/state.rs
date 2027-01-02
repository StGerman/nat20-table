//! State and sheet views, action options, and what the engine is waiting on.
//!
//! Visibility is structural (CLAUDE.md Rule 3): the DM and owner see [`CreatureFull`], everyone
//! else sees [`CreatureObserved`], which has no Hit Point or Armor Class field at all.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    Ability, Aim, CheckTest, CompelledKind, Condition, DamageType, DeedDm, Handle, HealthBand,
    LifeState, Light, MarginNote, MarginNoteDm, Mode, OptionId, PointFt, PromptId, RejectReason,
    Side, Skill, SpawnWhen, WorldDm, WorldPlayer,
};

/// The session state, projected for the request's `viewer`, tagged by `view`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "view", rename_all = "snake_case")]
pub enum State {
    /// What the DM sees: every creature in full.
    Dm {
        /// Explore or combat.
        mode: Mode,
        /// The loaded scene, if any.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        scene_id: Option<String>,
        /// The combat round, in combat mode.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        round: Option<u32>,
        /// The light over the place (API-80): absent is Bright Light. Public; a creature's
        /// Darkvision is on its own sheet only.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        light: Option<Light>,
        /// Initiative order, in combat mode; empty in explore mode.
        initiative: Vec<Handle>,
        /// Every creature in the scene.
        creatures: Vec<CreatureFull>,
        /// The scene's named landmarks, in scene file order.
        anchors: Vec<AnchorView>,
        /// Items lying on the ground in the scene (protocol §4.19), in the order they came
        /// there. Public. Empty, and left out, when none lies there.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        ground_items: Vec<GroundItem>,
        /// Told illusions with a place in the scene (protocol §4.24), in the order they were
        /// laid. Empty, and left out, when there is none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        marks: Vec<MarkView>,
        /// Lasting illusions somebody holds up that have no mark yet, and may have one
        /// (`lay_mark`, protocol §4.24). Empty, and left out, when there is none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        unplaced_illusions: Vec<UnplacedIllusion>,
        /// Scene flags set this session, sorted. They persist across scenes.
        flags: Vec<String>,
        /// The loaded scene's checks, in scene file order.
        checks: Vec<CheckView>,
        /// The loaded scene's encounters, in scene file order.
        encounters: Vec<EncounterView>,
        /// The loaded scene's spawns, in scene file order.
        spawns: Vec<SpawnView>,
        /// The living creatures of the scene that surrendered or are tied up, in scene order:
        /// whom a `load_scene` that does not take them along leaves behind (protocol §2). Empty,
        /// and left out, when there is none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        captives: Vec<Handle>,
        /// The living world, once `start_campaign` ran.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        world: Option<WorldDm>,
        /// Every deed the world remembers in a session played at a site with no campaign
        /// (API-121, protocol §4.15), by id: this session's and those of the sessions before
        /// that the roster's world carried in. `world.deeds` holds a campaign's. DM only: no
        /// player view has the field. Empty, and left out, when there is none or a campaign runs.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        site_deeds: Vec<DeedDm>,
        /// The margin notes of the party's map (decision 0104), in the world file's order:
        /// every one, with whether it shows. Filled when the session is on a world map, by a
        /// campaign or at a site, whose world has notes; empty, and left out, otherwise.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        notes: Vec<MarginNoteDm>,
    },
    /// What one player sees: their own creature in full, the others as observed.
    Player {
        /// The creature whose player is looking.
        viewer: Handle,
        /// Explore or combat.
        mode: Mode,
        /// The loaded scene, if any.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        scene_id: Option<String>,
        /// The combat round, in combat mode.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        round: Option<u32>,
        /// The light over the place (API-80): absent is Bright Light. Public; a creature's
        /// Darkvision is on its own sheet only.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        light: Option<Light>,
        /// Initiative order, in combat mode; empty in explore mode.
        initiative: Vec<Handle>,
        /// The viewer's own creature.
        me: CreatureFull,
        /// Every other creature the viewer perceives.
        others: Vec<CreatureObserved>,
        /// The scene's named landmarks, in scene file order, with the distance from the viewer.
        anchors: Vec<AnchorObserved>,
        /// Items lying on the ground in the scene (protocol §4.19), in the order they came
        /// there, with the distance from the viewer. Public. Empty, and left out, when none
        /// lies there.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        ground_items: Vec<GroundItemObserved>,
        /// What is heard or seen at a place of the scene (protocol §4.24), in the order it came
        /// there, with the distance from the viewer. Empty, and left out, when there is none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        marks: Vec<MarkObserved>,
        /// The living world, once `start_campaign` ran.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        world: Option<WorldPlayer>,
        /// The margin notes on the party's map that show (decision 0104), in the world file's
        /// order: the same for every party seat. Empty, and left out, when none shows or the
        /// session is on no world map.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        notes: Vec<MarginNote>,
    },
}

/// A scene encounter as the DM sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EncounterView {
    /// Encounter id from the scene, the `encounter_id` a `start_combat` names.
    pub id: String,
    /// Whether this encounter is the fight running now.
    pub running: bool,
    /// Whether `end_combat{surrender}` would be accepted now: the encounter is running and its
    /// surrender condition holds (decision D5). The engine works this out; the DM decides
    /// whether to call it.
    pub surrender_available: bool,
    /// The creatures that `end_combat{surrender}` would make `neutral` now: the surrender
    /// condition's creatures still conscious, in the condition's order. Empty, and left out,
    /// unless `surrender_available`. A creature of the fight that the condition doesn't name
    /// (a wolf beside surrendering goblins) is never here and fights on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub surrendering: Vec<Handle>,
    /// Whether `end_combat{truce}` would be accepted now: the encounter is running and a whole
    /// round has passed with no blow struck (AGT-193). The engine works this out; the DM decides
    /// whether the two sides have made peace. Left out while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub truce_available: bool,
    /// The creatures of the running fight that will run on their next turn
    /// (`stand_down{run}`, API-131), in the order they were named. Left out when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub running_away: Vec<Handle>,
    /// The side the scene would have surprised if this encounter started now (decision D4). Left
    /// out when it would surprise nobody.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surprises: Option<Side>,
}

/// A scene spawn as the DM sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SpawnView {
    /// Spawn id from the scene, the `spawn_id` a `spawn` names.
    pub id: String,
    /// What places it, as the scene file declares it. Only `dm` spawns answer `spawn`.
    pub when: SpawnWhen,
    /// Whether its creatures have been placed in this scene. A spawn is placed at most once
    /// per scene.
    pub placed: bool,
}

/// A scenario check as the DM sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CheckView {
    /// Check id from the scene.
    pub id: String,
    /// The skill or saving throw.
    pub test: CheckTest,
    /// The DC.
    pub dc: u8,
    /// Whether the check was already rolled in this scene; it cannot be rolled again.
    pub rolled: bool,
}

/// A named landmark as the DM sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AnchorView {
    /// Anchor id from the scene, the `anchor` a `move` names.
    pub id: String,
    /// What the characters call it, e.g. "the mill gate".
    pub name: String,
    /// Where it is, in feet.
    pub position_ft: PointFt,
}

/// A named landmark as one player sees it: the DM's view plus how far away it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AnchorObserved {
    /// Anchor id from the scene, the `anchor` a `move` names.
    pub id: String,
    /// What the characters call it, e.g. "the mill gate".
    pub name: String,
    /// Where it is, in feet.
    pub position_ft: PointFt,
    /// Straight-line distance from the viewer's creature, in feet.
    pub distance_ft: f32,
}

/// An item lying on the ground in the scene (protocol §4.19).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GroundItem {
    /// Its handle, the `item` a `pick_up` names: a plain name, unique in the scene.
    pub handle: Handle,
    /// The item's id, as on the sheet (`scimitar`).
    pub item: String,
    /// Its display name (`Scimitar`).
    pub name: String,
    /// Where it lies, in feet.
    pub position_ft: PointFt,
}

/// An item lying on the ground as one player sees it: the DM's view plus how far away it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GroundItemObserved {
    /// Its handle, the `item` a `pick_up` names.
    pub handle: Handle,
    /// The item's id, as on the sheet (`scimitar`).
    pub item: String,
    /// Its display name (`Scimitar`).
    pub name: String,
    /// Where it lies, in feet.
    pub position_ft: PointFt,
    /// Straight-line distance from the viewer's creature, in feet.
    pub distance_ft: f32,
}

/// Whether a mark is heard or seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MarkKind {
    /// A sound comes from there.
    Sound,
    /// Something is seen there.
    Image,
}

/// A told illusion's place in the scene as the DM sees it (protocol §4.24).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MarkView {
    /// Its handle, the `mark` a `move` and a `notice_mark` name: a plain name, unique in the
    /// scene.
    pub handle: Handle,
    /// What is heard or seen there, as everyone reads it.
    pub name: String,
    /// Whether it is heard or seen.
    pub kind: MarkKind,
    /// Where it is, in feet.
    pub position_ft: PointFt,
    /// Who notices it now, as the DM last said; empty once a fight starts.
    pub noticed: Vec<Handle>,
    /// Whose spell it is. DM only.
    pub by: Handle,
    /// The effect that holds it, as in the caster's `effects`. DM only.
    pub effect: String,
}

/// A lasting illusion with no place in the scene yet (protocol §4.24). DM only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UnplacedIllusion {
    /// Whose spell it is, the `by` of a `lay_mark`.
    pub by: Handle,
    /// The effect that holds it, the `effect` of a `lay_mark`.
    pub effect: String,
    /// The spell's name (`Minor Illusion`).
    pub name: String,
    /// How far from `by` a mark can be laid, in feet.
    pub within_ft: u32,
}

/// A mark as one player sees it: what it pretends to be, and how far away. It never says that it
/// is an illusion or whose.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MarkObserved {
    /// Its handle.
    pub handle: Handle,
    /// What is heard or seen there.
    pub name: String,
    /// Whether it is heard or seen.
    pub kind: MarkKind,
    /// Where it is, in feet.
    pub position_ft: PointFt,
    /// Straight-line distance from the viewer's creature, in feet.
    pub distance_ft: f32,
    /// Who notices it now, of the creatures the viewer perceives and the viewer's own.
    pub noticed: Vec<Handle>,
}

/// Who laid one of a creature's conditions (CON-71): the holder of a grapple, whoever frightens
/// or charms it. Shown wherever that creature's `conditions` are, for the conditions shown there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ConditionSource {
    /// Which condition: `grappled`, `frightened` or `charmed`.
    pub condition: Condition,
    /// The creature that laid it.
    pub by: Handle,
}

/// What anyone who looks at a creature sees on it (protocol §5): a fire, a knot and a broken leg
/// are never hidden from anyone at the table (API-118, API-124).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InPlainSight {
    /// It is on fire: Fire damage at the start of each of its turns until someone puts it out.
    Burning,
    /// It is tied up.
    Bound {
        /// Who tied it, while they are in the scene.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<Handle>,
        /// What with.
        with: Bond,
    },
    /// Its leg is broken, until it is healed to its Hit Point maximum (API-124).
    BrokenLeg,
    /// It is ill, and has the Poisoned condition for it, until something ends that (API-125).
    Sick,
}

/// Who tied a creature up, and with what.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Binding {
    /// Who tied it, while they are in the scene.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<Handle>,
    /// What with.
    pub with: Bond,
}

/// What a creature is tied up with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Bond {
    /// A rope of any kind.
    Rope,
    /// Manacles.
    Manacles,
}

/// A creature as its owner and the DM see it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CreatureFull {
    /// Session handle.
    pub handle: Handle,
    /// Display name.
    pub name: String,
    /// Which side it is on.
    pub side: Side,
    /// Position, in feet.
    pub position_ft: PointFt,
    /// Current Hit Points.
    pub hp: u32,
    /// Hit Point maximum.
    pub hp_max: u32,
    /// Temporary Hit Points.
    pub temp_hp: u32,
    /// Armor Class.
    pub ac: u32,
    /// Speed, in feet.
    pub speed_ft: u32,
    /// Active conditions, by name. A creature at 0 Hit Points that is not dead is
    /// `unconscious`.
    pub conditions: Vec<Condition>,
    /// Who laid each of its conditions that a creature laid (the holder of a grapple, whoever
    /// frightens or charms it), for the conditions listed here; left out when none (CON-71).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub condition_sources: Vec<ConditionSource>,
    /// Exhaustion level, 0 to 6.
    pub exhaustion: u8,
    /// Conscious, unconscious, stable, knocked out or dead.
    pub life_state: LifeState,
    /// The health band other players see.
    pub health: HealthBand,
    /// What anyone sees on it: that it burns, is tied up, or has a broken leg; left out
    /// when none of them (API-118, API-124).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub in_plain_sight: Vec<InPlainSight>,
    /// Lasting effects on it that run out or end, such as Bless or a Help's Advantage, in the
    /// order they began. Owner and DM only: other players learn of them from the table, and see
    /// only those that compel it.
    pub effects: Vec<EffectLine>,
    /// The spell it is concentrating on, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub concentration: Option<SheetConcentration>,
    /// The Beast whose shape it is in (Wild Shape), if any: its Armor Class and Speed above are
    /// the Beast's, its Hit Points its own (CON-114).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<Form>,
}

/// The shape of a Beast a creature is in (Wild Shape). Everyone sees what it looks like; the
/// numbers the shape gives are its owner's and the DM's alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Form {
    /// The Beast's id (`wolf`).
    pub id: String,
    /// The Beast's name ("Wolf").
    pub name: String,
}

/// A creature as another player perceives it. Has no Hit Points, Armor Class or stat block, by design.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CreatureObserved {
    /// Session handle.
    pub handle: Handle,
    /// Display name.
    pub name: String,
    /// Which side it is on.
    pub side: Side,
    /// Position, in feet.
    pub position_ft: PointFt,
    /// Distance from the viewer, in feet.
    pub distance_ft: f32,
    /// Unhurt, bloodied or down.
    pub health: HealthBand,
    /// Conditions the viewer can see.
    pub conditions: Vec<Condition>,
    /// Who laid each of its conditions that a creature laid (the holder of a grapple, whoever
    /// frightens or charms it), for the conditions listed here; left out when none (CON-71).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub condition_sources: Vec<ConditionSource>,
    /// What anyone sees on it: that it burns, is tied up, or has a broken leg; left out
    /// when none of them (API-118, API-124).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub in_plain_sight: Vec<InPlainSight>,
    /// The effects that compel it, each with `compelled` (CON-124); left out when none. Its other
    /// effects are its owner's and the DM's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<EffectLine>,
    /// The Beast whose shape it is in, if any (CON-114).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<Form>,
}

/// A creature's full sheet. Only its owner and the DM receive it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Sheet {
    /// Session handle.
    pub handle: Handle,
    /// Display name.
    pub name: String,
    /// Which side it is on.
    pub side: Side,
    /// Character level. Absent for monsters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    /// Class id, e.g. `fighter`. Absent for monsters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    /// Subclass id, once chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subclass: Option<String>,
    /// Species id for characters, creature type for monsters.
    pub species: String,
    /// The Beast whose shape it is in, if any (CON-114). While it lasts the Armor Class, Speed,
    /// Strength, Dexterity, Constitution, attacks and gear here are the Beast's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<Form>,
    /// Proficiency Bonus.
    pub proficiency_bonus: u8,
    /// The six abilities with their saving throws, Strength to Charisma.
    pub abilities: Vec<AbilityLine>,
    /// The eighteen skills, in alphabetical order.
    pub skills: Vec<SkillLine>,
    /// Armor Class.
    pub ac: u32,
    /// Speed, in feet.
    pub speed_ft: u32,
    /// Initiative bonus.
    pub initiative_bonus: i8,
    /// Passive Perception, as core computes it (SRD 5.2.1): 10 plus the Perception bonus, plus 5
    /// with Advantage on Perception checks or minus 5 with Disadvantage.
    pub passive_perception: u8,
    /// Current Hit Points.
    pub hp: u32,
    /// Hit Point maximum.
    pub hp_max: u32,
    /// Temporary Hit Points.
    pub temp_hp: u32,
    /// Hit Point Dice by die size, smallest first: one die per class level, spent on a short
    /// rest. Empty for a creature without Hit Point Dice, such as a monster.
    pub hit_dice: Vec<HitDicePool>,
    /// Spell slots by level; empty for non-casters.
    pub spell_slots: Vec<SpellSlots>,
    /// One line per class with the Spellcasting feature; empty for non-casters.
    pub spellcasting: Vec<SpellcastingLine>,
    /// Spells it can cast or prepare: cantrips, then levelled spells by level, each by name.
    /// A class that prepares from its entire list (the Cleric) lists only what is prepared.
    /// Spells a feat or a species gives (Magic Initiate) are listed as prepared.
    pub spells: Vec<SpellLine>,
    /// Whether `prepare_spells` is open to it now: it finished a Long Rest that lets its class
    /// change ready spells, and the party has not travelled or fought since. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_change_spells: bool,
    /// The spell it is concentrating on, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub concentration: Option<SheetConcentration>,
    /// Limited-use features, e.g. Second Wind, by id. Per-turn action economy (action, bonus
    /// action, reaction) is not listed; `legal_actions` reports it.
    pub resources: Vec<ResourcePool>,
    /// Active conditions, by name. A creature at 0 Hit Points that is not dead is
    /// `unconscious`.
    pub conditions: Vec<Condition>,
    /// Who laid each of its conditions that a creature laid (the holder of a grapple, whoever
    /// frightens or charms it), for the conditions listed here; left out when none (CON-71).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub condition_sources: Vec<ConditionSource>,
    /// Lasting effects on it that run out or end, such as Bless or a Help's Advantage, in the
    /// order they began. Features that last for good are in `features` instead.
    pub effects: Vec<EffectLine>,
    /// Exhaustion level, 0 to 6.
    pub exhaustion: u8,
    /// Conscious, unconscious, stable or dead.
    pub life_state: LifeState,
    /// Death saving throws so far, while unconscious.
    pub death_saves: DeathSaves,
    /// Equipped items in slot order (armor, then weapons), then carried items in the order they
    /// were picked up.
    pub equipment: Vec<ItemLine>,
    /// Feats, then features granted by class, subclass, species and background (as actions,
    /// e.g. Second Wind, or as lasting effects), each once.
    pub features: Vec<FeatureLine>,
    /// The tools it is proficient with, carried or not, in id order. Left out when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<ToolLine>,
    /// The coins it carries.
    pub purse: Purse,
    /// Experience Points and whether the next level is due. Absent for monsters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xp: Option<Experience>,
    /// What its features have shown it of other creatures, each entry for as long as the feature
    /// holds (Hunter's Lore: while its Hunter's Mark is on the quarry; Divine Sense: while it lasts
    /// and the creature is within 60 feet). Stat-block data that no other view carries (protocol
    /// §5). Left out when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revealed: Vec<Revealed>,
}

/// What one feature has shown a creature of another. With no `creature_type` a list left out is
/// empty: the creature has none of that kind, and its knower knows so. With one, the feature shows
/// the type and the distance and nothing else, and the lists say nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Revealed {
    /// The creature it is about.
    pub about: Handle,
    /// The feature that shows it, by its id in `features` (`ranger.hunter.hunters_lore`).
    pub by: String,
    /// What kind of creature it is, for a feature that shows that (Divine Sense, ENG-76).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creature_type: Option<CreatureType>,
    /// How far it is from the knower now, in whole feet, for a feature that shows where it is
    /// (Divine Sense). Its position is in the state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance_ft: Option<u32>,
    /// The damage that does nothing to it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub immunities: Vec<DamageType>,
    /// The conditions it can't have. Exhaustion, which the wire keeps as a level, is not listed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub condition_immunities: Vec<Condition>,
    /// The damage it takes half of.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resistances: Vec<DamageType>,
    /// The damage it takes double of.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vulnerabilities: Vec<DamageType>,
}

/// The SRD's kinds of creature (SRD 5.2.1, Creature Type).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CreatureType {
    /// An utterly alien being.
    Aberration,
    /// An animal of the natural world.
    Beast,
    /// A creature of the Upper Planes.
    Celestial,
    /// A made thing.
    Construct,
    /// A dragon, or its kin.
    Dragon,
    /// A creature of the Elemental Planes.
    Elemental,
    /// A creature of the Feywild.
    Fey,
    /// A creature of the Lower Planes: a demon, a devil.
    Fiend,
    /// A giant, or its kin.
    Giant,
    /// A person of any people.
    Humanoid,
    /// A monster in the strictest sense, not natural.
    Monstrosity,
    /// A gelatinous creature.
    Ooze,
    /// A walking plant or fungus.
    Plant,
    /// A dead creature that walks.
    Undead,
}

/// A character's Experience Points (SRD 5.2.1, Character Advancement).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Experience {
    /// Experience Points so far.
    pub points: u32,
    /// The Experience Points the next level needs. Absent at level 20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_level: Option<u32>,
    /// The character has the points for its next level: its player may call `level_up` out of
    /// combat.
    pub can_level_up: bool,
}

/// One choice of a level-up, asked of the levelling creature's player only (protocol §4.14), or
/// of the morning's change of ready spells (protocol §4.23).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LevelUpChoice {
    /// Echo it in `answer_level_up`.
    pub prompt_id: PromptId,
    /// The creature levelling up.
    pub actor: Handle,
    /// The level it reaches; the level it has when the choice is `after_a_rest`.
    pub level: u8,
    /// Asked by `prepare_spells`, not by a level-up. Left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub after_a_rest: bool,
    /// What is chosen, in plain words, e.g. "Spell Selection".
    pub label: String,
    /// How many options to pick.
    pub picks: u8,
    /// The options, in a stable order.
    pub options: Vec<LevelUpOption>,
    /// The option ids recommended, as many as `picks`. An `answer_level_up` with no `picks`
    /// takes them.
    pub recommended: Vec<String>,
}

/// One option of a level-up choice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LevelUpOption {
    /// Echo it in `answer_level_up.picks`, e.g. `hold_person` or `athletics`.
    pub id: String,
    /// Display name, e.g. "Hold Person".
    pub name: String,
    /// One plain line on what it does, from the rules (a spell's own summary).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

/// Coins by denomination (SRD 5.2.1: 1 PP = 10 GP, 1 GP = 10 SP = 100 CP, 1 EP = 50 CP). In a
/// request a denomination left out is 0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Coins {
    /// Copper pieces.
    #[serde(default)]
    pub cp: u32,
    /// Silver pieces.
    #[serde(default)]
    pub sp: u32,
    /// Electrum pieces.
    #[serde(default)]
    pub ep: u32,
    /// Gold pieces.
    #[serde(default)]
    pub gp: u32,
    /// Platinum pieces.
    #[serde(default)]
    pub pp: u32,
}

/// What a creature's purse holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Purse {
    /// The coins, by denomination.
    pub coins: Coins,
    /// Their worth in copper pieces, computed by the engine, so nobody at the table does sums.
    pub total_cp: u64,
}

/// One ability on a sheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AbilityLine {
    /// The ability.
    pub ability: Ability,
    /// Score, 1 to 30.
    pub score: u8,
    /// Modifier.
    pub modifier: i8,
    /// Saving throw bonus: what the engine adds to the d20, without dice bonuses such as Bless.
    pub save_bonus: i8,
    /// Whether the creature is proficient in this saving throw.
    pub save_proficient: bool,
}

/// One skill on a sheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SkillLine {
    /// The skill.
    pub skill: Skill,
    /// Total bonus: what the engine adds to the d20, without dice bonuses such as Bless.
    pub bonus: i8,
    /// Proficiency in it.
    pub proficiency: ProficiencyLevel,
}

/// Proficiency in a skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProficiencyLevel {
    /// Not proficient.
    None,
    /// Proficient: adds the Proficiency Bonus.
    Proficient,
    /// Expertise: adds twice the Proficiency Bonus.
    Expertise,
}

/// Hit Point Dice of one size.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HitDicePool {
    /// Die size, e.g. `10` for d10.
    pub die: u8,
    /// Dice left to spend.
    pub remaining: u32,
    /// Dice when fully rested.
    pub max: u32,
}

/// Spell slots of one level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SpellSlots {
    /// Spell slot level, 1 to 9.
    pub level: u8,
    /// Slots left.
    pub remaining: u32,
    /// Slots when fully rested.
    pub max: u32,
}

/// One class's Spellcasting feature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SpellcastingLine {
    /// Class id, e.g. `cleric`.
    pub class: String,
    /// The spellcasting ability, e.g. Wisdom.
    pub ability: Ability,
    /// Spell save DC: 8 plus the ability modifier plus the Proficiency Bonus.
    pub save_dc: u8,
    /// Spell attack bonus: the ability modifier plus the Proficiency Bonus, without dice
    /// bonuses such as Bless.
    pub attack_bonus: i8,
}

/// A spell on a sheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SpellLine {
    /// Spell id from the registry, e.g. `cure_wounds`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Spell level; 0 for a cantrip.
    pub level: u8,
    /// Whether it can be cast now: a cantrip, or a prepared spell. A known spell that is not
    /// prepared (a Wizard's spellbook) is `false`.
    pub prepared: bool,
    /// Whether casting it starts Concentration.
    pub concentration: bool,
    /// What the spell does, in one to three plain sentences: the text its option carries. It never
    /// carries a DC, odds or a computed number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

/// A limited-use feature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ResourcePool {
    /// Resource id, e.g. `fighter.second_wind`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Uses left.
    pub remaining: u32,
    /// Uses when recharged.
    pub max: u32,
    /// When every expended use comes back.
    pub recharge: Recharge,
    /// Expended uses a Short Rest gives back when `recharge` is `long_rest`, e.g. 1 for Second
    /// Wind. Absent when a Short Rest gives none back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_rest_regain: Option<u32>,
}

/// When a resource recharges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Recharge {
    /// At the start of each turn.
    Turn,
    /// On a Short or Long Rest.
    ShortRest,
    /// On a Long Rest.
    LongRest,
    /// Never on its own.
    Never,
}

/// Death saving throws so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DeathSaves {
    /// Successes, 0 to 3.
    pub successes: u8,
    /// Failures, 0 to 3.
    pub failures: u8,
}

/// An item on a sheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ItemLine {
    /// Item id from the registry, e.g. `longsword`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// How many.
    pub quantity: u32,
    /// Whether it is equipped or wielded.
    pub equipped: bool,
    /// Whether the creature is attuned to it. Left out for an item that needs no attunement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attunement: Option<Attunement>,
    /// Its charges. Left out for an item without any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charges: Option<ItemCharges>,
    /// The weapon's mastery property, e.g. `sap`, with what it does (SRD 5.2.1, Weapon Mastery).
    /// Left out when the creature can't use it: not a weapon, or not a kind it has mastered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mastery: Option<FeatureLine>,
}

/// Where a creature stands with an item that requires attunement (SRD 5.2.1, Attunement;
/// protocol §4.21).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Attunement {
    /// Not attuned: the item's magic does not work for it.
    Needed,
    /// Not attuned yet: it will be at the end of its next Short Rest (`attune`).
    Pending,
    /// Attuned: the item's magic works for it.
    Attuned,
}

/// An item's charges (SRD 5.2.1, Charges). The engine keeps one count per item id: two copies of
/// one item share it (decision 0154).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ItemCharges {
    /// Charges left.
    pub left: u32,
    /// Charges it holds when full.
    pub max: u32,
}

/// A tool a creature is proficient with (SRD 5.2.1, Equipment, Tools).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ToolLine {
    /// Item id from the registry, e.g. `thieves_tools`.
    pub id: String,
    /// Display name.
    pub name: String,
}

/// A feature on a sheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FeatureLine {
    /// Feature id, e.g. `fighting_style.defense`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// What the feature does, in one to three plain sentences. It never carries a DC, odds or a
    /// computed number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

/// One option the actor can take at the pending prompt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ActionOption {
    /// Echo it in `submit`.
    pub option_id: OptionId,
    /// The engine action id behind the option.
    pub action: String,
    /// Display name, e.g. "Longsword attack".
    pub name: String,
    /// What the option does, in one to three plain sentences: the rule's own short text from the
    /// engine, the same for every viewer. It never carries a DC, odds or a computed number. Absent
    /// when the rule has none (a monster's own attacks).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// What taking it spends.
    pub cost: ActionCost,
    /// What `submit` must name as targets.
    pub targeting: Targeting,
    /// How many targets `submit` may name: 0 for `none`, `self`, `point` and `area`, 1 for
    /// `single`.
    pub max_targets: u32,
    /// Range in feet, when the option has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range_ft: Option<f32>,
    /// Creatures the option can target, with their distance.
    pub targets: Vec<TargetCandidate>,
    /// Variants `submit` must pick from, e.g. a spell's casting level. Empty when none.
    pub variants: Vec<OptionVariant>,
    /// The spell this option casts, for a spell. Its option id is `cast/<spell>/<slot level>`,
    /// or `cast/<spell>` for a cantrip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spell: Option<OptionSpell>,
    /// The carried item this option uses up, for a potion. Its option id is `use/<item>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<OptionItem>,
    /// The area it fills, for an option whose `targeting` is `area`, with whom each aim would
    /// catch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<OptionArea>,
    /// Items on the ground the option can take as its target (`pick_up`, §4.19), with their
    /// distance; `submit.targets` names one by its handle. Left out when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<ItemCandidate>,
    /// Free spaces the option can take the actor to, for an option whose `targeting` is `point`
    /// (protocol §4.4). Left out when none is worth naming; `submit.aim` still takes a point.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spots: Vec<Spot>,
    /// Whether `submit.words` may carry the course its target is told to follow (Suggestion,
    /// protocol §4.22). Left out while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub takes_words: bool,
}

/// An item on the ground an option can target (§4.19).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ItemCandidate {
    /// The item's handle on the ground, such as `scimitar_1`.
    pub handle: Handle,
    /// Its item id, as on a sheet.
    pub item: String,
    /// Its display name.
    pub name: String,
    /// Distance from the actor, in feet.
    pub distance_ft: f32,
    /// Whether it is within the option's range now.
    pub in_range: bool,
}

/// The area an option fills, and a preview of each aim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OptionArea {
    /// Its shape.
    pub shape: AreaShape,
    /// Its size in feet: a cone's or a line's length, a cube's side, a sphere's or a cylinder's
    /// radius.
    pub size_ft: f32,
    /// Whether it starts at the actor (a cone, Thunderwave's cube): the aim then only points it.
    /// Otherwise the aim is its centre, and must be within `range_ft`.
    pub from_self: bool,
    /// The creatures each aim would catch, allies included, for every creature and anchor of the
    /// scene that catches at least one. An aim not listed here may still be submitted.
    pub aims: Vec<AreaAim>,
}

/// A free space an option can take its actor to: in range, in sight, and with room to stand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Spot {
    /// Pass it as `submit.aim`.
    pub aim: Aim,
    /// Where the actor comes to stand.
    pub point: PointFt,
    /// How far that is from the actor, in feet.
    pub distance_ft: f32,
}

/// The shape of an area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AreaShape {
    /// A cone, e.g. Burning Hands.
    Cone,
    /// A sphere.
    Sphere,
    /// A cube.
    Cube,
    /// A cylinder.
    Cylinder,
    /// A line.
    Line,
}

/// One aim of an area option and the creatures it would catch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AreaAim {
    /// Pass it as `submit.aim`.
    pub aim: Aim,
    /// The creatures the area would catch, the actor's allies included, by handle.
    pub catches: Vec<Handle>,
}

/// A lasting effect on a creature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EffectLine {
    /// Effect id from the registry with `/` for dots, e.g. `spell/bless`, `help/attack_roll`.
    pub id: String,
    /// Display name, e.g. "Bless".
    pub name: String,
    /// The creature whose action put it there: the creature itself for its own Dash or Rage.
    pub source: Handle,
    /// Present when the effect compels the creature: `source` is whoever compels it (CON-124).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compelled: Option<Compelled>,
}

/// The hold an effect has on a creature: on the creature's turns in a fight its body is not its
/// own (decision 0157; protocol §4.22). Public.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Compelled {
    /// What kind of hold it is.
    pub kind: CompelledKind,
    /// The course it was told to follow, as `submit.words` gave it (Suggestion).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// True for a hold of one turn (Command): its save was made when it was laid, and no turn
    /// opens with another. Left out for one that holds from turn to turn.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub one_turn: bool,
}

/// A turn that is not the creature's own: who drives it (protocol §4.22).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Driven {
    /// Whoever laid the effect that drives it.
    pub by: Handle,
    /// What kind of hold it is.
    pub kind: CompelledKind,
    /// The course the creature was told to follow (Suggestion).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// True when the hold takes this one turn only (Command): the order is all the body does.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub one_turn: bool,
    /// Where the order has it walk now, a point `move` takes: toward `by` (Command's Approach) or
    /// away from them (Flee). Left out when no walk is ordered or none is left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub walk_to: Option<PointFt>,
}

/// The spell a creature is concentrating on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SheetConcentration {
    /// The spell's id, as in `spells` (`bless`).
    pub spell: String,
}

/// The spell an option casts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OptionSpell {
    /// Spell id from the registry, as on the sheet, e.g. `bless`.
    pub id: String,
    /// The level it is cast at: the slot it spends, or 0 for a cantrip.
    pub level: u8,
    /// Whether casting it starts Concentration, ending any Concentration the caster holds.
    pub concentration: bool,
    /// Whether it has a Verbal component, so its casting can be heard; absent when it has none
    /// (API-118).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub verbal: bool,
    /// Cast as a Ritual: ten minutes longer, with no slot and no use spent. Offered only out of a
    /// fight; absent when it is not one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ritual: bool,
}

/// The item an option uses up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OptionItem {
    /// Item id from the registry, as on the sheet, e.g. `potion_of_healing`.
    pub id: String,
    /// How many the actor carries now, this one included.
    pub remaining: u32,
}

/// What an option costs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ActionCost {
    /// Actions spent.
    pub action: u8,
    /// Bonus Actions spent.
    pub bonus_action: u8,
    /// Reactions spent.
    pub reaction: u8,
    /// Movement spent, in feet.
    pub movement_ft: u32,
    /// Spell slot level spent, for spells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spell_slot: Option<u8>,
    /// The pool of limited uses it spends from, such as a Monk's Focus Points. Absent for an
    /// option that spends none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pool: Option<PoolCost>,
}

/// What an option spends from a pool of limited uses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PoolCost {
    /// The pool's id, as the sheet's `resources` has it, e.g. `monk.focus_point`.
    pub id: String,
    /// Uses or points spent.
    pub amount: u32,
}

/// What an option targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Targeting {
    /// No target.
    None,
    /// The actor itself.
    #[serde(rename = "self")]
    OnSelf,
    /// One creature.
    Single,
    /// Up to `max_targets` creatures.
    Multiple,
    /// A free space the actor goes to (Misty Step), named with `submit.aim`; `spots` lists the ones
    /// the engine found.
    Point,
    /// An area, aimed with `submit.aim`; `area` says its shape and whom each aim catches.
    Area,
}

/// A creature an option can target.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TargetCandidate {
    /// The creature.
    pub handle: Handle,
    /// Its side.
    pub side: Side,
    /// Distance from the actor, in feet.
    pub distance_ft: f32,
    /// Whether it is within the option's range now.
    pub in_range: bool,
}

/// A variant of an option.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OptionVariant {
    /// Echo it in `submit.variant`.
    pub variant: String,
    /// Display name, e.g. "Level 2 slot".
    pub name: String,
}

/// What a creature has left of its turn in a fight: its action economy and movement. Owner and DM
/// only, like the options it comes with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TurnBudget {
    /// Actions left this turn: 1 at the start of a turn, one more after Action Surge, 0 once spent.
    pub action: u8,
    /// Bonus Actions left this turn.
    pub bonus_action: u8,
    /// Reactions left until the start of its next turn.
    pub reaction: u8,
    /// Movement left this turn, in whole feet, rounded down.
    pub movement_ft: u32,
    /// This turn's movement in feet, Dash included: what `movement_ft` counts down from.
    pub speed_ft: u32,
}

/// An option the actor has but cannot take now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UnavailableOption {
    /// The option's id.
    pub option_id: OptionId,
    /// Display name.
    pub name: String,
    /// Why not.
    pub reason: RejectReason,
    /// One plain sentence.
    pub message: String,
}

/// Who the engine waits on next, tagged by `kind`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Awaiting {
    /// A creature's turn: `legal_actions`, then `submit`, `move` or `end_turn`.
    Action {
        /// Echo it in `submit`, `move` and `end_turn`.
        prompt_id: PromptId,
        /// Whose turn it is.
        actor: Handle,
    },
    /// A creature may react to a trigger: answer with `react`.
    Reaction {
        /// Echo it in `react`.
        prompt_id: PromptId,
        /// The creature that may react.
        actor: Handle,
        /// What triggered it.
        trigger: ReactionTrigger,
        /// The reactions it can take.
        options: Vec<ReactionOption>,
    },
    /// Nothing pending: explore mode, or a session with no scene yet.
    #[serde(rename = "none")]
    Idle,
    /// A character's level-up is open, out of combat: its player answers the choice that
    /// `level_up` or the last `answer_level_up` returned (protocol §4.14). The choice itself
    /// goes only to that player.
    LevelUp {
        /// Echo it in `answer_level_up`.
        prompt_id: PromptId,
        /// The creature levelling up.
        actor: Handle,
    },
    /// Combat ended by itself because a side is down. The scene is already back in explore mode
    /// and nothing is pending. Reported until a command changes the session (`load_scene`,
    /// `start_combat`, or any explore command that acts), after which it reads `none`; read-only
    /// and rejected commands keep reporting it.
    /// Go on with any explore command, `start_combat` or `load_scene`; `end_combat` is not needed.
    CombatOver {
        /// The side left standing, if any.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        winner: Option<Side>,
        /// Why combat ended.
        reason: CombatOverReason,
    },
    /// No session: call `new_session`.
    NoSession,
}

/// The event that opened a reaction prompt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReactionTrigger {
    /// The triggering event's `seq`: the mover's `moved` for an Opportunity Attack, and the
    /// attacker's `action` for a reaction to an attack such as Shield. The attack roll itself is
    /// logged only once the reaction is resolved, against the final AC.
    pub event_seq: u64,
    /// One plain sentence, e.g. "goblin_1 moves out of Bren's reach".
    pub summary: String,
}

/// A reaction the actor can take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReactionOption {
    /// Echo it in `react.choice`.
    pub choice: u32,
    /// The option's id.
    pub option_id: OptionId,
    /// Display name, e.g. "Opportunity Attack".
    pub name: String,
    /// What it costs, when that is more than the reaction itself: a Bonus Action, a spell slot.
    /// Two options with one id, such as Divine Smite cast free and Divine Smite cast with a
    /// slot, are told apart by it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<ActionCost>,
}

/// Why combat ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CombatOverReason {
    /// Every creature on one side is down.
    SideDown,
    /// The DM ended it: the other side surrendered.
    Surrender,
    /// The DM ended it: the other side fled.
    Fled,
    /// A scenario trigger ended it.
    Scenario,
    /// The DM ended it: both sides stood down, and nobody won.
    Truce,
}
