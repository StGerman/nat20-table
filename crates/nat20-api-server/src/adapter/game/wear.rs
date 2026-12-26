//! Wearing and wielding (protocol §4.20): `equip` and `unequip` (API-90). Core picks the slot,
//! moves the items between the pack and the slots and lays the item's effects; this module says
//! when it may happen and what it costs in a fight.

use nat20_core::components::{
    items::{
        equipment::{loadout::Loadout, slots::SlotProvider},
        inventory::{InventoryItemIdentifier, ItemIdFilter, ItemInstance},
    },
    resource::ResourceAmountMap,
};
use nat20_core::systems::weapon_change;

use super::goods::{core_item_id, ensure_inventory, short_item_id};
use super::*;

/// The turn's one free interaction with an object (SRD 5.2.1, Interacting with Things).
const OBJECT_INTERACTION: &str = "resource.object_interaction";
/// The turn's Action, which a Shield put on or taken off takes (SRD 5.2.1, Armor: Utilize).
const ACTION: &str = "resource.action";

/// What a change of gear costs.
#[derive(Clone, Copy)]
enum WearCost {
    /// Out of a fight.
    Nothing,
    /// The turn's one free object interaction.
    Interaction,
    /// The Action.
    Action,
    /// The one weapon an attack of the Attack action lets its maker draw or stow (SRD 5.2.1,
    /// Attack): core keeps the count (`systems::weapon_change`).
    WithAttack,
}

impl Game {
    /// `equip`: a carried item goes on, or into the hand; what it displaces goes to the pack.
    pub fn equip(&mut self, actor: &str, item: &str) -> Result<(), ApiError> {
        let entity = self.entity(actor)?;
        let id = wearable_id(item)?;
        if conditions::form_of(&self.engine, entity).is_some() {
            return Err(rejected(
                RejectReason::InBeastShape,
                format!("{actor} is in a Beast's shape and puts nothing on."),
            ));
        }
        ensure_inventory(&mut self.engine, entity);
        if systems::inventory::item_count(&self.engine.world, entity, &id) == 0 {
            return Err(rejected(
                RejectReason::NotCarried,
                format!("{actor} has no {item} in the pack."),
            ));
        }
        // What core would put away for it, asked of a copy, so the cost is known before it moves.
        let displaced =
            systems::helpers::get_component_clone::<Loadout>(&self.engine.world, entity)
                .equip(&id)
                .map_err(|_| cannot_equip(item))?;
        let cost = self.wear_cost(entity, actor, displaced.iter().chain([&id]))?;
        systems::inventory::equip(
            &mut self.engine,
            entity,
            &InventoryItemIdentifier::Id {
                id: id.clone(),
                filter: ItemIdFilter::First,
            },
        )
        .map_err(|_| {
            error(
                ErrorCode::Internal,
                "core refused an item it had a slot for",
            )
        })?;
        self.pay_wear(entity, cost)?;
        for old in &displaced {
            self.log_wear(EventKind::ItemUnequipped {
                actor: Handle(actor.to_owned()),
                item: short_item_id(old),
            });
        }
        self.log_wear(EventKind::ItemEquipped {
            actor: Handle(actor.to_owned()),
            item: item.to_owned(),
        });
        self.changed_gear();
        Ok(())
    }

    /// `unequip`: a worn or wielded item goes to the pack. Of two alike the one in the later slot
    /// goes, so the main hand keeps its weapon.
    pub fn unequip(&mut self, actor: &str, item: &str) -> Result<(), ApiError> {
        let entity = self.entity(actor)?;
        let id = wearable_id(item)?;
        ensure_inventory(&mut self.engine, entity);
        let slot = {
            let loadout = systems::loadout::loadout(&self.engine.world, entity);
            crate::adapter::sheet::SLOTS
                .into_iter()
                .rev()
                .find(|slot| loadout.item_in_slot(slot) == Some(&id))
        }
        .ok_or_else(|| {
            rejected(
                RejectReason::NotCarried,
                format!("{actor} neither wears nor wields a {item}."),
            )
        })?;
        let cost = self.wear_cost(entity, actor, [&id])?;
        systems::inventory::unequip(&mut self.engine, entity, &slot)
            .map_err(|_| error(ErrorCode::Internal, "the slot emptied by itself"))?;
        self.pay_wear(entity, cost)?;
        self.log_wear(EventKind::ItemUnequipped {
            actor: Handle(actor.to_owned()),
            item: item.to_owned(),
        });
        self.changed_gear();
        Ok(())
    }

    /// Whether `actor` may change `items` now, and what it costs: nothing out of a fight; in one,
    /// on its own turn, the Action when a Shield is among them, else the object interaction. One
    /// weapon alone may go with an attack of the Attack action instead: with one already made this
    /// turn first, since that owes nothing, and with one still to come only when the interaction is
    /// spent. Armor takes minutes, so never in a fight.
    fn wear_cost<'a>(
        &self,
        entity: Entity,
        actor: &str,
        items: impl IntoIterator<Item = &'a ItemId>,
    ) -> Result<WearCost, ApiError> {
        self.require_conscious(entity, actor, "change what they wear or wield")?;
        let incapacitated = EffectId::new("nat20_core", INCAPACITATED);
        if systems::effects::has_effect(&self.engine, entity, &incapacitated) {
            return Err(rejected(
                RejectReason::ConditionPrevents,
                format!("{actor} is Incapacitated and cannot change what they wear or wield."),
            ));
        }
        if self.mode() != Mode::Combat {
            return Ok(WearCost::Nothing);
        }
        let (mut things, mut weapons, mut shield) = (0, 0, false);
        for id in items {
            things += 1;
            match ItemsRegistry::get(id) {
                Some(ItemInstance::Armor(_)) => {
                    return Err(error(
                        ErrorCode::WrongMode,
                        "Armor takes minutes to put on or take off: out of combat only.",
                    ));
                }
                Some(ItemInstance::Shield(_)) => shield = true,
                Some(ItemInstance::Weapon(_)) => weapons += 1,
                _ => {}
            }
        }
        self.require_action_prompt(entity)?;
        let world = &self.engine.world;
        let affords =
            |resource| systems::resources::can_afford(world, entity, &one(resource)).is_ok();
        let spent = |message| Err(rejected(RejectReason::InsufficientResource, message));
        if shield {
            return if weapon_change::is_owed(world, entity) {
                spent(format!(
                    "A Shield takes {actor}'s Action, and it is the attack's a weapon was drawn or stowed for."
                ))
            } else if affords(ACTION) {
                Ok(WearCost::Action)
            } else {
                spent(format!(
                    "A Shield takes {actor}'s Action, and it is spent this turn."
                ))
            };
        }
        let one_weapon = things == 1 && weapons == 1;
        if one_weapon && weapon_change::is_earned(world, entity) {
            Ok(WearCost::WithAttack)
        } else if affords(OBJECT_INTERACTION) {
            Ok(WearCost::Interaction)
        } else if one_weapon && weapon_change::available(world, entity) {
            Ok(WearCost::WithAttack)
        } else if one_weapon {
            spent(format!(
                "{actor} has already used the turn's one free object interaction, and has no attack left this turn to draw or stow a weapon with."
            ))
        } else {
            spent(format!(
                "{actor} has already used the turn's one free object interaction."
            ))
        }
    }

    fn pay_wear(&mut self, entity: Entity, cost: WearCost) -> Result<(), ApiError> {
        let world = &mut self.engine.world;
        let paid = match cost {
            WearCost::Nothing => true,
            WearCost::Interaction => {
                systems::resources::spend(world, entity, &one(OBJECT_INTERACTION)).is_ok()
            }
            WearCost::Action => systems::resources::spend(world, entity, &one(ACTION)).is_ok(),
            WearCost::WithAttack => weapon_change::take(world, entity),
        };
        if paid {
            Ok(())
        } else {
            Err(error(
                ErrorCode::Internal,
                "a resource checked a moment ago is gone",
            ))
        }
    }

    fn log_wear(&mut self, kind: EventKind) {
        self.pending.push(Pending {
            round: self.round(),
            visibility: Visibility::Public,
            kind,
        });
    }

    /// The options a weapon in hand gives have changed with it.
    fn changed_gear(&mut self) {
        self.listed = None;
        self.close_finished_fight();
        self.drain();
    }
}

fn one(resource: &str) -> ResourceAmountMap {
    ResourceAmountMap::from_iter([(
        ResourceId::new("nat20_core", resource),
        ResourceAmount::Flat(1),
    )])
}

fn cannot_equip(item: &str) -> ApiError {
    rejected(
        RejectReason::CannotEquip,
        format!("A {item} is neither worn nor wielded."),
    )
}

/// An item somebody can wear or wield: never a stat block's own weapon (a wolf's Bite).
fn wearable_id(item: &str) -> Result<ItemId, ApiError> {
    let id = core_item_id(item)?;
    if super::ground::stat_block_only(&id) {
        return Err(error(
            ErrorCode::BadRequest,
            format!("{item} is part of a creature's stat block, not a thing to put on or away."),
        ));
    }
    if ItemsRegistry::get(&id).is_some_and(|thing| thing.valid_slots().is_empty()) {
        return Err(cannot_equip(item));
    }
    Ok(id)
}
