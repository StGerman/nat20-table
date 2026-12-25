//! The engine side of a session: an `EngineState`, the loaded scene, and the log entries the
//! engine produced since the session last took them.
//!
//! The game owns the clock. Nat20 resolves actions over simulated time (`EngineState::update`),
//! so after every decision the session ticks the engine until nothing is moving or acting,
//! copies new engine events into the log, and runs scripted creatures until a client decision
//! is needed.

use std::collections::{BTreeSet, HashMap, HashSet};

use nat20_api_contract::{
    ActionCost, ActionOption, Aim, Anchor, ApiError, AreaAim, AreaShape as WireAreaShape,
    CheckSpec, CheckTest, CheckView, CombatOverReason, ConcentrationEndReason, Condition,
    Consequence, Control, CreatureFull, DcSource, Encounter, EncounterView, EndCombatReason,
    EndRule, EndWhen, ErrorCode, ErrorHint, EventKind, Handle, Hazard, HealthBand, HelpSpec,
    HitDiceSpend, HitPointsRegained, Light, Mode, MoveTarget, OptionArea, OptionId, OptionVariant,
    Placement, PointFt, PregenFile, ReactionOption, RejectReason, RollId, RollKind, RollView,
    RosterCharacter, RosterChoice, ScenarioCheck, SceneFile, Sheet, Side, Spawn, SpawnUnless,
    SpawnView, SpawnWhen, SurrenderCondition, SurrenderTrigger, TargetCandidate, Targeting,
    TurnBudget, UnavailableOption, Visibility,
};
use nat20_core::components::vision::LightLevel;
use nat20_core::hecs::{self, Entity};
use nat20_core::parry3d::na::Point3;
use nat20_core::{
    components::{
        actions::{
            action::{ActionCooldownMap, ActionPayloadComponent},
            action_builder::{ActionBuilder, ActionBuilderState, ReactionBuilder},
            targeting::{AreaShape, LineOfSight, TargetInstance, TargetingKind},
        },
        activity::{Activity, ActivityState},
        d20::D20CheckDC,
        damage::DamageRoll,
        dice::DiceSet,
        faction::{Attitude, AttitudeOverride, FactionSet},
        health::{hit_point_dice::HitPointDice, hit_points::HitPoints, life_state::LifeState},
        id::{
            ActionId, ActionVariantId, EffectId, EntityIdentifier, FactionId, ItemId, Name,
            ResourceId,
        },
        modifier::{FlatModifiable, ModifierMap, ModifierSource},
        resource::{RechargeRule, ResourceAmount, ResourceBudgetKind, ResourceMap},
        saving_throw::SavingThrowKind,
        time::{EntityClock, TimeMode, TimeStep, TurnBoundary},
    },
    engine::{
        action_prompt::{ActionData, ActionPromptKind},
        encounter::EncounterId,
        engine_state::EngineState,
        event::{EventKind as EngineKind, EventScope},
        geometry::{WorldGeometry, WorldGeometrySource, WorldPath},
    },
    registry::registry::{ItemsRegistry, MonstersRegistry},
    systems::{
        self,
        movement::{MovementError, TargetPathFindingResult},
        time::RestKind,
    },
};
use nat20_core::{rerecast, uom};

use crate::{
    adapter::{
        conditions,
        events::{
            HpTracker, LogWriter, Pending, RollKeys, combat_over, concentrating_on, wire_life_state,
        },
        monster, names, pregen, sheet,
    },
    errors::{error, rejected},
    scene,
};

pub(super) mod goods;

/// Checks what a creature is to carry before it is placed (an NPC's, when the campaign loads).
pub(crate) fn check_carries(carries: &nat20_api_contract::Carries) -> Result<(), String> {
    goods::check_carries(carries)
}
pub(super) mod bonds;
mod ground;
mod level_up;
mod night;
mod npcs;
mod roster;
#[cfg(test)]
mod things_file;
mod wear;
pub use goods::purse;
pub use night::DAYS_FOOD_QUARTER_LB;
pub use npcs::NpcNow;

/// Where a refused variant's message starts listing the valid ids (AGT-50). Only the actor's
/// owner and the DM may see them, so the server cuts the message here for anyone else.
pub const VALID_VARIANTS: &str = "; send one of: ";

/// Simulated seconds per engine tick while settling.
const TICK_SECONDS: f32 = 0.1;
/// Upper bound on ticks per settle; a single action or move finishes far sooner, so hitting
/// this means the engine is stuck.
const MAX_TICKS: usize = 2_000;
/// Upper bound on scripted decisions in one `advance`.
const MAX_SCRIPTED_STEPS: usize = 200;
/// Scripted creatures take at most this many actions per turn before ending it.
const MAX_SCRIPTED_ACTIONS_PER_TURN: usize = 4;
/// Core's Multiattack charge: a further part of a Multiattack under way costs one in place of
/// the action (core #146).
const EXTRA_ATTACK: &str = "nat20_core::resource.extra_attack";
/// Actions the actor may take on itself as well as on a creature beside it: core's default ones
/// that tend a creature a web holds or an infernal wound hurts (core #149, #153), and the
/// Paladin's Lay On Hands, whose touch may be their own.
const ON_SELF_TOO: [&str; 3] = [
    "nat20_core::action.attack_web",
    "nat20_core::action.paladin.lay_on_hands",
    "nat20_core::action.stanch_infernal_wound",
];
/// Core's default actions every creature has but can take only in a situation: on a burning
/// creature, a webbed one or an infernal wound (core #149, #150, #153). They are offered when it
/// holds and never listed as unavailable, so a sheet without a fire does not say "no action left
/// to put the fire out".
const SITUATIONAL: [&str; 3] = [
    "nat20_core::action.attack_web",
    "nat20_core::action.extinguish_burning",
    "nat20_core::action.stanch_infernal_wound",
];

const METERS_PER_FOOT: f32 = 0.3048;

#[derive(Clone)]
struct SceneCreature {
    handle: String,
    entity: Entity,
    side: Side,
    control: Control,
    /// The pregen file it was built from, for a character.
    pregen: Option<String>,
    /// The scene file's stat block id it was spawned from, for a monster: the monster policy
    /// reads the block's listed actions from it (MON-25, rule T1).
    monster: Option<String>,
}

/// A target the monster policy weighs.
struct Candidate {
    entity: Entity,
    handle: String,
    distance_m: f32,
    prone: bool,
    /// A creature friendly to the attacker, conscious and not Incapacitated, is beside it.
    engaged: bool,
}

/// The deed a scene fight's end writes (API-57), worked out from the scene file alone: the
/// session, which holds the world, writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FightEnd {
    /// Every deed the encounter's `on_end` names: when the world remembers any of them, the fight
    /// was fought before and keeps its first outcome.
    pub named: Vec<String>,
    /// The deed of the first rule that holds.
    pub deed: String,
    /// The party-side participants, in the encounter's order, downed ones included.
    pub by: Vec<String>,
}

/// The terms the DM names for a `start_fight` (API-65): what a scene file's encounter holds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FightTerms {
    /// The side that rolls Initiative with Disadvantage.
    pub surprised: Option<Side>,
    /// When `end_combat{surrender}` is accepted.
    pub surrender: Option<SurrenderCondition>,
    /// Other early ends `end_combat` accepts.
    pub end_reasons: Vec<EndCombatReason>,
    /// What the world remembers at the fight's end.
    pub on_end: Vec<EndRule>,
}

struct Scene {
    id: String,
    creatures: Vec<SceneCreature>,
    handles: HashMap<Entity, String>,
    anchors: Vec<Anchor>,
    checks: Vec<ScenarioCheck>,
    hazards: Vec<Hazard>,
    encounters: Vec<Encounter>,
    /// Scenario checks already rolled in this scene; each is rolled at most once (decision D3).
    attempted: HashSet<String>,
    /// Authored encounters started in this scene, so `start_fight` knows which still owe their
    /// `on_end` deed (API-57).
    fought: HashSet<String>,
    /// Fights the DM started with `start_fight`: their `on_end` is read only once no hostile
    /// creature stands in the scene (API-65).
    own_fights: HashSet<String>,
    spawns: Vec<Spawn>,
    /// Spawns already placed in this scene; each is placed at most once.
    placed: BTreeSet<String>,
    /// Pregen files of the spawns' characters, read with the scene.
    pregens: HashMap<String, PregenFile>,
    /// The allies a card's wagon fight took (ENG-48, rule A1): party creatures that play the
    /// `hold` policy and never count as a conscious party creature. Gone with the scene.
    allies: HashSet<Entity>,
    /// Items lying on the ground, in the order they came there (protocol §4.19). Gone with the
    /// scene.
    ground: Vec<ground::GroundEntry>,
}

/// What `request_check` returns: the roll's local key, its total and whether it succeeded.
pub struct CheckOutcome {
    pub key: String,
    pub total: i32,
    pub success: bool,
}

/// The SRD DC ladder: very easy to nearly impossible.
const DC_LADDER: [u8; 6] = [5, 10, 15, 20, 25, 30];

/// What the engine waits on, in API terms. The session adds prompt ids.
#[derive(Debug, Clone, PartialEq)]
pub enum Wait {
    /// Explore mode, or nothing pending.
    Idle,
    /// A client-controlled creature's action prompt.
    Action { actor: String },
    /// A client-controlled creature's reaction prompt.
    Reaction {
        actor: String,
        options: Vec<ReactionOption>,
        trigger: String,
        /// The logged event the reaction answers, found by the session in its log.
        cause: Option<TriggerCause>,
    },
    /// Combat ended with this side standing.
    CombatOver { winner: Option<Side> },
}

/// The logged event a reaction answers: the mover's `moved` (an Opportunity Attack), or else
/// the trigger creature's latest `action` (an attack that Shield answers). Core triggers Shield
/// on the attack roll itself, but the roll is logged only once it is resolved, after the
/// reaction, so the log never shows a hit that Shield then turned into a miss.
#[derive(Debug, Clone, PartialEq)]
pub enum TriggerCause {
    /// The creature moving out of reach.
    Moved(String),
    /// The creature whose action triggered the reaction.
    Acted(String),
}

/// One option at an action prompt and the engine action behind it.
/// What `pick_option` finds: the option, its variant, the targets' entities (for an area, the
/// creatures it catches) and an area option's aim.
type Picked = (
    OptionEntry,
    Option<ActionVariantId>,
    Vec<Entity>,
    Option<TargetInstance>,
);

/// An option a client's `submit` takes at the end of a walk, because its target was out of reach
/// or sight (API-31).
struct WalkThenAct {
    entity: Entity,
    actor: Handle,
    option_id: OptionId,
    name: String,
    targets: Vec<Handle>,
}

impl WalkThenAct {
    fn of(entity: Entity, actor: &str, option: &ActionOption, targets: &[String]) -> Self {
        Self {
            entity,
            actor: Handle(actor.to_owned()),
            option_id: option.option_id.clone(),
            name: option.name.clone(),
            targets: targets.iter().map(|t| Handle(t.clone())).collect(),
        }
    }
}

/// A walk core makes on its own: to reach an option's target (`MoveAndAct`), or toward a target it
/// can't reach this turn (`Move`, a scripted monster's approach), or on from where a move provoked
/// an opportunity attack (ENG-22). Logged as `moved` once the walker stops (API-32).
struct Walk {
    entity: Entity,
    from: Point3<f32>,
    /// It goes on after a reaction the walker provoked, so it is logged after that reaction's
    /// entries, not before them.
    after_reaction: bool,
    /// The anchor a `move` was walking to, and where its route ends: the `moved` that gets there
    /// names it (protocol §4.1).
    anchor: Option<(String, Point3<f32>)>,
}

#[derive(Clone)]
struct OptionEntry {
    option: ActionOption,
    action_id: ActionId,
    context: usize,
    /// The engine variants behind `option.variants`, in the same order.
    variants: Vec<ActionVariantId>,
}

/// What the engine needs next.
#[derive(Debug, Clone)]
enum Awaiting {
    CombatOver {
        winner: Option<Side>,
    },
    Action {
        actor: Entity,
    },
    Reaction {
        reactor: Entity,
        trigger: Option<Entity>,
        /// Whether the trigger is the `trigger` creature moving out of reach.
        moving: bool,
        /// Each option with its place in core's own list, in the order they are offered.
        options: Vec<(usize, ActionData)>,
    },
    Nothing,
}

/// Rounds of 6 seconds that pass between two scenes: ten minutes (decision D9).
const ROUNDS_BETWEEN_SCENES: usize = 100;

/// Core's Prone condition (SRD 5.2.1 Rules Glossary › Prone).
const PRONE: &str = "effect.condition.prone";
/// The conditions of `docs/design/srd-bestiary-design.md` §5 whose laying action rule T1 takes.
const T1_CONDITIONS: [&str; 3] = [
    "effect.condition.grappled",
    "effect.condition.frightened",
    "effect.condition.charmed",
];
/// Core's Incapacitated condition.
const INCAPACITATED: &str = "effect.condition.incapacitated";
/// The Wolf's and Giant Rat's trait: Advantage when an ally is within 5 feet of the target.
const PACK_TACTICS: &str = "effect.monster.pack_tactics";
/// The Escape action: it targets the grappler whose hold it breaks (core #160, ENG-71).
const ESCAPE: &str = "nat20_core::action.escape";
/// The goblins' Bonus Action Disengage.
const NIMBLE_ESCAPE: &str = "nat20_core::action.monster.nimble_escape";
/// 5 feet, and a little over for creatures standing on a slope.
const REACH_M: f32 = 5.0 * METERS_PER_FOOT + 0.05;

/// A loaded scene and its engine.
pub struct Game {
    engine: EngineState,
    /// The terrain the engine's geometry was built from; `None` is the default map.
    map: Option<String>,
    scene: Scene,
    /// The running or finished combat, if any.
    encounter: Option<EncounterId>,
    /// The scene encounter `encounter` was started from.
    scene_encounter: Option<String>,
    /// Entries not yet taken by the session; it assigns `seq` and roll ids.
    pending: Vec<Pending>,
    /// Hit Points per creature as of the last logged event.
    hp: HpTracker,
    keys: RollKeys,
    global_seen: usize,
    /// Set when combat ended by itself: the side left standing, if any.
    winner: Option<Option<Side>>,
    scripted_turn: Option<(usize, Entity, usize)>,
    /// Which of its one action and one bonus action under rule T1 (MON-25) the scripted creature
    /// whose turn it is (round, creature) has already used: `[action, bonus action]`.
    scripted_block: Option<(usize, Entity, [bool; 2])>,
    /// Scene flags set this session; they outlive the scene that set them.
    flags: BTreeSet<String>,
    /// The spell each creature concentrated on when the log last caught up, so a Concentration
    /// that ends without an engine event (its spell ran out) is still logged.
    concentrating: HashMap<Entity, String>,
    /// Each creature's conditions and lasting effects when the log last caught up, so their
    /// changes are logged though core logs none.
    shown: HashMap<Entity, conditions::Snapshot>,
    /// The creatures the area option being submitted catches, so its `action` entry names them
    /// even when the area kills some before the log is written.
    area_caught: Vec<Entity>,
    /// The option a client's walk is on its way to take, until the log shows it taken or the
    /// walker stops without it; then the log says so with `action_dropped` (API-31).
    walk_then_act: Option<WalkThenAct>,
    /// Walks core is making for an option, not yet logged (API-32).
    walks: Vec<Walk>,
    /// While a `move` runs: the mover, and every creature its walk gave an opportunity attack
    /// window so far, in prompt order (`provoked`, protocol §4.1).
    provokers: Option<(Entity, Vec<Entity>)>,
    /// The highest round of this scene's fights whose round spawns were looked at, so each
    /// round spawn is placed or cancelled once per scene.
    spawn_round: u32,
    /// Creatures that surrendered this session; `loot` may take what they carry.
    yielded: HashSet<Entity>,
    /// The round of the running fight's last blow (an attack, a saving throw, a damage roll or
    /// damage taken), 0 before its first: from two rounds after it, a truce may end the fight
    /// (AGT-193). Counted as the log's entries are taken.
    blow_round: u32,
    /// How the last scene fight ended, for its `on_end` deeds (API-57), until the session takes
    /// it with the `combat_over` it came with.
    fight_end: Option<FightEnd>,
    /// How many times the engine did not settle this session; each is a bug, reported on stderr.
    stalls: usize,
    /// The option list the last `legal_actions` built, kept for the `submit` that follows it
    /// (API-17): building it probes a path for every option and target. The server drops it on
    /// every command that can change the game ([`Game::forget_options`]), and a `submit` uses
    /// it up.
    listed: Option<Listed>,
    /// Set while [`Game::as_if_next_turn`] runs, so a kept option list says which it was.
    next_turn: bool,
    /// The level-up in progress, if any (API-44); one character levels up at a time.
    level_up: Option<level_up::OpenLevelUp>,
    /// Level-up choices asked this session, for their prompt ids (`l1`, `l2`, ...).
    level_up_prompts: u32,
    /// The level-up choices each character made in play, by handle, kept for the roster.
    history: HashMap<String, Vec<RosterChoice>>,
    /// The characters the session's roster saved: a scene pregen of the same handle is rebuilt
    /// as saved (API-45).
    roster: Vec<RosterCharacter>,
}

/// One creature's option list, as built now or as if its next turn began (explore mode).
struct Listed {
    entity: Entity,
    next_turn: bool,
    options: Vec<OptionEntry>,
}

impl Game {
    /// Loads `scene` in explore mode. The first scene gets a new engine; every later scene
    /// reuses the previous one, so the creatures in `party` keep everything the engine tracks
    /// (Hit Points, resources, spell slots, life state). They are placed at the scene's
    /// `party_start` anchors in party order, the last anchor taking any extra creatures. Every
    /// other creature of the previous scene is removed, and a running fight is abandoned.
    ///
    /// The scene has been read and checked by [`crate::scene::read`], and the session has
    /// checked that every party handle is a creature of `previous`. If loading fails, `previous`
    /// comes back unchanged in the error, so a refused load changes nothing.
    #[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
    pub fn load(
        previous: Option<Game>,
        scene: &SceneFile,
        party: &[Handle],
        roster: &[RosterCharacter],
    ) -> Result<Self, (Option<Game>, ApiError)> {
        let fail = |previous, e| Err((previous, e));
        // An open level-up belongs to a creature of this game: a scene that leaves it behind
        // would leave its prompt unanswerable (API-44).
        if let Some(open) = previous.as_ref().and_then(|g| g.level_up.as_ref())
            && !party.iter().any(|h| h.0 == open.handle())
        {
            let message = format!(
                "{}'s level-up is open; carry {} into the next scene or answer it first.",
                open.handle(),
                open.handle()
            );
            return fail(previous, rejected(RejectReason::LevelUpOpen, message));
        }
        if scene.creatures.is_empty() && party.is_empty() {
            return fail(
                previous,
                if scene.party_start.is_empty() {
                    error(ErrorCode::BadScene, "A scene needs at least one creature.")
                } else {
                    error(
                        ErrorCode::BadRequest,
                        format!(
                            "Scene {} places no creature of its own; carry its party in with load_scene{{party}}.",
                            scene.id
                        ),
                    )
                },
            );
        }
        if !party.is_empty() && scene.party_start.is_empty() {
            return fail(
                previous,
                error(
                    ErrorCode::BadRequest,
                    format!("Scene {} takes no party (it has no party_start).", scene.id),
                ),
            );
        }
        // Carried creatures share the scene's handle space, spawn creatures included.
        let scene_defs = || {
            scene
                .creatures
                .iter()
                .chain(scene.spawns.iter().flat_map(|s| &s.creatures))
        };
        if let Some(clash) = party.iter().find(|h| scene_defs().any(|c| c.handle == **h)) {
            return fail(
                previous,
                error(
                    ErrorCode::BadScene,
                    format!(
                        "{} is carried in and also defined by scene {}.",
                        clash.0, scene.id
                    ),
                ),
            );
        }
        // Pregen files are read and stat block ids checked before anything is spawned, the
        // spawns' with the scene's own.
        let mut pregens = HashMap::new();
        for def in scene_defs() {
            if let Some(id) = &def.pregen
                && !pregens.contains_key(id)
            {
                match pregen::read(id) {
                    Ok(file) => pregens.insert(id.clone(), file),
                    Err(m) => return fail(previous, error(ErrorCode::BadScene, m)),
                };
            }
            if let Some(monster) = &def.monster
                && let Err(m) = monster::check(monster)
            {
                return fail(previous, error(ErrorCode::BadScene, m));
            }
        }

        let had_previous = previous.is_some();
        let (mut game, carried) = match previous {
            Some(mut game) => {
                let carried: Vec<SceneCreature> = party
                    .iter()
                    .map(|h| {
                        let c = game
                            .scene
                            .creatures
                            .iter()
                            .find(|c| c.handle == h.0)
                            .expect("the session checks party handles");
                        SceneCreature {
                            handle: c.handle.clone(),
                            entity: c.entity,
                            side: c.side,
                            control: c.control,
                            pregen: c.pregen.clone(),
                            monster: c.monster.clone(),
                        }
                    })
                    .collect();
                game.keys = RollKeys::default();
                (game, carried)
            }
            None => {
                let mut game = Self::empty(scene.id.clone(), scene.map.as_deref());
                if let Err(why) = bonds::restore_charges(&mut game.engine, roster) {
                    return fail(
                        None,
                        error(ErrorCode::BadRoster, format!("The roster's {why}.")),
                    );
                }
                (game, Vec::new())
            }
        };
        game.roster = roster.to_vec();

        // Spawn the scene's own creatures. On any failure they are removed again.
        let mut spawned: Vec<SceneCreature> = Vec::new();
        let rollback = |game: &mut Game, spawned: &[SceneCreature]| {
            for c in spawned {
                let _ = game.engine.despawn(c.entity);
            }
            game.global_seen = game.engine.event_log.events.len();
        };
        for def in &scene.creatures {
            match spawn_creature(&mut game.engine, def, &pregens, &game.roster) {
                Ok(entity) => spawned.push(SceneCreature {
                    handle: def.handle.0.clone(),
                    entity,
                    side: def.side,
                    control: def.control,
                    pregen: def.pregen.clone(),
                    monster: def.monster.clone(),
                }),
                Err(e) => {
                    rollback(&mut game, &spawned);
                    return fail(had_previous.then_some(game), e);
                }
            }
        }

        // Spawn creatures are placed later. Spawning each one now, and removing it again, runs
        // every check placing it will, so a scene that loads can always place its spawns.
        let mut trial: Vec<SceneCreature> = Vec::new();
        let mut failed = None;
        for def in scene.spawns.iter().flat_map(|s| &s.creatures) {
            match spawn_creature(&mut game.engine, def, &pregens, &game.roster) {
                Ok(entity) => trial.push(SceneCreature {
                    handle: def.handle.0.clone(),
                    entity,
                    side: def.side,
                    control: def.control,
                    pregen: def.pregen.clone(),
                    monster: def.monster.clone(),
                }),
                Err(e) => {
                    failed = Some(e);
                    break;
                }
            }
        }

        let creatures: Vec<SceneCreature> = carried.into_iter().chain(spawned).collect();
        if failed.is_none() {
            let all: Vec<SceneCreature> = creatures.iter().chain(&trial).cloned().collect();
            failed = check_sides(&game.engine, &all).err();
        }
        rollback(&mut game, &trial);
        if let Some(e) = failed {
            let new: Vec<SceneCreature> = creatures
                .into_iter()
                .filter(|c| !party.iter().any(|h| h.0 == c.handle))
                .collect();
            rollback(&mut game, &new);
            return fail(had_previous.then_some(game), e);
        }

        // Commit: nothing below can fail.
        if let Some(id) = game.encounter.take()
            && game.engine.encounter(&id).is_some()
        {
            systems::combat::end_encounter(&mut game.engine, &id);
        }
        game.stand_up();
        // Ten minutes pass between scenes (decision D9): a round of turns for every 6 seconds,
        // counted on the turns of the scene being left, helpers the new scene leaves behind
        // included. Whatever lasts until someone's next turn (a Help's Advantage) ends, and so
        // does every spell of ten minutes or less (Bless, Guidance, Shield of Faith) with the
        // Concentration holding it. Time passes for the creatures left behind too, so a spell
        // they shared with a carried creature ends on both sides.
        let turns: Vec<Entity> = game.scene.creatures.iter().map(|c| c.entity).collect();
        for _ in 0..ROUNDS_BETWEEN_SCENES {
            for &turn in &turns {
                for boundary in [TurnBoundary::Start, TurnBoundary::End] {
                    for &entity in &turns {
                        systems::effects::effects_mut(&mut game.engine.world, entity).advance_time(
                            TimeStep::TurnBoundary {
                                entity: turn,
                                boundary,
                            },
                        );
                    }
                }
            }
        }
        // The creatures' own clocks move on by the same ten minutes, effects aside (the rounds
        // above did those), so the 16 hours core counts before the next Long Rest keep step
        // with the world's clock across scene changes.
        for &entity in &turns {
            if let Ok(mut clock) = game.engine.world.get::<&mut EntityClock>(entity) {
                let mode = clock.mode();
                clock.set_mode(TimeMode::RealTime);
                clock.update(TimeStep::RealTime {
                    delta_seconds: (ROUNDS_BETWEEN_SCENES * 6) as f32,
                });
                clock.set_mode(mode);
            }
        }
        // The update sweeps what expired, and what ran out is logged while the old scene's
        // casters still have their handles, before anyone leaves.
        game.engine.update(0.0);
        game.log_unseen_changes();
        for old in &game.scene.creatures {
            if !creatures.iter().any(|c| c.entity == old.entity) {
                let _ = game.engine.despawn(old.entity);
                game.hp.remove(&old.entity);
            }
        }
        // Items on the ground stay where they lay, with the scene they lay in.
        for item in &game.scene.ground {
            let _ = game.engine.despawn(item.entity);
        }
        if game.map != scene.map {
            game.engine.geometry = load_geometry(scene.map.as_deref());
            game.map = scene.map.clone();
        }
        for (i, c) in creatures.iter().enumerate() {
            let at = if i < party.len() {
                Placement::Anchor {
                    anchor: scene.party_start[i.min(scene.party_start.len() - 1)].clone(),
                }
            } else {
                scene
                    .creatures
                    .iter()
                    .find(|d| d.handle.0 == c.handle)
                    .expect("every new creature comes from the scene")
                    .at
                    .clone()
            };
            systems::geometry::teleport_to_ground(
                &mut game.engine.world,
                &game.engine.geometry,
                c.entity,
                &to_core_point(scene::position(scene, &at)),
            );
            game.hp
                .entry(c.entity)
                .or_insert_with(|| hit_points(&game.engine, c.entity));
        }
        // The scene's light over the whole place (API-80): absent is Bright Light.
        game.engine.ambient_light = match scene.light {
            None | Some(Light::Bright) => LightLevel::Bright,
            Some(Light::Dim) => LightLevel::Dim,
            Some(Light::Darkness) => LightLevel::Darkness,
        };
        game.scene = Scene {
            id: scene.id.clone(),
            handles: creatures
                .iter()
                .map(|c| (c.entity, c.handle.clone()))
                .collect(),
            creatures,
            anchors: scene.anchors.clone(),
            checks: scene.checks.clone(),
            hazards: scene.hazards.clone(),
            encounters: scene.encounters.clone(),
            attempted: HashSet::new(),
            fought: HashSet::new(),
            own_fights: HashSet::new(),
            spawns: scene.spawns.clone(),
            placed: BTreeSet::new(),
            pregens,
            allies: HashSet::new(),
            ground: Vec::new(),
        };
        game.scene_encounter = None;
        game.winner = None;
        game.scripted_turn = None;
        game.scripted_block = None;
        game.spawn_round = 0;
        // Spawning, despawning and ending a fight write nothing the log shows; skip them.
        game.global_seen = game.engine.event_log.events.len();
        Ok(game)
    }

    /// A game with a new engine and no creatures, before its first scene is placed.
    fn empty(scene_id: String, map: Option<&str>) -> Self {
        Self {
            engine: EngineState::new(load_geometry(map)),
            map: map.map(str::to_owned),
            scene: Scene {
                id: scene_id,
                creatures: Vec::new(),
                handles: HashMap::new(),
                anchors: Vec::new(),
                checks: Vec::new(),
                hazards: Vec::new(),
                encounters: Vec::new(),
                attempted: HashSet::new(),
                fought: HashSet::new(),
                own_fights: HashSet::new(),
                spawns: Vec::new(),
                placed: BTreeSet::new(),
                pregens: HashMap::new(),
                allies: HashSet::new(),
                ground: Vec::new(),
            },
            encounter: None,
            scene_encounter: None,
            pending: Vec::new(),
            hp: HpTracker::new(),
            keys: RollKeys::default(),
            global_seen: 0,
            winner: None,
            scripted_turn: None,
            scripted_block: None,
            flags: BTreeSet::new(),
            concentrating: HashMap::new(),
            shown: HashMap::new(),
            area_caught: Vec::new(),
            walk_then_act: None,
            walks: Vec::new(),
            provokers: None,
            spawn_round: 0,
            yielded: HashSet::new(),
            blow_round: 0,
            fight_end: None,
            stalls: 0,
            listed: None,
            next_turn: false,
            level_up: None,
            level_up_prompts: 0,
            history: HashMap::new(),
            roster: Vec::new(),
        }
    }

    /// Drops the option list `legal_actions` kept (API-17). The server calls it before every
    /// command that can change the game, so a `submit` only ever reuses a list built on the
    /// state it acts on.
    pub fn forget_options(&mut self) {
        self.listed = None;
    }

    /// The options `entity` can take now: the list `legal_actions` kept, when it was built for
    /// the same creature, both now or both as if its next turn began; else built afresh.
    fn options_now(&mut self, entity: Entity) -> Vec<OptionEntry> {
        match self.listed.take() {
            Some(listed) if listed.entity == entity && listed.next_turn == self.next_turn => {
                listed.options
            }
            _ => self.options(entity),
        }
    }

    /// The deeds a scenario check of this scene remembers on `success` or failure (API-57). The
    /// session writes them right after the check's `check_resolved`; a hazard never has one.
    pub fn check_deeds(&self, check_id: &str, success: bool) -> Vec<String> {
        let Some(check) = self.scene.checks.iter().find(|c| c.id == check_id) else {
            return Vec::new();
        };
        let consequences = if success {
            &check.on_success
        } else {
            &check.on_failure
        };
        consequences
            .iter()
            .filter_map(|c| match c {
                Consequence::Remember { deed } => Some(deed.clone()),
                _ => None,
            })
            .collect()
    }

    /// The `on_end` outcome of the scene fight whose `combat_over` was just logged, once.
    pub fn take_fight_end(&mut self) -> Option<FightEnd> {
        self.fight_end.take()
    }

    /// Works out what a scene fight's end writes (API-57): `None` for a fight that is not the
    /// scene's, that the party did not win, or where no `on_end` rule holds. `surrendered` are the
    /// creatures that gave up, if it ended so.
    fn end_deeds(&self, winner: Option<Side>, surrendered: &[Entity]) -> Option<FightEnd> {
        let encounter = self
            .scene_encounter
            .as_ref()
            .and_then(|id| self.scene.encounters.iter().find(|e| e.id == *id))?;
        if winner != Some(Side::Party) {
            return None;
        }
        // The DM's own fight writes its deed only once no foe stands in the scene (API-65): a
        // first skirmish with one of them is not the fight the rules are about.
        let own = self.scene.own_fights.contains(&encounter.id);
        if own
            && self.scene.creatures.iter().any(|c| {
                c.side == Side::Hostile && life_state_name(&self.engine, c.entity) == "normal"
            })
        {
            return None;
        }
        let yielded: Vec<String> = surrendered.iter().map(|e| self.handle_of(*e)).collect();
        let deed = encounter
            .on_end
            .iter()
            .find(|rule| match &rule.when {
                // In the DM's own fight a rule that names nobody counts any surrender.
                EndWhen::Surrender { yielded: counted } if own && counted.is_empty() => {
                    !yielded.is_empty()
                }
                EndWhen::Surrender { yielded: counted } => {
                    counted.iter().any(|h| yielded.contains(&h.0))
                }
                EndWhen::Won {} => true,
            })?
            .remember
            .clone();
        let by = encounter
            .participants
            .iter()
            .filter(|h| {
                self.scene
                    .creatures
                    .iter()
                    .any(|c| c.handle == h.0 && c.side == Side::Party)
            })
            .map(|h| h.0.clone())
            .collect();
        Some(FightEnd {
            named: encounter
                .on_end
                .iter()
                .map(|r| r.remember.clone())
                .collect(),
            deed,
            by,
        })
    }

    /// Log entries produced since the last call, in order, without `seq`.
    pub fn take_entries(&mut self) -> Vec<Pending> {
        self.log_unseen_changes();
        // A walk paused by a reaction that a scripted creature settled inside the same command
        // logs two `moved` with nothing between them; the reader sees one walk (ENG-22).
        let mut entries: Vec<Pending> = Vec::with_capacity(self.pending.len());
        for entry in &self.pending {
            if is_blow(&entry.kind) {
                self.blow_round = self.blow_round.max(entry.round.unwrap_or(0));
            }
        }
        for entry in std::mem::take(&mut self.pending) {
            if let (
                Some(Pending {
                    kind:
                        EventKind::Moved {
                            actor: walker,
                            to: paused_at,
                            anchor: paused_anchor @ None,
                            ..
                        },
                    ..
                }),
                EventKind::Moved {
                    actor,
                    from,
                    to,
                    anchor,
                },
            ) = (entries.last_mut(), &entry.kind)
                && walker == actor
                && paused_at == from
            {
                *paused_at = *to;
                paused_anchor.clone_from(anchor);
                continue;
            }
            entries.push(entry);
        }
        entries
    }

    /// Logs what changed with no engine event of its own: Concentration that ran out, then
    /// conditions and lasting effects.
    fn log_unseen_changes(&mut self) {
        self.log_expired_concentration();
        self.log_condition_changes();
    }

    /// Logs `condition_added` / `condition_removed` (public) and `effect_started` /
    /// `effect_ended` (owner and DM) for each change since the log last caught up, found against
    /// a snapshot since core logs neither. Each goes right after the entry that explains it, when
    /// there is one: Unconscious after the creature's `life_state`; an effect that ran out at a
    /// turn boundary after that `turn_start` or `turn_end`; a spell's effect after its caster's
    /// `concentration_ended` for that spell. Anything else goes at the end of the entries so far,
    /// after the action that caused it.
    fn log_condition_changes(&mut self) {
        let mut now = HashMap::new();
        let creatures: Vec<(Entity, String)> = self
            .scene
            .creatures
            .iter()
            .map(|c| (c.entity, c.handle.clone()))
            .collect();
        for (entity, handle) in creatures {
            let snap = conditions::Snapshot {
                conditions: conditions::conditions_of(&self.engine, entity),
                sources: conditions::sources_of(&self.engine, entity, &self.scene.handles),
                effects: conditions::effects_of(&self.engine, entity, &self.scene.handles),
            };
            let before = self.shown.remove(&entity).unwrap_or_default();
            let target = Handle(handle.clone());
            let owner = Visibility::Owner {
                handle: target.clone(),
            };
            for old in &before.effects {
                if snap.effects.iter().any(|e| e.instance == old.instance) {
                    continue;
                }
                let anchor = self.effect_end_anchor(old);
                self.insert_after(
                    anchor,
                    owner.clone(),
                    EventKind::EffectEnded {
                        target: target.clone(),
                        effect: old.line.id.clone(),
                        name: old.line.name.clone(),
                    },
                );
            }
            for &condition in &before.conditions {
                if snap.conditions.contains(&condition) {
                    continue;
                }
                let anchor = self.condition_anchor(&handle, condition);
                self.insert_after(
                    anchor,
                    Visibility::Public,
                    EventKind::ConditionRemoved {
                        target: target.clone(),
                        condition,
                        source: None,
                    },
                );
            }
            for new in &snap.effects {
                if before.effects.iter().any(|e| e.instance == new.instance) {
                    continue;
                }
                self.insert_after(
                    None,
                    owner.clone(),
                    EventKind::EffectStarted {
                        target: target.clone(),
                        effect: new.line.id.clone(),
                        name: new.line.name.clone(),
                        source: new.line.source.clone(),
                    },
                );
            }
            for &condition in &snap.conditions {
                if before.conditions.contains(&condition) {
                    continue;
                }
                let anchor = self.condition_anchor(&handle, condition);
                self.insert_after(
                    anchor,
                    Visibility::Public,
                    EventKind::ConditionAdded {
                        target: target.clone(),
                        condition,
                        source: None,
                        by: snap
                            .sources
                            .iter()
                            .find(|s| s.condition == condition)
                            .map(|s| s.by.clone()),
                    },
                );
            }
            now.insert(entity, snap);
        }
        self.shown = now;
    }

    /// Where an effect's end goes: after the turn entry that ran it out, or after its caster's
    /// `concentration_ended` for its spell.
    fn effect_end_anchor(&self, effect: &conditions::EffectSnap) -> Option<usize> {
        if let Some(spell) = &effect.spell {
            let ended = self.pending.iter().rposition(|e| {
                matches!(&e.kind, EventKind::ConcentrationEnded { actor, spell: s, .. }
                    if *actor == effect.line.source && s == spell)
            });
            if ended.is_some() {
                return ended;
            }
        }
        let (entity, boundary) = effect.ends_at?;
        let handle = self.scene.handles.get(&entity)?;
        self.pending
            .iter()
            .rposition(|e| match (&e.kind, boundary) {
                (EventKind::TurnStart { actor }, TurnBoundary::Start)
                | (EventKind::TurnEnd { actor }, TurnBoundary::End) => actor.0 == *handle,
                _ => false,
            })
    }

    /// Where a condition's change goes: Unconscious after the creature's last `life_state`.
    fn condition_anchor(&self, handle: &str, condition: Condition) -> Option<usize> {
        if condition != Condition::Unconscious {
            return None;
        }
        self.pending.iter().rposition(
            |e| matches!(&e.kind, EventKind::LifeState { target, .. } if target.0 == handle),
        )
    }

    /// Inserts an entry right after `anchor`, or at the end of the entries so far, in the
    /// anchor's round (else the round now).
    fn insert_after(&mut self, anchor: Option<usize>, visibility: Visibility, kind: EventKind) {
        let round = match anchor {
            Some(i) => self.pending[i].round,
            None => self.pending.last().map_or(self.round(), |e| e.round),
        };
        let entry = Pending {
            round,
            visibility,
            kind,
        };
        match anchor {
            // After whatever this function already put behind the anchor, so the order of a
            // batch is the order of the code above.
            Some(i) => {
                let mut at = i + 1;
                while at < self.pending.len() && self.inserted_here(at) {
                    at += 1;
                }
                self.pending.insert(at, entry)
            }
            None => self.pending.push(entry),
        }
    }

    /// Whether the entry at `at` is one `log_condition_changes` inserted.
    fn inserted_here(&self, at: usize) -> bool {
        matches!(
            self.pending[at].kind,
            EventKind::ConditionAdded { .. }
                | EventKind::ConditionRemoved { .. }
                | EventKind::EffectStarted { .. }
                | EventKind::EffectEnded { .. }
        )
    }

    /// Logs `concentration_ended{expired}` for each creature that stopped concentrating with no
    /// entry saying why. Core ends Concentration with the spell's last effect and logs nothing
    /// (ENG-13), so the end is found here, against what the log last showed: right after the
    /// caster's `turn_start` when it ran out at that turn boundary in a fight, else at the end of
    /// the entries so far. Runs on every `take_entries`, and also where a spell can run out and
    /// be cast again before the next one: between scenes (before the old scene's creatures
    /// leave) and at an explore turn's boundary.
    fn log_expired_concentration(&mut self) {
        let mut now = HashMap::new();
        for c in &self.scene.creatures {
            let Some(spell) = self.concentrating.get(&c.entity) else {
                continue;
            };
            let current = concentrating_on(&self.engine, c.entity);
            let logged = self.pending.iter().any(|e| {
                matches!(&e.kind, EventKind::ConcentrationEnded { actor, spell: s, .. }
                    if actor.0 == c.handle && s == spell)
            });
            if current.as_ref() == Some(spell) || logged {
                continue;
            }
            let turn_start = self.pending.iter().rposition(
                |e| matches!(&e.kind, EventKind::TurnStart { actor } if actor.0 == c.handle),
            );
            let round = turn_start.and_then(|i| self.pending[i].round);
            let entry = Pending::public(
                round,
                EventKind::ConcentrationEnded {
                    actor: Handle(c.handle.clone()),
                    spell: spell.clone(),
                    reason: ConcentrationEndReason::Expired,
                },
            );
            match turn_start {
                Some(i) => self.pending.insert(i + 1, entry),
                None => self.pending.push(entry),
            }
        }
        for c in &self.scene.creatures {
            if let Some(spell) = concentrating_on(&self.engine, c.entity) {
                now.insert(c.entity, spell);
            }
        }
        self.concentrating = now;
    }

    /// Whether `handle` is a creature in the scene.
    pub fn has_creature(&self, handle: &str) -> bool {
        self.scene.creatures.iter().any(|c| c.handle == handle)
    }

    pub fn scene_id(&self) -> &str {
        &self.scene.id
    }

    /// The light over the place (API-80): `None` for Bright Light.
    pub fn light(&self) -> Option<Light> {
        match self.engine.ambient_light {
            LightLevel::Bright => None,
            LightLevel::Dim => Some(Light::Dim),
            LightLevel::Darkness => Some(Light::Darkness),
        }
    }

    /// Combat while an encounter runs and has not ended by itself; explore otherwise.
    pub fn mode(&self) -> Mode {
        if self.running_encounter().is_some() {
            Mode::Combat
        } else {
            Mode::Explore
        }
    }

    /// The combat round, in combat mode.
    pub fn round(&self) -> Option<u32> {
        self.running_encounter()
            .and_then(|id| self.engine.encounter(&id))
            .map(|e| e.round() as u32)
    }

    /// Handles in initiative order, in combat mode.
    pub fn initiative(&self) -> Vec<Handle> {
        self.running_encounter()
            .and_then(|id| self.engine.encounter(&id))
            .map(|e| {
                e.initiative_order()
                    .iter()
                    .map(|(entity, _)| Handle(self.handle_of(*entity)))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Every creature in full form, in scene order.
    pub fn creatures(&self) -> Vec<CreatureFull> {
        let engine = &self.engine;
        self.scene
            .creatures
            .iter()
            .map(|c| {
                let (hp, hp_max, temp_hp) = hit_points(engine, c.entity);
                let position_ft = systems::geometry::get_foot_position(&engine.world, c.entity)
                    .map(from_core_point)
                    .unwrap_or(PointFt {
                        x_ft: 0.0,
                        y_ft: 0.0,
                        z_ft: 0.0,
                    });
                let speed_m: f32 = systems::movement::speed(engine, c.entity)
                    .total_speed()
                    .get::<uom::si::length::meter>();
                CreatureFull {
                    handle: Handle(c.handle.clone()),
                    name: engine
                        .entity_name(&EntityIdentifier::from_world(&engine.world, c.entity))
                        .as_str()
                        .to_string(),
                    side: c.side,
                    position_ft,
                    hp,
                    hp_max,
                    temp_hp,
                    ac: systems::loadout::armor_class(engine, c.entity)
                        .total()
                        .max(0) as u32,
                    speed_ft: (speed_m / METERS_PER_FOOT).round() as u32,
                    conditions: conditions::conditions_of(engine, c.entity),
                    condition_sources: conditions::sources_of(
                        engine,
                        c.entity,
                        &self.scene.handles,
                    ),
                    exhaustion: systems::exhaustion::level(&engine.world, c.entity),
                    life_state: life_state_of(engine, c.entity),
                    health: health_band(hp, hp_max),
                    effects: conditions::effects_of(engine, c.entity, &self.scene.handles)
                        .into_iter()
                        .map(|e| e.line)
                        .collect(),
                    concentration: sheet::concentration(engine, c.entity),
                }
            })
            .collect()
    }

    /// The full sheet of `handle`, for its owner or the DM. Reads only; rolls nothing.
    pub fn sheet(&self, handle: &str) -> Result<Sheet, ApiError> {
        let entity = self.entity(handle)?;
        let side = self
            .scene
            .creatures
            .iter()
            .find(|c| c.entity == entity)
            .map_or(Side::Neutral, |c| c.side);
        Ok(sheet::sheet(
            &self.engine,
            entity,
            handle,
            side,
            &self.scene.handles,
        ))
    }

    /// The scene's anchors, in scene file order.
    pub fn anchors(&self) -> &[Anchor] {
        &self.scene.anchors
    }

    /// Session flags, sorted.
    pub fn flags(&self) -> Vec<String> {
        self.flags.iter().cloned().collect()
    }

    /// The scene's checks, in scene file order, with whether each was rolled.
    pub fn checks(&self) -> Vec<CheckView> {
        self.scene
            .checks
            .iter()
            .map(|c| CheckView {
                id: c.id.clone(),
                test: c.test.clone(),
                dc: c.dc,
                rolled: self.scene.attempted.contains(&c.id),
            })
            .collect()
    }

    // ---- commands -------------------------------------------------------

    /// Rolls an ability check or saving throw for `actor` in explore mode and applies a scenario
    /// check's consequences in order. The roll entry comes first, then `check_resolved`, then
    /// what the consequences log.
    #[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
    pub fn request_check(
        &mut self,
        actor: &str,
        check: &CheckSpec,
    ) -> Result<CheckOutcome, ApiError> {
        if self.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::NotImplemented,
                "In combat a check is an action; request_check serves explore mode only for now.",
            ));
        }
        let entity = self.entity(actor)?;
        let (test, dc, dc_source, scenario, tool) = match check {
            CheckSpec::Scenario { check_id, tool } => {
                let Some(found) = self.scene.checks.iter().find(|c| c.id == *check_id) else {
                    let mut e = error(
                        ErrorCode::UnknownCheck,
                        format!("Scene {} has no check {check_id}.", self.scene.id),
                    );
                    let known_ids: Vec<String> =
                        self.scene.checks.iter().map(|c| c.id.clone()).collect();
                    if !known_ids.is_empty() {
                        e.hint = Some(ErrorHint {
                            legal_option_ids: Vec::new(),
                            awaiting: None,
                            known_ids,
                        });
                    }
                    return Err(e);
                };
                if self.scene.attempted.contains(check_id) {
                    return Err(rejected(
                        RejectReason::AlreadyAttempted,
                        format!(
                            "{check_id} was already rolled in this scene; each scenario check is rolled once per scene."
                        ),
                    ));
                }
                (
                    found.test.clone(),
                    found.dc,
                    DcSource::Scenario,
                    Some(found.clone()),
                    tool,
                )
            }
            CheckSpec::Ladder {
                ability,
                skill,
                dc,
                tool,
            } => {
                if !DC_LADDER.contains(dc) {
                    return Err(error(
                        ErrorCode::BadRequest,
                        format!("A ladder DC is one of 5, 10, 15, 20, 25 or 30, not {dc}."),
                    ));
                }
                let Some(skill) = skill else {
                    return Err(error(
                        ErrorCode::NotImplemented,
                        "A ladder check without a skill is not served yet; name the skill.",
                    ));
                };
                if sheet::core_ability(*ability) != sheet::core_skill(*skill).ability() {
                    return Err(error(
                        ErrorCode::NotImplemented,
                        format!(
                            "{} checks with another ability than {:?} are not served yet.",
                            sheet::skill_word(*skill),
                            sheet::core_skill(*skill).ability(),
                        ),
                    ));
                }
                (
                    CheckTest::Skill { skill: *skill },
                    *dc,
                    DcSource::Ladder,
                    None,
                    tool,
                )
            }
        };
        if !systems::health::is_alive(&self.engine.world, entity)
            || life_state_name(&self.engine, entity) != "normal"
        {
            return Err(rejected(
                RejectReason::ConditionPrevents,
                format!("{actor} is down and cannot make a check."),
            ));
        }
        let tool = tool
            .as_deref()
            .map(|tool| self.check_tool(entity, actor, tool, &test))
            .transpose()?;

        // An explore command that acts closes a finished fight's `combat_over`, as `move` does.
        self.close_finished_fight();
        if let Some(scenario) = &scenario {
            self.scene.attempted.insert(scenario.id.clone());
        }
        let (key, total, success) = self.roll_check(entity, &test, dc, dc_source, tool.as_ref());
        self.pending.push(Pending {
            round: None,
            visibility: Visibility::Dm,
            kind: EventKind::CheckResolved {
                check_id: scenario.as_ref().map(|c| c.id.clone()),
                actor: Handle(actor.to_owned()),
                roll_id: RollId(key.clone()),
                success,
            },
        });
        if let Some(scenario) = scenario {
            let consequences = if success {
                &scenario.on_success
            } else {
                &scenario.on_failure
            };
            self.apply(entity, consequences);
        }
        // Anything the engine logged on its own (a concentration save after damage).
        self.drain();
        Ok(CheckOutcome {
            key,
            total,
            success,
        })
    }

    /// The tool `actor` wants to make `test` with: a tool, for an ability check, that it carries.
    fn check_tool(
        &mut self,
        entity: Entity,
        actor: &str,
        tool: &str,
        test: &CheckTest,
    ) -> Result<ItemId, ApiError> {
        let id = goods::core_item_id(tool)?;
        if systems::tools::tool(&id).is_none() {
            return Err(error(
                ErrorCode::BadRequest,
                format!("{tool} is not a tool a check is made with; leave `tool` out."),
            ));
        }
        if matches!(test, CheckTest::Save { .. }) {
            return Err(error(
                ErrorCode::BadRequest,
                "This check is a saving throw, and no tool helps with one; leave `tool` out.",
            ));
        }
        goods::ensure_inventory(&mut self.engine, entity);
        if systems::inventory::item_count(&self.engine.world, entity, &id) == 0 {
            return Err(rejected(
                RejectReason::NotCarried,
                format!("{actor} does not carry {tool}."),
            ));
        }
        Ok(id)
    }

    /// Rolls `test` against `dc` for `entity`, with `tool` if there is one (`check_tool` has
    /// passed it), and logs the roll. Returns the roll's local key, its total and whether it
    /// succeeded.
    fn roll_check(
        &mut self,
        entity: Entity,
        test: &CheckTest,
        dc: u8,
        dc_source: DcSource,
        tool: Option<&ItemId>,
    ) -> (String, i32, bool) {
        let dc_value = ModifierMap::from(ModifierSource::Base, dc as i32).evaluate();
        let (dc, label) = match test {
            CheckTest::Skill { skill } => (
                D20CheckDC::Skill {
                    skill: sheet::core_skill(*skill),
                    dc: dc_value,
                },
                match tool.and_then(systems::tools::tool) {
                    Some(tool) => format!(
                        "a {:?} ({}) check with {}",
                        tool.ability,
                        sheet::skill_word(*skill),
                        tool.item.name
                    ),
                    None => format!(
                        "a {:?} ({}) check",
                        sheet::core_skill(*skill).ability(),
                        sheet::skill_word(*skill)
                    ),
                },
            ),
            CheckTest::Save { ability } => (
                D20CheckDC::SavingThrow {
                    saving_throw: SavingThrowKind::Ability(sheet::core_ability(*ability)),
                    dc: dc_value,
                },
                format!("a {} saving throw", sheet::ability_word(*ability)),
            ),
        };
        // The check goes through the engine's event handling, so whatever waits on it acts: the
        // Advantage of a Help is spent by the check it was for.
        self.drain();
        let event = match tool {
            Some(tool) => systems::tools::check(&mut self.engine, entity, tool, &dc, None)
                .expect("check_tool passed the tool"),
            None => systems::d20::check(&mut self.engine, entity, &dc),
        };
        let EngineKind::D20CheckPerformed { result, .. } = &event.kind else {
            unreachable!("a check makes a D20CheckPerformed event");
        };
        let mut result = result.clone();
        self.engine.process_event(event);
        self.decline_explore_reactions();
        // The roll is logged below with its DC's source, so the engine's own record of it is
        // left out; anything else the check set off is logged as usual.
        let mut writer = LogWriter {
            engine: &self.engine,
            handles: &self.scene.handles,
            round: None,
            hp: &mut self.hp,
            keys: &mut self.keys,
            initiative: Vec::new(),
            concentration: Default::default(),
            area_targets: &self.area_caught,
            rule_dc: false,
        };
        let mut entries = Vec::new();
        for event in self.engine.event_log.events.iter().skip(self.global_seen) {
            match &event.kind {
                EngineKind::D20CheckResolved {
                    result: resolved, ..
                } => result = resolved.clone(),
                _ => entries.extend(writer.entries(event)),
            }
        }
        self.global_seen = self.engine.event_log.events.len();
        self.pending.extend(entries);
        let success = result.is_success(&dc);
        let roller = self.handle_of(entity);
        let mut writer = self.writer();
        let (entry, key) = writer.explore_check(&roller, label, &result, &dc, dc_source);
        self.pending.push(entry);
        (key, result.total(), success)
    }

    /// Applies consequences to `entity`, in order.
    fn apply(&mut self, entity: Entity, consequences: &[Consequence]) {
        for consequence in consequences {
            match consequence {
                Consequence::Flag { flag } => {
                    if self.flags.insert(flag.clone()) {
                        self.pending.push(Pending {
                            round: None,
                            visibility: Visibility::Dm,
                            kind: EventKind::FlagSet { flag: flag.clone() },
                        });
                    }
                }
                Consequence::Hazard { hazard_id } => {
                    let hazard = self
                        .scene
                        .hazards
                        .iter()
                        .find(|h| h.id == *hazard_id)
                        .cloned()
                        .expect("scene::read checks hazard ids");
                    self.pending.push(Pending {
                        round: None,
                        visibility: Visibility::Dm,
                        kind: EventKind::HazardTriggered {
                            hazard_id: hazard.id.clone(),
                            actor: Handle(self.handle_of(entity)),
                        },
                    });
                    let (_, _, saved) = self.roll_check(
                        entity,
                        &CheckTest::Save {
                            ability: hazard.save.ability,
                        },
                        hazard.save.dc,
                        DcSource::Scenario,
                        None,
                    );
                    // scene::read refuses a hazard that sets off another hazard, so this ends.
                    let next = if saved {
                        &hazard.on_success
                    } else {
                        &hazard.on_failure
                    };
                    self.apply(entity, next);
                }
                Consequence::Damage { dice, damage_type } => {
                    let (count, size, bonus) =
                        scene::parse_dice(dice).expect("scene::read checks damage dice");
                    let mut damage = ModifierMap::default();
                    let source = ModifierSource::Custom("Hazard".into());
                    damage.add_modifier(
                        source.clone(),
                        format!("{count}d{size}")
                            .parse::<DiceSet>()
                            .expect("scene::read allows only dice the engine rolls"),
                    );
                    damage.add_modifier(source, bonus as i32);
                    let mut roll =
                        DamageRoll::new(damage, names::core_damage_type(*damage_type)).roll(false);
                    let (taken, new_life_state) =
                        systems::health::damage(&mut self.engine, entity, &mut roll, None, None);
                    let roller = self.handle_of(entity);
                    let mut writer = self.writer();
                    let entries = writer.plain_damage(
                        &roller,
                        entity,
                        &roll,
                        taken.as_ref(),
                        new_life_state.as_ref(),
                    );
                    self.pending.extend(entries);
                }
                // The session writes it into the world, which the game does not hold
                // ([`Game::check_deeds`]).
                Consequence::Remember { .. } => {}
            }
        }
    }

    /// The Help action out of combat: `actor` assists `ally`'s next check with a skill, or tries
    /// to stabilize a creature at 0 Hit Points. The engine runs its own Help action, so the
    /// range, the proficiency and the Medicine check are its rules.
    pub fn help(&mut self, actor: &str, help: &HelpSpec) -> Result<(), ApiError> {
        if self.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "In combat, Help is one of the options legal_actions lists.",
            ));
        }
        let entity = self.entity(actor)?;
        if !systems::health::is_alive(&self.engine.world, entity)
            || life_state_name(&self.engine, entity) != "normal"
        {
            return Err(rejected(
                RejectReason::ConditionPrevents,
                format!("{actor} is down and cannot help."),
            ));
        }
        let (action, variant, other) = match help {
            HelpSpec::AssistCheck { ally, skill } => {
                let word = serde_json::to_value(skill).expect("a skill serializes");
                let word = word.as_str().expect("a skill serializes as a string");
                (
                    "nat20_core::action.help.assist_ability_check",
                    Some(format!("nat20_core::variant.help.{word}")),
                    ally,
                )
            }
            HelpSpec::Stabilize { target } => ("nat20_core::action.help.stabilize", None, target),
        };
        let other_entity = self.entity(&other.0)?;
        if other_entity == entity {
            return Err(rejected(
                RejectReason::InvalidTarget,
                format!("{actor} cannot help itself."),
            ));
        }
        let action: ActionId = action.parse().expect("core has the Help actions");
        let variant: Option<ActionVariantId> =
            variant.map(|v| v.parse().expect("every skill has a Help variant"));
        let goal = (other_entity, other.0.as_str());
        // Everything is checked before the helper's turn moves on, so a refused help changes
        // nothing. The check runs as if the new turn had begun: the action a fight or an earlier
        // help spent is back for it, and taken away again after.
        self.as_if_next_turn(entity, |game| {
            game.check_help(entity, actor, &action, variant.as_ref(), goal)
        })?;
        self.next_explore_turn(entity);
        let builder = self.help_builder(entity, actor, &action, variant.as_ref(), goal)?;
        let engine = &mut self.engine;
        let activity = builder.build(engine).map_err(|e| refusal(&e))?;
        engine.submit_activity(activity).map_err(|e| refusal(&e))?;
        // An explore command that acts closes a finished fight's `combat_over`, as `move` does.
        self.close_finished_fight();
        self.settle();
        self.decline_explore_reactions();
        self.drain();
        Ok(())
    }

    /// A Short Rest for `participants` in explore mode: each spends the Hit Point Dice
    /// `hit_dice` gives it (largest die first), then the engine finishes the rest and recharges
    /// short-rest resources. Everything is checked before anything changes. Returns the Hit
    /// Points each participant regained, in `participants` order.
    #[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
    pub fn short_rest(
        &mut self,
        participants: &[Handle],
        hit_dice: &[HitDiceSpend],
    ) -> Result<Vec<HitPointsRegained>, ApiError> {
        if self.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "Nobody can take a short rest during combat: rolling Initiative interrupts a rest.",
            ));
        }
        if participants.is_empty() {
            return Err(error(
                ErrorCode::BadRequest,
                "A short rest needs at least one participant.",
            ));
        }
        let mut entities = Vec::new();
        for handle in participants {
            let entity = self.entity(&handle.0)?;
            if entities.contains(&entity) {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!("{} is listed twice in participants.", handle.0),
                ));
            }
            entities.push(entity);
        }
        for (handle, entity) in participants.iter().zip(&entities) {
            // SRD 5.2.1 Short Rest: you need at least 1 Hit Point to start one.
            if !systems::health::is_alive(&self.engine.world, *entity)
                || life_state_name(&self.engine, *entity) != "normal"
            {
                return Err(rejected(
                    RejectReason::ConditionPrevents,
                    format!(
                        "{} is at 0 Hit Points and cannot take a short rest.",
                        handle.0
                    ),
                ));
            }
        }
        let mut spends: HashMap<Entity, u32> = HashMap::new();
        for spend in hit_dice {
            let Some(entity) = participants
                .iter()
                .position(|h| *h == spend.handle)
                .map(|i| entities[i])
            else {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!(
                        "{} spends Hit Point Dice but is not among the participants.",
                        spend.handle.0
                    ),
                ));
            };
            if spends.insert(entity, spend.count).is_some() {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!("{} is listed twice in hit_dice.", spend.handle.0),
                ));
            }
            // The message names only the count asked for: dice left are on the owner's sheet.
            if spend.count > hit_dice_left(&self.engine, entity) {
                return Err(rejected(
                    RejectReason::InsufficientResource,
                    format!(
                        "{} does not have {} Hit Point Dice left to spend.",
                        spend.handle.0, spend.count
                    ),
                ));
            }
        }

        // Whatever happened before the rest is already in the log.
        self.drain();
        // An explore command that acts closes a finished fight's `combat_over`.
        self.close_finished_fight();
        systems::time::start_rest(&mut self.engine, entities.clone(), &RestKind::Short)
            .expect("explore mode: nobody is in combat");
        let mut healed = Vec::new();
        for (handle, entity) in participants.iter().zip(&entities) {
            let mut regained_total = 0;
            for _ in 0..spends.get(entity).copied().unwrap_or(0) {
                let die = self
                    .engine
                    .world
                    .get::<&HitPointDice>(*entity)
                    .ok()
                    .and_then(|dice| {
                        dice.pools()
                            .filter(|(_, remaining, _)| *remaining > 0)
                            .map(|(die, _, _)| die)
                            .max()
                    })
                    .expect("checked above: enough dice left");
                let before = hit_points(&self.engine, *entity).0;
                let result = systems::health::spend_hit_point_die(&mut self.engine, *entity, die)
                    .expect("checked above: resting, out of combat, a die left");
                let regained = hit_points(&self.engine, *entity).0.saturating_sub(before);
                regained_total += regained;
                let mut writer = self.writer();
                let entries = writer.hit_point_die(*entity, die as u8, &result, regained);
                self.pending.extend(entries);
            }
            healed.push(HitPointsRegained {
                handle: handle.clone(),
                amount: regained_total,
            });
        }
        systems::time::finish_rest(&mut self.engine, entities.clone())
            .expect("every participant started this short rest");
        self.drain();
        self.grant_wishes(&entities);
        Ok(healed)
    }

    /// A log writer for entries made outside the engine's own event log.
    fn writer(&mut self) -> LogWriter<'_> {
        LogWriter {
            engine: &self.engine,
            handles: &self.scene.handles,
            round: None,
            hp: &mut self.hp,
            keys: &mut self.keys,
            initiative: Vec::new(),
            concentration: Default::default(),
            area_targets: &[],
            rule_dc: false,
        }
    }

    /// Moves `actor` and returns the feet it moved, who it provoked, whether its walk reaches
    /// where it was sent, and whether its route got there and stopped short because a creature
    /// stands there (`taken`). Every walk ends on the last free spot along its route, so one
    /// to a point or an anchor where a creature stands stops short of it (ENG-21). In explore
    /// mode the creature walks its route at no movement cost and provokes nobody, since nobody
    /// is fighting. In combat the session has checked the prompt: the route must fit in the
    /// movement left, or with `partial` it is walked as far as the movement goes (API-35); an
    /// opportunity attack holds the creature where it was provoked until the reaction is
    /// resolved.
    #[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
    pub fn move_to(
        &mut self,
        actor: &str,
        to: &MoveTarget,
        partial: bool,
    ) -> Result<(f32, Vec<Handle>, bool, bool), ApiError> {
        let entity = self.entity(actor)?;
        let combat = self.mode() == Mode::Combat;
        // Explore mode has no movement to run out of, so every walk there goes the whole way.
        let partial = partial && combat;
        if combat {
            self.require_action_prompt(entity)?;
        } else if !systems::health::is_alive(&self.engine.world, entity)
            || life_state_name(&self.engine, entity) != "normal"
        {
            return Err(rejected(
                RejectReason::ConditionPrevents,
                format!("{actor} is down and cannot move."),
            ));
        }
        let (goal, anchor, goal_in_reach) = self.goal(entity, to, combat, partial)?;
        let from = systems::geometry::get_foot_position(&self.engine.world, entity)
            .expect("scene creatures have a position");
        let route = systems::movement::path(&self.engine, entity, &goal, partial, combat).map_err(
            |e| match e {
                MovementError::NoPathFound => rejected(
                    RejectReason::NoPath,
                    format!("There is no route for {actor} to get there."),
                ),
                MovementError::InsufficientSpeed => rejected(
                    RejectReason::InsufficientResource,
                    format!(
                        "{actor} has {} ft of movement left this turn, not enough to get there.",
                        round_ft(
                            systems::movement::speed(&self.engine, entity)
                                .remaining_movement()
                                .get::<uom::si::length::meter>()
                        )
                    ),
                ),
                // Frightened (core #135): the route comes closer to the source of its fear.
                MovementError::ConditionPrevents => too_frightened(actor),
                other => refusal(&other),
            },
        )?;
        let full_end = *route.full_path.points.last().unwrap_or(&from);
        // A walk ends on the last free spot along the route it takes: a creature can't end its
        // move in another's space (SRD 5.2.1, Moving Around Other Creatures). That cuts short a
        // partial walk where the movement runs out, and any walk to a point or an anchor where a
        // creature stands (ENG-21). With none along the way, nothing moves and the move is
        // refused.
        // `taken` only for a route that gets to its goal: a partial walk the movement cut short
        // first is the movement's case, whoever stands at the goal.
        let reaches = route.reaches_goal();
        let taken = reaches && !systems::movement::is_free_spot(&self.engine, entity, &full_end);
        let (end, walked_m) = if reaches && !taken {
            (
                full_end,
                route.full_path.length.get::<uom::si::length::meter>(),
            )
        } else {
            self.last_free_spot(entity, &route.taken_path)
                .unwrap_or((from, 0.0))
        };
        // A creature goal can itself fall short of the creature: core cuts a partial path to a
        // creature back to a free spot, and that spot is the goal then (`goal`).
        let reached = !taken && (end - full_end).norm() < 0.05 && goal_in_reach;
        if (end - from).norm() < 0.05 && !reached {
            return Err(if taken {
                rejected(
                    RejectReason::NoPath,
                    format!(
                        "Someone already stands there, and {actor} has no free spot on the way to stop at."
                    ),
                )
            } else {
                rejected(
                    RejectReason::InsufficientResource,
                    format!("{actor} has no movement left this turn to get any closer."),
                )
            });
        }
        let anchor = anchor.filter(|_| reached);
        // Frightened holds out of a fight too: the walk the creature takes, up to where it stops,
        // may not come closer to the source of its fear. In a fight the engine checks that walk
        // itself when it is submitted.
        if !combat {
            let walked = route.full_path.trim_to_length(uom::si::f32::Length::new::<
                uom::si::length::meter,
            >(walked_m));
            if systems::frightened::refuses_path(&self.engine, entity, &walked) {
                return Err(too_frightened(actor));
            }
        }

        let round = self.round();
        let before = remaining_movement_m(&self.engine, entity);
        let moved_m = if combat {
            self.engine
                .submit_activity(Activity::Move { entity, goal: end })
                .map_err(|e| refusal(&e))?;
            self.provokers = Some((entity, Vec::new()));
            self.settle();
            self.note_provoker();
            before - remaining_movement_m(&self.engine, entity)
        } else {
            // Nobody is fighting, so the creature is simply placed where its walk ends.
            systems::geometry::teleport_to(&mut self.engine.world, entity, &end);
            // An explore command that acts closes a finished fight's `combat_over`.
            self.close_finished_fight();
            walked_m
        };
        let landed = systems::geometry::get_foot_position(&self.engine.world, entity)
            .expect("scene creatures have a position");
        // A creature that provoked is still walking: once the reaction is settled it walks on
        // to its goal (ENG-22), and that walk is logged as `moved` when it stops (API-32).
        let walking_on = self
            .engine
            .world
            .get::<&ActivityState>(entity)
            .is_ok_and(|s| !s.is_idle());
        if walking_on {
            self.walks.push(Walk {
                entity,
                from: landed,
                after_reaction: true,
                anchor: anchor.clone().map(|anchor| (anchor, end)),
            });
        }
        let arrived = (landed - end).norm() < 0.05;
        self.pending.push(Pending::public(
            round,
            EventKind::Moved {
                actor: Handle(actor.to_owned()),
                from: from_core_point(from),
                to: from_core_point(landed),
                anchor: anchor.filter(|_| arrived),
            },
        ));
        self.drain();
        if combat {
            self.advance();
            self.note_provoker();
        }
        // Every window the walk opened in this command, the ones a scripted creature settled
        // inside it included (protocol §4.1).
        let provoked = self
            .provokers
            .take()
            .map(|(_, reactors)| reactors)
            .unwrap_or_default()
            .into_iter()
            .map(|reactor| Handle(self.handle_of(reactor)))
            .collect();
        // A scripted reaction settled inside this command lets the creature walk on before the
        // response (ENG-22), and that walk counts too. Movement left only grows again at the
        // creature's next turn, which `max` keeps out.
        let moved_m = if combat {
            moved_m.max(before - remaining_movement_m(&self.engine, entity))
        } else {
            moved_m
        };
        Ok((round_ft(moved_m), provoked, reached, taken))
    }

    /// While a `move` runs, records the creature a pending opportunity attack window on the
    /// mover belongs to, once.
    fn note_provoker(&mut self) {
        let Some((mover, _)) = self.provokers else {
            return;
        };
        if let Awaiting::Reaction {
            reactor,
            trigger: Some(trigger),
            moving: true,
            ..
        } = self.awaiting()
            && trigger == mover
            && let Some((_, reactors)) = &mut self.provokers
            && !reactors.contains(&reactor)
        {
            reactors.push(reactor);
        }
    }

    /// Where a move ends, in core coordinates, and the anchor it names.
    fn goal(
        &mut self,
        entity: Entity,
        to: &MoveTarget,
        combat: bool,
        partial: bool,
    ) -> Result<(Point3<f32>, Option<String>, bool), ApiError> {
        match to {
            MoveTarget::Point { point } => Ok((to_core_point(*point), None, true)),
            MoveTarget::Anchor { anchor } => {
                let found = self.scene.anchors.iter().find(|a| a.id == *anchor);
                let Some(found) = found else {
                    let mut e = error(
                        ErrorCode::UnknownAnchor,
                        format!("Scene {} has no anchor {anchor}.", self.scene.id),
                    );
                    let known_ids: Vec<String> =
                        self.scene.anchors.iter().map(|a| a.id.clone()).collect();
                    if !known_ids.is_empty() {
                        e.hint = Some(ErrorHint {
                            legal_option_ids: Vec::new(),
                            awaiting: None,
                            known_ids,
                        });
                    }
                    return Err(e);
                };
                Ok((to_core_point(found.position_ft), Some(anchor.clone()), true))
            }
            MoveTarget::Creature { handle } => {
                let target = self.entity(&handle.0)?;
                if target == entity {
                    return Err(error(
                        ErrorCode::BadRequest,
                        "A creature cannot move next to itself.",
                    ));
                }
                let target = TargetInstance::Entity {
                    entity: EntityIdentifier::from_world(&self.engine.world, target),
                    point_on_entity: None,
                };
                let reach = uom::si::f32::Length::new::<uom::si::length::foot>(5.0);
                let near = systems::movement::path_in_range_of_target(
                    &self.engine,
                    entity,
                    &target,
                    reach,
                    partial,
                    LineOfSight::ignore(),
                    combat,
                )
                .map_err(|e| match e {
                    MovementError::InsufficientSpeed => rejected(
                        RejectReason::InsufficientResource,
                        "Not enough movement left this turn to get next to that creature.",
                    ),
                    MovementError::ConditionPrevents => rejected(
                        RejectReason::ConditionPrevents,
                        "Too frightened to move closer to the source of its fear.",
                    ),
                    _ => rejected(
                        RejectReason::NoPath,
                        format!("There is no route to {}.", handle.0),
                    ),
                })?;
                let here = systems::geometry::get_foot_position(&self.engine.world, entity)
                    .expect("scene creatures have a position");
                let end = near
                    .path_result
                    .full_path
                    .points
                    .last()
                    .copied()
                    .unwrap_or(here);
                // Within reach the way core measures it: from the mover's shape standing there.
                let target_point = target
                    .position(&self.engine.world)
                    .expect("a scene creature has a position");
                let in_reach = systems::geometry::get_shape_at_point(
                    &self.engine.world,
                    &self.engine.geometry,
                    entity,
                    &end,
                )
                .is_some_and(|shape| {
                    shape
                        .shape
                        .distance_to_point(&shape.transform, &target_point, true)
                        <= reach.get::<uom::si::length::meter>() + 0.01
                });
                Ok((end, None, in_reach))
            }
        }
    }

    /// The furthest point along `path` where `entity` could end its move, and how far along the
    /// path it is in metres, searched by distance rather than by the path's corners: a straight
    /// walk has only its two ends, and the far one may be another creature's space.
    fn last_free_spot(&self, entity: Entity, path: &WorldPath) -> Option<(Point3<f32>, f32)> {
        const STEP_M: f32 = 0.25;
        let start = *path.points.first()?;
        let mut distance = path.length.get::<uom::si::length::meter>();
        while distance > 0.0 {
            let point = path.point_at_distance(uom::si::f32::Length::new::<
                uom::si::length::meter,
            >(distance))?;
            if systems::movement::is_free_spot(&self.engine, entity, &point) {
                return Some((point, distance));
            }
            distance -= STEP_M;
        }
        Some((start, 0.0))
    }

    /// Starts the scene encounter `encounter_id`: rolls initiative for its participants, the
    /// surprised side with Disadvantage, and runs scripted turns until a client decides.
    /// Participants not in the scene are left out.
    pub fn start_combat(&mut self, encounter_id: &str) -> Result<(), ApiError> {
        self.start_combat_surprised(encounter_id, None)
    }

    /// `start_combat`, with `surprised` rolling Initiative with Disadvantage whatever the
    /// scene's own surprise says (a card's surprised fight, ENG-47).
    fn start_combat_surprised(
        &mut self,
        encounter_id: &str,
        surprised: Option<Side>,
    ) -> Result<(), ApiError> {
        if self.running_encounter().is_some() {
            return Err(error(ErrorCode::WrongMode, "Combat is already running."));
        }
        let Some(found) = self.scene.encounters.iter().find(|e| e.id == encounter_id) else {
            let mut e = error(
                ErrorCode::UnknownEncounter,
                format!("Scene {} has no encounter {encounter_id}.", self.scene.id),
            );
            let known_ids: Vec<String> =
                self.scene.encounters.iter().map(|e| e.id.clone()).collect();
            if !known_ids.is_empty() {
                e.hint = Some(ErrorHint {
                    legal_option_ids: Vec::new(),
                    awaiting: None,
                    known_ids,
                });
            }
            return Err(e);
        };
        let mut entities: Vec<Entity> = found
            .participants
            .iter()
            .filter_map(|h| self.entity(&h.0).ok())
            .collect();
        // Flag spawns whose flag is set arrive as the fight starts and join it.
        let arriving: Vec<Spawn> = self
            .scene
            .spawns
            .iter()
            .filter(|s| {
                !self.scene.placed.contains(&s.id)
                    && matches!(&s.when, SpawnWhen::Flag { flag } if self.flags.contains(flag))
            })
            .cloned()
            .collect();
        let arriving_sides: Vec<Side> = arriving
            .iter()
            .flat_map(|s| s.creatures.iter().map(|c| c.side))
            .collect();
        // The surprised side rolls initiative with Disadvantage once the scene's flag is set
        // (decision D4, SRD 5.2.1 Surprise).
        let surprised_side: Option<Side> = surprised.or_else(|| {
            found
                .surprise
                .as_ref()
                .filter(|surprise| self.flags.contains(&surprise.when_flag))
                .map(|surprise| surprise.surprised)
        });
        // An ally never counts as a conscious party creature (rule A5).
        let standing = |side: Side| {
            arriving_sides.contains(&side)
                || entities.iter().any(|e| {
                    self.side_of(*e) == Some(side)
                        && !self.scene.allies.contains(e)
                        && life_state_name(&self.engine, *e) == "normal"
                })
        };
        if !standing(Side::Party) || !standing(Side::Hostile) {
            return Err(error(
                ErrorCode::BadRequest,
                format!(
                    "{encounter_id} needs at least one conscious party creature and one conscious hostile creature."
                ),
            ));
        }
        // Whatever happened before this fight is already in the log.
        self.drain();
        entities.extend(self.place(&arriving)?);
        let surprised: HashSet<Entity> = entities
            .iter()
            .copied()
            .filter(|e| surprised_side.is_some() && self.side_of(*e) == surprised_side)
            .collect();
        let encounter = systems::combat::start_surprised_encounter(
            &mut self.engine,
            entities.into_iter().collect(),
            surprised,
        );
        self.encounter = Some(encounter);
        self.scene_encounter = Some(encounter_id.to_owned());
        self.scene.fought.insert(encounter_id.to_owned());
        self.blow_round = 0;
        self.winner = None;
        self.scripted_turn = None;
        self.scripted_block = None;
        self.drain();
        self.log_initiative();
        self.advance();
        Ok(())
    }

    /// `start_fight`: a fight among creatures present that no authored encounter fits (API-34).
    /// It runs as a scene encounter `fight_<n>` under the terms the DM named (API-65), added to
    /// the scene's encounters so the DM's view and `end_combat` treat it like any other.
    pub fn start_fight(
        &mut self,
        participants: &[Handle],
        terms: FightTerms,
    ) -> Result<(), ApiError> {
        if matches!(terms.surprised, Some(Side::Neutral)) {
            return Err(error(
                ErrorCode::BadRequest,
                "Only the party or the hostile side can be surprised.",
            ));
        }
        if !terms.on_end.is_empty() && !terms.end_reasons.is_empty() {
            return Err(error(
                ErrorCode::BadRequest,
                "A fight that writes deeds (on_end) takes no end_reasons: a flight is a party win and would write the won deed.",
            ));
        }
        self.start_fight_with(participants, terms)
    }

    /// `start_fight` with the `surprised` side rolling Initiative with Disadvantage (SRD 5.2.1,
    /// Surprise) and no other terms: a card's fight whose monsters are caught unready (ENG-47).
    pub fn start_fight_surprised(
        &mut self,
        participants: &[Handle],
        surprised: Option<Side>,
    ) -> Result<(), ApiError> {
        self.start_fight_with(
            participants,
            FightTerms {
                surprised,
                ..FightTerms::default()
            },
        )
    }

    fn start_fight_with(
        &mut self,
        participants: &[Handle],
        terms: FightTerms,
    ) -> Result<(), ApiError> {
        if self.running_encounter().is_some() {
            return Err(error(ErrorCode::WrongMode, "Combat is already running."));
        }
        // A fight an authored encounter writes deeds for, and not yet fought here, is started by
        // that encounter, so its end is remembered (API-57).
        if let Some(encounter) = self.scene.encounters.iter().find(|e| {
            !e.on_end.is_empty()
                && !self.scene.fought.contains(&e.id)
                && participants.iter().any(|h| {
                    e.participants.contains(h)
                        && self
                            .scene
                            .creatures
                            .iter()
                            .any(|c| c.handle == h.0 && c.side != Side::Party)
                })
        }) {
            return Err(error(
                ErrorCode::BadRequest,
                format!(
                    "The scene's encounter {} is this fight; start it with start_combat{{encounter_id: {}}}.",
                    encounter.id, encounter.id
                ),
            ));
        }
        for (i, handle) in participants.iter().enumerate() {
            if participants[..i].contains(handle) {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!("{} is listed twice.", handle.0),
                ));
            }
            let entity = self.entity(&handle.0)?;
            if !systems::health::is_alive(&self.engine.world, entity)
                || life_state_name(&self.engine, entity) != "normal"
            {
                return Err(rejected(
                    RejectReason::ConditionPrevents,
                    format!("{} is down and cannot join a fight.", handle.0),
                ));
            }
        }
        // A neutral in the fight is the one attacked, or the one attacking (API-60): it turns
        // hostile, so it counts as hostile here.
        // An ally is on no side here (rule A5): the party side needs a Blade.
        let sides: Vec<Option<Side>> = participants
            .iter()
            .map(|h| {
                self.entity(&h.0)
                    .ok()
                    .filter(|e| !self.scene.allies.contains(e))
                    .and_then(|e| self.side_of(e))
            })
            .map(|side| match side {
                Some(Side::Neutral) => Some(Side::Hostile),
                other => other,
            })
            .collect();
        if !sides.contains(&Some(Side::Party)) || !sides.contains(&Some(Side::Hostile)) {
            return Err(error(
                ErrorCode::BadRequest,
                "A fight needs at least one party creature and one hostile creature.",
            ));
        }
        let n = (1..)
            .find(|n| {
                let id = format!("fight_{n}");
                !self.scene.encounters.iter().any(|e| e.id == id)
            })
            .expect("some number is free");
        let id = format!("fight_{n}");
        let encounter = Encounter {
            id: id.clone(),
            participants: participants.to_vec(),
            surprise: None,
            surrender: terms.surrender,
            end_reasons: terms.end_reasons,
            on_end: terms.on_end,
        };
        // The terms pass the checks a scene file's encounter does, before anything changes.
        if let Some(problem) = scene::encounter_terms_problem(&encounter, true) {
            return Err(error(ErrorCode::BadRequest, problem));
        }
        self.turn_hostile(participants);
        self.scene.encounters.push(encounter);
        // Known as the DM's own before it starts: the engine plays turns at once, and a fight
        // that ends in them reads its `on_end` as an own fight does.
        self.scene.own_fights.insert(id.clone());
        let started = self.start_combat_surprised(&id, terms.surprised);
        if started.is_err() {
            self.scene.encounters.pop();
            self.scene.own_fights.remove(&id);
        }
        started
    }

    /// Turns the neutral creatures among `handles` hostile (API-60): their side, their attitudes
    /// toward every other creature of the scene, and a public `turned_hostile`. They stay hostile.
    fn turn_hostile(&mut self, handles: &[Handle]) {
        let turned: Vec<Handle> = handles
            .iter()
            .filter(|h| self.entity(&h.0).ok().and_then(|e| self.side_of(e)) == Some(Side::Neutral))
            .cloned()
            .collect();
        if turned.is_empty() {
            return;
        }
        for creature in &mut self.scene.creatures {
            if turned.iter().any(|h| h.0 == creature.handle) {
                creature.side = Side::Hostile;
                // A creature that surrendered and fights again is no longer a captive to loot.
                self.yielded.remove(&creature.entity);
            }
        }
        let all = self.scene.creatures.clone();
        for c in all
            .iter()
            .filter(|c| turned.iter().any(|h| h.0 == c.handle))
        {
            for other in all.iter().filter(|o| o.entity != c.entity) {
                self.align_attitudes(c, other);
            }
        }
        let round = self.round();
        self.pending.push(Pending::public(
            round,
            EventKind::TurnedHostile { handles: turned },
        ));
    }

    /// Places the creatures of the scene spawn `spawn_id`, declared `when: dm`. During a fight
    /// they join it.
    pub fn spawn(&mut self, spawn_id: &str) -> Result<Vec<Handle>, ApiError> {
        let Some(found) = self.scene.spawns.iter().find(|s| s.id == spawn_id).cloned() else {
            let mut e = error(
                ErrorCode::UnknownSpawn,
                format!("Scene {} has no spawn {spawn_id}.", self.scene.id),
            );
            let known_ids: Vec<String> = self.scene.spawns.iter().map(|s| s.id.clone()).collect();
            if !known_ids.is_empty() {
                e.hint = Some(ErrorHint {
                    legal_option_ids: Vec::new(),
                    awaiting: None,
                    known_ids,
                });
            }
            return Err(e);
        };
        match &found.when {
            SpawnWhen::Dm => {}
            SpawnWhen::Flag { flag } => {
                return Err(rejected(
                    RejectReason::Automatic,
                    format!("{spawn_id} arrives by itself when a fight starts with {flag} set."),
                ));
            }
            SpawnWhen::Round { round, .. } => {
                return Err(rejected(
                    RejectReason::Automatic,
                    format!("{spawn_id} arrives by itself in round {round}."),
                ));
            }
        }
        if self.scene.placed.contains(spawn_id) {
            return Err(rejected(
                RejectReason::AlreadySpawned,
                format!("{spawn_id} is already placed in this scene."),
            ));
        }
        // A fight that ended by itself is closed before anything new is placed.
        self.drain();
        self.close_finished_fight();
        let placed = self.place(std::slice::from_ref(&found))?;
        Ok(placed.iter().map(|e| Handle(self.handle_of(*e))).collect())
    }

    /// Places every creature of `spawns` at its placement, logs `spawned` for each spawn and
    /// returns the new creatures. During a fight they join it, each rolling initiative. On any
    /// failure nothing is placed.
    fn place(&mut self, spawns: &[Spawn]) -> Result<Vec<Entity>, ApiError> {
        let defs: Vec<nat20_api_contract::SceneCreature> = spawns
            .iter()
            .flat_map(|s| s.creatures.iter().cloned())
            .collect();
        let entities = self.place_defs(&defs, false)?;
        for spawn in spawns {
            self.scene.placed.insert(spawn.id.clone());
            self.pending.push(Pending {
                round: self.round(),
                visibility: Visibility::Dm,
                kind: EventKind::Spawned {
                    spawn_id: spawn.id.clone(),
                    handles: spawn.creatures.iter().map(|c| c.handle.clone()).collect(),
                },
            });
        }
        self.join_running_fight(&entities);
        Ok(entities)
    }

    /// Spawns `defs` and puts each at its placement; with `find_room`, on the nearest free
    /// spot within 10 feet of it (`no_room` when there is none). Logs nothing and joins no
    /// fight. On any failure nothing is placed.
    fn place_defs(
        &mut self,
        defs: &[nat20_api_contract::SceneCreature],
        find_room: bool,
    ) -> Result<Vec<Entity>, ApiError> {
        let mut new: Vec<SceneCreature> = Vec::new();
        let mut failed = None;
        for def in defs {
            match spawn_creature(&mut self.engine, def, &self.scene.pregens, &self.roster) {
                Ok(entity) => new.push(SceneCreature {
                    handle: def.handle.0.clone(),
                    entity,
                    side: def.side,
                    control: def.control,
                    pregen: def.pregen.clone(),
                    monster: def.monster.clone(),
                }),
                Err(e) => {
                    failed = Some(e);
                    break;
                }
            }
        }
        if failed.is_none() {
            let all: Vec<SceneCreature> =
                self.scene.creatures.iter().chain(&new).cloned().collect();
            if find_room {
                // A creature the DM places takes the side it is placed on: a townsfolk Guard
                // placed hostile is hostile to the party (MON-11), whatever its faction says.
                for c in &new {
                    for other in &all {
                        if other.entity != c.entity {
                            self.align_attitudes(c, other);
                        }
                    }
                }
            }
            failed = check_sides(&self.engine, &all).err();
        }
        if failed.is_none() {
            for (def, c) in defs.iter().zip(&new) {
                let at = match &def.at {
                    Placement::Point { point } => *point,
                    Placement::Anchor { anchor } => {
                        self.scene
                            .anchors
                            .iter()
                            .find(|a| a.id == *anchor)
                            .expect("anchors are checked before placing")
                            .position_ft
                    }
                };
                if !find_room {
                    systems::geometry::teleport_to_ground(
                        &mut self.engine.world,
                        &self.engine.geometry,
                        c.entity,
                        &to_core_point(at),
                    );
                } else if !self.put_on_free_spot(c.entity, at) {
                    failed = Some(rejected(
                        RejectReason::NoRoom,
                        format!(
                            "There is no free spot within 10 feet of where {} was to stand.",
                            c.handle
                        ),
                    ));
                    break;
                }
            }
        }
        if let Some(e) = failed {
            // The creatures already here forget the attitudes towards the ones that leave.
            for other in &self.scene.creatures {
                if let Ok(mut overrides) =
                    self.engine.world.get::<&mut AttitudeOverride>(other.entity)
                {
                    for c in &new {
                        overrides.entities.remove(&c.entity);
                    }
                }
            }
            for c in &new {
                let _ = self.engine.despawn(c.entity);
            }
            self.global_seen = self.engine.event_log.events.len();
            return Err(e);
        }
        for c in &new {
            self.hp.insert(c.entity, hit_points(&self.engine, c.entity));
            self.scene.handles.insert(c.entity, c.handle.clone());
        }
        // Spawning writes nothing the log shows; skip it.
        self.global_seen = self.engine.event_log.events.len();
        let entities: Vec<Entity> = new.iter().map(|c| c.entity).collect();
        self.scene.creatures.extend(new);
        Ok(entities)
    }

    /// New creatures join the running fight, if there is one, each rolling initiative.
    fn join_running_fight(&mut self, entities: &[Entity]) {
        if let Some(encounter) = self.running_encounter() {
            for entity in entities {
                systems::combat::join_encounter(&mut self.engine, &encounter, *entity);
            }
            self.log_joined_initiative(entities);
        }
    }

    /// Puts `entity` on the ground at `at`, or on the nearest free spot on the 5-foot grid
    /// around it, up to 10 feet away, in a fixed order. False when every spot is taken.
    fn put_on_free_spot(&mut self, entity: Entity, at: PointFt) -> bool {
        let mut offsets: Vec<(f32, f32)> = vec![(0.0, 0.0)];
        for ring in [1i32, 2] {
            for dx in -ring..=ring {
                for dy in -ring..=ring {
                    if dx.abs().max(dy.abs()) == ring {
                        offsets.push((dx as f32 * 5.0, dy as f32 * 5.0));
                    }
                }
            }
        }
        for (dx, dy) in offsets {
            let spot = PointFt {
                x_ft: at.x_ft + dx,
                y_ft: at.y_ft + dy,
                z_ft: at.z_ft,
            };
            systems::geometry::teleport_to_ground(
                &mut self.engine.world,
                &self.engine.geometry,
                entity,
                &to_core_point(spot),
            );
            let Some(feet) = systems::geometry::get_foot_position(&self.engine.world, entity)
            else {
                continue;
            };
            if systems::movement::is_free_spot(&self.engine, entity, &feet) {
                return true;
            }
        }
        false
    }

    /// `place_creature`: places one monster the scene file doesn't list (API-33).
    pub fn place_creature(
        &mut self,
        handle: &Handle,
        monster: &str,
        side: Side,
        at: &Placement,
        name: Option<&str>,
        carries: Option<&nat20_api_contract::Carries>,
    ) -> Result<(), ApiError> {
        if !scene::is_creature_handle(&handle.0) || self.handle_taken(&handle.0) {
            return Err(error(
                ErrorCode::BadRequest,
                format!(
                    "{} can't be a new creature's handle: it must be a plain name no creature, spawn or item on the ground of this scene uses, and not dm or world.",
                    handle.0
                ),
            ));
        }
        if let Some(name) = name
            && (name.trim().is_empty()
                || name.chars().count() > 40
                || name
                    .chars()
                    .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')))
        {
            return Err(error(
                ErrorCode::BadRequest,
                "A display name is one line of at most 40 characters.",
            ));
        }
        if let Placement::Anchor { anchor } = at
            && !self.scene.anchors.iter().any(|a| a.id == *anchor)
        {
            let mut e = error(
                ErrorCode::UnknownAnchor,
                format!("Scene {} has no anchor {anchor}.", self.scene.id),
            );
            e.hint = Some(ErrorHint {
                legal_option_ids: Vec::new(),
                awaiting: None,
                known_ids: self.scene.anchors.iter().map(|a| a.id.clone()).collect(),
            });
            return Err(e);
        }
        if monster::check(monster).is_err() {
            return Err(error(
                ErrorCode::UnknownStatBlock,
                format!("There is no stat block {monster}."),
            ));
        }
        let def = nat20_api_contract::SceneCreature {
            handle: handle.clone(),
            pregen: None,
            monster: Some(monster.to_owned()),
            side,
            control: Control::Scripted,
            at: at.clone(),
            carries: carries.cloned(),
            npc: None,
        };
        // A fight that ended by itself is closed before anything new is placed.
        self.drain();
        self.close_finished_fight();
        // A creature the scene file doesn't list is the caller's request, not a bad scene.
        let placed = self
            .place_defs(std::slice::from_ref(&def), true)
            .map_err(|mut e| {
                if e.code == ErrorCode::BadScene {
                    e.code = ErrorCode::BadRequest;
                }
                e
            })?;
        if let Some(name) = name {
            let _ = self
                .engine
                .world
                .insert_one(placed[0], Name::new(name.trim()));
        }
        self.pending.push(Pending {
            round: self.round(),
            visibility: Visibility::Dm,
            kind: EventKind::CreaturePlaced {
                handle: handle.clone(),
                monster: monster.to_owned(),
            },
        });
        self.join_running_fight(&placed);
        Ok(())
    }

    /// Places an ally for a card's wagon fight (ENG-48, rules A1 and A3): on the party side at
    /// `anchor`, playing `hold`.
    pub fn place_ally(
        &mut self,
        handle: &Handle,
        monster: &str,
        anchor: &str,
        name: Option<&str>,
    ) -> Result<(), ApiError> {
        self.place_creature(
            handle,
            monster,
            Side::Party,
            &Placement::Anchor {
                anchor: anchor.to_owned(),
            },
            name,
            None,
        )?;
        self.make_ally(&handle.0)
    }

    /// A creature already in the scene joins a wagon fight as an ally (rule A10): one creature,
    /// on the party side from now on, playing `hold`.
    pub fn make_ally(&mut self, handle: &str) -> Result<(), ApiError> {
        let entity = self.entity(handle)?;
        // One left down by an earlier fight here sits this one out, as a downed Blade would.
        if life_state_name(&self.engine, entity) != "normal" {
            return Err(error(
                ErrorCode::BadRequest,
                format!("{handle} is down, so they sit this fight out."),
            ));
        }
        let Some(index) = self.scene.creatures.iter().position(|c| c.entity == entity) else {
            return Err(error(
                ErrorCode::BadRequest,
                format!("{handle} is not here."),
            ));
        };
        if self.scene.creatures[index].side != Side::Party {
            self.scene.creatures[index].side = Side::Party;
            let ally = self.scene.creatures[index].clone();
            let others: Vec<SceneCreature> = self
                .scene
                .creatures
                .iter()
                .filter(|c| c.entity != entity)
                .cloned()
                .collect();
            for other in &others {
                self.align_attitudes(&ally, other);
            }
        }
        self.scene.allies.insert(entity);
        Ok(())
    }

    /// The scene's anchor `id`, or its first when it has none by that id (rule A3); none for a
    /// scene with no anchor.
    pub fn anchor_or_first(&self, id: Option<&str>) -> Option<String> {
        id.and_then(|id| self.scene.anchors.iter().find(|a| a.id == id))
            .or_else(|| self.scene.anchors.first())
            .map(|a| a.id.clone())
    }

    /// Places the round spawns due since the last look, unless their `unless` holds then.
    fn round_spawns(&mut self) {
        let Some(round) = self.running_encounter().and(self.round()) else {
            return;
        };
        if round <= self.spawn_round {
            return;
        }
        let from = self.spawn_round;
        self.spawn_round = round;
        let due: Vec<Spawn> = self
            .scene
            .spawns
            .iter()
            .filter(|s| !self.scene.placed.contains(&s.id))
            .filter(|s| match &s.when {
                SpawnWhen::Round { round: r, unless } => {
                    *r > from && *r <= round && !unless.is_some_and(|u| self.spawn_cancelled(u))
                }
                _ => false,
            })
            .cloned()
            .collect();
        if due.is_empty() {
            return;
        }
        if let Err(e) = self.place(&due) {
            crate::log::log_line!("round spawn not placed: {}", e.message);
        }
    }

    /// Whether `unless` holds now.
    fn spawn_cancelled(&self, unless: SpawnUnless) -> bool {
        match unless {
            SpawnUnless::AnyPartyBloodied => self
                .scene
                .creatures
                .iter()
                .filter(|c| c.side == Side::Party)
                .any(|c| {
                    let (hp, hp_max, _) = hit_points(&self.engine, c.entity);
                    life_state_name(&self.engine, c.entity) != "normal" || 2 * hp <= hp_max
                }),
        }
    }

    /// The scene's spawns as the DM sees them.
    pub fn spawns(&self) -> Vec<SpawnView> {
        self.scene
            .spawns
            .iter()
            .map(|s| SpawnView {
                id: s.id.clone(),
                when: s.when.clone(),
                placed: self.scene.placed.contains(&s.id),
            })
            .collect()
    }

    /// Ends the running fight early, for a reason its scene encounter allows. The caller has
    /// checked that a fight is running.
    #[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
    pub fn end_combat(&mut self, reason: EndCombatReason) -> Result<(), ApiError> {
        let (Some(core_id), Some(found)) = (
            self.running_encounter(),
            self.scene_encounter
                .as_ref()
                .and_then(|id| self.scene.encounters.iter().find(|e| e.id == *id)),
        ) else {
            return Err(error(
                ErrorCode::WrongMode,
                "There is no combat in this scene to end.",
            ));
        };
        let id = found.id.clone();
        let mut fleeing: Vec<Entity> = Vec::new();
        let (surrendering, winner, reason) = match reason {
            EndCombatReason::Fled => {
                if !found.end_reasons.contains(&EndCombatReason::Fled) {
                    return Err(rejected(
                        RejectReason::ConditionNotMet,
                        format!("{id} does not list fled among the ways it can end."),
                    ));
                }
                // Every participant not on the party's side runs, except those at 0 Hit Points,
                // who stay where they fell. Scene order keeps the event deterministic.
                let participants: Vec<Entity> = self
                    .engine
                    .encounter(&core_id)
                    .map(|running| {
                        running
                            .initiative_order()
                            .iter()
                            .map(|(entity, _)| *entity)
                            .collect()
                    })
                    .unwrap_or_default();
                fleeing = self
                    .scene
                    .creatures
                    .iter()
                    .filter(|c| participants.contains(&c.entity) && c.side != Side::Party)
                    .filter(|c| life_state_name(&self.engine, c.entity) == "normal")
                    .map(|c| c.entity)
                    .collect();
                (Vec::new(), Some(Side::Party), CombatOverReason::Fled)
            }
            EndCombatReason::Scenario => {
                if !found.end_reasons.contains(&EndCombatReason::Scenario) {
                    return Err(rejected(
                        RejectReason::ConditionNotMet,
                        format!("{id} does not list scenario among the ways it can end."),
                    ));
                }
                (Vec::new(), None, CombatOverReason::Scenario)
            }
            EndCombatReason::Truce => {
                if !self.truce_holds() {
                    return Err(rejected(
                        RejectReason::ConditionNotMet,
                        format!(
                            "No whole round of {id} has passed without a blow struck, so it is no truce yet."
                        ),
                    ));
                }
                (Vec::new(), None, CombatOverReason::Truce)
            }
            EndCombatReason::Surrender => {
                let Some(condition) = found.surrender.as_ref().filter(|c| self.surrender_holds(c))
                else {
                    return Err(error(
                        ErrorCode::SurrenderNotAvailable,
                        if found.surrender.is_some() {
                            format!("The surrender condition of {id} does not hold right now.")
                        } else {
                            format!("{id} declares no surrender condition.")
                        },
                    ));
                };
                // The side they surrender to is the other one.
                let winner = match condition
                    .creatures
                    .iter()
                    .find_map(|h| self.entity(&h.0).ok())
                    .and_then(|e| self.side_of(e))
                {
                    Some(Side::Hostile) => Some(Side::Party),
                    Some(Side::Party) => Some(Side::Hostile),
                    _ => None,
                };
                (
                    self.surrendering(condition),
                    winner,
                    CombatOverReason::Surrender,
                )
            }
        };

        let round = self.round();
        self.drain();
        // XP is counted before the surrendered change sides and the fled leave.
        let participants: Vec<Entity> = self
            .engine
            .encounter(&core_id)
            .map(|running| {
                running
                    .initiative_order()
                    .iter()
                    .map(|(entity, _)| *entity)
                    .collect()
            })
            .unwrap_or_default();
        let xp = self.award_xp(&participants, winner);
        if reason == CombatOverReason::Surrender {
            // The creatures that gave up and the winners stop being enemies, in core too, so
            // they can share a later scene (an interrogation) without a fight. Core takes the
            // more hostile of the two directions, so both change: the surrendered creatures
            // toward the winners' factions, and each winner toward the surrendered creatures
            // only, so the rest of their faction stays as it was.
            let winner_entities: Vec<Entity> = self
                .scene
                .creatures
                .iter()
                .filter(|c| Some(c.side) == winner)
                .map(|c| c.entity)
                .collect();
            let winner_factions: HashSet<FactionId> = winner_entities
                .iter()
                .filter_map(|e| self.engine.world.get::<&FactionSet>(*e).ok())
                .flat_map(|factions| factions.iter().cloned().collect::<Vec<_>>())
                .collect();
            for entity in &surrendering {
                self.attitude_overrides(*entity, |overrides| {
                    for faction in &winner_factions {
                        overrides
                            .factions
                            .insert(faction.clone(), Attitude::Neutral);
                    }
                });
            }
            for entity in &winner_entities {
                self.attitude_overrides(*entity, |overrides| {
                    for surrendered in &surrendering {
                        overrides.entities.insert(*surrendered, Attitude::Neutral);
                    }
                });
            }
            self.yielded.extend(surrendering.iter().copied());
            for creature in &mut self.scene.creatures {
                if surrendering.contains(&creature.entity) {
                    creature.side = Side::Neutral;
                }
            }
            let handles = surrendering
                .iter()
                .map(|e| Handle(self.handle_of(*e)))
                .collect();
            self.pending
                .push(Pending::public(round, EventKind::Surrendered { handles }));
        }
        if reason == CombatOverReason::Truce {
            self.make_peace(&participants);
        }
        if reason == CombatOverReason::Fled {
            let handles = fleeing.iter().map(|e| Handle(self.handle_of(*e))).collect();
            self.pending
                .push(Pending::public(round, EventKind::Fled { handles }));
        }
        systems::combat::end_encounter(&mut self.engine, &core_id);
        self.drain();
        // The creatures that ran have left the scene (Milestone 5 spec D11).
        for entity in &fleeing {
            let _ = self.engine.despawn(*entity);
            self.hp.remove(entity);
        }
        self.scene
            .creatures
            .retain(|c| !fleeing.contains(&c.entity));
        self.stand_up();
        self.fight_end = self.end_deeds(winner, &surrendering);
        self.pending.push(combat_over(round, winner, reason));
        self.pending.extend(xp);
        self.encounter = None;
        self.scene_encounter = None;
        self.scripted_turn = None;
        self.scripted_block = None;
        Ok(())
    }

    /// The scene's encounters as the DM sees them.
    pub fn encounters(&self) -> Vec<EncounterView> {
        let running = self
            .running_encounter()
            .and(self.scene_encounter.as_deref());
        self.scene
            .encounters
            .iter()
            .map(|e| {
                let holding = e
                    .surrender
                    .as_ref()
                    .filter(|c| running == Some(e.id.as_str()) && self.surrender_holds(c));
                EncounterView {
                    id: e.id.clone(),
                    truce_available: running == Some(e.id.as_str()) && self.truce_holds(),
                    running: running == Some(e.id.as_str()),
                    surrender_available: holding.is_some(),
                    surrendering: holding
                        .map(|c| {
                            self.surrendering(c)
                                .into_iter()
                                .map(|e| Handle(self.handle_of(e)))
                                .collect()
                        })
                        .unwrap_or_default(),
                }
            })
            .collect()
    }

    /// Whether a truce may end the running fight: a whole round has passed with no blow struck,
    /// the round before this one and this one so far (AGT-193).
    fn truce_holds(&self) -> bool {
        self.round()
            .is_some_and(|round| round >= self.blow_round + 2)
    }

    /// After a truce, every participant not on the party's side becomes `neutral`, and it and
    /// the party's creatures stop being enemies to each other, as after a surrender: each one's
    /// attitude toward the other side's creatures only, so their factions keep theirs.
    fn make_peace(&mut self, participants: &[Entity]) {
        let of_side = |party: bool| -> Vec<Entity> {
            self.scene
                .creatures
                .iter()
                .filter(|c| participants.contains(&c.entity))
                .filter(|c| (c.side == Side::Party) == party)
                .map(|c| c.entity)
                .collect()
        };
        let (party, others) = (of_side(true), of_side(false));
        for (one, toward) in [(&party, &others), (&others, &party)] {
            for entity in one {
                self.attitude_overrides(*entity, |overrides| {
                    for other in toward {
                        overrides.entities.insert(*other, Attitude::Neutral);
                    }
                });
            }
        }
        for creature in &mut self.scene.creatures {
            if others.contains(&creature.entity) {
                creature.side = Side::Neutral;
            }
        }
    }

    /// The creatures a surrender under `condition` would make neutral: its creatures in the scene
    /// that are still conscious, in the condition's order.
    fn surrendering(&self, condition: &SurrenderCondition) -> Vec<Entity> {
        condition
            .creatures
            .iter()
            .filter_map(|h| self.entity(&h.0).ok())
            .filter(|e| life_state_name(&self.engine, *e) == "normal")
            .collect()
    }

    /// Makes `a` and `b` hostile to each other when their sides oppose, and not hostile when they
    /// don't, by overriding both creatures' attitudes towards each other. Leaves a pair whose
    /// factions already agree with their sides as it is.
    fn align_attitudes(&mut self, a: &SceneCreature, b: &SceneCreature) {
        let attitude = if matches!(
            (a.side, b.side),
            (Side::Party, Side::Hostile) | (Side::Hostile, Side::Party)
        ) {
            Attitude::Hostile
        } else if a.side == b.side {
            Attitude::Friendly
        } else {
            Attitude::Neutral
        };
        if systems::factions::mutual_attitude(&self.engine.world, a.entity, b.entity) == attitude {
            return;
        }
        let (ea, eb) = (a.entity, b.entity);
        self.attitude_overrides(ea, |o| {
            o.entities.insert(eb, attitude);
        });
        self.attitude_overrides(eb, |o| {
            o.entities.insert(ea, attitude);
        });
    }

    /// Changes `entity`'s attitude overrides in core, adding the component the first time.
    fn attitude_overrides(&mut self, entity: Entity, change: impl FnOnce(&mut AttitudeOverride)) {
        if self.engine.world.get::<&AttitudeOverride>(entity).is_err() {
            let _ = self
                .engine
                .world
                .insert_one(entity, AttitudeOverride::new());
        }
        if let Ok(mut overrides) = self.engine.world.get::<&mut AttitudeOverride>(entity) {
            change(&mut overrides);
        }
    }

    /// Whether any trigger of a surrender condition holds, counted over its creatures that are
    /// in the scene. With none of them in the scene nobody can surrender, and a leader who is
    /// not in the scene is not down.
    fn surrender_holds(&self, condition: &SurrenderCondition) -> bool {
        let creatures: Vec<Entity> = condition
            .creatures
            .iter()
            .filter_map(|h| self.entity(&h.0).ok())
            .collect();
        if creatures.is_empty() {
            return false;
        }
        let down = |e: Entity| {
            !systems::health::is_alive(&self.engine.world, e)
                || life_state_name(&self.engine, e) != "normal"
        };
        condition.any_of.iter().any(|trigger| match trigger {
            SurrenderTrigger::HpFractionAtMost { fraction } => {
                let (hp, hp_max) = creatures.iter().fold((0, 0), |(hp, max), e| {
                    let (h, m, _) = hit_points(&self.engine, *e);
                    (hp + h, max + m)
                });
                hp_max > 0 && (hp as f32) <= fraction * hp_max as f32
            }
            SurrenderTrigger::StandingAtMost { count } => {
                creatures.iter().filter(|e| !down(**e)).count() as u32 <= *count
            }
            SurrenderTrigger::LeaderDown { handle } => self.entity(&handle.0).is_ok_and(down),
        })
    }

    /// The options at `actor`'s pending action prompt, and the ones it has but cannot take.
    pub fn legal_actions(
        &mut self,
        actor: &str,
    ) -> Result<(Vec<ActionOption>, Vec<UnavailableOption>), ApiError> {
        let entity = self.entity(actor)?;
        self.require_action_prompt(entity)?;
        Ok(self.listing(entity))
    }

    /// What `actor` has left of its turn: actions, Bonus Actions and Reactions by their resource
    /// uses, movement from its effective Speed (Dash included).
    pub fn turn_budget(&self, actor: &str) -> Result<TurnBudget, ApiError> {
        let entity = self.entity(actor)?;
        let engine = &self.engine;
        let mut budget = TurnBudget {
            action: 0,
            bonus_action: 0,
            reaction: 0,
            movement_ft: 0,
            speed_ft: 0,
        };
        if let Ok(map) = engine.world.get::<&ResourceMap>(entity) {
            for (id, kind) in map.iter() {
                let ResourceBudgetKind::Flat(uses) = kind else {
                    continue;
                };
                match id.id() {
                    "resource.action" => budget.action = uses.current_uses(),
                    "resource.bonus_action" => budget.bonus_action = uses.current_uses(),
                    "resource.reaction" => budget.reaction = uses.current_uses(),
                    _ => {}
                }
            }
        }
        let speed = systems::movement::speed(engine, entity);
        let feet =
            |length: uom::si::f32::Length| length.get::<uom::si::length::meter>() / METERS_PER_FOOT;
        // A hair of slack so 30 ft stored as 9.144 m is not floored to 29.
        budget.movement_ft = (feet(speed.remaining_movement()) + 1e-3).floor() as u32;
        budget.speed_ft = feet(speed.total_speed()).round() as u32;
        Ok(budget)
    }

    /// Out of combat: the options `actor` could take on a turn of its own, listed as if that turn
    /// began now (its action and Bonus Action back). Nothing changes.
    pub fn explore_legal_actions(
        &mut self,
        actor: &str,
    ) -> Result<(Vec<ActionOption>, Vec<UnavailableOption>), ApiError> {
        let entity = self.entity(actor)?;
        Ok(self.as_if_next_turn(entity, |game| game.listing(entity)))
    }

    /// Runs `f` as if `entity`'s next turn had begun: the action, Bonus Action and per-turn uses
    /// a fight or an earlier explore action spent are back for it, and taken away again after.
    fn as_if_next_turn<T>(&mut self, entity: Entity, f: impl FnOnce(&mut Self) -> T) -> T {
        let world = &mut self.engine.world;
        let resources = systems::helpers::get_component_clone::<ResourceMap>(world, entity);
        let cooldowns = systems::helpers::get_component_clone::<ActionCooldownMap>(world, entity);
        systems::resources::recharge(world, entity, &RechargeRule::Turn);
        let was = std::mem::replace(&mut self.next_turn, true);
        let out = f(self);
        self.next_turn = was;
        let world = &mut self.engine.world;
        *systems::helpers::get_component_mut::<ResourceMap>(world, entity) = resources;
        *systems::helpers::get_component_mut::<ActionCooldownMap>(world, entity) = cooldowns;
        out
    }

    /// The options `entity` can take now, and the ones it has but cannot take. The list is kept
    /// for a `submit` that follows.
    fn listing(&mut self, entity: Entity) -> (Vec<ActionOption>, Vec<UnavailableOption>) {
        let entries = self.options(entity);
        let options = entries.iter().map(|o| o.option.clone()).collect();
        self.listed = Some(Listed {
            entity,
            next_turn: self.next_turn,
            options: entries,
        });

        // Actions the creature has but cannot use right now, so a caller can explain why not.
        let engine = &mut self.engine;
        let available = match ActionBuilder::available(engine, entity).state() {
            Ok(ActionBuilderState::Action { actions }) => actions.clone(),
            _ => Default::default(),
        };
        let mut unavailable = Vec::new();
        for (action_id, contexts) in systems::actions::all_actions(engine, entity) {
            if available.contains_key(&action_id)
                || SITUATIONAL.contains(&action_id.to_string().as_str())
                || systems::actions::get_action(&action_id).is_none_or(|a| a.is_reaction())
            {
                continue;
            }
            let problem = contexts.iter().find_map(|(context, cost)| {
                systems::actions::action_usable(
                    engine,
                    entity,
                    &action_id,
                    None,
                    context,
                    cost,
                    &[
                        systems::actions::ActionUsabilityCheck::ActionKnown,
                        systems::actions::ActionUsabilityCheck::Variant,
                    ],
                )
                .err()
            });
            let (reason, message) = match problem {
                Some(problem) => reason_for(&format!("{problem:?}")),
                // Known and without variants, so what is missing is an action, bonus action
                // or use this turn.
                None => (
                    RejectReason::ActionAlreadyUsed,
                    "It cannot be used again this turn.".to_string(),
                ),
            };
            let (option_id, name) = match contexts.first() {
                Some((context, _)) => names::option_for(engine, entity, &action_id, context),
                None => names::option_id_and_name(&action_id, None),
            };
            unavailable.push(UnavailableOption {
                option_id: OptionId(option_id),
                name,
                reason,
                message,
            });
        }
        unavailable.sort_by(|a, b| a.option_id.0.cmp(&b.option_id.0));
        (options, unavailable)
    }

    /// Takes one option at `actor`'s pending action prompt.
    pub fn submit(
        &mut self,
        actor: &str,
        option_id: &str,
        targets: &[String],
        aim: Option<&Aim>,
        variant: Option<&str>,
    ) -> Result<(), ApiError> {
        let entity = self.entity(actor)?;
        self.require_action_prompt(entity)?;
        let (option, variant, target_entities, area) =
            self.pick_option(entity, actor, option_id, targets, aim, variant)?;
        if area.is_some() {
            self.area_caught.clone_from(&target_entities);
        }
        let submitted = self.submit_entity(
            entity,
            &option.action_id,
            variant.as_ref(),
            option.context,
            &target_entities,
            area,
        );
        if submitted.is_err() {
            self.area_caught.clear();
        }
        if submitted? {
            self.walk_then_act = Some(WalkThenAct::of(entity, actor, &option.option, targets));
        }
        self.settle();
        self.drain();
        self.area_caught.clear();
        self.advance();
        Ok(())
    }

    /// Out of combat: `actor` takes one option as a turn of its own. Its next turn begins first,
    /// as for Help: the action and Bonus Action come back, and whatever lasted until the start of
    /// its turn ends. Everything is checked before that, so a refused submit changes nothing.
    pub fn explore_submit(
        &mut self,
        actor: &str,
        option_id: &str,
        targets: &[String],
        aim: Option<&Aim>,
        variant: Option<&str>,
    ) -> Result<(), ApiError> {
        let entity = self.entity(actor)?;
        if !systems::health::is_alive(&self.engine.world, entity)
            || life_state_name(&self.engine, entity) != "normal"
        {
            return Err(rejected(
                RejectReason::ConditionPrevents,
                format!("{actor} is down and cannot act."),
            ));
        }
        let (option, variant, target_entities, area) = self.as_if_next_turn(entity, |game| {
            game.pick_option(entity, actor, option_id, targets, aim, variant)
        })?;
        // Acting on an enemy starts a fight, and a fight starts only with start_combat, so
        // Initiative and surprise come from the scene.
        let side = |e: Entity| {
            self.scene
                .creatures
                .iter()
                .find(|c| c.entity == e)
                .map(|c| c.side)
        };
        let enemies = |a: Option<Side>, b: Option<Side>| {
            matches!(
                (a, b),
                (Some(Side::Party), Some(Side::Hostile)) | (Some(Side::Hostile), Some(Side::Party))
            )
        };
        // Breaking a hostile's hold is no attack: a grapple can outlast the fight that made it
        // (one ended by the scene), and Escape must still reach its grappler (protocol §4.8).
        let escape = option.action_id.to_string() == ESCAPE;
        if let Some(&enemy) = target_entities
            .iter()
            .find(|&&t| !escape && enemies(side(entity), side(t)))
        {
            return Err(error(
                ErrorCode::WrongMode,
                format!(
                    "{option_id} on {} starts a fight; call start_combat first.",
                    self.handle_of(enemy)
                ),
            ));
        }
        self.next_explore_turn(entity);
        if area.is_some() {
            self.area_caught.clone_from(&target_entities);
        }
        let submitted = self.submit_entity(
            entity,
            &option.action_id,
            variant.as_ref(),
            option.context,
            &target_entities,
            area,
        );
        if submitted.is_err() {
            self.area_caught.clear();
        }
        if submitted? {
            self.walk_then_act = Some(WalkThenAct::of(entity, actor, &option.option, targets));
        }
        // An explore command that acts closes a finished fight's `combat_over`, as `move` does.
        self.close_finished_fight();
        self.settle();
        self.decline_explore_reactions();
        self.drain();
        self.area_caught.clear();
        Ok(())
    }

    /// The option `option_id` among `entity`'s options now, the variant asked for, and the
    /// targets' entities. For an area option, the creatures its aim catches and the aim itself.
    #[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
    fn pick_option(
        &mut self,
        entity: Entity,
        actor: &str,
        option_id: &str,
        targets: &[String],
        aim: Option<&Aim>,
        variant: Option<&str>,
    ) -> Result<Picked, ApiError> {
        // A target is a creature, or an item on the ground for an option that takes one (§4.19).
        let target_entities = targets
            .iter()
            .map(
                |t| match self.scene.ground.iter().find(|g| g.handle == *t) {
                    Some(g) => Ok(g.entity),
                    None => self.entity(t),
                },
            )
            .collect::<Result<Vec<_>, _>>()?;
        let option = self
            .options_now(entity)
            .into_iter()
            .find(|o| o.option.option_id.0 == option_id)
            .ok_or_else(|| {
                if let Some(name) = self.item_left_none(entity, option_id) {
                    return rejected(
                        RejectReason::NoItemLeft,
                        format!("{actor} has no {name} left; see legal_actions."),
                    );
                }
                error(
                    ErrorCode::UnknownOption,
                    format!(
                        "{option_id} is not one of {actor}'s options right now; see legal_actions."
                    ),
                )
            })?;

        let variant = match (variant, option.variants.is_empty()) {
            (None, true) => None,
            (Some(_), true) => {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!("{option_id} has no variants; send it without one."),
                ));
            }
            (None, false) => {
                return Err(rejected(
                    RejectReason::NeedsVariant,
                    format!("{option_id} needs one of its variants; see legal_actions."),
                ));
            }
            (Some(wanted), false) => Some(
                option
                    .variants
                    .iter()
                    .find(|v| names::variant_stem(v) == wanted)
                    .ok_or_else(|| {
                        // The valid ids, so a caller that sent a bare `heal` for
                        // `divine_spark/heal` can fix it on its retry. The server drops
                        // them for a viewer who may not list the actor's options.
                        let valid: Vec<String> =
                            option.variants.iter().map(names::variant_stem).collect();
                        error(
                            ErrorCode::UnknownOption,
                            format!(
                                "{wanted} is not one of {option_id}'s variants right now{VALID_VARIANTS}{}.",
                                valid.join(", ")
                            ),
                        )
                    })?
                    .clone(),
            ),
        };
        if option.option.targeting != Targeting::Area {
            if aim.is_some() {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!("{option_id} is not an area option; send targets, not an aim."),
                ));
            }
            // A target-less Escape goes to the one grappler, and is refused here, before any
            // turn starts, when two or more hold the actor (ENG-71, protocol §4.8).
            let target_entities = if option.action_id.to_string() == ESCAPE {
                self.escape_target(entity, target_entities)?
            } else {
                target_entities
            };
            return Ok((option, variant, target_entities, None));
        }
        if !targets.is_empty() {
            return Err(rejected(
                RejectReason::InvalidTarget,
                format!("{option_id} is aimed with aim, not targets."),
            ));
        }
        let Some(aim) = aim else {
            return Err(rejected(
                RejectReason::NeedsPoint,
                format!(
                    "{option_id} needs an aim: a creature, an anchor or a point; see area.aims in legal_actions."
                ),
            ));
        };
        let target = self.aim_target(aim)?;
        let catches = {
            let engine = &mut self.engine;
            let mut builder = ActionBuilder::available(engine, entity);
            builder.action(engine, &option.action_id);
            if let Some(variant) = &variant {
                builder.variant(&engine.world, variant);
            }
            if pick_context(&mut builder, &engine.world, option.context) {
                area_catches(engine, &mut builder, target.clone())
            } else {
                Some(Vec::new())
            }
        };
        let Some(catches) = catches else {
            return Err(rejected(
                RejectReason::OutOfRange,
                format!(
                    "That aim is beyond {option_id}'s range of {} feet; aim closer.",
                    option.option.range_ft.unwrap_or(0.0)
                ),
            ));
        };
        if catches.is_empty() {
            return Err(rejected(
                RejectReason::AreaEmpty,
                format!(
                    "That aim of {option_id} catches no creature, so nothing was spent; see area.aims in legal_actions."
                ),
            ));
        }
        Ok((option, variant, catches, Some(target)))
    }

    /// The creature an Escape breaks free of, checked before any turn starts (protocol §4.8).
    /// Named, it must be one creature whose grapple holds `entity` (`invalid_target`
    /// otherwise). Not named, it is the one grappler holding `entity`, none when nobody does,
    /// and a `needs_target` refusal when two or more do.
    fn escape_target(&self, entity: Entity, named: Vec<Entity>) -> Result<Vec<Entity>, ApiError> {
        let mut grapplers = systems::grapple::grapplers(&self.engine, entity);
        grapplers.sort_by_key(|e| e.to_bits());
        grapplers.dedup();
        if !named.is_empty() {
            if named.len() > 1 || !grapplers.contains(&named[0]) {
                return Err(rejected(
                    RejectReason::InvalidTarget,
                    "Escape breaks one hold at a time: name one creature that holds you (see \
                     the option's targets).",
                ));
            }
            return Ok(named);
        }
        if grapplers.len() > 1 {
            return Err(rejected(
                RejectReason::NeedsTarget,
                "Two or more creatures hold you; name the one whose grapple to break (see the \
                 option's targets).",
            ));
        }
        Ok(grapplers)
    }

    /// The engine target an aim names: a creature, or a point for an anchor or a point.
    fn aim_target(&self, aim: &Aim) -> Result<TargetInstance, ApiError> {
        Ok(match aim {
            Aim::Creature { handle } => TargetInstance::entity(EntityIdentifier::from_world(
                &self.engine.world,
                self.entity(&handle.0)?,
            )),
            Aim::Point { point } => TargetInstance::Point(to_core_point(*point)),
            Aim::Anchor { anchor } => {
                let Some(found) = self.scene.anchors.iter().find(|a| a.id == *anchor) else {
                    let mut e = error(
                        ErrorCode::UnknownAnchor,
                        format!("Scene {} has no anchor {anchor}.", self.scene.id),
                    );
                    e.hint = Some(ErrorHint {
                        legal_option_ids: Vec::new(),
                        awaiting: None,
                        known_ids: self.scene.anchors.iter().map(|a| a.id.clone()).collect(),
                    });
                    return Err(e);
                };
                TargetInstance::Point(to_core_point(found.position_ft))
            }
        })
    }

    /// The item's name when `option_id` is `use/<item>` for a known item `entity` no longer
    /// carries; `None` otherwise.
    fn item_left_none(&self, entity: Entity, option_id: &str) -> Option<String> {
        let word = option_id.strip_prefix("use/")?;
        let item = ItemId::new("nat20_core", format!("item.{word}"));
        ItemsRegistry::get(&item)?;
        (systems::inventory::item_count(&self.engine.world, entity, &item) == 0)
            .then(|| names::item_name(&item))
    }

    /// Answers `actor`'s pending reaction prompt; `None` declines.
    pub fn react(&mut self, actor: &str, choice: Option<u32>) -> Result<(), ApiError> {
        let entity = self.entity(actor)?;
        let index = match self.awaiting() {
            Awaiting::Reaction {
                reactor, options, ..
            } if reactor == entity => match choice.map(|c| options.get(c as usize)) {
                Some(None) => {
                    return Err(error(
                        ErrorCode::UnknownOption,
                        format!("{actor} has {} reaction options.", options.len()),
                    ));
                }
                Some(Some((index, _))) => Some(*index),
                None => None,
            },
            other => {
                return Err(error(
                    ErrorCode::NotYourTurn,
                    format!(
                        "The engine is not waiting on a reaction from {actor}: {}.",
                        self.describe(&other)
                    ),
                ));
            }
        };
        self.react_entity(entity, index)?;
        self.settle();
        self.drain();
        self.advance();
        Ok(())
    }

    /// Ends `actor`'s turn.
    pub fn end_turn(&mut self, actor: &str) -> Result<(), ApiError> {
        let entity = self.entity(actor)?;
        self.require_action_prompt(entity)?;
        if let Err(refused) = systems::combat::end_turn(&mut self.engine, entity) {
            let why = match refused {
                systems::combat::EndTurnError::NotCurrentEntity { .. } => "it is not their turn",
                systems::combat::EndTurnError::PendingPrompt { .. } => "a reaction is still open",
            };
            return Err(error(
                ErrorCode::NotYourTurn,
                format!("{} cannot end the turn now: {why}.", self.handle_of(entity)),
            ));
        }
        self.settle();
        self.drain();
        self.advance();
        Ok(())
    }

    /// What the engine waits on, with handles instead of entities.
    pub fn wait(&self) -> Wait {
        match self.awaiting() {
            Awaiting::Nothing => Wait::Idle,
            Awaiting::CombatOver { winner } => Wait::CombatOver { winner },
            Awaiting::Action { actor } => Wait::Action {
                actor: self.handle_of(actor),
            },
            Awaiting::Reaction {
                reactor,
                trigger,
                moving,
                options,
            } => {
                let actor = self.handle_of(reactor);
                Wait::Reaction {
                    cause: trigger.map(|by| {
                        let by = self.handle_of(by);
                        if moving {
                            TriggerCause::Moved(by)
                        } else {
                            TriggerCause::Acted(by)
                        }
                    }),
                    trigger: match trigger {
                        Some(by) => format!("{actor} may react to {}.", self.handle_of(by)),
                        None => format!("{actor} may react."),
                    },
                    actor,
                    options: options
                        .iter()
                        .enumerate()
                        .map(|(i, (_, o))| {
                            let (option_id, name) =
                                names::option_for(&self.engine, reactor, &o.action_id, &o.context);
                            ReactionOption {
                                choice: i as u32,
                                option_id: OptionId(option_id),
                                name,
                                cost: reaction_cost(&o.resource_cost),
                            }
                        })
                        .collect(),
                }
            }
        }
    }

    /// Every option `entity` can take now, with the engine action and context behind each id.
    #[expect(
        clippy::cognitive_complexity,
        clippy::too_many_lines,
        reason = "older than the limit, decision 0160"
    )]
    fn options(&mut self, entity: Entity) -> Vec<OptionEntry> {
        let scene_entities: Vec<(String, Entity, Side)> = self
            .scene
            .creatures
            .iter()
            .map(|c| (c.handle.clone(), c.entity, c.side))
            .collect();
        let ground: Vec<ground::GroundEntry> = self.scene.ground.clone();
        // What an area can be aimed at: each other living creature, then each anchor.
        let aims: Vec<(Aim, TargetInstance)> = scene_entities
            .iter()
            .filter(|(_, other, _)| {
                *other != entity && life_state_name(&self.engine, *other) != "dead"
            })
            .map(|(handle, other, _)| {
                (
                    Aim::Creature {
                        handle: Handle(handle.clone()),
                    },
                    TargetInstance::entity(EntityIdentifier::from_world(
                        &self.engine.world,
                        *other,
                    )),
                )
            })
            .chain(self.scene.anchors.iter().map(|a| {
                (
                    Aim::Anchor {
                        anchor: a.id.clone(),
                    },
                    TargetInstance::Point(to_core_point(a.position_ft)),
                )
            }))
            .collect();
        let engine = &mut self.engine;
        let actions = match ActionBuilder::available(engine, entity).state() {
            Ok(ActionBuilderState::Action { actions }) => actions.clone(),
            _ => return Vec::new(),
        };

        let mut out: Vec<OptionEntry> = Vec::new();
        for (action_id, contexts) in &actions {
            // An action with variants (Help with a check: which skill) is one option; its
            // variants are the ones the actor can use on at least one target.
            let mut builder = ActionBuilder::available(engine, entity);
            builder.action(engine, action_id);
            let variant_ids: Vec<Option<ActionVariantId>> = match builder.state() {
                Ok(ActionBuilderState::Variant { variants, .. }) => {
                    variants.iter().cloned().map(Some).collect()
                }
                _ => vec![None],
            };
            for (index, (context, cost)) in contexts.iter().enumerate() {
                let start = |engine: &mut EngineState, variant: Option<&ActionVariantId>| {
                    let mut builder = ActionBuilder::available(engine, entity);
                    builder.action(engine, action_id);
                    if let Some(variant) = variant {
                        builder.variant(&engine.world, variant);
                    }
                    pick_context(&mut builder, &engine.world, index).then_some(builder)
                };
                let mut usable: Vec<ActionVariantId> = Vec::new();
                let mut targets: Vec<TargetCandidate> = Vec::new();
                let mut items: Vec<nat20_api_contract::ItemCandidate> = Vec::new();
                let mut shape = None;
                let mut area = None;
                for variant in &variant_ids {
                    let Some(builder) = start(engine, variant.as_ref()) else {
                        continue;
                    };
                    let Ok(ActionBuilderState::Targets { action, .. }) = builder.state() else {
                        continue;
                    };
                    let targeting_context =
                        systems::actions::targeting_context_data(&engine.world, action);
                    let range_m: f32 = targeting_context
                        .range
                        .max()
                        .get::<uom::si::length::meter>();
                    let (targeting, max_targets) = match targeting_context.kind {
                        // Core fills in the actor and checks no allowed target until the
                        // action is validated: Extinguish (core #150) is only for a burning actor.
                        TargetingKind::SelfTarget if engine.validate_action(action).is_err() => {
                            continue;
                        }
                        TargetingKind::SelfTarget => (Targeting::OnSelf, 0),
                        TargetingKind::Single => (Targeting::Single, 1),
                        TargetingKind::Multiple { max_targets, .. } => {
                            (Targeting::Multiple, max_targets as u32)
                        }
                        TargetingKind::Area {
                            shape: area_shape,
                            fixed_on_actor,
                            ..
                        } => {
                            let Some((wire_shape, size_m)) = wire_area_shape(&area_shape) else {
                                continue;
                            };
                            if area.is_none() {
                                let mut previews = Vec::new();
                                for (aim, target) in &aims {
                                    let Some(mut probe) = start(engine, variant.as_ref()) else {
                                        continue;
                                    };
                                    let caught = area_catches(engine, &mut probe, target.clone())
                                        .unwrap_or_default();
                                    let catches: Vec<Handle> = scene_entities
                                        .iter()
                                        .filter(|(_, e, _)| caught.contains(e))
                                        .map(|(h, _, _)| Handle(h.clone()))
                                        .collect();
                                    if !catches.is_empty() {
                                        previews.push(AreaAim {
                                            aim: aim.clone(),
                                            catches,
                                        });
                                    }
                                }
                                area = Some(OptionArea {
                                    shape: wire_shape,
                                    size_ft: round_ft(size_m),
                                    from_self: fixed_on_actor,
                                    aims: previews,
                                });
                            }
                            (Targeting::Area, 0)
                        }
                    };
                    let mut found = Vec::new();
                    if !matches!(targeting, Targeting::OnSelf | Targeting::Area) {
                        for (handle, other, side) in &scene_entities {
                            // A creature at 0 Hit Points stays a target: Help can stabilize it.
                            // The actor itself is a target only for an item it can drink, or
                            // for an action that tends what holds or hurts it (a web, a wound).
                            if (*other == entity
                                && context.carried_item().is_none()
                                && !ON_SELF_TOO.contains(&action_id.to_string().as_str()))
                                || life_state_name(engine, *other) == "dead"
                            {
                                continue;
                            }
                            let Some(mut probe) = start(engine, variant.as_ref()) else {
                                continue;
                            };
                            probe.target_entity(engine, *other);
                            let in_range = match probe.state() {
                                Ok(ActionBuilderState::Targets {
                                    path_to_target: Some(TargetPathFindingResult::AlreadyInRange(_)),
                                    ..
                                }) => true,
                                Ok(ActionBuilderState::Targets {
                                    path_to_target: Some(TargetPathFindingResult::PathFound(path)),
                                    ..
                                }) if path.path_result.reaches_goal() => false,
                                _ => continue,
                            };
                            found.push(TargetCandidate {
                                handle: Handle(handle.clone()),
                                side: *side,
                                distance_ft: distance_m(engine, entity, *other)
                                    .map(round_ft)
                                    .unwrap_or(0.0),
                                in_range,
                            });
                        }
                        // An item on the ground is a target only for an option that may take
                        // one (`pick_up`, §4.19); core's allowed targets say which.
                        for g in &ground {
                            let Some(mut probe) = start(engine, variant.as_ref()) else {
                                continue;
                            };
                            probe.target_entity(engine, g.entity);
                            let in_range = match probe.state() {
                                Ok(ActionBuilderState::Targets {
                                    path_to_target: Some(TargetPathFindingResult::AlreadyInRange(_)),
                                    ..
                                }) => true,
                                Ok(ActionBuilderState::Targets {
                                    path_to_target: Some(TargetPathFindingResult::PathFound(path)),
                                    ..
                                }) if path.path_result.reaches_goal() => false,
                                _ => continue,
                            };
                            let distance_ft = ground::item_distance_ft(engine, entity, g.entity);
                            if !items.iter().any(|i| i.handle.0 == g.handle) {
                                items.push(nat20_api_contract::ItemCandidate {
                                    handle: Handle(g.handle.clone()),
                                    item: goods::short_item_id(&g.item),
                                    name: ground::item_display_name(&g.item),
                                    distance_ft,
                                    in_range,
                                });
                            }
                        }
                        if found.is_empty() && items.is_empty() {
                            continue;
                        }
                    }
                    if let Some(variant) = variant {
                        usable.push(variant.clone());
                    }
                    for candidate in found {
                        match targets.iter_mut().find(|t| t.handle == candidate.handle) {
                            Some(known) => known.in_range |= candidate.in_range,
                            None => targets.push(candidate),
                        }
                    }
                    shape.get_or_insert((targeting, max_targets, range_m));
                }
                let Some((targeting, max_targets, range_m)) = shape else {
                    continue;
                };
                usable.sort_by_key(names::variant_stem);
                let (mut option_id, name) = names::option_for(engine, entity, action_id, context);
                if out.iter().any(|o| o.option.option_id.0 == option_id) {
                    option_id = format!("{option_id}/{index}");
                }
                out.push(OptionEntry {
                    option: ActionOption {
                        option_id: OptionId(option_id),
                        action: action_id.to_string(),
                        name,
                        summary: names::option_summary(action_id, context),
                        cost: action_cost(cost),
                        targeting,
                        max_targets,
                        range_ft: match &area {
                            Some(area) => (!area.from_self).then(|| round_ft(range_m)),
                            None => (targeting != Targeting::OnSelf).then(|| round_ft(range_m)),
                        },
                        targets,
                        variants: usable
                            .iter()
                            .map(|v| OptionVariant {
                                variant: names::variant_stem(v),
                                name: names::variant_name(v),
                            })
                            .collect(),
                        spell: names::option_spell(context),
                        item: names::option_item(engine, entity, context),
                        area,
                        items: std::mem::take(&mut items),
                    },
                    action_id: action_id.clone(),
                    context: index,
                    variants: usable,
                });
            }
        }
        out.sort_by(|a, b| a.option.option_id.0.cmp(&b.option.option_id.0));
        out
    }

    // ---- engine driving -------------------------------------------------

    /// Submits one option to the engine. `Ok(true)` when the actor first walks toward its target,
    /// to take the option where the walk ends if it gets in reach. Any walk it starts is logged by
    /// `drain` (API-32).
    fn submit_entity(
        &mut self,
        entity: Entity,
        action_id: &ActionId,
        variant: Option<&ActionVariantId>,
        context: usize,
        targets: &[Entity],
        area: Option<TargetInstance>,
    ) -> Result<bool, ApiError> {
        let engine = &mut self.engine;
        let mut builder = ActionBuilder::available(engine, entity);
        builder.action(engine, action_id);
        if let Ok(ActionBuilderState::Variant { .. }) = builder.state() {
            let Some(variant) = variant else {
                return Err(rejected(
                    RejectReason::NeedsVariant,
                    "This option needs one of its variants.",
                ));
            };
            builder.variant(&engine.world, variant);
        }
        if !pick_context(&mut builder, &engine.world, context) {
            return Err(error(
                ErrorCode::UnknownOption,
                "That option is not offered at this prompt.",
            ));
        }
        if let Ok(ActionBuilderState::Targets { action, .. }) = builder.state() {
            let kind = systems::actions::targeting_context_data(&engine.world, action).kind;
            if matches!(kind, TargetingKind::SelfTarget) {
                // A self-targeted option takes no targets (`max_targets: 0`); never quietly
                // run it on the actor when the caller named someone else.
                if !targets.is_empty() {
                    return Err(rejected(
                        RejectReason::InvalidTarget,
                        "This option targets its user; send it without targets.",
                    ));
                }
                // The builder fills in the actor itself for most self-targeted
                // actions; only add it when it did not.
                if action.targets.is_empty() {
                    builder.target_entity(engine, entity);
                }
            } else if let Some(area) = area {
                builder.target(engine, area);
            } else {
                // Escape breaks one grappler's hold (core #160, ENG-71). Sent without a target,
                // it goes to the one grappler when only one holds the actor; held by two, the
                // caller picks whose hold to break from the option's targets.
                let held_by: Vec<Entity>;
                let targets = if targets.is_empty() && action_id.to_string() == ESCAPE {
                    let mut grapplers = systems::grapple::grapplers(engine, entity);
                    grapplers.sort_by_key(|e| e.to_bits());
                    grapplers.dedup();
                    held_by = grapplers;
                    match held_by.len() {
                        1 => held_by.as_slice(),
                        0 => &[],
                        _ => {
                            return Err(rejected(
                                RejectReason::NeedsTarget,
                                "Two or more creatures hold you; name the one whose grapple to \
                                 break (see the option's targets).",
                            ));
                        }
                    }
                } else {
                    targets
                };
                if targets.is_empty() {
                    return Err(rejected(
                        RejectReason::NeedsTarget,
                        "This option needs a target.",
                    ));
                }
                for target in targets {
                    builder.target_entity(engine, *target);
                }
            }
        }
        let activity = builder.build(engine).map_err(|e| refusal(&e))?;
        // Core walks without acting (`Move`) when the target is beyond the movement left: the
        // option is dropped where the walk ends, as for a walk an opportunity attack stops.
        let walks = matches!(
            activity,
            Activity::MoveAndAct { .. } | Activity::Move { .. }
        );
        let from = systems::geometry::get_foot_position(&engine.world, entity);
        engine.submit_activity(activity).map_err(|e| refusal(&e))?;
        if let Some(from) = from.filter(|_| walks) {
            self.walks.push(Walk {
                entity,
                from,
                after_reaction: false,
                anchor: None,
            });
        }
        Ok(walks)
    }

    fn react_entity(&mut self, entity: Entity, choice: Option<usize>) -> Result<(), ApiError> {
        let engine = &mut self.engine;
        let mut builder = ReactionBuilder::new(engine, entity);
        match choice {
            Some(index) => builder.option_index(index),
            None => builder.option_none(),
        };
        let activity = builder.build().map_err(|e| refusal(&e))?;
        engine.submit_activity(activity).map_err(|e| refusal(&e))
    }

    /// Whether `entity` can take one of the Help actions on `goal` now: the target within reach,
    /// and the variant's own requirement (proficiency in the skill) met.
    fn check_help(
        &mut self,
        entity: Entity,
        actor: &str,
        action: &ActionId,
        variant: Option<&ActionVariantId>,
        goal: (Entity, &str),
    ) -> Result<(), ApiError> {
        self.help_builder(entity, actor, action, variant, goal)?;
        let engine = &self.engine;
        let contexts = systems::actions::all_actions(engine, entity)
            .remove(action)
            .unwrap_or_default();
        let mut problem = None;
        for (context, cost) in &contexts {
            match systems::actions::action_usable(
                engine,
                entity,
                action,
                variant,
                context,
                cost,
                &[],
            ) {
                Ok(()) => return Ok(()),
                Err(e) => problem = problem.or(Some(e)),
            }
        }
        Err(match problem {
            Some(problem) => refusal(&problem),
            None => refusal(&"ActionNotKnown"),
        })
    }

    /// A builder for one of the Help actions aimed at `goal`, its target within reach.
    fn help_builder(
        &mut self,
        entity: Entity,
        actor: &str,
        action: &ActionId,
        variant: Option<&ActionVariantId>,
        (target, target_handle): (Entity, &str),
    ) -> Result<ActionBuilder, ApiError> {
        let engine = &mut self.engine;
        let mut builder = ActionBuilder::available(engine, entity);
        builder.action(engine, action);
        if let Some(variant) = variant {
            builder.variant(&engine.world, variant);
        }
        if !pick_context(&mut builder, &engine.world, 0) {
            return Err(match builder.state() {
                Err(problem) => refusal(problem),
                Ok(_) => refusal(&"InvalidTarget"),
            });
        }
        builder.target_entity(engine, target);
        match builder.state() {
            Ok(ActionBuilderState::Targets {
                path_to_target: Some(TargetPathFindingResult::AlreadyInRange(_)),
                ..
            }) => Ok(builder),
            Ok(ActionBuilderState::Targets {
                path_to_target: Some(_),
                ..
            }) => Err(rejected(
                RejectReason::OutOfRange,
                format!("{actor} must be within 5 feet of {target_handle}; move there first."),
            )),
            Ok(_) => Err(refusal(&"InvalidTarget")),
            Err(problem) => Err(refusal(problem)),
        }
    }

    /// Out of combat a creature's turns pass with the story: each action it takes in explore mode
    /// starts its next turn first, as the engine does for a creature outside an encounter. Its
    /// action is back, and whatever lasted until the start of its next turn ends. The turn
    /// boundaries themselves are not logged; nobody is taking turns.
    fn next_explore_turn(&mut self, entity: Entity) {
        self.drain();
        let mark = self.pending.len();
        // What the creature gave others (a Help's Advantage) lives on them and ends at its turn
        // too, so every creature's effects see the boundary.
        // Their clocks run for the boundaries only (see `pause_story_clocks`).
        let creatures: Vec<Entity> = self.scene.creatures.iter().map(|c| c.entity).collect();
        for &creature in &creatures {
            systems::time::set_time_mode(&mut self.engine.world, creature, TimeMode::RealTime);
        }
        for boundary in [TurnBoundary::End, TurnBoundary::Start] {
            for &creature in &creatures {
                systems::time::advance_time(
                    &mut self.engine,
                    creature,
                    TimeStep::TurnBoundary { entity, boundary },
                );
            }
        }
        self.pause_story_clocks();
        // The update sweeps effects that expired at the boundary.
        self.engine.update(0.0);
        self.drain();
        let mut index = 0;
        self.pending.retain(|entry| {
            index += 1;
            index <= mark
                || !matches!(
                    entry.kind,
                    EventKind::TurnStart { .. } | EventKind::TurnEnd { .. }
                )
        });
        // A spell that ran out at the boundary is logged before the turn's action, which may
        // cast the same spell again.
        self.log_unseen_changes();
    }

    /// Out of combat nobody is asked to react: a reaction window that opens in explore mode
    /// (Tactical Mind after a failed check) is declined, so the check or action resolves as
    /// rolled (TASKS CHK-6).
    fn decline_explore_reactions(&mut self) {
        for _ in 0..MAX_SCRIPTED_STEPS {
            let Some(prompt) = self.engine.next_prompt(EventScope::Global) else {
                return;
            };
            let ActionPromptKind::Reactions { options, .. } = &prompt.kind else {
                return;
            };
            let reactors: Vec<Entity> = options.keys().copied().collect();
            for reactor in reactors {
                if let Err(e) = self.react_entity(reactor, None) {
                    crate::log::log_line!(
                        "nat20-api-server: could not decline an explore reaction: {e:?}"
                    );
                    return;
                }
            }
            self.settle();
        }
    }

    /// Out of combat time passes with the story, not with the ticks that play out a move or an
    /// action: the clock of every creature outside a fight is paused, so what lasts until
    /// someone's next turn (a Help) lasts until that turn, however long the engine takes to
    /// settle. Core gives a creature outside an encounter a real-time clock; a fight's
    /// participants keep the turn-based clocks core gives them.
    /// Lets `minutes` of world time pass out of combat for every creature in the scene (a
    /// journey leg, API-41): effects and Concentration that run out end, and what ran out is
    /// logged. Nothing rolls.
    pub fn pass_minutes(&mut self, minutes: u32) {
        if minutes == 0 {
            return;
        }
        self.drain();
        let creatures: Vec<Entity> = self.scene.creatures.iter().map(|c| c.entity).collect();
        for &creature in &creatures {
            systems::time::set_time_mode(&mut self.engine.world, creature, TimeMode::RealTime);
            systems::time::advance_time(
                &mut self.engine,
                creature,
                TimeStep::RealTime {
                    delta_seconds: minutes as f32 * 60.0,
                },
            );
        }
        self.pause_story_clocks();
        // The update sweeps what expired.
        self.engine.update(0.0);
        self.drain();
        self.log_unseen_changes();
    }

    fn pause_story_clocks(&mut self) {
        for c in &self.scene.creatures {
            if self.engine.encounter_for_entity(c.entity).is_none() {
                systems::time::set_time_mode(&mut self.engine.world, c.entity, TimeMode::Paused);
            }
        }
    }

    /// Ticks the engine until no creature is moving or acting and no event is
    /// waiting on anything but a reaction decision.
    fn settle(&mut self) {
        self.pause_story_clocks();
        for tick in 0..MAX_TICKS {
            if tick >= 2 && self.quiescent() {
                return;
            }
            self.engine.update(TICK_SECONDS);
        }
        self.stalls += 1;
        crate::log::log_line!(
            "engine did not settle within {MAX_TICKS} ticks ({} times this session)",
            self.stalls
        );
    }

    fn quiescent(&self) -> bool {
        let engine = &self.engine;
        let all_idle = self.scene.creatures.iter().all(|c| {
            engine
                .world
                .get::<&ActivityState>(c.entity)
                .map(|s| s.is_idle())
                .unwrap_or(true)
        });
        let Some(encounter) = self.encounter else {
            // A reaction window out of combat (Tactical Mind after a failed check) holds the
            // action that opened it until someone declines it.
            let reaction = engine
                .next_prompt(EventScope::Global)
                .is_some_and(|p| matches!(p.kind, ActionPromptKind::Reactions { .. }));
            return all_idle || reaction;
        };
        let scope = engine.prompts.scope(&EventScope::Encounter(encounter));
        let waiting_on_reaction = engine
            .next_prompt(EventScope::Encounter(encounter))
            .is_some_and(|p| matches!(p.kind, ActionPromptKind::Reactions { .. }));
        let no_pending = scope.is_none_or(|s| s.pending_events().is_empty());
        // A reaction prompt holds everyone it doesn't wait on, even a creature still mid-move or
        // mid-attack: one that provoked an opportunity attack (ENG-22), or an attacker
        // whose roll waits on Shield. Ticking on would change nothing.
        waiting_on_reaction || (all_idle && no_pending)
    }

    /// Runs scripted creatures until the engine waits on a client, or combat
    /// is over.
    fn advance(&mut self) {
        for _ in 0..MAX_SCRIPTED_STEPS {
            self.settle();
            self.drain();
            // Catch conditions up at each step: a creature downed by one turn and back up by the
            // next would otherwise show no change by the end of the command.
            self.log_unseen_changes();
            if self.check_combat_over() {
                return;
            }
            self.round_spawns();
            match self.awaiting() {
                Awaiting::Action { actor } if self.control_of(actor) == Some(Control::Scripted) => {
                    self.scripted_action(actor);
                }
                Awaiting::Reaction {
                    reactor, trigger, ..
                } if self.control_of(reactor) == Some(Control::Scripted) => {
                    self.note_provoker();
                    // Scripted creatures take the first reaction offered (for a goblin, the
                    // opportunity attack) when an enemy set it off, and decline otherwise: the
                    // engine offers an opportunity attack on any creature leaving reach, ally
                    // or not.
                    let enemy = trigger.is_some_and(|t| {
                        systems::factions::mutual_attitude(&self.engine.world, reactor, t)
                            == Attitude::Hostile
                    });
                    let choice = enemy.then_some(0);
                    if self.react_entity(reactor, choice).is_err()
                        && let Err(e) = self.react_entity(reactor, None)
                    {
                        // Neither taking nor declining moved the engine on: retrying the
                        // same prompt would only spin, so leave it pending and say why.
                        crate::log::log_line!("scripted reaction is stuck: {}", e.message);
                        return;
                    }
                }
                _ => return,
            }
        }
        crate::log::log_line!("scripted creatures did not yield within {MAX_SCRIPTED_STEPS} steps");
    }

    /// The monster policy (MON-6, Milestone 5 spec D6). First its block's own condition and
    /// Recharge actions under rule T1 (`block_action`, MON-25). A Bloodied goblin in melee first takes
    /// Nimble Escape and steps away, so it shoots instead. Then it attacks, preferring a melee
    /// weapon already in reach, then any weapon already in range, then moving into melee. Melee
    /// goes for a Prone target first, and a creature with Pack Tactics for one an ally is
    /// beside; a ranged attack avoids Prone targets. Ties go to the nearer target, then by
    /// handle, so a seed replays the same fight. End the turn when no attack is possible.
    fn scripted_action(&mut self, actor: Entity) {
        if self.scene.allies.contains(&actor) {
            self.hold_action(actor);
            return;
        }
        let round = self
            .encounter
            .and_then(|id| self.engine.encounter(&id))
            .map(|enc| enc.round())
            .unwrap_or(0);
        let taken = match self.scripted_turn {
            Some((r, e, n)) if r == round && e == actor => n,
            _ => 0,
        };

        if taken < MAX_SCRIPTED_ACTIONS_PER_TURN && self.block_action(actor, round) {
            self.scripted_turn = Some((round, actor, taken + 1));
            return;
        }

        if taken < MAX_SCRIPTED_ACTIONS_PER_TURN && self.multiattack_part(actor) {
            self.scripted_turn = Some((round, actor, taken + 1));
            return;
        }

        if taken < MAX_SCRIPTED_ACTIONS_PER_TURN
            && let Some(hostile) = self.should_escape(actor)
        {
            let nimble: ActionId = NIMBLE_ESCAPE.parse().expect("a valid action id");
            if self
                .submit_entity(actor, &nimble, None, 0, &[], None)
                .is_ok()
            {
                self.settle();
                self.drain();
                self.log_unseen_changes();
                self.scripted_retreat(actor, hostile);
                self.scripted_turn = Some((round, actor, taken + 1));
                return;
            }
        }

        let choice = if taken < MAX_SCRIPTED_ACTIONS_PER_TURN {
            self.choose_attack(actor)
        } else {
            None
        };
        if let Some((action_id, context, target)) = choice
            && self
                .submit_entity(actor, &action_id, None, context, &[target], None)
                .is_ok()
        {
            self.scripted_turn = Some((round, actor, taken + 1));
            return;
        }
        // A scripted turn is the current creature's, run only once no prompt is open; core
        // panicked here before it returned the refusal, and a refusal would stall the fight
        systems::combat::end_turn(&mut self.engine, actor)
            .expect("a scripted turn ends on the current creature with no prompt open");
    }

    /// The ally policy `hold` (ENG-48, rule A4): an ally never moves. It attacks the nearest
    /// hostile creature already within its melee reach (ties by handle) that has not yielded,
    /// with its stat block's melee attack, and otherwise ends its turn.
    fn hold_action(&mut self, actor: Entity) {
        let round = self.round().map_or(0, |r| r as usize);
        let taken = match self.scripted_turn {
            Some((r, e, n)) if r == round && e == actor => n,
            _ => 0,
        };
        let targets: Vec<Entity> = self
            .hostiles_of(actor)
            .into_iter()
            .filter(|t| !self.yielded.contains(&t.entity))
            .map(|t| t.entity)
            .collect();
        let melee: Option<ActionId> = "nat20_core::action.melee_attack".parse().ok();
        let attack = melee
            .filter(|_| taken < MAX_SCRIPTED_ACTIONS_PER_TURN)
            .and_then(|melee| {
                let engine = &mut self.engine;
                let contexts = match ActionBuilder::available(engine, actor).state() {
                    Ok(ActionBuilderState::Action { actions }) => actions.get(&melee)?.len(),
                    _ => return None,
                };
                for target in &targets {
                    for context in 0..contexts {
                        let mut probe = ActionBuilder::available(engine, actor);
                        probe.action(engine, &melee);
                        if !pick_context(&mut probe, &engine.world, context) {
                            continue;
                        }
                        probe.target_entity(engine, *target);
                        if matches!(
                            probe.state(),
                            Ok(ActionBuilderState::Targets {
                                path_to_target: Some(TargetPathFindingResult::AlreadyInRange(_)),
                                ..
                            })
                        ) {
                            return Some((melee.clone(), context, *target));
                        }
                    }
                }
                None
            });
        if let Some((action_id, context, target)) = attack
            && self
                .submit_entity(actor, &action_id, None, context, &[target], None)
                .is_ok()
        {
            self.scripted_turn = Some((round, actor, taken + 1));
            return;
        }
        // A scripted turn is the current creature's, run only once no prompt is open; core
        // panicked here before it returned the refusal, and a refusal would stall the fight
        systems::combat::end_turn(&mut self.engine, actor)
            .expect("a scripted turn ends on the current creature with no prompt open");
    }

    /// Rule T1 (MON-25, `docs/design/srd-bestiary-design.md` §5): at most one action and one
    /// bonus action a turn, each the first its stat block lists (actions, then bonus actions)
    /// that lays a §5 condition (Grappled, Frightened, Charmed) or carries Recharge, then the
    /// first other Recharge action the engine offers, by id: one an equipped weapon supplies
    /// (the Ape's Rock, the Minotaur's Gore; Codex review, finding 35). Each must be one that the
    /// engine offers, and that has a fitting hostile in range. For a condition action a fitting
    /// hostile is one the engine accepts as a target, not already under the condition, not held
    /// by this monster and not immune to it by its block, read here from core's components and
    /// never through a view (Rule 3). A Recharge action that lays no condition needs only a
    /// hostile in range. An area is aimed at the nearest fitting hostile. The engine alone says
    /// what the action costs and whether it is offered: the policy counts no attacks and rolls
    /// nothing (Rule 4). Returns whether one was taken; the caller then attacks with whatever the
    /// engine still offers.
    fn block_action(&mut self, actor: Entity, round: usize) -> bool {
        let Some(block) = self
            .scene
            .creatures
            .iter()
            .find(|c| c.entity == actor)
            .and_then(|c| c.monster.as_deref())
            .and_then(|m| monster::monster_id(m).ok())
            .and_then(|id| MonstersRegistry::get(&id))
        else {
            return false;
        };
        let mut used = match self.scripted_block {
            Some((r, e, used)) if r == round && e == actor => used,
            _ => [false; 2],
        };
        let available = match ActionBuilder::available(&self.engine, actor).state() {
            Ok(ActionBuilderState::Action { actions }) => actions.clone(),
            _ => return false,
        };
        let hostiles: Vec<Entity> = self
            .hostiles_of(actor)
            .into_iter()
            .map(|t| t.entity)
            .collect();
        // The block's own actions in its order, then the Recharge actions its weapons supply.
        let candidates: Vec<ActionId> = block
            .actions
            .iter()
            .cloned()
            .chain(
                available
                    .keys()
                    .filter(|id| {
                        !block.actions.contains(id)
                            && systems::actions::get_action(id)
                                .is_some_and(|a| matches!(a.cooldown, Some(RechargeRule::Roll(_))))
                    })
                    .cloned(),
            )
            .collect();
        for slot in 0..2 {
            if used[slot] {
                continue;
            }
            for action_id in &candidates {
                let Some(action) = systems::actions::get_action(action_id) else {
                    continue;
                };
                let cost = action_cost(&action.resource_cost);
                let in_slot = if slot == 0 {
                    cost.action > 0
                } else {
                    cost.action == 0 && cost.bonus_action > 0
                };
                if !in_slot {
                    continue;
                }
                let laid = laid_conditions(action);
                let recharge = matches!(action.cooldown, Some(RechargeRule::Roll(_)));
                if laid.is_empty() && !recharge {
                    continue;
                }
                let Some(contexts) = available.get(action_id).map(|c| c.len()) else {
                    continue;
                };
                let engine = &self.engine;
                let fitting: Vec<Entity> = hostiles
                    .iter()
                    .copied()
                    .filter(|t| {
                        laid.is_empty()
                            || (!conditions::held_by(engine, *t, actor)
                                && laid.iter().any(|c| {
                                    !systems::effects::has_effect(engine, *t, c)
                                        && !systems::effects::is_immune(&engine.world, *t, c)
                                }))
                    })
                    .collect();
                let Some((context, target, area)) =
                    self.aim_block_action(actor, action_id, contexts, &fitting)
                else {
                    continue;
                };
                let targets: Vec<Entity> = if area.is_some() {
                    Vec::new()
                } else {
                    vec![target]
                };
                if self
                    .submit_entity(actor, action_id, None, context, &targets, area)
                    .is_ok()
                {
                    used[slot] = true;
                    self.scripted_block = Some((round, actor, used));
                    return true;
                }
            }
        }
        false
    }

    /// A further part of a Multiattack already under way (Codex review, finding 36): the first
    /// action, by id, other than the generic weapon attacks `choose_attack` makes, that the engine
    /// offers now for a Multiattack charge (core's current cost, `resource.extra_attack`) in
    /// place of the action, at the nearest hostile the engine accepts as a target. The Chuul's
    /// Paralyzing Tentacles after its Pincers, the Giant Constrictor Snake's Constrict on a
    /// creature it holds, the Wight's Life Drain in place of an attack. Core alone keeps each
    /// part's count: a part with none left costs the action again and is not offered for a
    /// charge. Returns whether one was taken.
    fn multiattack_part(&mut self, actor: Entity) -> bool {
        let (Ok(charge), Ok(melee), Ok(ranged)) = (
            EXTRA_ATTACK.parse::<ResourceId>(),
            "nat20_core::action.melee_attack".parse::<ActionId>(),
            "nat20_core::action.ranged_attack".parse::<ActionId>(),
        ) else {
            return false;
        };
        let available = match ActionBuilder::available(&self.engine, actor).state() {
            Ok(ActionBuilderState::Action { actions }) => actions.clone(),
            _ => return false,
        };
        let hostiles: Vec<Entity> = self
            .hostiles_of(actor)
            .into_iter()
            .map(|t| t.entity)
            .collect();
        for (action_id, uses) in &available {
            // A named stat-block action only: a weapon's attack is `choose_attack`'s, and any
            // attack (an Unarmed Strike too) may spend a charge.
            if *action_id == melee
                || *action_id == ranged
                || !action_id.to_string().contains("::action.monster.")
                || !uses.iter().any(|(_, cost)| cost.contains_key(&charge))
            {
                continue;
            }
            let Some((context, target, area)) =
                self.aim_block_action(actor, action_id, uses.len(), &hostiles)
            else {
                continue;
            };
            let targets: Vec<Entity> = if area.is_some() {
                Vec::new()
            } else {
                vec![target]
            };
            if self
                .submit_entity(actor, action_id, None, context, &targets, area)
                .is_ok()
            {
                return true;
            }
        }
        false
    }

    /// The first of `candidates` (nearest first) that `action_id`, in one of its `contexts`, can
    /// take where the actor stands: the engine accepts it as a target and it is in range. An
    /// area is aimed at the candidate's feet. Returns the context, the candidate and the area aim.
    fn aim_block_action(
        &mut self,
        actor: Entity,
        action_id: &ActionId,
        contexts: usize,
        candidates: &[Entity],
    ) -> Option<(usize, Entity, Option<TargetInstance>)> {
        let engine = &mut self.engine;
        for target in candidates {
            for context in 0..contexts {
                let mut probe = ActionBuilder::available(engine, actor);
                probe.action(engine, action_id);
                if !pick_context(&mut probe, &engine.world, context) {
                    continue;
                }
                let kind = match probe.state() {
                    Ok(ActionBuilderState::Targets { action, .. }) => {
                        systems::actions::targeting_context_data(&engine.world, action).kind
                    }
                    _ => continue,
                };
                let instance = match kind {
                    TargetingKind::SelfTarget => continue,
                    TargetingKind::Area { .. } => TargetInstance::Point(
                        systems::geometry::get_foot_position(&engine.world, *target)?,
                    ),
                    _ => {
                        TargetInstance::entity(EntityIdentifier::from_world(&engine.world, *target))
                    }
                };
                probe.target(engine, instance.clone());
                let Ok(ActionBuilderState::Targets {
                    action,
                    path_to_target: Some(TargetPathFindingResult::AlreadyInRange(_)),
                }) = probe.state()
                else {
                    continue;
                };
                let accepted = systems::actions::action_usable_on_targets(
                    engine,
                    actor,
                    &action.action_id,
                    action.variant.as_ref(),
                    &action.context,
                    &action.resource_cost,
                    &action.targets,
                    &[],
                )
                .is_ok();
                if accepted {
                    let area = matches!(instance, TargetInstance::Point(_)).then_some(instance);
                    return Some((context, *target, area));
                }
            }
        }
        None
    }

    /// The hostile creature a Bloodied `actor` should get away from with Nimble Escape: the
    /// nearest one in reach, when the actor can take Nimble Escape and has a ranged attack.
    fn should_escape(&mut self, actor: Entity) -> Option<Entity> {
        let (hp, hp_max, _) = hit_points(&self.engine, actor);
        if health_band(hp, hp_max) != HealthBand::Bloodied {
            return None;
        }
        let nimble: ActionId = NIMBLE_ESCAPE.parse().ok()?;
        let ranged: ActionId = "nat20_core::action.ranged_attack".parse().ok()?;
        let available = match ActionBuilder::available(&self.engine, actor).state() {
            Ok(ActionBuilderState::Action { actions }) => actions.clone(),
            _ => return None,
        };
        if !available.contains_key(&nimble) || !available.contains_key(&ranged) {
            return None;
        }
        self.hostiles_of(actor)
            .into_iter()
            .find(|t| t.distance_m <= REACH_M)
            .map(|t| t.entity)
    }

    /// Steps `actor` away from the hostile creatures around it as far as its movement allows,
    /// straight away from where they stand together (from `hostile` when that is no direction),
    /// or a shorter or turned way when the terrain bends the route. A route that ends within
    /// reach of a hostile creature is no escape, so the actor stays where it is if every one
    /// does.
    fn scripted_retreat(&mut self, actor: Entity, hostile: Entity) {
        let world = &self.engine.world;
        let (Some(here), Some(there)) = (
            systems::geometry::get_foot_position(world, actor),
            systems::geometry::get_foot_position(world, hostile),
        ) else {
            return;
        };
        let hostiles: Vec<Point3<f32>> = self
            .hostiles_of(actor)
            .iter()
            .filter_map(|t| systems::geometry::get_foot_position(world, t.entity))
            .collect();
        let step = remaining_movement_m(&self.engine, actor);
        let Some(away) = retreat_direction(here, there, &hostiles) else {
            return;
        };
        if step <= 0.0 {
            return;
        }
        let route = retreat_goals(here, away, step)
            .into_iter()
            .find_map(|goal| {
                let route =
                    systems::movement::path(&self.engine, actor, &goal, false, true).ok()?;
                let end = *route.full_path.points.last().unwrap_or(&here);
                out_of_reach(end, &hostiles).then_some(route)
            });
        let Some(route) = route else {
            return;
        };
        let end = *route.full_path.points.last().unwrap_or(&here);
        let round = self.round();
        if self
            .engine
            .submit_activity(Activity::Move {
                entity: actor,
                goal: end,
            })
            .is_err()
        {
            return;
        }
        self.settle();
        let landed = systems::geometry::get_foot_position(&self.engine.world, actor)
            .expect("scene creatures have a position");
        self.pending.push(Pending::public(
            round,
            EventKind::Moved {
                actor: Handle(self.handle_of(actor)),
                from: from_core_point(here),
                to: from_core_point(landed),
                anchor: None,
            },
        ));
        self.drain();
    }

    /// The conscious creatures hostile to `actor`, nearest first, with what the policy weighs.
    fn hostiles_of(&self, actor: Entity) -> Vec<Candidate> {
        let engine = &self.engine;
        let prone = EffectId::new("nat20_core", PRONE);
        let incapacitated = EffectId::new("nat20_core", INCAPACITATED);
        let standing = |e: Entity| {
            life_state_name(engine, e) == "normal"
                && !systems::effects::has_effect(engine, e, &incapacitated)
        };
        let allies: Vec<Entity> = self
            .scene
            .creatures
            .iter()
            .filter(|c| c.entity != actor && standing(c.entity))
            .filter(|c| {
                systems::factions::mutual_attitude(&engine.world, actor, c.entity)
                    == Attitude::Friendly
            })
            .map(|c| c.entity)
            .collect();
        let mut hostiles: Vec<Candidate> = self
            .scene
            .creatures
            .iter()
            .filter(|c| c.entity != actor)
            .filter(|c| life_state_name(engine, c.entity) == "normal")
            .filter(|c| {
                systems::factions::mutual_attitude(&engine.world, actor, c.entity)
                    == Attitude::Hostile
            })
            .map(|c| Candidate {
                entity: c.entity,
                handle: c.handle.clone(),
                distance_m: distance_m(engine, actor, c.entity).unwrap_or(f32::MAX),
                prone: systems::effects::has_effect(engine, c.entity, &prone),
                engaged: allies
                    .iter()
                    .any(|a| distance_m(engine, *a, c.entity).is_some_and(|d| d <= REACH_M)),
            })
            .collect();
        hostiles.sort_by(|a, b| {
            a.distance_m
                .total_cmp(&b.distance_m)
                .then_with(|| a.handle.cmp(&b.handle))
        });
        hostiles
    }

    fn choose_attack(&mut self, actor: Entity) -> Option<(ActionId, usize, Entity)> {
        let hostiles = self.hostiles_of(actor);
        let pack_tactics = systems::effects::has_effect(
            &self.engine,
            actor,
            &EffectId::new("nat20_core", PACK_TACTICS),
        );
        // Melee: Prone first, then (with Pack Tactics) one an ally is beside. The sort is
        // stable, so nearest and then handle order break ties.
        let mut for_melee: Vec<&Candidate> = hostiles.iter().collect();
        for_melee.sort_by_key(|t| (!t.prone, !(pack_tactics && t.engaged)));
        // Ranged: a Prone target beyond 5 feet gives Disadvantage, so it goes last.
        let mut for_ranged: Vec<&Candidate> = hostiles.iter().collect();
        for_ranged.sort_by_key(|t| t.prone);

        let melee: ActionId = "nat20_core::action.melee_attack".parse().ok()?;
        let ranged: ActionId = "nat20_core::action.ranged_attack".parse().ok()?;
        let engine = &mut self.engine;
        let available = match ActionBuilder::available(engine, actor).state() {
            Ok(ActionBuilderState::Action { actions }) => actions.clone(),
            _ => return None,
        };

        // (action, allow moving first)
        for (action_id, allow_move) in [(&melee, false), (&ranged, false), (&melee, true)] {
            let Some(contexts) = available.get(action_id) else {
                continue;
            };
            let order = if *action_id == ranged {
                &for_ranged
            } else {
                &for_melee
            };
            for context in 0..contexts.len() {
                for target in order.iter().map(|t| &t.entity) {
                    let mut probe = ActionBuilder::available(engine, actor);
                    probe.action(engine, action_id);
                    if !pick_context(&mut probe, &engine.world, context) {
                        continue;
                    }
                    probe.target_entity(engine, *target);
                    let usable = match probe.state() {
                        Ok(ActionBuilderState::Targets {
                            path_to_target: Some(TargetPathFindingResult::AlreadyInRange(_)),
                            ..
                        }) => true,
                        Ok(ActionBuilderState::Targets {
                            path_to_target: Some(TargetPathFindingResult::PathFound(path)),
                            ..
                        }) => allow_move && path.path_result.reaches_goal(),
                        _ => false,
                    };
                    if usable {
                        return Some((action_id.clone(), context, *target));
                    }
                }
            }
        }
        None
    }

    /// Combat ends when the party or the hostile side has nobody left standing.
    fn check_combat_over(&mut self) -> bool {
        if self.winner.is_some() {
            return true;
        }
        let Some(encounter) = self.encounter else {
            return false;
        };
        let Some(running) = self.engine.encounter(&encounter) else {
            return false;
        };
        let participants: Vec<Entity> = running
            .initiative_order()
            .iter()
            .map(|(entity, _)| *entity)
            .collect();
        // A fight is lost when the last Blade is down, whichever allies stand (rule A5).
        let standing = |side: Side| {
            participants.iter().any(|e| {
                self.side_of(*e) == Some(side)
                    && !self.scene.allies.contains(e)
                    && life_state_name(&self.engine, *e) == "normal"
            })
        };
        let (party, hostile) = (standing(Side::Party), standing(Side::Hostile));
        if party && hostile {
            return false;
        }
        let winner = if party {
            Some(Side::Party)
        } else if hostile {
            Some(Side::Hostile)
        } else {
            None
        };
        let round = Some(running.round() as u32);
        self.drain();
        let xp = self.award_xp(&participants, winner);
        systems::combat::end_encounter(&mut self.engine, &encounter);
        self.drain();
        self.stand_up();
        self.fight_end = self.end_deeds(winner, &[]);
        self.pending
            .push(combat_over(round, winner, CombatOverReason::SideDown));
        self.pending.extend(xp);
        self.winner = Some(winner);
        true
    }

    /// Core stands a Prone creature up at the start of its turn (MON-8), and out of combat
    /// nobody takes turns, so when a fight ends every conscious creature still Prone stands.
    /// Movement out of combat costs nothing. A creature whose Speed is 0 stays Prone.
    /// `condition_removed{prone}` is logged with the next batch, after `combat_over`.
    fn stand_up(&mut self) {
        let prone = EffectId::new("nat20_core", PRONE);
        for c in &self.scene.creatures {
            // A creature can't stand up while its Speed is 0 (SRD 5.2.1, Prone)
            let speed_m = systems::movement::speed(&self.engine, c.entity)
                .total_speed()
                .get::<uom::si::length::meter>();
            if life_state_name(&self.engine, c.entity) == "normal" && speed_m > 0.0 {
                systems::effects::remove_effects_by_id(&mut self.engine, c.entity, &prone);
            }
        }
    }

    /// Closes the `combat_over` notice of a fight that ended by itself. The ended encounter goes
    /// too, or clearing `winner` alone would read as combat again.
    fn close_finished_fight(&mut self) {
        if self.winner.take().is_some() {
            self.encounter = None;
            self.scene_encounter = None;
        }
    }

    /// The encounter while combat runs; `None` in explore mode or once combat ended by itself.
    fn running_encounter(&self) -> Option<EncounterId> {
        self.encounter.filter(|_| self.winner.is_none())
    }

    fn awaiting(&self) -> Awaiting {
        if let Some(winner) = self.winner {
            return Awaiting::CombatOver { winner };
        }
        let Some(encounter) = self.encounter else {
            return Awaiting::Nothing;
        };
        let scope_id = EventScope::Encounter(encounter);
        let Some(prompt) = self.engine.next_prompt(scope_id) else {
            return Awaiting::Nothing;
        };
        match &prompt.kind {
            ActionPromptKind::Action { actor } => Awaiting::Action { actor: *actor },
            ActionPromptKind::Reactions { event, options } => {
                let decided = self
                    .engine
                    .prompts
                    .scope(&scope_id)
                    .and_then(|s| s.decisions_for_prompt(&prompt.id));
                // Deterministic order: by scene order.
                for c in &self.scene.creatures {
                    if let Some(opts) = options.get(&c.entity)
                        && !decided.is_some_and(|d| d.contains_key(&c.entity))
                    {
                        return Awaiting::Reaction {
                            reactor: c.entity,
                            trigger: event.actor(),
                            moving: matches!(event.kind, EngineKind::MovingOutOfReach { .. }),
                            options: in_offer_order(opts),
                        };
                    }
                }
                Awaiting::Nothing
            }
        }
    }

    fn describe(&self, awaiting: &Awaiting) -> String {
        match awaiting {
            Awaiting::Nothing if self.encounter.is_none() => {
                "in explore mode; start_combat first".into()
            }
            Awaiting::Nothing => "not waiting on anyone".into(),
            Awaiting::CombatOver { winner } => match winner {
                Some(side) => format!("done, combat is over and the {} side won", side_word(*side)),
                None => "done, combat is over with nobody standing".into(),
            },
            Awaiting::Action { actor } => format!("waiting on {}'s action", self.handle_of(*actor)),
            Awaiting::Reaction { reactor, .. } => {
                format!("waiting on {}'s reaction", self.handle_of(*reactor))
            }
        }
    }

    fn require_action_prompt(&self, entity: Entity) -> Result<(), ApiError> {
        match self.awaiting() {
            Awaiting::Action { actor } if actor == entity => Ok(()),
            Awaiting::Nothing if self.encounter.is_none() => Err(error(
                ErrorCode::WrongMode,
                "There is no combat in this scene yet; call start_combat first.",
            )),
            other => Err(error(
                ErrorCode::NotYourTurn,
                format!(
                    "{} cannot act now: the engine is {}.",
                    self.handle_of(entity),
                    self.describe(&other)
                ),
            )),
        }
    }

    /// Copies new engine events into the pending log.
    #[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
    fn drain(&mut self) {
        // A reaction prompt holds every walker where it is until it is answered.
        let held = matches!(self.awaiting(), Awaiting::Reaction { .. });
        let engine = &self.engine;
        let encounter = self.encounter.and_then(|id| engine.encounter(&id));
        let initiative = encounter
            .map(|e| {
                e.initiative_order()
                    .iter()
                    .map(|(entity, _)| {
                        self.scene
                            .handles
                            .get(entity)
                            .cloned()
                            .unwrap_or_else(|| format!("{entity:?}"))
                    })
                    .collect()
            })
            .unwrap_or_default();
        // Items on the ground answer to their handles too: a `pick_up`'s `action` names the item
        // it takes (§4.19).
        let mut named = self.scene.handles.clone();
        named.extend(
            self.scene
                .ground
                .iter()
                .map(|g| (g.entity, g.handle.clone())),
        );
        let mut writer = LogWriter {
            engine,
            handles: &named,
            round: encounter.map(|e| e.round() as u32),
            hp: &mut self.hp,
            keys: &mut self.keys,
            initiative,
            concentration: Default::default(),
            area_targets: &self.area_caught,
            rule_dc: false,
        };

        // One engine log holds the encounter's events and the rest, in the order they happened.
        let events = &engine.event_log.events;
        let new_events = &events[self.global_seen.min(events.len())..];
        self.global_seen = events.len();
        let mut entries = Vec::new();
        for event in new_events {
            entries.extend(writer.entries(event));
        }
        // An item taken off the ground (`pick_up`, in a fight or out of one) leaves the scene's
        // ground; core has despawned its world item by now (§4.19).
        use nat20_api_contract::EventKind as Kind;
        for event in new_events {
            let EngineKind::ItemPickedUp { entity, .. } = &event.kind else {
                continue;
            };
            let Some(index) = self
                .scene
                .ground
                .iter()
                .position(|g| !engine.world.contains(g.entity))
            else {
                continue;
            };
            let taken = self.scene.ground.remove(index);
            entries.push(Pending::public(
                encounter.map(|e| e.round() as u32),
                Kind::ItemPickedUp {
                    actor: Handle(
                        self.scene
                            .handles
                            .get(&entity.id())
                            .cloned()
                            .unwrap_or_else(|| format!("{:?}", entity.id())),
                    ),
                    item: goods::short_item_id(&taken.item),
                    handle: Handle(taken.handle),
                },
            ));
        }

        // A walk core made for an option is logged as a `move` is, once the walker has stopped:
        // right before its `action` when it got to act, else first, or last for a walk on after
        // a reaction (API-32, ENG-22). The `action` ends the walk even while a reaction keeps the
        // walker busy. A walker a reaction holds mid-walk has its walk so far logged now, so the
        // reaction can name it (protocol §3), and walks on from there; any other walk still under
        // way waits for the next batch.
        for walk in std::mem::take(&mut self.walks) {
            let actor = Handle(
                self.scene
                    .handles
                    .get(&walk.entity)
                    .cloned()
                    .unwrap_or_else(|| format!("{:?}", walk.entity)),
            );
            let acted = entries
                .iter()
                .position(|e| matches!(&e.kind, Kind::Action { actor: a, .. } if *a == actor));
            let walking = engine
                .world
                .get::<&ActivityState>(walk.entity)
                .is_ok_and(|s| !s.is_idle());
            let Some(landed) = systems::geometry::get_foot_position(&engine.world, walk.entity)
            else {
                continue;
            };
            let walked = (landed - walk.from).norm() >= 0.05;
            if walking && acted.is_none() {
                if held && walked {
                    self.walks.push(Walk {
                        entity: walk.entity,
                        from: landed,
                        after_reaction: true,
                        anchor: walk.anchor.clone(),
                    });
                } else {
                    self.walks.push(walk);
                    continue;
                }
            } else if !walked {
                continue;
            }
            let last = entries.len();
            let at = acted.unwrap_or(if walk.after_reaction { last } else { 0 });
            entries.insert(
                at,
                Pending::public(
                    encounter.map(|e| e.round() as u32),
                    Kind::Moved {
                        actor,
                        from: from_core_point(walk.from),
                        to: from_core_point(landed),
                        anchor: walk
                            .anchor
                            .filter(|(_, end)| (landed - end).norm() < 0.05)
                            .map(|(anchor, _)| anchor),
                    },
                ),
            );
        }

        // A walk that stopped without the option it walked for: the opportunity attack it
        // provoked dropped the walker (protocol §4.1), or the option couldn't be taken where the
        // walk ended, and core drops the option it carried (API-31).
        if let Some(walk) = self.walk_then_act.take() {
            let acted = entries
                .iter()
                .any(|e| matches!(&e.kind, Kind::Action { actor, .. } if *actor == walk.actor));
            let walking = engine
                .world
                .get::<&ActivityState>(walk.entity)
                .is_ok_and(|s| !s.is_idle());
            if !acted && walking {
                self.walk_then_act = Some(walk);
            } else if !acted {
                entries.push(Pending::public(
                    encounter.map(|e| e.round() as u32),
                    Kind::ActionDropped {
                        actor: walk.actor,
                        option_id: walk.option_id,
                        name: walk.name,
                        targets: walk.targets,
                    },
                ));
            }
        }

        // Within one batch put "combat begins" first, and each round header right before the
        // first turn that starts after it: the writer stamps the whole batch with the round the
        // engine is in now, so what comes before the header belongs to the round before.
        entries.sort_by_key(|e| !matches!(e.kind, Kind::CombatStarted { .. }));
        let headers: Vec<Pending> = entries
            .iter()
            .filter(|e| matches!(e.kind, Kind::Round { .. }))
            .cloned()
            .collect();
        entries.retain(|e| !matches!(e.kind, Kind::Round { .. }));
        for mut header in headers {
            let Kind::Round { number } = header.kind else {
                continue;
            };
            header.round = Some(number);
            let at = entries
                .iter()
                .position(|e| {
                    matches!(e.kind, Kind::TurnStart { .. }) && e.round.is_none_or(|r| r >= number)
                })
                .unwrap_or(entries.len());
            for entry in &mut entries[..at] {
                if entry.round.is_some_and(|r| r >= number) {
                    entry.round = Some(number.saturating_sub(1).max(1));
                }
            }
            entries.insert(at, header);
        }

        // The HP tracker must agree with the engine once the batch is written. A creature the
        // engine keeps up where the damage alone put it down (Undead Fortitude's 1 Hit Point)
        // gets a closing `hit_points` with the engine's numbers, so the log never leaves a living
        // creature at 0. Other drift (a level's new maximum) is fixed silently, as before.
        let round = encounter.map(|e| e.round() as u32);
        for c in &self.scene.creatures {
            let actual = hit_points(engine, c.entity);
            let Some(&tracked) = self.hp.get(&c.entity) else {
                self.hp.insert(c.entity, actual);
                continue;
            };
            if tracked != actual {
                crate::log::log_line!(
                    "nat20-api-server: HP tracker for {} drifted to {tracked:?}, engine has {actual:?}",
                    c.handle
                );
                self.hp.insert(c.entity, actual);
                if tracked.0 > 0 || actual.0 == 0 {
                    continue;
                }
                let (hp, hp_max, temp_hp) = actual;
                entries.push(Pending {
                    round,
                    visibility: Visibility::Owner {
                        handle: Handle(c.handle.clone()),
                    },
                    kind: EventKind::HitPoints {
                        target: Handle(c.handle.clone()),
                        hp,
                        hp_max,
                        temp_hp,
                    },
                });
            }
        }
        self.pending.extend(entries);
    }

    fn log_initiative(&mut self) {
        let engine = &self.engine;
        let Some(encounter) = self.encounter.and_then(|id| engine.encounter(&id)) else {
            return;
        };
        let writer = LogWriter {
            engine,
            handles: &self.scene.handles,
            round: Some(encounter.round() as u32),
            hp: &mut self.hp,
            keys: &mut self.keys,
            initiative: Vec::new(),
            concentration: Default::default(),
            area_targets: &[],
            rule_dc: false,
        };
        let entries: Vec<Pending> = encounter
            .initiative_order()
            .iter()
            .map(|(entity, roll)| {
                writer.initiative(&EntityIdentifier::from_world(&engine.world, *entity), roll)
            })
            .collect();
        // Initiative goes right after "Combat begins" and before round 1.
        let insert_at = self
            .pending
            .iter()
            .position(|e| matches!(e.kind, nat20_api_contract::EventKind::CombatStarted { .. }))
            .map(|i| i + 1)
            .unwrap_or(0);
        let tail = self.pending.split_off(insert_at);
        self.pending.extend(entries);
        self.pending.extend(tail);
    }

    /// Logs the initiative rolls of creatures that joined a running fight.
    fn log_joined_initiative(&mut self, joined: &[Entity]) {
        let engine = &self.engine;
        let Some(encounter) = self.encounter.and_then(|id| engine.encounter(&id)) else {
            return;
        };
        let writer = LogWriter {
            engine,
            handles: &self.scene.handles,
            round: Some(encounter.round() as u32),
            hp: &mut self.hp,
            keys: &mut self.keys,
            initiative: Vec::new(),
            concentration: Default::default(),
            area_targets: &[],
            rule_dc: false,
        };
        let entries: Vec<Pending> = encounter
            .initiative_order()
            .iter()
            .filter(|(entity, _)| joined.contains(entity))
            .map(|(entity, roll)| {
                writer.initiative(&EntityIdentifier::from_world(&engine.world, *entity), roll)
            })
            .collect();
        self.pending.extend(entries);
    }

    // ---- lookups --------------------------------------------------------

    /// A scene creature's purse in core, in copper pieces (AGT-78's trial balance).
    pub fn purse_copper(&self, handle: &str) -> Option<i64> {
        let entity = self.entity(handle).ok()?;
        i64::try_from(goods::purse(&self.engine, entity).total_cp).ok()
    }

    fn entity(&self, handle: &str) -> Result<Entity, ApiError> {
        self.scene
            .creatures
            .iter()
            .find(|c| c.handle == handle)
            .map(|c| c.entity)
            .ok_or_else(|| {
                error(
                    ErrorCode::UnknownCreature,
                    format!("There is no creature {handle} in this scene."),
                )
            })
    }

    fn control_of(&self, entity: Entity) -> Option<Control> {
        self.scene
            .creatures
            .iter()
            .find(|c| c.entity == entity)
            .map(|c| c.control)
    }

    fn side_of(&self, entity: Entity) -> Option<Side> {
        self.scene
            .creatures
            .iter()
            .find(|c| c.entity == entity)
            .map(|c| c.side)
    }

    /// The pregen file a scene character was built from.
    fn pregen_of(&self, entity: Entity) -> Option<String> {
        self.scene
            .creatures
            .iter()
            .find(|c| c.entity == entity)
            .and_then(|c| c.pregen.clone())
    }

    fn handle_of(&self, entity: Entity) -> String {
        self.scene
            .handles
            .get(&entity)
            .cloned()
            .unwrap_or_else(|| format!("{entity:?}"))
    }
}

pub(super) fn load_geometry(map: Option<&str>) -> WorldGeometry {
    let terrain = scene::map_path(map);
    WorldGeometry::try_from(WorldGeometrySource::Obj {
        file_path: terrain,
        config: rerecast::ConfigBuilder::default().build(),
        try_cache: false,
    })
    .expect("scene map loads")
}

/// Sides decide who wins; faction attitudes decide who may attack whom. The party and hostile
/// sides must be hostile to each other, and nobody to their own side or to a neutral creature,
/// or a fight could never end.
/// Spawns one scene or spawn creature in the engine, unplaced.
fn spawn_creature(
    engine: &mut EngineState,
    def: &nat20_api_contract::SceneCreature,
    pregens: &HashMap<String, PregenFile>,
    roster: &[RosterCharacter],
) -> Result<Entity, ApiError> {
    let entity = spawn_bare(engine, def, pregens, roster)?;
    if let Some(carries) = &def.carries
        && let Err(m) = goods::add_carries(engine, entity, carries)
    {
        // A refused scene load keeps the game before it: leave no half-made creature in its world.
        let _ = engine.despawn(entity);
        return Err(error(
            ErrorCode::BadScene,
            format!("{}'s carries: {m}", def.handle.0),
        ));
    }
    Ok(entity)
}

fn spawn_bare(
    engine: &mut EngineState,
    def: &nat20_api_contract::SceneCreature,
    pregens: &HashMap<String, PregenFile>,
    roster: &[RosterCharacter],
) -> Result<Entity, ApiError> {
    match (&def.pregen, &def.monster) {
        (Some(pregen), None) => match roster.iter().find(|c| c.handle == def.handle) {
            Some(saved) => pregen::spawn_saved(engine, &pregens[pregen], saved)
                .map_err(|m| error(ErrorCode::BadRoster, format!("The roster's {m}."))),
            None => {
                pregen::spawn(engine, &pregens[pregen]).map_err(|m| error(ErrorCode::BadScene, m))
            }
        },
        (None, Some(monster)) => {
            monster::spawn(engine, monster).map_err(|m| error(ErrorCode::BadScene, m))
        }
        _ => Err(error(
            ErrorCode::BadScene,
            format!("{} needs exactly one of pregen or monster.", def.handle.0),
        )),
    }
}

fn check_sides(engine: &EngineState, creatures: &[SceneCreature]) -> Result<(), ApiError> {
    for (i, a) in creatures.iter().enumerate() {
        for b in &creatures[i + 1..] {
            let hostile = systems::factions::mutual_attitude(&engine.world, a.entity, b.entity)
                == Attitude::Hostile;
            let should_be = matches!(
                (a.side, b.side),
                (Side::Party, Side::Hostile) | (Side::Hostile, Side::Party)
            );
            if hostile != should_be {
                return Err(error(
                    ErrorCode::BadScene,
                    format!(
                        "{} ({}) and {} ({}) are {}, so the fight could never end.",
                        a.handle,
                        side_word(a.side),
                        b.handle,
                        side_word(b.side),
                        if hostile {
                            "hostile to each other but not on opposing sides"
                        } else {
                            "on opposing sides but not hostile"
                        }
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// Contract points are feet with `z_ft` up; core works in metres with `y` up.
/// The creatures an area option would catch aimed at `target`, allies included; `None` when the
/// aim is beyond the option's range from where the actor stands. `builder` stands at the
/// option's targets.
fn area_catches(
    engine: &mut EngineState,
    builder: &mut ActionBuilder,
    target: TargetInstance,
) -> Option<Vec<Entity>> {
    builder.target(engine, target);
    match builder.state() {
        Ok(ActionBuilderState::Targets {
            action,
            path_to_target: None | Some(TargetPathFindingResult::AlreadyInRange(_)),
        }) => Some(systems::actions::get_targeted_entities(
            engine, action, None,
        )),
        _ => None,
    }
}

/// An area's wire shape and its size in metres (see `OptionArea::size_ft`); `None` for a shape
/// the wire does not name (the capsule core uses for a free space, as Misty Step's).
fn wire_area_shape(shape: &AreaShape) -> Option<(WireAreaShape, f32)> {
    use uom::si::length::meter;
    Some(match shape {
        AreaShape::Cone { length, .. } => (WireAreaShape::Cone, length.get::<meter>()),
        AreaShape::Sphere { radius } => (WireAreaShape::Sphere, radius.get::<meter>()),
        AreaShape::Cube { side_length } => (WireAreaShape::Cube, side_length.get::<meter>()),
        AreaShape::Cylinder { radius, .. } => (WireAreaShape::Cylinder, radius.get::<meter>()),
        // A line as wide as it is long is a cube from the actor (Thunderwave).
        AreaShape::Line { length, width } if length == width => {
            (WireAreaShape::Cube, length.get::<meter>())
        }
        AreaShape::Line { length, .. } => (WireAreaShape::Line, length.get::<meter>()),
        AreaShape::Capsule { .. } => return None,
    })
}

fn to_core_point(point: PointFt) -> Point3<f32> {
    Point3::new(
        point.x_ft * METERS_PER_FOOT,
        point.z_ft * METERS_PER_FOOT,
        point.y_ft * METERS_PER_FOOT,
    )
}

/// The inverse of [`to_core_point`], rounded to a tenth of a foot.
pub(crate) fn from_core_point(point: Point3<f32>) -> PointFt {
    PointFt {
        x_ft: round_ft(point.x),
        y_ft: round_ft(point.z),
        z_ft: round_ft(point.y),
    }
}

/// Hit Point Dice `entity` has left, over every die size; 0 without a pool.
fn hit_dice_left(engine: &EngineState, entity: Entity) -> u32 {
    engine
        .world
        .get::<&HitPointDice>(entity)
        .map(|dice| {
            dice.pools()
                .map(|(_, remaining, _)| u32::from(remaining))
                .sum()
        })
        .unwrap_or(0)
}

fn life_state_name(engine: &EngineState, entity: Entity) -> &'static str {
    match engine.world.get::<&LifeState>(entity).map(|s| *s) {
        Ok(LifeState::Normal) => "normal",
        Ok(LifeState::Unconscious(_)) => "unconscious",
        Ok(LifeState::Stable) => "stable",
        Ok(LifeState::Dead) | Err(_) => "dead",
    }
}

fn remaining_movement_m(engine: &EngineState, entity: Entity) -> f32 {
    systems::movement::speed(engine, entity)
        .remaining_movement()
        .get::<uom::si::length::meter>()
}

fn distance_m(engine: &EngineState, a: Entity, b: Entity) -> Option<f32> {
    let pa = systems::geometry::get_foot_position(&engine.world, a)?;
    let pb = systems::geometry::get_foot_position(&engine.world, b)?;
    Some((pa - pb).norm())
}

/// The level direction a retreat from `here` takes: away from the middle of `hostiles`, or away
/// from `there` when the actor stands at that middle. `None` when neither gives a direction.
fn retreat_direction(
    here: Point3<f32>,
    there: Point3<f32>,
    hostiles: &[Point3<f32>],
) -> Option<nat20_core::parry3d::na::Vector3<f32>> {
    let level = |mut v: nat20_core::parry3d::na::Vector3<f32>| {
        v.y = 0.0;
        (v.norm() >= 1e-3).then(|| v.normalize())
    };
    let middle = (!hostiles.is_empty()).then(|| {
        let sum = hostiles
            .iter()
            .fold(nat20_core::parry3d::na::Vector3::zeros(), |acc, p| {
                acc + p.coords
            });
        Point3::from(sum / hostiles.len() as f32)
    });
    middle
        .and_then(|m| level(here - m))
        .or_else(|| level(here - there))
}

/// Where a retreat of up to `step` metres along `away` may end, best first: the whole step,
/// then three quarters and half of it, each straight on and then turned 45 degrees either way.
fn retreat_goals(
    here: Point3<f32>,
    away: nat20_core::parry3d::na::Vector3<f32>,
    step: f32,
) -> Vec<Point3<f32>> {
    let turned = |degrees: f32| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        nat20_core::parry3d::na::Vector3::new(
            away.x * cos + away.z * sin,
            0.0,
            -away.x * sin + away.z * cos,
        )
    };
    let mut goals = Vec::new();
    for share in [1.0, 0.75, 0.5] {
        for degrees in [0.0, 45.0, -45.0] {
            goals.push(here + turned(degrees) * (step * share));
        }
    }
    goals
}

/// Whether `point` is beyond the policy's reach of every one of `hostiles`.
fn out_of_reach(point: Point3<f32>, hostiles: &[Point3<f32>]) -> bool {
    hostiles.iter().all(|h| (point - h).norm() > REACH_M + 1e-3)
}

/// Selects option `index` of the chosen action. The builder skips the choice
/// itself when an action has a single option, so index 0 is then a no-op.
fn pick_context(builder: &mut ActionBuilder, world: &hecs::World, index: usize) -> bool {
    match builder.state() {
        Ok(ActionBuilderState::Context { .. }) => {
            builder.context_index(world, index);
            builder.state().is_ok()
        }
        Ok(ActionBuilderState::Targets { .. }) => index == 0,
        _ => false,
    }
}

/// The engine's refusal of a decision as a contract error. The Debug text goes to stderr only.
fn refusal(problem: &impl std::fmt::Debug) -> ApiError {
    let debug = format!("{problem:?}");
    crate::log::log_line!("nat20-api-server: engine refused a decision: {debug}");
    let (reason, message) = reason_for(&debug);
    rejected(reason, message)
}

/// Maps an engine error's Debug text to a reject reason and one plain sentence.
fn reason_for(debug: &str) -> (RejectReason, String) {
    let table: [(&str, RejectReason, &str); 13] = [
        (
            // Charmed (core #136): before the plain `InvalidTarget` row, which it sits inside.
            "NotCharmer",
            RejectReason::InvalidTarget,
            "A charmed creature cannot attack the one who charmed it.",
        ),
        (
            // Frightened (core #135), from a move the adapter did not map itself.
            "ConditionPrevents",
            RejectReason::ConditionPrevents,
            "A condition prevents this.",
        ),
        (
            "Requires proficiency",
            RejectReason::NotProficient,
            "The actor is not proficient in the skill this option needs.",
        ),
        (
            "OutOfRange",
            RejectReason::OutOfRange,
            "The target is out of range.",
        ),
        (
            "NoLineOfSight",
            RejectReason::InvalidTarget,
            "There is no line of sight to the target.",
        ),
        (
            "NoTargetsProvided",
            RejectReason::NeedsTarget,
            "This option needs a target.",
        ),
        (
            "ExceedsMaxTargets",
            RejectReason::InvalidTarget,
            "Too many targets for this option.",
        ),
        (
            "DuplicateTarget",
            RejectReason::InvalidTarget,
            "The same target was given twice.",
        ),
        (
            "InvalidTarget",
            RejectReason::InvalidTarget,
            "That creature cannot be targeted by this option.",
        ),
        (
            "NotEnoughResources",
            RejectReason::InsufficientResource,
            "The actor lacks the resources this option costs.",
        ),
        (
            "InsufficientResource",
            RejectReason::InsufficientResource,
            "The actor lacks the resources this option costs.",
        ),
        (
            "NotKnown",
            RejectReason::NotKnown,
            "The actor does not know this option.",
        ),
        (
            "InsufficientSpeed",
            RejectReason::InsufficientResource,
            "Not enough movement left this turn to get there.",
        ),
    ];
    for (needle, reason, message) in table {
        if debug.contains(needle) {
            return (reason, message.to_string());
        }
    }
    // Unmapped engine refusals: the target or the moment is wrong for this option.
    (
        RejectReason::InvalidTarget,
        "The engine refused this decision.".to_string(),
    )
}

fn round_ft(meters: f32) -> f32 {
    // `+ 0.0` turns a rounded -0.0 into 0.0, so the wire never shows "-0.0".
    (meters / METERS_PER_FOOT * 10.0).round() / 10.0 + 0.0
}

/// (current, max, temporary) Hit Points.
fn hit_points(engine: &EngineState, entity: Entity) -> (u32, u32, u32) {
    let points = systems::helpers::get_component::<HitPoints>(&engine.world, entity);
    (
        points.current(),
        points.max(),
        points.temp().map_or(0, |t| t.amount()),
    )
}

/// The refusal of a walk that comes closer to the source of the walker's fear (Frightened,
/// core #135).
fn too_frightened(actor: &str) -> ApiError {
    rejected(
        RejectReason::ConditionPrevents,
        format!("{actor} is too frightened to move closer to the source of its fear."),
    )
}

/// SRD 5.2.1: Bloodied is half Hit Points or fewer.
pub fn health_band(hp: u32, hp_max: u32) -> HealthBand {
    if hp == 0 {
        HealthBand::Down
    } else if hp * 2 <= hp_max {
        HealthBand::Bloodied
    } else {
        HealthBand::Unhurt
    }
}

fn side_word(side: Side) -> &'static str {
    match side {
        Side::Party => "party",
        Side::Hostile => "hostile",
        Side::Neutral => "neutral",
    }
}

/// The §5 conditions (Grappled, Frightened, Charmed) an action's own phases lay (rule T1).
fn laid_conditions(action: &nat20_core::components::actions::action::Action) -> Vec<EffectId> {
    let mut out: Vec<EffectId> = Vec::new();
    for phase in action.kind.phases(None) {
        for component in phase.payload.components() {
            if let ActionPayloadComponent::Effect(template) = component
                && T1_CONDITIONS.contains(&template.effect_id.id())
                && !out.contains(&template.effect_id)
            {
                out.push(template.effect_id.clone());
            }
        }
    }
    out
}

/// Action economy spent by an option; other resources (Second Wind uses and the like) are on
/// the sheet.
fn action_cost(map: &HashMap<ResourceId, ResourceAmount>) -> ActionCost {
    let mut cost = ActionCost {
        action: 0,
        bonus_action: 0,
        reaction: 0,
        movement_ft: 0,
        spell_slot: None,
    };
    for (id, amount) in map {
        let count = match *amount {
            ResourceAmount::Flat(n) => n,
            ResourceAmount::Tiered { amount, .. } => amount,
        };
        match id.id() {
            "resource.action" => cost.action += count,
            "resource.bonus_action" => cost.bonus_action += count,
            "resource.reaction" => cost.reaction += count,
            "resource.spell_slot" => {
                if let ResourceAmount::Tiered { tier, .. } = *amount {
                    cost.spell_slot = Some(tier);
                }
            }
            _ => {}
        }
    }
    cost
}

/// Reaction options as they are offered: core's order, but spells after the rest, by slot spent
/// (none first) and id, since core lists one spell's free cast and its slot in no fixed order.
fn in_offer_order(options: &[ActionData]) -> Vec<(usize, ActionData)> {
    let mut offered: Vec<(usize, ActionData)> = options.iter().cloned().enumerate().collect();
    offered.sort_by_key(|(_, o)| {
        o.context.spell.as_ref().map(|spell| {
            let slot = action_cost(&o.resource_cost).spell_slot.unwrap_or(0);
            (slot, spell.id.to_string())
        })
    });
    offered
}

/// What a reaction costs, when that is more than the reaction itself.
fn reaction_cost(map: &HashMap<ResourceId, ResourceAmount>) -> Option<ActionCost> {
    let cost = action_cost(map);
    (cost.action > 0 || cost.bonus_action > 0 || cost.spell_slot.is_some()).then_some(cost)
}

fn life_state_of(engine: &EngineState, entity: Entity) -> nat20_api_contract::LifeState {
    match engine.world.get::<&LifeState>(entity) {
        Ok(state) => wire_life_state(&state),
        Err(_) => nat20_api_contract::LifeState::Dead,
    }
}

/// Whether an event is a blow struck in a fight: an attack, a saving throw or a damage roll, or
/// damage taken (AGT-193). A death save, a check, healing or a move is none.
fn is_blow(kind: &EventKind) -> bool {
    match kind {
        EventKind::Roll {
            roll: RollView::Full { kind, .. } | RollView::Player { kind, .. },
        } => matches!(
            kind,
            RollKind::Attack | RollKind::SavingThrow | RollKind::Damage
        ),
        EventKind::DamageTaken { .. } => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use nat20_api_contract::{RollKind, RollOutcome, RollView};
    use nat20_core::components::actions::action::ActionConditionResolution;
    use nat20_core::components::effects::effect::{EffectInstanceTemplate, EffectLifetimeTemplate};

    use super::*;

    /// A move the engine refuses for lack of movement says so, as the route check before it does,
    /// instead of the catch-all sentence (Bren just up from prone, Scene 3 live run, 2026-10-27).
    #[test]
    fn a_move_refused_for_lack_of_movement_says_so() {
        let (reason, message) = reason_for(&format!("{:?}", MovementError::InsufficientSpeed));
        assert_eq!(reason, RejectReason::InsufficientResource);
        assert_eq!(message, "Not enough movement left this turn to get there.");
    }

    /// A fighter's failed stabilize out of combat opens Tactical Mind while the Help is still
    /// acting; the engine waits on that window, which is declined, instead of ticking on.
    #[test]
    fn a_failed_stabilize_out_of_combat_settles_at_the_tactical_mind_window() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "help_yard").unwrap();
        // With seed 5 Ana's first DC 10 Medicine check fails.
        crate::adapter::seed_dice(5);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("help_yard loads");
        };
        let fall = CheckSpec::Scenario {
            check_id: "loft_fall".to_owned(),
            tool: None,
        };
        game.request_check("bren", &fall).unwrap();
        let bren = game.entity("bren").unwrap();
        assert_eq!(life_state_name(&game.engine, bren), "unconscious");

        let stabilize = HelpSpec::Stabilize {
            target: Handle("bren".to_owned()),
        };
        game.help("ana", &stabilize).unwrap();
        assert_eq!(life_state_name(&game.engine, bren), "unconscious");
        assert_eq!(game.stalls, 0);
        assert!(game.engine.next_prompt(EventScope::Global).is_none());
    }

    /// Plays a scene fight until `handle` has ended `turns` turns, ending each client
    /// creature's turn as it comes up; returns every entry logged.
    fn play_turns(game: &mut Game, handle: &str, turns: usize) -> Vec<Pending> {
        let mut entries = game.take_entries();
        for _ in 0..40 {
            let ended = entries
                .iter()
                .filter(|e| matches!(&e.kind, EventKind::TurnEnd { actor } if actor.0 == handle))
                .count();
            if ended >= turns || game.winner.is_some() {
                break;
            }
            let Awaiting::Action { actor } = game.awaiting() else {
                break;
            };
            let who = game.handle_of(actor);
            game.end_turn(&who).unwrap();
            entries.extend(game.take_entries());
        }
        entries
    }

    /// The `action` entries of each of `handle`'s turns, in order: (option id, targets).
    fn actions_by_turn(entries: &[Pending], handle: &str) -> Vec<Vec<(String, Vec<String>)>> {
        let mut turns: Vec<Vec<(String, Vec<String>)>> = Vec::new();
        let mut inside = false;
        for entry in entries {
            match &entry.kind {
                EventKind::TurnStart { actor } => {
                    inside = actor.0 == handle;
                    if inside {
                        turns.push(Vec::new());
                    }
                }
                EventKind::Action {
                    actor,
                    option_id,
                    targets,
                    ..
                } if inside && actor.0 == handle => {
                    turns.last_mut().expect("inside a turn").push((
                        option_id.0.clone(),
                        targets.iter().map(|t| t.0.clone()).collect(),
                    ));
                }
                _ => {}
            }
        }
        turns
    }

    /// The last `hit_points` `handle` has in `entries`.
    fn last_hit_points(entries: &[Pending], handle: &str) -> Option<(u32, u32, u32)> {
        entries.iter().rev().find_map(|e| match &e.kind {
            EventKind::HitPoints {
                target,
                hp,
                hp_max,
                temp_hp,
            } if target.0 == handle => Some((*hp, *hp_max, *temp_hp)),
            _ => None,
        })
    }

    /// Undead Fortitude (core #127): a blow that drops a Zombie to 0 Hit Points can leave it
    /// at 1 on its save. The log then closes on the engine's numbers, never on the 0 the damage
    /// alone made (Copilot on table #755). Bren hits the zombie until it falls, over seeds until
    /// one save keeps it up.
    #[test]
    fn a_zombie_kept_up_by_undead_fortitude_is_logged_at_one_hit_point() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "zombie_yard").unwrap();
        let mut kept_up = 0;
        for seed in 1..=30 {
            crate::adapter::seed_dice(seed);
            let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
                panic!("zombie_yard loads");
            };
            game.start_combat("yard").unwrap();
            let zombie = game.entity("zombie").unwrap();
            let mut entries = game.take_entries();
            for _ in 0..40 {
                if game.winner.is_some() {
                    break;
                }
                let Awaiting::Action { actor } = game.awaiting() else {
                    break;
                };
                let who = game.handle_of(actor);
                if who == "bren" && game.turn_budget("bren").is_ok_and(|b| b.action > 0) {
                    let (options, _) = game.legal_actions("bren").unwrap();
                    let swing = options.iter().find(|o| {
                        o.option_id.0.contains("melee")
                            && o.targets.iter().any(|t| t.handle.0 == "zombie")
                    });
                    if let Some(swing) = swing {
                        let id = swing.option_id.0.clone();
                        game.submit("bren", &id, &["zombie".to_owned()], None, None)
                            .unwrap();
                        let batch = game.take_entries();
                        let downs = batch
                            .iter()
                            .filter(|e| {
                                matches!(&e.kind, EventKind::HitPoints { target, hp: 0, .. }
                                    if target.0 == "zombie")
                            })
                            .count();
                        if downs > 0 && systems::health::is_alive(&game.engine.world, zombie) {
                            kept_up += 1;
                        }
                        entries.extend(batch);
                        // Before the first hit the log has no word on the zombie: unhurt.
                        let (_, hp_max, _) = hit_points(&game.engine, zombie);
                        assert_eq!(
                            last_hit_points(&entries, "zombie").unwrap_or((hp_max, hp_max, 0)),
                            hit_points(&game.engine, zombie),
                            "seed {seed}: the log's last word on the zombie is the engine's"
                        );
                        continue;
                    }
                }
                game.end_turn(&who).unwrap();
                entries.extend(game.take_entries());
            }
        }
        assert!(kept_up > 0, "some seed keeps the zombie up on its save");
    }

    /// Core #149's infernal wound and #150's Burning (API-78). With nothing to tend, Bren is
    /// offered neither Stanch nor Extinguish, nor told he can't take them. Wounded, he may stanch
    /// himself; burning, he may roll out the fire. The wound's Hit Point loss at his turn's start
    /// (`HitPointsLost`, no damage) keeps the log's last word on him at the engine's numbers.
    #[test]
    #[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
    fn an_infernal_wound_and_a_fire_are_tended_and_the_loss_is_logged() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "zombie_yard").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("zombie_yard loads");
        };
        game.start_combat("yard").unwrap();
        let bren = game.entity("bren").unwrap();
        let mut entries = game.take_entries();
        let to_brens_turn = |game: &mut Game, entries: &mut Vec<Pending>| {
            for _ in 0..10 {
                let Awaiting::Action { actor } = game.awaiting() else {
                    panic!("the fight goes on");
                };
                let who = game.handle_of(actor);
                if who == "bren" {
                    return;
                }
                game.end_turn(&who).unwrap();
                entries.extend(game.take_entries());
            }
            panic!("Bren's turn comes");
        };
        to_brens_turn(&mut game, &mut entries);
        let ids = |game: &mut Game| {
            let (options, unavailable) = game.legal_actions("bren").unwrap();
            (
                options
                    .into_iter()
                    .map(|o| o.option_id.0)
                    .collect::<Vec<_>>(),
                unavailable
                    .into_iter()
                    .map(|o| o.option_id.0)
                    .collect::<Vec<_>>(),
            )
        };
        let (offered, unavailable) = ids(&mut game);
        for word in ["stanch_infernal_wound", "extinguish_burning", "attack_web"] {
            assert!(
                !offered
                    .iter()
                    .chain(&unavailable)
                    .any(|id| id.starts_with(word)),
                "nothing to tend, so no {word}: {offered:?} {unavailable:?}"
            );
        }
        let lay = |game: &mut Game, effect: &str| {
            let template = EffectInstanceTemplate {
                effect_id: EffectId::new("nat20_core", effect),
                lifetime: EffectLifetimeTemplate::Permanent,
                end_condition: None,
                grapple: None,
            };
            let zombie = game.entity("zombie").unwrap();
            systems::effects::add_effect_template(
                &mut game.engine,
                zombie,
                bren,
                ModifierSource::Custom("Test".into()),
                &template,
                None,
                ActionConditionResolution::Unconditional,
            );
        };
        lay(&mut game, "effect.monster.infernal_wound");
        let (offered, _) = ids(&mut game);
        assert!(offered.contains(&"stanch_infernal_wound".to_owned()));
        assert!(!offered.contains(&"extinguish_burning".to_owned()));
        let (options, _) = game.legal_actions("bren").unwrap();
        let stanch = options
            .iter()
            .find(|o| o.option_id.0 == "stanch_infernal_wound")
            .unwrap();
        assert!(
            stanch.targets.iter().any(|t| t.handle.0 == "bren"),
            "Bren may stanch his own wound"
        );
        lay(&mut game, "effect.burning");
        let (offered, _) = ids(&mut game);
        assert!(offered.contains(&"extinguish_burning".to_owned()));

        let before = hit_points(&game.engine, bren);
        game.end_turn("bren").unwrap();
        entries.extend(game.take_entries());
        to_brens_turn(&mut game, &mut entries);
        let now = hit_points(&game.engine, bren);
        assert!(now.0 < before.0, "the wound bled at Bren's turn's start");
        assert_eq!(
            last_hit_points(&entries, "bren"),
            Some(now),
            "the log's last word on Bren is the engine's"
        );
        // The wound's 1d10 is logged with a key the session turns into a roll id (Rule 4), right
        // before the `hit_points` it set (Copilot on table #764).
        let at = entries
            .iter()
            .position(|e| {
                matches!(&e.kind, EventKind::Roll { roll: RollView::Full { label, roller, .. } }
                    if label == "hit points lost" && roller.0 == "bren")
            })
            .expect("the wound's roll is logged");
        let EventKind::Roll {
            roll: RollView::Full {
                id, dice, total, ..
            },
        } = &entries[at].kind
        else {
            unreachable!()
        };
        assert!(id.0.starts_with('#'), "the roll has a key: {id:?}");
        assert_eq!(dice.len(), 1);
        assert_eq!(dice[0].dice, "1d10");
        assert!((1..=10).contains(total), "{total}");
        assert!(
            matches!(&entries[at + 1].kind, EventKind::HitPoints { target, .. } if target.0 == "bren"),
            "the loss follows its roll: {:?}",
            entries[at + 1].kind
        );
    }

    /// Core #150's Burning: the 1d4 Fire damage at a turn's start is logged as a damage roll with
    /// a key, and its `damage_taken` cites that roll (Rule 4; Copilot on table #764).
    #[test]
    fn a_burning_tick_logs_its_roll_and_the_damage_cites_it() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "zombie_yard").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("zombie_yard loads");
        };
        game.start_combat("yard").unwrap();
        let bren = game.entity("bren").unwrap();
        let zombie = game.entity("zombie").unwrap();
        let template = EffectInstanceTemplate {
            effect_id: EffectId::new("nat20_core", "effect.burning"),
            lifetime: EffectLifetimeTemplate::Permanent,
            end_condition: None,
            grapple: None,
        };
        systems::effects::add_effect_template(
            &mut game.engine,
            zombie,
            bren,
            ModifierSource::Custom("Test".into()),
            &template,
            None,
            ActionConditionResolution::Unconditional,
        );
        let entries = play_turns(&mut game, "bren", 2);
        let fire = entries
            .iter()
            .find_map(|e| match &e.kind {
                EventKind::DamageTaken {
                    target,
                    damage_type: nat20_api_contract::DamageType::Fire,
                    source_roll,
                    ..
                } if target.0 == "bren" => Some(source_roll.clone()),
                _ => None,
            })
            .expect("Bren burned at his turn's start");
        let cited = fire.expect("the fire's damage cites a roll");
        let roll = entries
            .iter()
            .find_map(|e| match &e.kind {
                EventKind::Roll {
                    roll:
                        RollView::Full {
                            id,
                            kind,
                            dice,
                            roller,
                            ..
                        },
                } if *id == cited => Some((*kind, dice.clone(), roller.0.clone())),
                _ => None,
            })
            .expect("the cited roll is logged");
        assert_eq!(roll.0, RollKind::Damage);
        assert_eq!(roll.1.first().map(|d| d.dice.as_str()), Some("1d4"));
        assert_eq!(roll.2, "bren");
        assert_eq!(
            last_hit_points(&entries, "bren"),
            Some(hit_points(&game.engine, bren)),
            "the log's last word on Bren is the engine's"
        );
    }

    /// Core #153's web: an attack on the web holding Bren damages the web, not Bren. Its roll is
    /// logged, but no `damage_taken` or `hit_points` names Bren (Copilot on table #764). Over
    /// seeds until one attack hits.
    #[test]
    fn an_attack_on_a_web_logs_its_roll_and_leaves_the_held_creature_unhurt() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "zombie_yard").unwrap();
        let mut hits = 0;
        for seed in 1..=20 {
            crate::adapter::seed_dice(seed);
            let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
                panic!("zombie_yard loads");
            };
            game.start_combat("yard").unwrap();
            for _ in 0..10 {
                let Awaiting::Action { actor } = game.awaiting() else {
                    panic!("the fight goes on");
                };
                let who = game.handle_of(actor);
                if who == "bren" {
                    break;
                }
                game.end_turn(&who).unwrap();
            }
            let bren = game.entity("bren").unwrap();
            let zombie = game.entity("zombie").unwrap();
            let template = EffectInstanceTemplate {
                effect_id: EffectId::new("nat20_core", "effect.monster.giant_spider_web"),
                lifetime: EffectLifetimeTemplate::Permanent,
                end_condition: None,
                grapple: None,
            };
            systems::effects::add_effect_template(
                &mut game.engine,
                zombie,
                bren,
                ModifierSource::Custom("Test".into()),
                &template,
                None,
                ActionConditionResolution::Unconditional,
            );
            game.take_entries();
            let before = hit_points(&game.engine, bren);
            let (options, _) = game.legal_actions("bren").unwrap();
            let option = options
                .iter()
                .find(|o| {
                    o.option_id.0.starts_with("attack_web")
                        && o.targets.iter().any(|t| t.handle.0 == "bren")
                })
                .unwrap_or_else(|| panic!("Bren may attack the web on him: {options:?}"));
            let id = option.option_id.0.clone();
            game.submit("bren", &id, &["bren".to_owned()], None, None)
                .unwrap();
            let batch = game.take_entries();
            assert_eq!(hit_points(&game.engine, bren), before, "seed {seed}");
            assert!(
                !batch.iter().any(|e| matches!(&e.kind,
                    EventKind::DamageTaken { target, .. } | EventKind::HitPoints { target, .. }
                        if target.0 == "bren")),
                "seed {seed}: the web's damage is not Bren's: {batch:?}"
            );
            if batch.iter().any(|e| {
                matches!(&e.kind, EventKind::Roll { roll: RollView::Full { kind: RollKind::Damage, id, .. } }
                    if id.0.starts_with('#'))
            }) {
                hits += 1;
            }
        }
        assert!(hits > 0, "some seed hits the web and logs its damage roll");
    }

    /// Core #154's Death Glare: a failed save drops Bren, at 20 Hit Points or fewer, to 0. The
    /// log says the fall once (Copilot on table #764). Over seeds until one save fails.
    #[test]
    fn a_death_glare_drop_to_zero_logs_one_fall() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "hag_yard").unwrap();
        let mut drops = 0;
        for seed in 1..=20 {
            crate::adapter::seed_dice(seed);
            let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
                panic!("hag_yard loads");
            };
            game.start_combat("yard").unwrap();
            let bren = game.entity("bren").unwrap();
            let hag = game.entity("hag").unwrap();
            let mut entries = game.take_entries();
            for _ in 0..10 {
                let Awaiting::Action { actor } = game.awaiting() else {
                    panic!("the fight goes on");
                };
                let who = game.handle_of(actor);
                if who == "hag" {
                    break;
                }
                game.end_turn(&who).unwrap();
                entries.extend(game.take_entries());
            }
            // Death Glare drops a Frightened creature at 20 Hit Points or fewer;
            // the pregen starts within it, so no Hit Points are set by hand.
            let (current, _, _) = hit_points(&game.engine, bren);
            assert!(
                current > 0 && current <= 20,
                "bren starts within the glare's reach"
            );
            let template = EffectInstanceTemplate {
                effect_id: EffectId::new("nat20_core", "effect.condition.frightened"),
                lifetime: EffectLifetimeTemplate::Permanent,
                end_condition: None,
                grapple: None,
            };
            systems::effects::add_effect_template(
                &mut game.engine,
                hag,
                bren,
                ModifierSource::Custom("Test".into()),
                &template,
                None,
                ActionConditionResolution::Unconditional,
            );
            let (options, _) = game.legal_actions("hag").unwrap();
            let glare = options
                .iter()
                .find(|o| o.option_id.0.contains("death_glare"))
                .unwrap_or_else(|| panic!("the hag may glare: {options:?}"));
            let id = glare.option_id.0.clone();
            game.submit("hag", &id, &["bren".to_owned()], None, None)
                .unwrap();
            let batch = game.take_entries();
            if hit_points(&game.engine, bren).0 > 0 {
                continue;
            }
            drops += 1;
            let falls = batch
                .iter()
                .filter(|e| matches!(&e.kind, EventKind::LifeState { target, .. } if target.0 == "bren"))
                .count();
            assert_eq!(falls, 1, "seed {seed}: one fall: {batch:?}");
            assert_eq!(
                last_hit_points(&batch, "bren").map(|(hp, _, _)| hp),
                Some(0),
                "seed {seed}"
            );
        }
        assert!(drops > 0, "some seed fails the save");
    }

    /// Frightened holds out of a fight too (Copilot on table #757): a Frightened Bren may not
    /// walk closer to the Lion that frightened him while exploring, and may walk away.
    #[test]
    fn a_frightened_hero_exploring_may_not_walk_closer_to_the_source() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "lion_flight").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("lion_flight loads");
        };
        let bren = game.entity("bren").unwrap();
        let lion = game.entity("lion").unwrap();
        let template = EffectInstanceTemplate {
            effect_id: EffectId::new("nat20_core", "effect.condition.frightened"),
            lifetime: EffectLifetimeTemplate::Permanent,
            end_condition: None,
            grapple: None,
        };
        systems::effects::add_effect_template(
            &mut game.engine,
            lion,
            bren,
            ModifierSource::Custom("Test".into()),
            &template,
            None,
            ActionConditionResolution::Unconditional,
        );
        let point = |x_ft| MoveTarget::Point {
            point: PointFt {
                x_ft,
                y_ft: 0.0,
                z_ft: 0.0,
            },
        };
        let refused = game
            .move_to("bren", &point(15.0), false)
            .expect_err("a walk toward the lion is refused");
        assert_eq!(refused.reason, Some(RejectReason::ConditionPrevents));
        game.move_to("bren", &point(-15.0), false)
            .expect("a walk away from the lion goes");
    }

    /// Rule T1 (MON-25): a scripted Constrictor Snake takes its Constrict, at most once a turn,
    /// until it holds the hero; then it bites the hero it holds instead.
    #[test]
    fn a_scripted_constrictor_snake_holds_a_hero() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "snake_coil").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("snake_coil loads");
        };
        game.start_combat("coil").unwrap();
        let snake = game.entity("snake").unwrap();
        let bren = game.entity("bren").unwrap();
        let mut entries = game.take_entries();
        for _ in 0..10 {
            if conditions::held_by(&game.engine, bren, snake) {
                break;
            }
            entries.extend(play_turns(&mut game, "snake", 1));
        }
        assert!(
            conditions::held_by(&game.engine, bren, snake),
            "the snake holds Bren"
        );
        let turns = actions_by_turn(&entries, "snake");
        assert!(!turns.is_empty());
        for turn in &turns {
            let constricts = turn
                .iter()
                .filter(|(id, _)| id.contains("constrictor_snake_constrict"))
                .count();
            assert_eq!(
                constricts, 1,
                "one Constrict a turn until it holds: {turn:?}"
            );
        }
        // Held now: the next turn the snake bites Bren rather than constrict him again.
        let done = turns.len();
        let more = play_turns(&mut game, "snake", 1);
        let next = actions_by_turn(&more, "snake");
        let turn = next
            .first()
            .unwrap_or_else(|| panic!("the snake took turn {done}"));
        assert!(
            turn.iter()
                .all(|(id, _)| !id.contains("constrictor_snake_constrict")),
            "no Constrict at a held hero: {turn:?}"
        );
        assert!(
            turn.iter()
                .any(|(_, targets)| targets == &["bren".to_string()]),
            "the snake bites Bren: {turn:?}"
        );
    }

    /// Rule T1 (MON-25): a scripted Lion roars once at a hero in range, and rends a hero already
    /// Frightened instead of roaring at him again.
    #[test]
    fn a_scripted_lion_roars_once_then_rends_a_frightened_hero() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "lion_den").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("lion_den loads");
        };
        game.start_combat("den").unwrap();
        let bren = game.entity("bren").unwrap();
        let entries = play_turns(&mut game, "lion", 1);
        let turns = actions_by_turn(&entries, "lion");
        assert_eq!(
            turns.first().map(Vec::as_slice),
            Some(&[("monster/lion_roar".to_string(), vec!["bren".to_string()])][..]),
            "the lion's first turn is one Roar at Bren"
        );

        let frightened = EffectId::new("nat20_core", "effect.condition.frightened");
        let source = ModifierSource::Custom("Test".into());
        systems::effects::add_permanent_effect(
            &mut game.engine,
            bren,
            frightened.clone(),
            &source,
            None,
        );
        assert!(systems::effects::has_effect(
            &game.engine,
            bren,
            &frightened
        ));
        let more = play_turns(&mut game, "lion", 1);
        let turns = actions_by_turn(&more, "lion");
        let turn = turns.first().expect("the lion took a second turn");
        assert!(
            turn.iter().all(|(id, _)| !id.contains("lion_roar")),
            "no Roar at a Frightened hero: {turn:?}"
        );
        assert!(
            turn.iter().any(
                |(id, targets)| id.contains("melee_attack") && targets == &["bren".to_string()]
            ),
            "the lion rends Bren: {turn:?}"
        );
    }

    /// Rule T1 (MON-25): a scripted Lion does not roar at a party-side Knight, whose block is
    /// immune to Frightened, the only creature in the Roar's range; it rends the Knight.
    #[test]
    fn a_scripted_lion_does_not_roar_at_a_block_immune_to_frightened() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "lion_knight").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("lion_knight loads");
        };
        game.start_combat("den").unwrap();
        let knight = game.entity("knight").unwrap();
        let entries = play_turns(&mut game, "lion", 2);
        let turns = actions_by_turn(&entries, "lion");
        assert_eq!(turns.len(), 2, "the lion took two turns");
        for turn in &turns {
            assert!(
                turn.iter().all(|(id, _)| !id.contains("lion_roar")),
                "no Roar at an immune Knight: {turn:?}"
            );
        }
        assert!(
            turns
                .iter()
                .flatten()
                .any(|(id, targets)| id.contains("melee_attack")
                    && targets == &["knight".to_string()]),
            "the lion rends the Knight: {turns:?}"
        );
        let frightened = EffectId::new("nat20_core", "effect.condition.frightened");
        assert!(!systems::effects::has_effect(
            &game.engine,
            knight,
            &frightened
        ));
    }

    /// A creature whose Speed is 0 can't stand up (SRD 5.2.1, Prone), so it stays Prone when the
    /// fight ends, while a Prone creature that can move stands.
    #[test]
    fn a_prone_creature_at_speed_0_stays_prone_when_the_fight_ends() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "prone_yard").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("prone_yard loads");
        };
        let prone = EffectId::new("nat20_core", PRONE);
        let paralyzed = EffectId::new("nat20_core", "effect.condition.paralyzed");
        let source = ModifierSource::Custom("Test".into());
        let held = game.entity("goblin_a").unwrap();
        let free = game.entity("goblin_b").unwrap();
        for entity in [held, free] {
            systems::effects::add_permanent_effect(
                &mut game.engine,
                entity,
                prone.clone(),
                &source,
                None,
            );
        }
        systems::effects::add_permanent_effect(&mut game.engine, held, paralyzed, &source, None);

        game.stand_up();

        assert!(systems::effects::has_effect(&game.engine, held, &prone));
        assert!(!systems::effects::has_effect(&game.engine, free, &prone));
    }

    /// A spent Recharge action's d6 at its monster's turn start (core #138) is logged as a
    /// `recharge` roll in DM view only, right after that `turn_start` (CON-71, protocol.md §6).
    /// Teleport is spent here directly: the wire does not offer it yet (CON-71's Status).
    #[test]
    fn a_recharge_roll_is_logged_dm_only_after_the_monsters_turn_start() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "blink_glade").unwrap();
        // With seed 1 the dog acts first.
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("blink_glade loads");
        };
        game.start_combat("glade").unwrap();
        let dog = game.entity("dog").unwrap();
        let teleport = ActionId::new("nat20_core", "action.monster.blink_dog_teleport");
        systems::actions::set_cooldown(
            &mut game.engine.world,
            dog,
            &teleport,
            RechargeRule::Roll(4),
        );
        game.take_entries();
        game.end_turn("dog").unwrap();
        game.end_turn("bren").unwrap();
        let entries = game.take_entries();
        let at = entries
            .iter()
            .position(|e| {
                matches!(
                    &e.kind,
                    EventKind::Roll {
                        roll: RollView::Full {
                            kind: RollKind::Recharge,
                            ..
                        }
                    }
                )
            })
            .expect("the dog's turn start rolls its recharge");
        assert!(
            matches!(&entries[at - 1].kind, EventKind::TurnStart { actor } if actor.0 == "dog")
        );
        assert_eq!(entries[at].visibility, Visibility::Dm);
        let EventKind::Roll {
            roll:
                RollView::Full {
                    roller,
                    dice,
                    against,
                    outcome,
                    total,
                    ..
                },
        } = &entries[at].kind
        else {
            unreachable!()
        };
        assert_eq!(roller.0, "dog");
        assert_eq!(dice[0].dice, "1d6");
        assert_eq!(against.as_ref().map(|a| a.value), Some(4));
        let back = *total >= 4;
        assert_eq!(
            *outcome,
            if back {
                RollOutcome::Success
            } else {
                RollOutcome::Failure
            }
        );
        let cooldowns = game.engine.world.get::<&ActionCooldownMap>(dog).unwrap();
        assert_eq!(cooldowns.contains_key(&teleport), !back);
    }

    /// `crowded_yard` in combat with Bren to act first: Bren at 0, Maren 30 feet west, a goblin
    /// 60 feet west.
    fn crowded_yard() -> Game {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "crowded_yard").unwrap();
        let start = |seed| {
            crate::adapter::seed_dice(seed);
            let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
                panic!("crowded_yard loads");
            };
            game.start_combat("yard_fight").unwrap();
            game
        };
        let seed = (1..50)
            .find(|seed| {
                let game = start(*seed);
                game.require_action_prompt(game.entity("bren").unwrap())
                    .is_ok()
            })
            .expect("some seed gives Bren the first turn");
        start(seed)
    }

    /// A partial move whose movement runs out in an ally's space stops short of the ally, at
    /// the last free spot along the straight walk, instead of not moving at all (Copilot on
    /// table #154): a straight walk's only corners are its two ends.
    #[test]
    fn a_partial_move_that_runs_out_in_an_allys_space_stops_before_it() {
        let mut game = crowded_yard();
        let far = MoveTarget::Point {
            point: PointFt {
                x_ft: -40.0,
                y_ft: 0.0,
                z_ft: 0.0,
            },
        };

        let (_, _, reached, taken) = game.move_to("bren", &far, true).unwrap();

        assert!(!reached);
        assert!(!taken, "the movement ran out, nobody stands at the point");

        // The movement runs out short of a point where the goblin stands: still the movement's
        // case, not `taken`.
        let mut game = crowded_yard();
        let at_goblin = MoveTarget::Point {
            point: PointFt {
                x_ft: -60.0,
                y_ft: 0.0,
                z_ft: 0.0,
            },
        };
        let (_, _, reached, taken) = game.move_to("bren", &at_goblin, true).unwrap();
        assert!(!reached && !taken);
        let bren = game.entity("bren").unwrap();
        let landed = systems::geometry::get_foot_position(&game.engine.world, bren).unwrap();
        let x_ft = from_core_point(landed).x_ft;
        assert!(
            x_ft < -15.0 && x_ft > -30.0,
            "Bren stops short of Maren, at {x_ft} ft"
        );
    }

    /// A move to a point where a creature stands ends on the last free spot before it, in
    /// combat and in explore mode, and says the point wasn't reached (ENG-21).
    #[test]
    fn a_move_to_a_point_where_a_creature_stands_ends_on_the_last_free_spot() {
        let to_maren = MoveTarget::Point {
            point: PointFt {
                x_ft: -30.0,
                y_ft: 0.0,
                z_ft: 0.0,
            },
        };
        let mut fight = crowded_yard();
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "crowded_yard").unwrap();
        let Ok(mut explore) = Game::load(None, &scene, &[], &[]) else {
            panic!("crowded_yard loads");
        };
        for game in [&mut fight, &mut explore] {
            let (moved_ft, _, reached, taken) = game.move_to("bren", &to_maren, false).unwrap();

            assert!(!reached && taken);
            let bren = game.entity("bren").unwrap();
            let landed = systems::geometry::get_foot_position(&game.engine.world, bren).unwrap();
            assert!(systems::movement::is_free_spot(&game.engine, bren, &landed));
            let x_ft = from_core_point(landed).x_ft;
            assert!(
                x_ft > -30.0 && x_ft < -20.0,
                "Bren stops just short of Maren, at {x_ft} ft"
            );
            assert!(
                (moved_ft + x_ft).abs() < 0.5,
                "moved_ft {moved_ft} is the walk to {x_ft} ft"
            );
        }

        // Standing next to Maren, Bren has no free spot on the way into her space: nothing
        // moves and the move is refused as having no route.
        let Err(refused) = explore.move_to("bren", &to_maren, false) else {
            panic!("a move with no free spot on the way is refused");
        };
        assert_eq!(refused.reason, Some(RejectReason::NoPath));
    }

    /// A partial move towards a creature out of range, whose movement runs out in an ally's
    /// space, ends where core cut it back to a free spot, and says the creature wasn't reached
    /// (Copilot on table #154).
    #[test]
    fn a_partial_move_that_ends_short_of_a_creature_did_not_reach_it() {
        let mut game = crowded_yard();
        let goblin = MoveTarget::Creature {
            handle: Handle("goblin_a".to_owned()),
        };

        let (_, _, reached, taken) = game.move_to("bren", &goblin, true).unwrap();

        assert!(!reached);
        assert!(!taken, "the movement ran out short of the goblin");
        let bren = game.entity("bren").unwrap();
        let landed = systems::geometry::get_foot_position(&game.engine.world, bren).unwrap();
        let x_ft = from_core_point(landed).x_ft;
        assert!(
            x_ft < -15.0 && x_ft > -30.0,
            "Bren walked towards the goblin and stopped short of Maren, at {x_ft} ft"
        );
    }

    fn at_ft(x_ft: f32, y_ft: f32) -> Point3<f32> {
        to_core_point(PointFt {
            x_ft,
            y_ft,
            z_ft: 0.0,
        })
    }

    /// A Bloodied goblin next to Bren with Maren 30 feet behind it: running straight away from
    /// Bren ends beside Maren (Copilot on table #78), so the retreat runs from both of them and
    /// takes the first way that ends out of everyone's reach.
    #[test]
    fn a_retreat_ends_out_of_every_hostile_creatures_reach() {
        let bren = at_ft(0.0, 0.0);
        let goblin = at_ft(-5.0, 0.0);
        let maren = at_ft(-35.0, 5.0);
        let step = 30.0 * METERS_PER_FOOT;

        let only_from_bren = retreat_direction(goblin, bren, &[bren]).unwrap();
        let old_end = retreat_goals(goblin, only_from_bren, step)[0];
        assert!(!out_of_reach(old_end, &[bren, maren]));

        let hostiles = [bren, maren];
        let away = retreat_direction(goblin, bren, &hostiles).unwrap();
        let end = retreat_goals(goblin, away, step)
            .into_iter()
            .find(|goal| out_of_reach(*goal, &hostiles))
            .expect("some retreat clears both");
        assert!(out_of_reach(end, &hostiles));
    }

    /// Plays client turns until it is `handle`'s turn, ending everyone else's.
    fn to_turn_of(game: &mut Game, handle: &str, entries: &mut Vec<Pending>) {
        for _ in 0..10 {
            let Awaiting::Action { actor } = game.awaiting() else {
                panic!("the fight goes on");
            };
            let who = game.handle_of(actor);
            if who == handle {
                return;
            }
            game.end_turn(&who).unwrap();
            entries.extend(game.take_entries());
        }
        panic!("{handle}'s turn comes");
    }

    /// What a test reads of a logged roll: kind, roller, target, dice, id and visibility.
    type LoggedRoll = (
        RollKind,
        String,
        Option<String>,
        Vec<String>,
        String,
        Visibility,
    );

    /// The `(kind, roller, target, dice, id, visibility)` of the roll labelled `label` in
    /// `entries`.
    fn roll_labelled(entries: &[Pending], label: &str) -> Option<LoggedRoll> {
        entries.iter().find_map(|e| match &e.kind {
            EventKind::Roll {
                roll:
                    RollView::Full {
                        kind,
                        label: l,
                        roller,
                        target,
                        dice,
                        id,
                        ..
                    },
            } if l == label => Some((
                *kind,
                roller.0.clone(),
                target.as_ref().map(|t| t.0.clone()),
                dice.iter().map(|d| d.dice.clone()).collect(),
                id.0.clone(),
                e.visibility.clone(),
            )),
            _ => None,
        })
    }

    /// Codex review, finding 8: the Shadow's Draining Swipe decreases Bren's Strength by 1d4.
    /// The 1d4 is logged with a key, the Shadow as roller and Bren as target; a drain to
    /// Strength 0 kills him, and the log then says his Hit Points are 0 and that he fell, once.
    /// He dies holding Temporary Hit Points, which core drops with his life, so the log's last
    /// numbers are the engine's, Temporary Hit Points at 0 too (Copilot on table #773).
    /// Over seeds until one swipe hits.
    #[test]
    fn a_shadow_drain_logs_its_roll_and_a_drain_to_zero_kills() {
        use nat20_core::components::{
            ability::Ability, health::hit_points::TemporaryHitPoints, modifier::KeyedFlatModifiable,
        };
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "shadow_yard").unwrap();
        let mut hits = 0;
        for seed in 1..=20 {
            crate::adapter::seed_dice(seed);
            let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
                panic!("shadow_yard loads");
            };
            game.start_combat("yard").unwrap();
            let bren = game.entity("bren").unwrap();
            let mut entries = game.take_entries();
            to_turn_of(&mut game, "shadow", &mut entries);
            // Strength 1: any drain takes it to 0.
            {
                let mut scores = game
                    .engine
                    .world
                    .get::<&mut nat20_core::components::ability::AbilityScoreMap>(bren)
                    .unwrap();
                let strength = scores.total(&Ability::Strength);
                scores.add_modifier(
                    &Ability::Strength,
                    ModifierSource::Custom("Test".into()),
                    1 - strength,
                );
            }
            // More Temporary Hit Points than the swipe's damage, so some are left when he dies.
            // The fighter has no source of them; the batch's end brings the tracker to them.
            game.engine
                .world
                .get::<&mut HitPoints>(bren)
                .unwrap()
                .set_temp(TemporaryHitPoints::new(
                    50,
                    &ModifierSource::Custom("Test".into()),
                ));
            game.drain();
            game.take_entries();
            assert_eq!(game.hp.get(&bren).map(|hp| hp.2), Some(50));
            let (options, _) = game.legal_actions("shadow").unwrap();
            let swipe = options
                .iter()
                .find(|o| {
                    o.option_id.0.contains("draining_swipe")
                        && o.targets.iter().any(|t| t.handle.0 == "bren")
                })
                .unwrap_or_else(|| panic!("the shadow may swipe at Bren: {options:?}"));
            let id = swipe.option_id.0.clone();
            game.submit("shadow", &id, &["bren".to_owned()], None, None)
                .unwrap();
            let batch = game.take_entries();
            let Some((kind, roller, target, dice, key, visibility)) =
                roll_labelled(&batch, "strength drained")
            else {
                continue;
            };
            hits += 1;
            assert_eq!(kind, RollKind::Damage, "seed {seed}");
            assert_eq!(roller, "shadow");
            assert_eq!(target.as_deref(), Some("bren"));
            assert_eq!(dice, vec!["1d4".to_owned()]);
            assert!(key.starts_with('#'), "the roll has a key: {key}");
            assert_eq!(visibility, Visibility::Public);
            assert!(!systems::health::is_alive(&game.engine.world, bren));
            let (_, max, _) = hit_points(&game.engine, bren);
            assert_eq!(hit_points(&game.engine, bren), (0, max, 0));
            assert_eq!(
                last_hit_points(&batch, "bren"),
                Some((0, max, 0)),
                "seed {seed}: the log says Bren is at 0, with no Temporary Hit Points: {batch:?}"
            );
            let falls = batch
                .iter()
                .filter(|e| matches!(&e.kind, EventKind::LifeState { target, .. } if target.0 == "bren"))
                .count();
            assert_eq!(falls, 1, "seed {seed}: one fall: {batch:?}");
        }
        assert!(hits > 0, "some seed's swipe hits");
    }

    /// Codex review, finding 9: a decreased Hit Point maximum is logged at both new numbers,
    /// as the engine has them. A Death Dog bites Bren until a failed save while he is already
    /// Poisoned decreases his maximum by its own 1d10: that roll is logged with a key, the dog as
    /// roller and Bren as target, and the maximum falls by its total. A Wight's Life Drain lowers
    /// the maximum by the damage it dealt, with no roll of its own. Both drive the engine over
    /// seeds (Copilot on table #773).
    #[test]
    fn a_hit_point_maximum_decrease_logs_its_roll_and_both_numbers() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let label = "hit point maximum decreased";

        let scene = scene::read(&data, "dog_yard").unwrap();
        let mut by_die = 0;
        for seed in 1..=30 {
            crate::adapter::seed_dice(seed);
            let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
                panic!("dog_yard loads");
            };
            game.start_combat("yard").unwrap();
            let bren = game.entity("bren").unwrap();
            let mut entries = game.take_entries();
            'fight: for _ in 0..6 {
                if game.winner.is_some() {
                    break;
                }
                to_turn_of(&mut game, "dog", &mut entries);
                for _ in 0..2 {
                    let Some(bite) = option_on(&mut game, "dog", "bite", "bren") else {
                        break;
                    };
                    let before = hit_points(&game.engine, bren);
                    game.submit("dog", &bite, &["bren".to_owned()], None, None)
                        .unwrap();
                    let batch = game.take_entries();
                    let after = hit_points(&game.engine, bren);
                    if let Some((kind, roller, target, dice, key, _)) = roll_labelled(&batch, label)
                    {
                        by_die += 1;
                        assert_eq!(kind, RollKind::Damage, "seed {seed}");
                        assert_eq!((roller.as_str(), target.as_deref()), ("dog", Some("bren")));
                        assert_eq!(dice, vec!["1d10".to_owned()]);
                        assert!(key.starts_with('#'), "{key}");
                        let total = u32::try_from(roll_total(&batch, label).unwrap()).unwrap();
                        assert_eq!(
                            after.1,
                            before.1.saturating_sub(total),
                            "seed {seed}: the maximum falls by the 1d10: {batch:?}"
                        );
                        assert_eq!(
                            last_hit_points(&batch, "bren"),
                            Some(after),
                            "seed {seed}: the log ends on the engine's numbers: {batch:?}"
                        );
                        break 'fight;
                    }
                    assert_eq!(after.1, before.1, "seed {seed}: no die, no decrease");
                    if game.winner.is_some() {
                        break 'fight;
                    }
                }
                game.end_turn("dog").unwrap();
                entries.extend(game.take_entries());
            }
        }
        assert!(
            by_die > 0,
            "some seed's second failed save decreases the maximum"
        );

        let scene = scene::read(&data, "wight_yard").unwrap();
        let mut by_damage = 0;
        for seed in 1..=20 {
            crate::adapter::seed_dice(seed);
            let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
                panic!("wight_yard loads");
            };
            game.start_combat("yard").unwrap();
            let bren = game.entity("bren").unwrap();
            let mut entries = game.take_entries();
            to_turn_of(&mut game, "wight", &mut entries);
            let drain = option_on(&mut game, "wight", "life_drain", "bren")
                .expect("the wight may drain Bren");
            let before = hit_points(&game.engine, bren);
            game.submit("wight", &drain, &["bren".to_owned()], None, None)
                .unwrap();
            let batch = game.take_entries();
            let after = hit_points(&game.engine, bren);
            if after.1 == before.1 {
                continue;
            }
            by_damage += 1;
            assert!(
                roll_labelled(&batch, label).is_none(),
                "seed {seed}: a decrease by damage taken logs no roll of its own: {batch:?}"
            );
            if after.0 > 0 {
                assert_eq!(
                    before.1 - after.1,
                    before.0 - after.0,
                    "seed {seed}: the maximum falls by the damage taken"
                );
            }
            assert_eq!(
                last_hit_points(&batch, "bren"),
                Some(after),
                "seed {seed}: the log ends on the engine's numbers: {batch:?}"
            );
        }
        assert!(by_damage > 0, "some seed's save against Life Drain fails");
    }

    /// The id of `actor`'s legal option whose id contains `part` and that may target `target`.
    fn option_on(game: &mut Game, actor: &str, part: &str, target: &str) -> Option<String> {
        let (options, _) = game.legal_actions(actor).ok()?;
        options
            .iter()
            .find(|o| {
                o.option_id.0.contains(part) && o.targets.iter().any(|t| t.handle.0 == target)
            })
            .map(|o| o.option_id.0.clone())
    }

    /// The total of the roll labelled `label` in `entries`.
    fn roll_total(entries: &[Pending], label: &str) -> Option<i32> {
        entries.iter().find_map(|e| match &e.kind {
            EventKind::Roll {
                roll: RollView::Full {
                    label: l, total, ..
                },
            } if l == label => Some(*total),
            _ => None,
        })
    }

    /// The DC origin of a roll labelled `label` by `roller`, in the DM's entries.
    fn dc_source_of(entries: &[Pending], kind: RollKind, roller: &str) -> Option<DcSource> {
        entries.iter().find_map(|e| match &e.kind {
            EventKind::Roll {
                roll:
                    RollView::Full {
                        kind: k,
                        roller: r,
                        dc_source,
                        ..
                    },
            } if *k == kind && r.0 == roller => *dc_source,
            _ => None,
        })
    }

    /// Codex review, finding 34: a monster's save DC is its stat block's, though core builds the
    /// Hell Hound's Fire Breath (8 + Constitution + Proficiency) as it builds a spell save DC;
    /// an Escape's DC is the grapple's, which a stat block states.
    #[test]
    fn a_monster_save_and_an_escape_cite_the_stat_block() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "hound_yard").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("hound_yard loads");
        };
        game.start_combat("yard").unwrap();
        let mut entries = game.take_entries();
        to_turn_of(&mut game, "hound", &mut entries);
        let aim = nat20_api_contract::Aim::Creature {
            handle: Handle("bren".to_owned()),
        };
        game.submit(
            "hound",
            "monster/hell_hound_fire_breath",
            &[],
            Some(&aim),
            None,
        )
        .unwrap();
        let batch = game.take_entries();
        assert_eq!(
            dc_source_of(&batch, RollKind::SavingThrow, "bren"),
            Some(DcSource::StatBlock),
            "{batch:?}"
        );

        let scene = scene::read(&data, "shadow_yard").unwrap();
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("shadow_yard loads");
        };
        game.start_combat("yard").unwrap();
        let mut entries = game.take_entries();
        to_turn_of(&mut game, "bren", &mut entries);
        let bren = game.entity("bren").unwrap();
        let shadow = game.entity("shadow").unwrap();
        let template = EffectInstanceTemplate {
            effect_id: systems::grapple::grappled(),
            lifetime: EffectLifetimeTemplate::Permanent,
            end_condition: None,
            grapple: Some(serde_json::from_value(serde_json::json!({ "escape_dc": 13 })).unwrap()),
        };
        systems::effects::add_effect_template(
            &mut game.engine,
            shadow,
            bren,
            ModifierSource::Custom("Test".into()),
            &template,
            None,
            ActionConditionResolution::Unconditional,
        );
        game.take_entries();
        // Escape targets the grappler (core #160, ENG-71): the option lists the Shadow, and sent
        // without a target, it goes to the one grappler that holds Bren.
        let (options, _) = game.legal_actions("bren").unwrap();
        let escape = options
            .iter()
            .find(|o| o.option_id.0 == "escape")
            .expect("a grappled Bren can Escape");
        assert_eq!(escape.max_targets, 1, "{escape:?}");
        assert_eq!(
            escape
                .targets
                .iter()
                .map(|t| t.handle.0.as_str())
                .collect::<Vec<_>>(),
            ["shadow"],
        );
        game.submit("bren", "escape", &[], None, Some("escape/athletics"))
            .unwrap();
        let batch = game.take_entries();
        assert_eq!(
            dc_source_of(&batch, RollKind::SkillCheck, "bren"),
            Some(DcSource::StatBlock),
            "{batch:?}"
        );
    }

    /// ENG-71 (core #160): held by two grapplers, Bren names whose hold to break. Without a
    /// target the Escape is refused; aimed at one Shadow, it breaks that hold only, against that
    /// grapple's DC, and the other Shadow still holds him.
    #[test]
    fn an_escape_held_by_two_breaks_one_hold() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "two_holds").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("two_holds loads");
        };
        game.start_combat("yard").unwrap();
        let mut entries = game.take_entries();
        to_turn_of(&mut game, "bren", &mut entries);
        let bren = game.entity("bren").unwrap();
        let shadow_a = game.entity("shadow_a").unwrap();
        let shadow_b = game.entity("shadow_b").unwrap();
        // Shadow A's hold is DC 1, Shadow B's DC 30: the check against A's succeeds, and B's
        // would never.
        for (grappler, dc) in [(shadow_a, 1), (shadow_b, 30)] {
            let template = EffectInstanceTemplate {
                effect_id: systems::grapple::grappled(),
                lifetime: EffectLifetimeTemplate::Permanent,
                end_condition: None,
                grapple: Some(
                    serde_json::from_value(serde_json::json!({ "escape_dc": dc })).unwrap(),
                ),
            };
            systems::effects::add_effect_template(
                &mut game.engine,
                grappler,
                bren,
                ModifierSource::Custom("Test".into()),
                &template,
                None,
                ActionConditionResolution::Unconditional,
            );
        }
        game.take_entries();
        let (options, _) = game.legal_actions("bren").unwrap();
        let escape = options
            .iter()
            .find(|o| o.option_id.0 == "escape")
            .expect("a grappled Bren can Escape");
        let mut targets: Vec<&str> = escape.targets.iter().map(|t| t.handle.0.as_str()).collect();
        targets.sort_unstable();
        assert_eq!(targets, ["shadow_a", "shadow_b"], "{escape:?}");

        let refused = game
            .submit("bren", "escape", &[], None, Some("escape/athletics"))
            .expect_err("held by two, an Escape without a target is refused");
        assert_eq!(refused.reason, Some(RejectReason::NeedsTarget));

        game.submit(
            "bren",
            "escape",
            &["shadow_a".to_owned()],
            None,
            Some("escape/athletics"),
        )
        .unwrap();
        let batch = game.take_entries();
        assert_eq!(
            dc_source_of(&batch, RollKind::SkillCheck, "bren"),
            Some(DcSource::StatBlock),
            "{batch:?}"
        );
        assert_eq!(
            systems::grapple::grapplers(&game.engine, bren),
            vec![shadow_b],
            "Shadow A's hold is broken, Shadow B's stays"
        );
    }

    /// Copilot on table #838: out of combat (a fight the scene ended, a hold that outlasted
    /// it), a target-less Escape held by two is refused before any turn starts, and an Escape
    /// named at a hostile grappler is not taken for starting a fight.
    #[test]
    fn an_escape_out_of_combat_reaches_a_hostile_grappler() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "two_holds").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("two_holds loads");
        };
        let bren = game.entity("bren").unwrap();
        let shadow_a = game.entity("shadow_a").unwrap();
        let shadow_b = game.entity("shadow_b").unwrap();
        for (grappler, dc) in [(shadow_a, 1), (shadow_b, 30)] {
            let template = EffectInstanceTemplate {
                effect_id: systems::grapple::grappled(),
                lifetime: EffectLifetimeTemplate::Permanent,
                end_condition: None,
                grapple: Some(
                    serde_json::from_value(serde_json::json!({ "escape_dc": dc })).unwrap(),
                ),
            };
            systems::effects::add_effect_template(
                &mut game.engine,
                grappler,
                bren,
                ModifierSource::Custom("Test".into()),
                &template,
                None,
                ActionConditionResolution::Unconditional,
            );
        }
        game.take_entries();

        let refused = game
            .explore_submit("bren", "escape", &[], None, Some("escape/athletics"))
            .expect_err("held by two, an Escape without a target is refused");
        assert_eq!(refused.reason, Some(RejectReason::NeedsTarget));
        let after_refusal = game.take_entries();
        assert!(
            after_refusal.is_empty(),
            "a refused submit starts no turn and logs nothing: {after_refusal:?}"
        );
        let both = ["shadow_a".to_owned(), "shadow_b".to_owned()];
        let refused = game
            .explore_submit("bren", "escape", &both, None, Some("escape/athletics"))
            .expect_err("an Escape names one hold");
        assert_eq!(refused.reason, Some(RejectReason::InvalidTarget));
        assert!(game.take_entries().is_empty(), "two named: no turn, no log");

        game.explore_submit(
            "bren",
            "escape",
            &["shadow_a".to_owned()],
            None,
            Some("escape/athletics"),
        )
        .expect("an Escape at a hostile grappler is no attack");
        assert_eq!(
            systems::grapple::grapplers(&game.engine, bren),
            vec![shadow_b],
            "Shadow A's hold is broken, Shadow B's stays"
        );
        game.take_entries();
        let refused = game
            .explore_submit(
                "bren",
                "escape",
                &["shadow_a".to_owned()],
                None,
                Some("escape/athletics"),
            )
            .expect_err("Shadow A no longer holds Bren");
        assert_eq!(refused.reason, Some(RejectReason::InvalidTarget));
        assert!(
            game.take_entries().is_empty(),
            "a former grappler: no turn, no log"
        );
    }

    /// Codex review, finding 35: an Ape twenty feet from Bren, out of reach of its Fists, throws
    /// its Rock (Recharge 6), an attack its gear supplies, rather than walking in to punch.
    #[test]
    fn an_ape_throws_its_rock_from_range() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "ape_rock").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
            panic!("ape_rock loads");
        };
        game.start_combat("rock").unwrap();
        let entries = play_turns(&mut game, "ape", 1);
        let turns = actions_by_turn(&entries, "ape");
        let first = turns.first().expect("the ape took a turn");
        assert!(
            first.first().is_some_and(|(id, _)| id.contains("ape_rock")),
            "the ape opens with its Rock: {turns:?}"
        );
    }

    /// Codex review, finding 36: the Chuul's Multiattack is two Pincers and Paralyzing
    /// Tentacles, the Tentacles on a creature it holds. Once a Pincer holds Bren, the policy uses
    /// the Tentacles in that same turn, at most once. Over seeds until a Pincer holds him.
    #[test]
    fn a_chuul_uses_its_tentacles_in_its_multiattack() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "chuul_hold").unwrap();
        let mut used = 0;
        for seed in 1..=20 {
            crate::adapter::seed_dice(seed);
            let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
                panic!("chuul_hold loads");
            };
            game.start_combat("hold").unwrap();
            let entries = play_turns(&mut game, "chuul", 1);
            let turns = actions_by_turn(&entries, "chuul");
            let Some(turn) = turns.first() else {
                continue;
            };
            let tentacles = turn
                .iter()
                .filter(|(id, _)| id.contains("paralyzing_tentacles"))
                .count();
            assert!(tentacles <= 1, "seed {seed}: one use: {turn:?}");
            let pincers = turn.iter().filter(|(id, _)| id.contains("pincer")).count();
            assert!(pincers <= 2, "seed {seed}: two Pincers at most: {turn:?}");
            used += tentacles;
        }
        assert!(
            used > 0,
            "some seed's Pincer holds Bren and the Tentacles follow"
        );
    }

    /// Review finding 10 on table #773: the Tentacles' repeat save cites the stat block, as the
    /// first does, at the same DC 13 (core #165 keeps the action on the repeat). Three Chuul
    /// turns over seeds 1 to 20.
    #[test]
    fn the_chuul_tentacles_repeat_save_cites_the_stat_block() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "chuul_hold").unwrap();
        let mut repeats = 0;
        for seed in 1..=20 {
            crate::adapter::seed_dice(seed);
            let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
                panic!("chuul_hold loads");
            };
            game.start_combat("hold").unwrap();
            let entries = play_turns(&mut game, "chuul", 3);
            let saves: Vec<_> = entries
                .iter()
                .filter_map(|e| match &e.kind {
                    EventKind::Roll {
                        roll:
                            RollView::Full {
                                kind: RollKind::SavingThrow,
                                roller,
                                against,
                                dc_source,
                                ..
                            },
                    } if roller.0 == "bren" => {
                        Some((against.as_ref().map(|a| a.value), *dc_source))
                    }
                    _ => None,
                })
                .collect();
            for save in &saves {
                assert_eq!(
                    *save,
                    (Some(13), Some(DcSource::StatBlock)),
                    "seed {seed}: {saves:?}"
                );
            }
            repeats += saves.len().saturating_sub(1);
        }
        assert!(
            repeats > 0,
            "some seed's Bren saves again against the Tentacles"
        );
    }

    /// Core #157's `HealingResult.prevented`: a cursed Bren (the Mummy's curse) can't regain
    /// Hit Points. A Death Dog's Bite injures him first, so the log and the engine agree on his
    /// wound (Copilot on table #773). His Second Wind's roll is still logged, but no `healed`
    /// follows it and his Hit Points stay where they were, in the engine and in the log. Over
    /// seeds until a Bite hits and leaves him up.
    #[test]
    fn healing_a_creature_that_cannot_regain_logs_the_roll_only() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "dog_yard").unwrap();
        let mut cursed = 0;
        for seed in 1..=20 {
            crate::adapter::seed_dice(seed);
            let Ok(mut game) = Game::load(None, &scene, &[], &[]) else {
                panic!("dog_yard loads");
            };
            game.start_combat("yard").unwrap();
            let bren = game.entity("bren").unwrap();
            let dog = game.entity("dog").unwrap();
            let mut entries = game.take_entries();
            to_turn_of(&mut game, "dog", &mut entries);
            let bite = option_on(&mut game, "dog", "bite", "bren").expect("the dog may bite Bren");
            game.submit("dog", &bite, &["bren".to_owned()], None, None)
                .unwrap();
            entries.extend(game.take_entries());
            if game.winner.is_some() {
                continue;
            }
            to_turn_of(&mut game, "bren", &mut entries);
            let before = hit_points(&game.engine, bren);
            if before.0 == 0 || before.0 == before.1 {
                continue;
            }
            assert_eq!(game.hp.get(&bren).copied(), Some(before), "seed {seed}");
            let template = EffectInstanceTemplate {
                effect_id: EffectId::new("nat20_core", "effect.monster.mummy_curse"),
                lifetime: EffectLifetimeTemplate::Permanent,
                end_condition: None,
                grapple: None,
            };
            systems::effects::add_effect_template(
                &mut game.engine,
                dog,
                bren,
                ModifierSource::Custom("Test".into()),
                &template,
                None,
                ActionConditionResolution::Unconditional,
            );
            game.take_entries();
            game.submit("bren", "fighter/second_wind", &[], None, None)
                .unwrap();
            let batch = game.take_entries();
            cursed += 1;
            assert!(
                batch.iter().any(|e| matches!(
                    &e.kind,
                    EventKind::Roll {
                        roll: RollView::Full {
                            kind: RollKind::Healing,
                            ..
                        }
                    }
                )),
                "seed {seed}: the healing roll is logged: {batch:?}"
            );
            assert!(
                !batch
                    .iter()
                    .any(|e| matches!(&e.kind, EventKind::Healed { .. })),
                "seed {seed}: nothing was regained: {batch:?}"
            );
            assert_eq!(hit_points(&game.engine, bren), before, "seed {seed}");
            assert_eq!(game.hp.get(&bren).copied(), Some(before), "seed {seed}");
            assert!(
                last_hit_points(&batch, "bren").is_none_or(|logged| logged == before),
                "seed {seed}: the log keeps his Hit Points: {batch:?}"
            );
        }
        assert!(cursed > 0, "some seed's Bite hits and leaves Bren up");
    }
}
