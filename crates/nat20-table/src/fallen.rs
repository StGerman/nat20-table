//! Fallen allies in a fight, for the run report (hands-and-check spec A3-M, AGT-57; TS
//! `game/src/table/fallen.ts`, CON-53). Pure functions: whether an AI player's combat turn began
//! with a fallen ally it could lift, and whether it did. The report counts the chances and names
//! every one missed; nothing here steers play.

use nat20_api_contract::{ActionOption, Event, EventKind, Handle, LifeState, TurnBudget};
use serde::Serialize;

use crate::js;

/// The pregens' spells that heal the creature they target. Spare the Dying only stabilises.
const HEALING_SPELLS: [&str; 2] = ["cure_wounds", "healing_word"];

// DEPRECATED(CON-56): drop with the run report's fight records (N14 narrowed to p95 by Stas,
// 2026-12-11).
/// Whether an option heals the creature it targets: a Potion of Healing, Divine Spark's heal, or
/// a healing spell (TS `lifts`).
pub fn lifts(option: &ActionOption) -> bool {
    let id = option.option_id.0.as_str();
    if id.starts_with("use/potion_of_healing") {
        return true;
    }
    if id == "cleric/divine_spark" {
        return option
            .variants
            .iter()
            .any(|v| v.variant == "divine_spark/heal");
    }
    option
        .spell
        .as_ref()
        .is_some_and(|s| HEALING_SPELLS.contains(&s.id.as_str()))
}

/// A lift an AI player could take on its turn: an option aimed at a fallen ally.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Lift {
    /// The fallen ally.
    pub ally: Handle,
    /// The option.
    pub option_id: String,
    /// How far the ally is, in whole feet.
    pub distance_ft: i64,
}

/// An AI player's combat turn that began with a fallen ally it could lift (spec A3-M).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LiftChance {
    /// The AI player.
    pub handle: Handle,
    /// When the turn began.
    pub at: String,
    /// The scene being played.
    pub scene: String,
    /// Its allies at 0 Hit Points and not dead when the turn began.
    pub fallen: Vec<Handle>,
    /// Every lift it could reach this turn.
    pub lifts: Vec<Lift>,
    /// The fallen allies it healed in the turn.
    pub lifted: Vec<Handle>,
    /// What it did in the turn, from the engine's `action` events: the option names with their
    /// targets.
    pub did: Vec<String>,
}

/// An ally at 0 Hit Points who isn't dead: unconscious, or stable (TS `isFallen`).
pub fn is_fallen(life: LifeState) -> bool {
    matches!(life, LifeState::Unconscious | LifeState::Stable)
}

// DEPRECATED(CON-56): drop with the run report's fight records (N14 narrowed to p95 by Stas,
// 2026-12-11).
/// The lifts in `options` aimed at a creature in `fallen` that the actor can reach this turn: in
/// range now, or after a straight walk with the movement it has left. A target out of range with
/// no `range_ft` counts as touch, 5 ft. Distances are the numbers the TS reads from the engine's
/// JSON (`js::number`), so a walk that just reaches is judged the same (TS `liftsOn`).
pub fn lifts_on(
    options: &[ActionOption],
    fallen: &[Handle],
    budget: Option<&TurnBudget>,
) -> Vec<Lift> {
    let walk = budget.map_or(0.0, |b| f64::from(b.movement_ft));
    options
        .iter()
        .filter(|o| lifts(o))
        .flat_map(|option| {
            let reach = option.range_ft.map_or(5.0, js::number);
            option
                .targets
                .iter()
                .filter(move |t| {
                    fallen.contains(&t.handle)
                        && (t.in_range || js::number(t.distance_ft) - reach <= walk)
                })
                .map(|t| Lift {
                    ally: t.handle.clone(),
                    option_id: option.option_id.0.clone(),
                    distance_ft: js::round(js::number(t.distance_ft)) as i64,
                })
        })
        .collect()
}

/// What an AI player did with a lift chance: [`LiftChance`]'s `lifted` and `did`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TurnOutcome {
    /// The fallen allies it healed in the turn.
    pub lifted: Vec<Handle>,
    /// What it did in the turn.
    pub did: Vec<String>,
}

// DEPRECATED(CON-56): drop with the run report's fight records (N14 narrowed to p95 by Stas,
// 2026-12-11).
/// What `handle` did with a lift chance in its turn's `events`, read up to its own `turn_end`:
/// the fallen allies healed, and its actions. Only the actor acts in its own turn, so a `healed`
/// event on a fallen ally there is its lift (TS `turnOutcome`).
pub fn turn_outcome(events: &[Event], handle: &Handle, fallen: &[Handle]) -> TurnOutcome {
    let mut lifted: Vec<Handle> = Vec::new();
    let mut did = Vec::new();
    for event in events {
        match &event.kind {
            EventKind::TurnEnd { actor } if actor == handle => break,
            EventKind::Healed { target, .. }
                if fallen.contains(target) && !lifted.contains(target) =>
            {
                lifted.push(target.clone());
            }
            EventKind::Action {
                actor,
                name,
                targets,
                ..
            } if actor == handle => {
                did.push(if targets.is_empty() {
                    name.clone()
                } else {
                    let on: Vec<&str> = targets.iter().map(|t| t.0.as_str()).collect();
                    format!("{name} on {}", on.join(", "))
                });
            }
            _ => {}
        }
    }
    TurnOutcome { lifted, did }
}
