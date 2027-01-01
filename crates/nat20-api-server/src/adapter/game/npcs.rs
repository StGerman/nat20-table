//! Place NPCs in a scene (API-48): placed on the party's arrival from what the world remembers,
//! and read back when the party leaves. The world keeps the record; core holds the creature
//! only while the party is in the NPC's place.

use nat20_api_contract::{CarriedItem, Carries, Coins};
use nat20_core::components::{health::life_state::LifeState, items::inventory::Inventory};

use super::*;

/// A place NPC as core holds them now.
pub struct NpcNow {
    /// Current Hit Points
    pub hp: u32,
    /// The maximum
    pub max_hp: u32,
    /// Not dead (a creature at 0 HP that isn't dead yet counts as alive)
    pub alive: bool,
    /// Coins
    pub coins: Coins,
    /// Items, each kind once, in the order first picked up
    pub items: Vec<CarriedItem>,
}

impl Game {
    /// Places a place NPC at `anchor` with what they carry, as a scripted creature named
    /// `name`, and gives back the Hit Points the party left them with (`hp`; none is full).
    #[allow(clippy::too_many_arguments)]
    pub fn place_npc(
        &mut self,
        handle: &str,
        monster: &str,
        side: Side,
        anchor: &str,
        name: &str,
        carries: &Carries,
        hp: Option<u32>,
    ) -> Result<(), ApiError> {
        self.place_creature(
            &Handle(handle.to_owned()),
            monster,
            side,
            &Placement::Anchor {
                anchor: anchor.to_owned(),
            },
            Some(name),
            Some(carries),
        )?;
        self.name_person(handle, handle);
        if let Some(hp) = hp {
            let entity = self.entity(handle)?;
            systems::health::restore(&mut self.engine.world, entity, hp);
        }
        Ok(())
    }

    /// Says which person of the story a creature placed in play is, by their `npc` id. One the
    /// scene file lists is named there.
    pub fn name_person(&mut self, handle: &str, npc: &str) {
        for creature in &mut self.scene.creatures {
            if creature.handle == handle {
                creature.npc = Some(npc.to_owned());
            }
        }
    }

    /// Has a creature placed in play hold its place, as a scene creature's `stays` does.
    pub fn hold_place(&mut self, handle: &str) {
        for creature in &mut self.scene.creatures {
            if creature.handle == handle {
                creature.stays = true;
            }
        }
    }

    /// Whether a creature in the scene is dead; false for one not in it.
    pub fn is_dead(&self, handle: &str) -> bool {
        self.entity(handle).is_ok_and(|entity| {
            self.engine
                .world
                .get::<&LifeState>(entity)
                .is_ok_and(|l| matches!(*l, LifeState::Dead))
        })
    }

    /// A place NPC as core holds them now; none when they aren't in the scene. Their items are
    /// what they carry beside what their stat block gives.
    pub fn npc_now(&self, handle: &str) -> Option<NpcNow> {
        let entity = self.entity(handle).ok()?;
        let world = &self.engine.world;
        let (hp, max_hp) = world
            .get::<&HitPoints>(entity)
            .map(|h| (h.current(), h.max()))
            .ok()?;
        let alive = world
            .get::<&LifeState>(entity)
            .map_or(hp > 0, |l| !matches!(*l, LifeState::Dead));
        let mut items: Vec<CarriedItem> = Vec::new();
        if let Ok(inventory) = world.get::<&Inventory>(entity) {
            let mut pack = inventory.items().to_vec();
            let here = self.scene.creatures.iter().find(|c| c.entity == entity);
            for id in here.iter().flat_map(|c| &c.block_pack) {
                goods::take_one(&mut pack, id);
            }
            for id in &pack {
                let item = goods::short_item_id(id);
                match items.iter_mut().find(|i| i.item == item) {
                    Some(line) => line.quantity += 1,
                    None => items.push(CarriedItem { item, quantity: 1 }),
                }
            }
        }
        Some(NpcNow {
            hp,
            max_hp,
            alive,
            coins: goods::purse(&self.engine, entity).coins,
            items,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    /// A person left down by an earlier fight in the scene does not join the next as an ally
    /// (ENG-48): a fight refuses a downed participant.
    #[test]
    fn a_downed_person_never_joins_a_wagon_fight() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "vale_town").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[], None) else {
            panic!("vale_town loads");
        };
        game.place_npc(
            "hal",
            "guard",
            Side::Neutral,
            "wagon",
            "Hal",
            &Carries {
                coins: Coins::default(),
                items: Vec::new(),
            },
            None,
        )
        .unwrap();
        let entity = game.entity("hal").unwrap();
        *game.engine.world.get::<&mut LifeState>(entity).unwrap() = LifeState::Stable;
        let refused = game.make_ally("hal").unwrap_err();
        assert!(refused.message.contains("is down"), "{}", refused.message);
        *game.engine.world.get::<&mut LifeState>(entity).unwrap() = LifeState::Normal;
        game.make_ally("hal").unwrap();
    }

    /// A townsperson the party left hurt comes back as hurt, with the coin they had.
    #[test]
    fn a_place_npc_comes_back_with_the_hit_points_and_coin_they_were_left_with() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "vale_town").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[], None) else {
            panic!("vale_town loads");
        };
        let carries = Carries {
            coins: Coins {
                gp: 4,
                ..Coins::default()
            },
            items: vec![CarriedItem {
                item: "potion_of_healing".to_owned(),
                quantity: 2,
            }],
        };
        game.place_npc(
            "hal",
            "guard",
            Side::Neutral,
            "wagon",
            "Hal",
            &carries,
            Some(3),
        )
        .unwrap();
        let now = game.npc_now("hal").unwrap();
        assert_eq!(now.hp, 3);
        assert!(now.max_hp > 3);
        assert!(now.alive);
        assert_eq!(now.coins.gp, 4);
        assert_eq!(now.items, carries.items);
        assert!(game.npc_now("nobody").is_none());

        // At full when none is given.
        game.place_npc(
            "ada",
            "commoner",
            Side::Neutral,
            "wagon",
            "Ada",
            &Carries {
                coins: Coins::default(),
                items: Vec::new(),
            },
            None,
        )
        .unwrap();
        let ada = game.npc_now("ada").unwrap();
        assert_eq!(ada.hp, ada.max_hp);
    }

    /// What the stat block puts in a pack stays the block's: a priest left and met again has one
    /// amulet, not one more each time (MAP-74).
    #[test]
    fn a_place_npc_does_not_come_back_with_their_blocks_pack_twice() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "vale_town").unwrap();
        crate::adapter::seed_dice(1);
        let Ok(mut game) = Game::load(None, &scene, &[], &[], None) else {
            panic!("vale_town loads");
        };
        let carries = Carries {
            coins: Coins::default(),
            items: vec![CarriedItem {
                item: "holy_symbol_amulet".to_owned(),
                quantity: 1,
            }],
        };
        game.place_npc(
            "ada",
            "priest_acolyte",
            Side::Neutral,
            "wagon",
            "Ada",
            &carries,
            None,
        )
        .unwrap();
        let entity = game.entity("ada").unwrap();
        let pack = game
            .engine
            .world
            .get::<&Inventory>(entity)
            .unwrap()
            .items()
            .len();
        assert_eq!(pack, 2, "the block's amulet and her own");
        assert_eq!(game.npc_now("ada").unwrap().items, carries.items);
    }
}
