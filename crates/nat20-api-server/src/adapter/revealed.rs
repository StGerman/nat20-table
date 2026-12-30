//! What a creature's features have shown it of others (CON-113): read from the engine each time a
//! sheet is asked for, so nobody has to remember an event. Only the sheet carries it (Rule 3).

use std::collections::HashMap;

use nat20_api_contract::{
    Condition, CreatureType as WireType, DamageType as WireDamage, Handle, Revealed,
};
use nat20_core::hecs::{Entity, World};
use nat20_core::{
    components::{
        damage::{DamageResistances, MitigationOperation},
        effects::effect_manager::EffectManager,
        species::CreatureType,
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
/// A Paladin's Divine Sense: "you know the location of any creature of those types within 60 feet
/// of yourself, and you know its creature type" (SRD 5.2.1). Where each stands is in every
/// player's state already, so the type is what it adds.
const DIVINE_SENSE: &str = "effect.paladin.divine_sense";
const DIVINE_SENSE_ID: &str = "paladin.divine_sense";
/// 60 feet, with the give a reach has.
const DIVINE_SENSE_M: f32 = 60.0 * METERS_PER_FOOT + 0.05;
const METERS_PER_FOOT: f32 = 0.3048;

/// What `knower` knows of the scene's other creatures now, in handle order.
pub fn to(
    engine: &EngineState,
    knower: Entity,
    handles: &HashMap<Entity, String>,
) -> Vec<Revealed> {
    let world = &engine.world;
    let mut known = Vec::new();
    if has_effect(world, knower, HUNTERS_LORE, None) {
        known.extend(
            handles
                .iter()
                .filter(|(quarry, _)| has_effect(world, **quarry, HUNTERS_MARK, Some(knower)))
                .map(|(quarry, handle)| nature(world, *quarry, handle, HUNTERS_LORE_ID)),
        );
    }
    if has_effect(world, knower, DIVINE_SENSE, None) {
        known.extend(
            handles
                .iter()
                .filter(|(other, _)| **other != knower)
                .filter_map(|(other, handle)| sensed(engine, knower, *other, handle)),
        );
    }
    known.sort_by(|a, b| (&a.about.0, &a.by).cmp(&(&b.about.0, &b.by)));
    known
}

/// What Divine Sense shows of `other`: that it is a Celestial, a Fiend or an Undead, while it is
/// alive and within 60 feet.
fn sensed(engine: &EngineState, knower: Entity, other: Entity, handle: &str) -> Option<Revealed> {
    let world = &engine.world;
    let creature_type = match *world.get::<&CreatureType>(other).ok()? {
        CreatureType::Celestial => WireType::Celestial,
        CreatureType::Fiend => WireType::Fiend,
        CreatureType::Undead => WireType::Undead,
        _ => return None,
    };
    let distance_m = super::game::distance_m(engine, knower, other)?;
    let alive = systems::health::is_alive(world, other);
    (distance_m <= DIVINE_SENSE_M && alive).then(|| Revealed {
        creature_type: Some(creature_type),
        distance_ft: Some((distance_m / METERS_PER_FOOT).round() as u32),
        ..nothing_yet(handle, DIVINE_SENSE_ID)
    })
}

/// An entry with nothing in it.
fn nothing_yet(handle: &str, by: &str) -> Revealed {
    Revealed {
        about: Handle(handle.to_owned()),
        by: by.to_owned(),
        creature_type: None,
        distance_ft: None,
        immunities: Vec::new(),
        condition_immunities: Vec::new(),
        resistances: Vec::new(),
        vulnerabilities: Vec::new(),
    }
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
    let mut revealed = nothing_yet(handle, by);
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
