//! Conditions and lasting effects as the wire names them (API-20). Core keeps no condition list:
//! a condition is an effect named `effect.condition.<condition>`, and a creature at 0 Hit Points
//! that is not dead has the Unconscious condition (SRD 5.2.1 Rules Glossary › Unconscious).

use std::collections::HashMap;

use nat20_api_contract::{
    Binding, Bond, Compelled, Condition, ConditionSource, EffectLine, Form, Handle, InPlainSight,
    Injury,
};
use nat20_core::hecs::Entity;
use nat20_core::{
    components::{
        effects::{
            effect::{EffectInstance, EffectInstanceId, EffectLifetime},
            effect_manager::EffectManager,
            form::beast_form,
        },
        health::life_state::LifeState,
        id::{EffectId, EntityIdentifier},
        modifier::ModifierSource,
        time::TurnBoundary,
    },
    engine::{engine_state::EngineState, event::EventKindTag},
    registry::registry::MonstersRegistry,
};

use super::{game::wire_kind, names};

/// Core's effects anyone sees on a creature, with what ties it for the bound ones.
const BURNING: &str = "effect.burning";
/// Core's id of a broken leg (API-124).
const BROKEN_LEG: &str = "effect.injury.broken_leg";
/// Our overlay's id of an illness (API-125).
const SICK: &str = "effect.injury.sick";
const BOUND_WITH_ROPE: &str = "effect.item.bound_with_rope";
const BOUND_WITH_MANACLES: &str = "effect.item.bound_with_manacles";
const BINDINGS: [(&str, Bond); 2] = [
    (BOUND_WITH_ROPE, Bond::Rope),
    (BOUND_WITH_MANACLES, Bond::Manacles),
];

/// What the log last showed of one creature's conditions and effects.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub conditions: Vec<Condition>,
    /// Who laid which of them, as `sources_of` reads it.
    pub sources: Vec<ConditionSource>,
    pub effects: Vec<EffectSnap>,
    pub form: Option<FormSnap>,
    /// It lies knocked out (API-119).
    pub knocked_out: bool,
}

/// The Beast's shape a creature is in.
#[derive(Debug, Clone)]
pub struct FormSnap {
    pub form: Form,
    /// Whose turn boundary ends it, when it runs out at one.
    pub ends_at: Option<(Entity, TurnBoundary)>,
}

/// One lasting effect, with what decides where its end is logged.
#[derive(Debug, Clone)]
pub struct EffectSnap {
    pub line: EffectLine,
    /// Core's instance id: a recast replaces the instance with one that shows the same line.
    pub instance: EffectInstanceId,
    /// Core's id of the effect.
    pub effect: EffectId,
    /// Whose turn boundary ends it, when it runs out at one.
    pub ends_at: Option<(Entity, TurnBoundary)>,
    /// The spell it belongs to, when it is a spell's effect (`bless`).
    pub spell: Option<String>,
    /// Core's id of the effect, when a d20 roll uses it up (Sap, a Help): a roll it changed names
    /// it among its sources of Advantage, its dice or its modifiers.
    pub until_roll: Option<String>,
}

impl EffectSnap {
    /// Whether everyone sees it begin and end: it compels the creature, or the creature burns or
    /// has an injury.
    pub fn seen_by_all(&self) -> bool {
        self.line.compelled.is_some() || in_sight(&self.effect)
    }
}

/// Whether the effect is one anybody sees on the creature, whoever laid it.
fn in_sight(effect: &EffectId) -> bool {
    [BURNING, BROKEN_LEG, SICK].contains(&effect.id())
}

/// Core's effect for an injury a scene gives.
pub fn injury_effect(injury: Injury) -> EffectId {
    match injury {
        Injury::BrokenLeg => EffectId::new("nat20_core", BROKEN_LEG),
        Injury::Sick => EffectId::new("nat20_demo", SICK),
    }
}

/// Whether a creature has an injury a scene gave it.
pub fn injured(engine: &EngineState, entity: Entity) -> bool {
    let effects = engine.world.get::<&EffectManager>(entity);
    effects.is_ok_and(|e| {
        e.values()
            .any(|i| [BROKEN_LEG, SICK].contains(&i.effect_id.id()))
    })
}

/// The injury a scene gave it, while it lasts.
pub fn injury(engine: &EngineState, entity: Entity) -> Option<Injury> {
    let effects = engine.world.get::<&EffectManager>(entity).ok()?;
    effects.values().find_map(|i| match i.effect_id.id() {
        BROKEN_LEG => Some(Injury::BrokenLeg),
        SICK => Some(Injury::Sick),
        _ => None,
    })
}

/// Core's effect for what ties a creature up.
pub fn binding_effect(with: Bond) -> EffectId {
    match with {
        Bond::Rope => EffectId::new("nat20_core", BOUND_WITH_ROPE),
        Bond::Manacles => EffectId::new("nat20_core", BOUND_WITH_MANACLES),
    }
}

/// The creature's conditions, in the contract's order, each once.
pub fn conditions_of(engine: &EngineState, entity: Entity) -> Vec<Condition> {
    let world = &engine.world;
    let mut out: Vec<Condition> = Vec::new();
    if let Ok(effects) = world.get::<&EffectManager>(entity) {
        for instance in effects.values() {
            if let Some(condition) = condition_of(instance) {
                out.push(condition);
            }
        }
    }
    if let Ok(state) = world.get::<&LifeState>(entity)
        && matches!(*state, LifeState::Unconscious(_) | LifeState::Stable)
    {
        out.push(Condition::Unconscious);
    }
    out.sort_by_key(|c| *c as u8);
    out.dedup();
    out
}

/// What anyone who looks at the creature sees on it (API-118, API-124): that it burns, what it is
/// tied with, then that its leg is broken or that it is ill.
pub fn in_plain_sight(
    engine: &EngineState,
    entity: Entity,
    handles: &HashMap<Entity, String>,
) -> Vec<InPlainSight> {
    let world = &engine.world;
    let Ok(effects) = world.get::<&EffectManager>(entity) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if effects.values().any(|i| i.effect_id.id() == BURNING) {
        out.push(InPlainSight::Burning);
    }
    let broken_leg = effects.values().any(|i| i.effect_id.id() == BROKEN_LEG);
    let sick = effects.values().any(|i| i.effect_id.id() == SICK);
    drop(effects);
    if let Some(Binding { by, with }) = binding(engine, entity, handles) {
        out.push(InPlainSight::Bound { by, with });
    }
    if broken_leg {
        out.push(InPlainSight::BrokenLeg);
    }
    if sick {
        out.push(InPlainSight::Sick);
    }
    out
}

/// Who tied the creature up and with what, if anyone did; a rope before manacles
/// when both hold it.
pub fn binding(
    engine: &EngineState,
    entity: Entity,
    handles: &HashMap<Entity, String>,
) -> Option<Binding> {
    let world = &engine.world;
    let effects = world.get::<&EffectManager>(entity).ok()?;
    BINDINGS.iter().find_map(|(id, with)| {
        let instance = effects.values().find(|i| i.effect_id.id() == *id)?;
        // One its scene found tied by nobody it has is not said to have tied itself (API-126).
        let by = instance.applier(world).filter(|e| *e != entity);
        let by = by.and_then(|e| handles.get(&e));
        Some(Binding {
            by: by.cloned().map(Handle),
            with: *with,
        })
    })
}

/// Who laid each of the creature's Grappled, Frightened and Charmed conditions (CON-71): the
/// applier of each such condition instance that a creature of the scene laid and that is still in
/// the world, as core keeps it (the grappler, `systems::frightened::sources`,
/// `systems::charmed::charmers`). Sorted by condition, then handle, each pair once.
pub fn sources_of(
    engine: &EngineState,
    entity: Entity,
    handles: &HashMap<Entity, String>,
) -> Vec<ConditionSource> {
    let world = &engine.world;
    let Ok(effects) = world.get::<&EffectManager>(entity) else {
        return Vec::new();
    };
    let mut out: Vec<ConditionSource> = effects
        .values()
        .filter_map(|instance| {
            let condition = condition_of(instance)?;
            if !matches!(
                condition,
                Condition::Grappled | Condition::Frightened | Condition::Charmed
            ) {
                return None;
            }
            let by = handles.get(&instance.applier(world)?)?;
            Some(ConditionSource {
                condition,
                by: Handle(by.clone()),
            })
        })
        .collect();
    out.sort_by(|a, b| (a.condition as u8, &a.by.0).cmp(&(b.condition as u8, &b.by.0)));
    out.dedup();
    out
}

/// Whether `holder` holds `entity`: one of its Grappled instances was laid by `holder` (the
/// monster policy's rule T1, MON-25, read server-side and never through a view).
pub fn held_by(engine: &EngineState, entity: Entity, holder: Entity) -> bool {
    let world = &engine.world;
    world.get::<&EffectManager>(entity).is_ok_and(|effects| {
        effects.values().any(|instance| {
            condition_of(instance) == Some(Condition::Grappled)
                && instance.applier(world) == Some(holder)
        })
    })
}

/// The condition an effect stands for: `effect.condition.poisoned` is `poisoned`.
fn condition_of(instance: &EffectInstance) -> Option<Condition> {
    condition_named(&instance.effect_id)
}

/// The condition an effect is, by its id; none for Exhaustion, which the wire doesn't have.
pub fn condition_named(effect: &EffectId) -> Option<Condition> {
    let word = effect.id().strip_prefix("effect.condition.")?;
    serde_json::from_value(serde_json::Value::String(word.to_string())).ok()
}

/// The creature's lasting effects in the order they began: top-level effects that run out at a
/// turn boundary, came from an action (a spell, Help, Dash), compel it or set it burning, leaving
/// out conditions and a Beast's shape.
pub fn effects_of(
    engine: &EngineState,
    entity: Entity,
    handles: &HashMap<Entity, String>,
) -> Vec<EffectSnap> {
    let world = &engine.world;
    let Ok(effects) = world.get::<&EffectManager>(entity) else {
        return Vec::new();
    };
    effects
        .values()
        .filter(|i| i.parent.is_none() && condition_of(i).is_none())
        // A Beast's shape is the creature's `form`, with an event of its own.
        .filter(|i| i.effect().form.is_none())
        .filter(|i| {
            !matches!(i.lifetime, EffectLifetime::Permanent)
                || matches!(i.source, ModifierSource::Action(_))
                || i.effect().compelled.is_some()
                || in_sight(&i.effect_id)
        })
        .map(|i| {
            let id = effect_id(i);
            let applier = i.applier(world).unwrap_or(entity);
            EffectSnap {
                instance: i.instance_id,
                effect: i.effect_id.clone(),
                line: EffectLine {
                    name: effect_name(&id),
                    id,
                    source: Handle(handles.get(&applier).cloned().unwrap_or_else(|| {
                        engine
                            .entity_name(&EntityIdentifier::from_world(world, applier))
                            .as_str()
                            .to_string()
                    })),
                    compelled: i.effect().compelled.as_ref().map(|c| Compelled {
                        kind: wire_kind(c.kind),
                        words: i.words.clone(),
                        one_turn: !c.resisted,
                    }),
                },
                ends_at: ends_at(i),
                spell: i
                    .effect_id
                    .id()
                    .starts_with("effect.spell.")
                    .then(|| names::effect_spell(&i.effect_id)),
                until_roll: ends_with_a_roll(i).then(|| i.effect_id.to_string()),
            }
        })
        .collect()
}

/// Whose turn boundary the effect runs out at, if it does at one.
fn ends_at(instance: &EffectInstance) -> Option<(Entity, TurnBoundary)> {
    match instance.lifetime {
        EffectLifetime::TurnBoundary {
            entity, boundary, ..
        } => Some((entity, boundary)),
        EffectLifetime::Permanent => None,
    }
}

/// The Beast's shape the creature is in, as core keeps it.
pub fn form_of(engine: &EngineState, entity: Entity) -> Option<FormSnap> {
    let held = beast_form(engine, entity)?;
    let ends_at = engine
        .world
        .get::<&EffectManager>(entity)
        .ok()?
        .values()
        .find(|i| i.effect_id == held.effect)
        .and_then(ends_at);
    let id = held.beast.id();
    let word = id.rsplit('.').next().unwrap_or(id);
    let name = MonstersRegistry::get(&held.beast).map_or_else(
        || names::title(&word.replace('_', " ")),
        |block| block.name.clone(),
    );
    Some(FormSnap {
        form: Form {
            id: word.to_owned(),
            name,
        },
        ends_at,
    })
}

/// Whether a d20 roll may end the effect, by its own rule or its action's.
fn ends_with_a_roll(instance: &EffectInstance) -> bool {
    instance
        .end_condition
        .iter()
        .chain(&instance.effect().end_conditions)
        .any(|end| {
            end.event_filter
                .kinds()
                .contains(&EventKindTag::D20CheckPerformed)
        })
}

/// The wire id of an effect: `nat20_core::effect.spell.bless` becomes `spell/bless`.
fn effect_id(instance: &EffectInstance) -> String {
    let id = instance.effect_id.id();
    id.strip_prefix("effect.").unwrap_or(id).replace('.', "/")
}

/// A display name from the wire id: a spell's effect is named after the spell (`spell/guidance/
/// survival` is "Guidance"), a Help's is "Help", a monster's after the monster's word
/// (`monster/lycanthropy/risen` is "Lycanthropy"), anything else after its last word
/// (`barbarian/rage` is "Rage").
fn effect_name(id: &str) -> String {
    let mut words = id.split('/');
    let word = match (words.next(), words.next()) {
        (Some("spell"), Some(spell)) => spell,
        (Some("monster"), Some(own)) => own,
        (Some("help"), _) => "help",
        _ => id.rsplit('/').next().unwrap_or(id),
    };
    names::title(&word.replace('_', " "))
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, path::Path};

    use nat20_core::registry::registry::{EffectsRegistry, REGISTRY_ROOT};

    use super::*;

    const PREFIX: &str = "effect.condition.";

    /// A condition word the wire can carry: a contract `Condition`, or an Exhaustion level
    /// (`exhaustion_1` to `exhaustion_6`), which the wire carries as a number.
    fn has_a_wire_home(word: &str) -> bool {
        if let Some(level) = word.strip_prefix("exhaustion_") {
            return matches!(level.parse::<u8>(), Ok(1..=6));
        }
        serde_json::from_value::<Condition>(serde_json::Value::String(word.to_string())).is_ok()
    }

    /// Every `effect.condition.<word>` named in a registry file under `root`, including the
    /// ones only a monster, an action or a script refers to.
    fn words_in_files(root: &Path, words: &mut BTreeSet<String>) {
        for entry in std::fs::read_dir(root).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                words_in_files(&path, words);
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            for (at, _) in text.match_indices(PREFIX) {
                let word: String = text[at + PREFIX.len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
                    .collect();
                // A bare prefix is a script building an id, not a condition.
                if !word.is_empty() {
                    words.insert(word);
                }
            }
        }
    }

    /// Rule T2 of the SRD bestiary design (API-70): every condition the pinned core's
    /// registry can lay has a home on the wire, so `conditions_of` never drops one.
    #[test]
    fn every_registry_condition_is_a_contract_condition_or_an_exhaustion_level() {
        let mut words: BTreeSet<String> = EffectsRegistry::keys()
            .filter_map(|id| id.id().strip_prefix(PREFIX).map(str::to_string))
            .collect();
        let registered = words.len();
        words_in_files(&REGISTRY_ROOT, &mut words);
        assert!(
            registered >= 15,
            "the registry has {registered} condition effects; expected the SRD's set"
        );
        let homeless: Vec<&String> = words.iter().filter(|w| !has_a_wire_home(w)).collect();
        assert!(
            homeless.is_empty(),
            "condition words with no contract Condition: {homeless:?}"
        );
    }

    #[test]
    fn exhaustion_levels_are_one_to_six() {
        assert!(has_a_wire_home("exhaustion_1"));
        assert!(has_a_wire_home("exhaustion_6"));
        assert!(!has_a_wire_home("exhaustion_7"));
        assert!(!has_a_wire_home("exhaustion_0"));
        assert!(has_a_wire_home("frightened"));
        assert!(!has_a_wire_home("bewildered"));
    }
}
