//! What a creature's features have shown it of others (CON-113): read from the engine each time a
//! sheet is asked for, so nobody has to remember an event. Only the sheet carries it (Rule 3).

use std::collections::HashMap;

use nat20_api_contract::{Condition, DamageType as WireDamage, Handle, Revealed};
use nat20_core::hecs::{Entity, World};
use nat20_core::{
    components::{
        damage::{DamageResistances, MitigationOperation},
        effects::effect_manager::EffectManager,
    },
    engine::engine_state::EngineState,
    registry::registry::EffectsRegistry,
    systems,
};

use super::{conditions::condition_named, names};

/// The Hunter's level 3 feature: while a creature bears its Hunter's Mark, the Hunter knows the
/// creature's Immunities, Resistances and Vulnerabilities (SRD 5.2.1).
const HUNTERS_LORE: &str = "effect.ranger.hunter.hunters_lore";
const HUNTERS_MARK: &str = "effect.spell.hunters_mark";
/// Hunter's Lore as `Sheet.features` lists it.
const HUNTERS_LORE_ID: &str = "ranger.hunter.hunters_lore";

/// What `knower` knows of the scene's other creatures now, in handle order.
pub fn to(
    engine: &EngineState,
    knower: Entity,
    handles: &HashMap<Entity, String>,
) -> Vec<Revealed> {
    let world = &engine.world;
    if !has_effect(world, knower, HUNTERS_LORE, None) {
        return Vec::new();
    }
    let mut known: Vec<Revealed> = handles
        .iter()
        .filter(|(quarry, _)| has_effect(world, **quarry, HUNTERS_MARK, Some(knower)))
        .map(|(quarry, handle)| nature(world, *quarry, handle, HUNTERS_LORE_ID))
        .collect();
    known.sort_by(|a, b| a.about.0.cmp(&b.about.0));
    known
}

/// Whether the effect named `id` is on `on`, laid by `by` when one is given.
fn has_effect(world: &World, on: Entity, id: &str, by: Option<Entity>) -> bool {
    world.get::<&EffectManager>(on).is_ok_and(|effects| {
        effects.values().any(|instance| {
            instance.effect_id.id() == id && (by.is_none() || instance.applier(world) == by)
        })
    })
}

/// What harms `creature` less or more than another, and what it can't have.
fn nature(world: &World, creature: Entity, handle: &str, by: &str) -> Revealed {
    let mut revealed = Revealed {
        about: Handle(handle.to_owned()),
        by: by.to_owned(),
        immunities: Vec::new(),
        condition_immunities: Vec::new(),
        resistances: Vec::new(),
        vulnerabilities: Vec::new(),
    };
    if let Ok(resistances) = world.get::<&DamageResistances>(creature) {
        for kind in names::DAMAGE_TYPES {
            let is = |operation: &MitigationOperation| {
                resistances
                    .effects
                    .get(&kind)
                    .is_some_and(|effects| effects.iter().any(|e| e.operation == *operation))
            };
            let wire: WireDamage = names::damage_type(&kind);
            if is(&MitigationOperation::Immunity) {
                revealed.immunities.push(wire);
                continue;
            }
            if is(&MitigationOperation::Resistance) {
                revealed.resistances.push(wire);
            }
            if is(&MitigationOperation::Vulnerability) {
                revealed.vulnerabilities.push(wire);
            }
        }
    }
    revealed.condition_immunities = condition_immunities(world, creature);
    revealed
}

/// The conditions `creature` can't have, by its nature or by an effect on it, as core rules it.
fn condition_immunities(world: &World, creature: Entity) -> Vec<Condition> {
    let mut conditions: Vec<Condition> = EffectsRegistry::keys()
        .filter_map(|id| Some((id, condition_named(id)?)))
        .filter(|(id, _)| systems::effects::is_immune(world, creature, id))
        .map(|(_, condition)| condition)
        .collect();
    conditions.sort_by_key(|condition| *condition as u8);
    conditions
}
