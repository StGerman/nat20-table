//! The party as the roster saves it (API-45): each character's pregen, level, XP, the level-up
//! picks made in play, gear, attunements, charges spent, coins, Exhaustion and hunger. Hit Points are not kept.

use nat20_api_contract::{EquipSlot, PregenItem, RosterCharacter};
use nat20_core::{
    components::{
        effects::form::{BeastForm, beast_form},
        id::ItemId,
        items::{equipment::slots::EquipmentSlot, inventory::Inventory},
        level::CharacterLevels,
    },
    registry::registry::MonstersRegistry,
};

use super::*;

/// The slots a roster (like a pregen file) equips, and their names on the wire.
pub(super) const ROSTER_SLOTS: [(EquipmentSlot, EquipSlot); 12] = [
    (EquipmentSlot::Armor, EquipSlot::Armor),
    (EquipmentSlot::MeleeMainHand, EquipSlot::MeleeMainHand),
    (EquipmentSlot::MeleeOffHand, EquipSlot::MeleeOffHand),
    (EquipmentSlot::RangedMainHand, EquipSlot::RangedMainHand),
    (EquipmentSlot::RangedOffHand, EquipSlot::RangedOffHand),
    (EquipmentSlot::Headwear, EquipSlot::Headwear),
    (EquipmentSlot::Cloak, EquipSlot::Cloak),
    (EquipmentSlot::Gloves, EquipSlot::Gloves),
    (EquipmentSlot::Boots, EquipSlot::Boots),
    (EquipmentSlot::Amulet, EquipSlot::Amulet),
    (EquipmentSlot::Ring1, EquipSlot::Ring1),
    (EquipmentSlot::Ring2, EquipSlot::Ring2),
];

impl Game {
    /// The characters to save: `party` in its order when given, else every party character in
    /// the scene, in scene order. A creature not built from a pregen (a placed stat block) is
    /// not saved. A party member left out of the scene keeps what the roster it came from says.
    pub fn roster_characters(&self, party: Option<&[Handle]>) -> Vec<RosterCharacter> {
        match party {
            Some(party) => party
                .iter()
                .filter_map(
                    |h| match self.scene.creatures.iter().find(|c| c.handle == h.0) {
                        Some(c) => self.saved(c),
                        None => self.roster.iter().find(|r| r.handle == *h).cloned(),
                    },
                )
                .collect(),
            None => self
                .scene
                .creatures
                .iter()
                .filter(|c| c.side == Side::Party)
                .filter_map(|c| self.saved(c))
                .collect(),
        }
    }

    pub(super) fn saved(&self, creature: &SceneCreature) -> Option<RosterCharacter> {
        let pregen = creature.pregen.clone()?;
        let world = &self.engine.world;
        let entity = creature.entity;
        let (mut level, xp) = {
            let levels = world.get::<&CharacterLevels>(entity).ok()?;
            (levels.total_level(), levels.experience())
        };
        // Picks from the roster this character was built from, then the ones made since.
        let mut choices: Vec<_> = self
            .roster
            .iter()
            .find(|r| r.handle.0 == creature.handle && r.pregen == pregen)
            .map(|r| r.choices.clone())
            .unwrap_or_default();
        choices.extend(
            self.history
                .get(&creature.handle)
                .cloned()
                .unwrap_or_default(),
        );
        // A level-up still open is saved as not begun: the level before it, none of its picks.
        // Its XP stays, so the character levels up again after loading.
        if let Some(open) = self
            .level_up
            .as_ref()
            .filter(|open| open.handle() == creature.handle && !open.after_a_rest())
        {
            level = open.level() - 1;
            choices.retain(|c| c.level != open.level());
        }
        let exhaustion = systems::exhaustion::exhaustion(world, entity);
        let bonds = self.saved_bonds(entity);
        Some(RosterCharacter {
            handle: Handle(creature.handle.clone()),
            pregen,
            level,
            xp,
            choices,
            equipment: gear(&self.engine, entity),
            attuned: bonds.attuned,
            charges_spent: bonds.charges_spent,
            cast_today: bonds.cast_today,
            purse: goods::purse(&self.engine, entity).coins,
            exhaustion: exhaustion.level,
            malnutrition: exhaustion.from_malnutrition,
            days_without_food: systems::exhaustion::days_without_food(world, entity),
            dead: life_state_name(&self.engine, entity) == "dead",
        })
    }

    /// The party's dead whom a load carrying `party` leaves in this scene, as the roster keeps
    /// them (API-122): each character built from a pregen who is dead here and stays.
    pub fn fallen_left(&self, party: &[Handle]) -> Vec<RosterCharacter> {
        let stays =
            |c: &&SceneCreature| c.side == Side::Party && !party.iter().any(|h| h.0 == c.handle);
        let left = self.scene.creatures.iter().filter(stays);
        left.filter_map(|c| self.saved(c))
            .filter(|saved| saved.dead)
            .collect()
    }
}

/// What a character carries, as a pregen file lists it: the equipped items with their slot,
/// then the carried ones in the order they were picked up, each kind once with its count.
pub(super) fn gear(engine: &EngineState, entity: Entity) -> Vec<PregenItem> {
    let world = &engine.world;
    let mut items: Vec<PregenItem> = Vec::new();
    let mut carried: Vec<String> = Vec::new();
    // A character in a Beast's shape: what merged into it is what it wears and carries, and the
    // Beast's teeth are not its own.
    let shape = beast_form(engine, entity);
    let (merged, worn) = shape.as_ref().map(BeastForm::set_aside).unwrap_or_default();
    let beasts: &[ItemId] = shape
        .as_ref()
        .and_then(|shape| MonstersRegistry::get(&shape.beast))
        .map_or(&[], |block| &block.gear);
    let loadout = systems::loadout::loadout(world, entity);
    for (slot, wire) in ROSTER_SLOTS {
        let in_slot = match &shape {
            Some(_) => worn.iter().find(|(s, _)| *s == slot).map(|(_, id)| id),
            None => loadout.item_in_slot(&slot),
        };
        if let Some(id) = in_slot {
            items.push(PregenItem {
                comment: None,
                item: id.to_string(),
                quantity: 1,
                equip: Some(wire),
            });
        }
    }
    drop(loadout);
    if let Ok(inventory) = world.get::<&Inventory>(entity) {
        let own = inventory.items().iter().filter(|id| !beasts.contains(id));
        carried.extend(merged.iter().chain(own).map(|id| id.to_string()));
    }
    for id in carried {
        match items
            .iter_mut()
            .find(|i| i.equip.is_none() && i.item == id && i.quantity < u8::MAX)
        {
            Some(line) => line.quantity += 1,
            None => items.push(PregenItem {
                comment: None,
                item: id,
                quantity: 1,
                equip: None,
            }),
        }
    }
    items
}
