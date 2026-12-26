//! Attunement and charges (protocol §4.21, API-94). Core owns both rules
//! (`systems::attunement`, `systems::charges`); this module holds a creature's wish to attune
//! until its next Short Rest, says when dawn is, and saves and restores both in a roster.

use std::collections::{BTreeMap, BTreeSet};

use nat20_api_contract::{CastToday, ChargesSpent};
use nat20_core::systems::attunement::{self, AttunementError};

use super::goods::{core_item_id, ensure_inventory};
use nat20_core::components::effects::form::is_set_aside;

use super::*;

/// What a creature means to do at the end of its next Short Rest: one item per rest (SRD 5.2.1,
/// Attunement). A component on the creature, so it follows it from scene to scene and is gone
/// with it.
pub struct AttuneWish {
    /// The item.
    pub item: ItemId,
    /// End the attunement rather than begin one.
    pub end: bool,
}

/// Whether `entity` waits for its next Short Rest to attune to `item`.
pub fn wishes_for(world: &nat20_core::hecs::World, entity: Entity, item: &ItemId) -> bool {
    world
        .get::<&AttuneWish>(entity)
        .is_ok_and(|wish| !wish.end && wish.item == *item)
}

/// What a roster keeps of a character's magic items ([`Game::saved_bonds`]).
pub(super) struct SavedBonds {
    pub attuned: Vec<String>,
    pub charges_spent: Vec<ChargesSpent>,
    pub cast_today: Vec<CastToday>,
}

impl Game {
    /// `attune`: records the wish, if core would allow it now.
    pub fn attune(&mut self, actor: &str, item: &str, end: bool) -> Result<(), ApiError> {
        if self.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "Attunement is the work of a Short Rest: ask for it out of combat.",
            ));
        }
        let entity = self.entity(actor)?;
        self.require_conscious(entity, actor, "attune to an item")?;
        let id = core_item_id(item)?;
        ensure_inventory(&mut self.engine, entity);
        if end {
            if !attunement::is_attuned(&self.engine.world, entity, &id) {
                return Err(refusal(actor, item, &AttunementError::NotAttuned));
            }
        } else {
            attunement::can_attune(&self.engine.world, entity, &id)
                .map_err(|why| refusal(actor, item, &why))?;
        }
        self.engine
            .world
            .insert_one(entity, AttuneWish { item: id, end })
            .map_err(|_| error(ErrorCode::Internal, "the creature is gone"))
    }

    /// The end of a Short Rest: each rester's wish comes true, or lapses if it no longer can (the
    /// item was given away since).
    pub(super) fn grant_wishes(&mut self, rested: &[Entity]) {
        for &entity in rested {
            let Ok(wish) = self.engine.world.remove_one::<AttuneWish>(entity) else {
                continue;
            };
            let _lapsed = if wish.end {
                attunement::end_by_choice(&mut self.engine, entity, &wish.item)
            } else {
                attunement::attune(&mut self.engine, entity, &wish.item)
            };
        }
        self.drain();
    }

    /// `dawns` dawns pass: each time, what regains charges at dawn rolls for them.
    pub fn dawn(&mut self, dawns: u32) {
        self.drain();
        for _ in 0..dawns {
            if self.engine.item_charges.spent_items().is_empty() {
                break;
            }
            systems::charges::regain_at_dawn(&mut self.engine);
        }
        self.drain();
    }

    /// The items `entity` is attuned to and has, and the charges spent and the once a day spells
    /// cast of what it has, by full id, for the roster.
    pub(super) fn saved_bonds(&self, entity: Entity) -> SavedBonds {
        // What merged into a Beast's shape is still the character's own.
        let world = &self.engine.world;
        let has = |id: &ItemId| {
            attunement::has_item(world, entity, id) || is_set_aside(world, entity, id)
        };
        let attuned = attunement::attuned(&self.engine.world, entity)
            .iter()
            .filter(|id| has(id))
            .map(ToString::to_string)
            .collect();
        let charges = &self.engine.item_charges;
        let used: Vec<ItemId> = charges.spent_items().into_iter().filter(has).collect();
        SavedBonds {
            attuned,
            charges_spent: used
                .iter()
                .map(|id| ChargesSpent {
                    item: id.to_string(),
                    spent: charges.spent(id),
                })
                .filter(|line| line.spent > 0)
                .collect(),
            cast_today: used
                .iter()
                .map(|id| CastToday {
                    item: id.to_string(),
                    spells: charges.cast_today(id).map(ToString::to_string).collect(),
                })
                .filter(|line| !line.spells.is_empty())
                .collect(),
        }
    }
}

/// Puts back the attunements [`Game::saved_bonds`] saved, on a creature that has its gear. One
/// core no longer allows is left out: a save outlives a change to an item.
pub fn restore_attunements(
    engine: &mut EngineState,
    entity: Entity,
    saved: &[String],
) -> Result<(), String> {
    for item in saved {
        let _no_longer = attunement::attune(engine, entity, &pregen::known_item(item)?);
    }
    Ok(())
}

/// Puts back the charges a roster's characters had spent and what their items cast today, once, as its session's first scene
/// loads: the count is the game's, not a creature's (decision 0154), so a character built again
/// in a later scene leaves it as play left it. A count for an item that has no charges now, or
/// a spell an item no longer casts once a day, is left out.
pub(super) fn restore_charges(
    engine: &mut EngineState,
    roster: &[RosterCharacter],
) -> Result<(), String> {
    let mut counts: BTreeMap<String, u32> = BTreeMap::new();
    let mut cast: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for character in roster {
        let known = |item: &str| {
            pregen::known_item(item).map_err(|why| format!("{}: {why}", character.handle.0))
        };
        for line in &character.cast_today {
            let item = known(&line.item)?;
            let again: BTreeSet<String> = systems::item_spells::spells(&item)
                .iter()
                .filter(|entry| entry.once_a_day)
                .map(|entry| entry.spell.to_string())
                .filter(|spell| line.spells.contains(spell))
                .collect();
            if !again.is_empty() {
                cast.entry(item.to_string()).or_default().extend(again);
            }
        }
        for line in &character.charges_spent {
            let item = known(&line.item)?;
            if let Some(definition) = systems::charges::definition(&item)
                && line.spent > 0
            {
                counts.insert(item.to_string(), line.spent.min(definition.max));
            }
        }
    }
    // Core changes the counts only by its own rules; a saved game puts them back in the form core
    // itself saves them in.
    engine.item_charges =
        serde_json::from_value(serde_json::json!({ "spent": counts, "cast": cast }))
            .map_err(|e| format!("the charges do not read: {e}"))?;
    Ok(())
}

fn refusal(actor: &str, item: &str, why: &AttunementError) -> ApiError {
    let (reason, message) = match why {
        AttunementError::NotRequired => (
            RejectReason::CannotAttune,
            format!("{item} needs no attunement; it works as it is."),
        ),
        AttunementError::NotCarried => (
            RejectReason::NotCarried,
            format!("{actor} neither carries nor wears {item}."),
        ),
        AttunementError::AlreadyAttuned => (
            RejectReason::CannotAttune,
            format!("{actor} is attuned to {item} already."),
        ),
        AttunementError::Full => (
            RejectReason::AttunementFull,
            format!(
                "{actor} is attuned to three items, the most a creature can be; end one at a Short Rest first."
            ),
        ),
        AttunementError::RequirementNotMet => (
            RejectReason::CannotAttune,
            format!("{item} asks for a spellcaster or a class that {actor} is not."),
        ),
        AttunementError::NotAttuned => (
            RejectReason::CannotAttune,
            format!("{actor} is not attuned to {item}."),
        ),
    };
    rejected(reason, message)
}
