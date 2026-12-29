//! Items on the ground (protocol §4.19): `drop`, `place_item` and `pick_up` out of a fight. Core
//! keeps each one as a world item entity (upstream's `WorldItem`, core #161); the scene keeps its
//! handle. Items on the ground are gone with the scene, as its creatures are.

use nat20_api_contract::GroundItem;
use nat20_core::{
    components::items::{
        equipment::loadout::Loadout,
        inventory::{InventoryItemIdentifier, ItemContainer, ItemIdFilter, ItemInstance},
    },
    entities::{common::EntityTemplate, item::WorldItemTemplate},
    systems::{geometry::Pose, inventory::ItemLocation},
};

use super::goods::{core_item_id, ensure_inventory, short_item_id};
use super::*;

/// How far a creature may reach for an item on the ground: 5 feet on the grid, with the same
/// slack as a melee reach (`REACH_M`) for a position core rounded.
const PICK_UP_FT: f32 = 5.0 + 0.05 / METERS_PER_FOOT;

/// One item lying on the ground in the scene.
#[derive(Clone)]
pub(super) struct GroundEntry {
    pub(super) handle: String,
    pub(super) entity: Entity,
    pub(super) item: ItemId,
}

impl Game {
    /// The items lying on the ground in the scene, in the order they came there.
    pub fn ground_items(&self) -> Vec<GroundItem> {
        self.scene
            .ground
            .iter()
            .filter_map(|g| {
                let position = item_position(&self.engine, g.entity)?;
                Some(GroundItem {
                    handle: Handle(g.handle.clone()),
                    item: short_item_id(&g.item),
                    name: item_display_name(&g.item),
                    position_ft: from_core_point(position),
                })
            })
            .collect()
    }

    /// `drop`: puts a carried, or else a wielded, item down at the actor's feet. Returns the
    /// handle it lies under. Worn armor, a shield and worn gear come off by doffing, which takes
    /// time (SRD 5.2.1, Armor), so a drop refuses them.
    pub fn drop_item(&mut self, actor: &str, item: &str) -> Result<String, ApiError> {
        let entity = self.entity(actor)?;
        let id = ground_item_id(item)?;
        ensure_inventory(&mut self.engine, entity);
        let location = if systems::inventory::item_count(&self.engine.world, entity, &id) > 0 {
            ItemLocation::Inventory(InventoryItemIdentifier::Id {
                id: id.clone(),
                filter: ItemIdFilter::First,
            })
        } else {
            let slot = self
                .engine
                .world
                .get::<&Loadout>(entity)
                .ok()
                .and_then(|loadout| {
                    crate::adapter::sheet::SLOTS
                        .into_iter()
                        .find(|slot| loadout.item_in_slot(slot).is_some_and(|held| *held == id))
                });
            match slot {
                Some(_) if !is_weapon(&id) => {
                    return Err(error(
                        ErrorCode::BadRequest,
                        format!(
                            "{actor} wears the {item}: armor, a shield and worn gear come off by \
                             doffing, not by a drop."
                        ),
                    ));
                }
                Some(slot) => ItemLocation::Equipped(slot),
                None => {
                    return Err(rejected(
                        RejectReason::NotCarried,
                        format!("{actor} has no {item} to drop."),
                    ));
                }
            }
        };
        let dropped =
            systems::inventory::drop_item(&mut self.engine, entity, &location).map_err(|_| {
                rejected(
                    RejectReason::NotCarried,
                    format!("{actor} has no {item} to drop."),
                )
            })?;
        let mut handle = String::new();
        for world_item in dropped {
            handle = self.new_ground_handle(item);
            self.scene.ground.push(GroundEntry {
                handle: handle.clone(),
                entity: world_item,
                item: id.clone(),
            });
            self.pending.push(Pending {
                round: self.round(),
                visibility: Visibility::Public,
                kind: EventKind::ItemDropped {
                    actor: Handle(actor.to_owned()),
                    item: item.to_owned(),
                    handle: Handle(handle.clone()),
                },
            });
        }
        // Dropping a wielded weapon can change what the creature's next options are.
        self.listed = None;
        self.close_finished_fight();
        self.drain();
        Ok(handle)
    }

    /// `place_item`: lays one item from the registry at an anchor of the scene.
    pub fn place_item(&mut self, item: &str, handle: &str, at: &str) -> Result<(), ApiError> {
        let id = ground_item_id(item)?;
        if !crate::scene::is_snake_case(handle) || handle == "dm" {
            return Err(error(
                ErrorCode::BadRequest,
                format!("The handle {handle:?} must be a plain snake_case name, not dm."),
            ));
        }
        if self.handle_taken(handle) {
            return Err(error(
                ErrorCode::BadRequest,
                format!("The handle {handle} is already taken in this scene."),
            ));
        }
        let anchor = self
            .scene
            .anchors
            .iter()
            .find(|a| a.id == at)
            .ok_or_else(|| {
                error(
                    ErrorCode::BadRequest,
                    format!("The scene has no anchor {at}."),
                )
            })?;
        let world_item = WorldItemTemplate {
            item: id.clone(),
            position: to_core_point(anchor.position_ft),
        }
        .spawn(&mut self.engine, None)
        .expect("spawning a world item can't fail");
        self.scene.ground.push(GroundEntry {
            handle: handle.to_owned(),
            entity: world_item,
            item: id,
        });
        self.pending.push(Pending {
            round: self.round(),
            visibility: Visibility::Public,
            kind: EventKind::ItemPlaced {
                item: item.to_owned(),
                handle: Handle(handle.to_owned()),
                at: at.to_owned(),
            },
        });
        self.close_finished_fight();
        self.drain();
        Ok(())
    }

    /// `pick_up`: takes an item lying within 5 feet into the actor's pack, out of a fight.
    pub fn pick_up(&mut self, actor: &str, item: &str) -> Result<(), ApiError> {
        if self.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "pick_up is served out of combat only; in a fight the actor's pick_up option \
                 does it.",
            ));
        }
        let entity = self.entity(actor)?;
        let index = self
            .scene
            .ground
            .iter()
            .position(|g| g.handle == item)
            .ok_or_else(|| {
                error(
                    ErrorCode::UnknownCreature,
                    format!("Nothing called {item} lies in this scene."),
                )
            })?;
        let ground = self.scene.ground[index].clone();
        self.require_conscious(entity, actor, "pick anything up")?;
        let near = systems::geometry::get_foot_position(&self.engine.world, entity)
            .zip(item_position(&self.engine, ground.entity))
            .is_some_and(|(feet, lies)| {
                let d = feet - lies;
                (d.x.abs().max(d.z.abs()) + d.y.abs()) / METERS_PER_FOOT <= PICK_UP_FT
            });
        if !near {
            return Err(rejected(
                RejectReason::OutOfRange,
                format!("{actor} must be within 5 feet of {item}; move there first."),
            ));
        }
        ensure_inventory(&mut self.engine, entity);
        systems::inventory::pick_up(&mut self.engine, entity, ground.entity)
            .expect("a scene's ground item is a world item");
        // `drain` logs `item_picked_up` from core's event and takes the item off the ground.
        self.close_finished_fight();
        self.drain();
        Ok(())
    }

    /// Whether a creature, a spawn yet to come, an item on the ground or a mark of this scene has
    /// `handle`.
    pub(super) fn handle_taken(&self, handle: &str) -> bool {
        self.scene.creatures.iter().any(|c| c.handle == handle)
            || self
                .scene
                .spawns
                .iter()
                .any(|s| s.creatures.iter().any(|c| c.handle.0 == handle))
            || self.scene.ground.iter().any(|g| g.handle == handle)
            || self.marks().iter().any(|m| m.handle.0 == handle)
    }

    /// The first free `<item>_<n>` handle, counting from 1.
    pub(super) fn new_ground_handle(&self, item: &str) -> String {
        (1..)
            .map(|n| format!("{item}_{n}"))
            .find(|h| !self.handle_taken(h))
            .expect("some number is free")
    }
}

/// Why `item` cannot be laid on the ground, for a pack's load (MAP-73). A pack is checked before
/// any server starts, so this may be the first read of the registries: ours are added first.
pub fn check_ground_item(item: &str) -> Result<(), String> {
    crate::adapter::use_registry_overlay();
    ground_item_id(item).map(drop).map_err(|e| e.message)
}

/// An item that can lie on the ground: any registry item but a stat block's own weapon. A natural
/// weapon (a wolf's Bite) weighs nothing and is worth nothing in core's registry, which says of
/// each "only a monster stat block equips it; it is not loot" (Copilot on table #854); a
/// stat-block weapon with a price is its monster's own (`monster_weapon`).
fn ground_item_id(item: &str) -> Result<ItemId, ApiError> {
    let id = core_item_id(item)?;
    if stat_block_only(&id) {
        return Err(error(
            ErrorCode::BadRequest,
            format!(
                "{item} is part of a creature's stat block, not a thing that can lie on the ground."
            ),
        ));
    }
    Ok(id)
}

/// Whether `id` is part of a stat block rather than a thing: a natural weapon, or a monster's own
/// (`ground_item_id`).
pub(super) fn stat_block_only(id: &ItemId) -> bool {
    match ItemsRegistry::get(id) {
        Some(ItemInstance::Weapon(weapon)) => {
            let item = weapon.item();
            (item.weight.get::<uom::si::mass::kilogram>() == 0.0
                && item.value.values.values().all(|coins| *coins == 0))
                || monster_weapon(id)
        }
        _ => false,
    }
}

/// Whether `id` is a weapon only one monster's stat block equips, priced like the weapon it
/// stands in for (the Guard Captain's 2d10 Longsword, 3 lb and 15 GP): core names each one after
/// its monster, `<monster>_<weapon>`, and lists it in that monster's gear (Copilot on table #862).
fn monster_weapon(id: &ItemId) -> bool {
    let short = |id: &str| id.rsplit('.').next().unwrap_or_default().to_owned();
    let item = short(&id.to_string());
    MonstersRegistry::keys().any(|monster| {
        item.starts_with(&format!("{}_", short(&monster.to_string())))
            && MonstersRegistry::get(monster).is_some_and(|block| block.gear.contains(id))
    })
}

/// Whether `id` is a weapon: the one thing in a slot a creature only holds, so a drop lets it
/// go at once.
fn is_weapon(id: &ItemId) -> bool {
    matches!(ItemsRegistry::get(id), Some(ItemInstance::Weapon(_)))
}

/// How far `item` lies from `actor`'s feet on the grid, in feet, as a melee reach counts it.
pub(super) fn item_distance_ft(engine: &EngineState, actor: Entity, item: Entity) -> f32 {
    systems::geometry::get_foot_position(&engine.world, actor)
        .zip(item_position(engine, item))
        .map(|(feet, lies)| {
            let d = feet - lies;
            round_ft(d.x.abs().max(d.z.abs()) + d.y.abs())
        })
        .unwrap_or(0.0)
}

/// Where an item lies.
fn item_position(engine: &EngineState, entity: Entity) -> Option<Point3<f32>> {
    engine
        .world
        .get::<&Pose>(entity)
        .ok()
        .map(|pose| Point3::from(pose.translation.vector))
}

/// The registry's display name of an item (`Scimitar`).
pub(super) fn item_display_name(item: &ItemId) -> String {
    match ItemsRegistry::get(item) {
        Some(instance) => instance.item().name.clone(),
        None => short_item_id(item),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A monster's own weapons never lie on the ground, priced or not; the weapon it stands in
    /// for, and a monster's ordinary gear, do.
    #[test]
    fn only_ordinary_weapons_lie_on_the_ground() {
        for own in ["wolf_bite", "guard_captain_longsword", "spy_shortsword"] {
            assert!(ground_item_id(own).is_err(), "{own}");
        }
        for loot in ["longsword", "scimitar", "shortsword", "rope"] {
            assert!(ground_item_id(loot).is_ok(), "{loot}");
        }
    }
}
