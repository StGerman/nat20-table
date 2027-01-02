//! Coin and items changing hands out of combat: `give`, `steal`, `search` and `loot` (ITM-6, API-116). Core moves
//! the coins and items (ENG-28) and computes passive scores (ENG-32); every movement is posted to
//! the session's ledger (`nat20-ledger`) and logged as a `ledger` entry.

use nat20_api_contract::{CarriedItem, Carries, Coins, Goods, LedgerGoods, LedgerReason, Purse};
use nat20_core::components::{
    items::{
        inventory::Inventory,
        money::{Currency, MonetaryValue},
    },
    skill::Skill as CoreSkill,
};

use super::*;

/// How far apart a giver and a receiver may stand: 5 feet, counted on the grid as the SRD
/// counts it (a diagonal square is 5 feet too), with the same 5 cm of slack as a melee reach
/// (`REACH_M`) for a position core rounded.
const REACH_FT: f32 = 5.0 + 0.05 / METERS_PER_FOOT;

impl Game {
    /// `give`: hands coin or one carried item to a creature within 5 feet.
    pub fn give(&mut self, actor: &str, to: &str, what: &Goods) -> Result<(), ApiError> {
        let (giver, receiver) = self.hand_to_hand(actor, to, "give")?;
        self.require_conscious(giver, actor, "give anything")?;
        if !systems::health::is_alive(&self.engine.world, receiver) {
            return Err(rejected(
                RejectReason::InvalidTarget,
                format!("{to} is dead and cannot take anything."),
            ));
        }
        ensure_inventory(&mut self.engine, giver);
        ensure_inventory(&mut self.engine, receiver);
        let goods = self.move_goods(giver, receiver, what)?;
        // Only a gift that happens closes a fight that ended by itself; a refused one changes nothing.
        self.close_finished_fight();
        self.post(
            actor,
            to,
            goods,
            LedgerReason::Trade,
            None,
            Visibility::Public,
        );
        Ok(())
    }

    /// `steal`: the thief's Sleight of Hand against the target's passive Perception. Returns the
    /// roll's key and whether the theft went unseen. A theft that goes unseen but finds the
    /// target without the goods takes nothing.
    pub fn steal(
        &mut self,
        actor: &str,
        target: &str,
        what: &Goods,
    ) -> Result<CheckOutcome, ApiError> {
        let (thief, victim) = self.hand_to_hand(actor, target, "steal")?;
        self.require_conscious(thief, actor, "steal")?;
        goods_ok(what)?;
        // An amount no ledger entry can carry is refused before the roll, as `give` refuses it.
        if let Goods::Coins { coins } = what {
            copper_u32(monetary(coins).total_in_copper())?;
        }
        self.close_finished_fight();
        ensure_inventory(&mut self.engine, thief);
        ensure_inventory(&mut self.engine, victim);
        // Passive Perception has no cap of 30: core's score is the DC as it is.
        let passive = systems::d20::passive_score(&self.engine, victim, CoreSkill::Perception)
            .clamp(0, i32::from(u8::MAX));
        let (key, total, success) = self.roll_check(
            thief,
            &CheckTest::Skill {
                skill: nat20_api_contract::Skill::SleightOfHand,
            },
            passive as u8,
            DcSource::Passive,
            RollTerms::default(),
        );
        let only_thief = Visibility::Owner {
            handle: Handle(actor.to_owned()),
            also: None,
        };
        // The roll is the thief's and the DM's: the target doesn't know a hand was in its pocket.
        if let Some(roll) = self
            .pending
            .iter_mut()
            .rev()
            .find(|p| matches!(p.kind, EventKind::Roll { .. }))
        {
            roll.visibility = only_thief.clone();
        }
        if success {
            // The victim not carrying `what` takes nothing and logs nothing (§4.9); the amount
            // and the item were checked before the roll, so that is the only refusal left.
            if let Ok(goods) = self.move_goods(victim, thief, what) {
                self.post(
                    target,
                    actor,
                    goods,
                    LedgerReason::Theft,
                    Some(RollId(key.clone())),
                    only_thief,
                );
            }
        } else {
            self.pending.push(Pending {
                round: None,
                visibility: Visibility::Public,
                kind: EventKind::TheftNoticed {
                    thief: Handle(actor.to_owned()),
                    target: Handle(target.to_owned()),
                },
            });
        }
        self.drain();
        Ok(CheckOutcome {
            key,
            total,
            success,
        })
    }

    /// `search`: names the coins and pack items of a fallen or surrendered creature within 5
    /// feet, to everyone. Nothing moves, and nothing found is an answer.
    pub fn search(&mut self, actor: &str, from: &str) -> Result<(), ApiError> {
        let (_, fallen) = self.over_the_fallen(actor, from, "search")?;
        let coins = purse(&self.engine, fallen).coins;
        let items = stacks(&carried_items(&self.engine, fallen))
            .into_iter()
            .map(|(item, quantity)| CarriedItem {
                item: short_item_id(&item),
                quantity,
            })
            .collect();
        self.close_finished_fight();
        self.pending.push(Pending {
            round: None,
            visibility: Visibility::Public,
            kind: EventKind::Searched {
                actor: Handle(actor.to_owned()),
                from: Handle(from.to_owned()),
                coins,
                items,
            },
        });
        Ok(())
    }

    /// `loot`: takes what is named from a fallen or surrendered creature within 5 feet, or
    /// every coin and carried item when nothing is. Worn and wielded gear stays.
    pub fn loot(&mut self, actor: &str, from: &str, what: Option<&Goods>) -> Result<(), ApiError> {
        let (looter, fallen) = self.over_the_fallen(actor, from, "loot")?;
        ensure_inventory(&mut self.engine, looter);
        ensure_inventory(&mut self.engine, fallen);
        let taken = match what {
            Some(what) => vec![self.move_goods(fallen, looter, what)?],
            None => self.take_everything(looter, fallen, from)?,
        };
        self.close_finished_fight();
        for goods in taken {
            self.post(
                from,
                actor,
                goods,
                LedgerReason::Loot,
                None,
                Visibility::Public,
            );
        }
        Ok(())
    }

    /// Moves every coin and carried item from the fallen creature to the looter; what moved,
    /// the coins first.
    fn take_everything(
        &mut self,
        looter: Entity,
        fallen: Entity,
        from: &str,
    ) -> Result<Vec<LedgerGoods>, ApiError> {
        let (money, items) = {
            let inventory =
                systems::helpers::get_component::<Inventory>(&self.engine.world, fallen);
            (inventory.money().clone(), inventory.items().to_vec())
        };
        if money.total_in_copper() == 0 && items.is_empty() {
            return Err(rejected(
                RejectReason::NothingCarried,
                format!("{from} carries nothing."),
            ));
        }
        let mut taken = Vec::new();
        if money.total_in_copper() > 0 {
            let copper = copper_u32(money.total_in_copper())?;
            systems::inventory::give_money(&mut self.engine.world, fallen, looter, money)
                .map_err(|_| error(ErrorCode::Internal, "the fallen creature's purse moved"))?;
            taken.push(LedgerGoods::Coins { copper });
        }
        for (item, quantity) in stacks(&items) {
            for _ in 0..quantity {
                systems::inventory::give_item(&mut self.engine.world, fallen, looter, &item);
            }
            taken.push(LedgerGoods::Item {
                item: short_item_id(&item),
                quantity,
            });
        }
        // Core moves items between packs without touching what they do for their holders.
        for holder in [fallen, looter] {
            systems::attunement::sync_carried(&mut self.engine, holder);
        }
        Ok(taken)
    }

    /// The creature that goes through another's things and the one they belong to: within 5
    /// feet, the first conscious, the second dead, at 0 Hit Points or surrendered.
    fn over_the_fallen(
        &self,
        actor: &str,
        from: &str,
        verb: &str,
    ) -> Result<(Entity, Entity), ApiError> {
        let (taker, fallen) = self.hand_to_hand(actor, from, verb)?;
        self.require_conscious(taker, actor, verb)?;
        let down = !systems::health::is_alive(&self.engine.world, fallen)
            || life_state_name(&self.engine, fallen) != "normal";
        if !down && !self.yielded.contains(&fallen) {
            return Err(rejected(
                RejectReason::NotFallen,
                format!(
                    "{from} is still on its feet; only a fallen or surrendered creature can be {verb}ed."
                ),
            ));
        }
        Ok((taker, fallen))
    }

    /// The two creatures of a hand-to-hand exchange: explore mode, two different creatures,
    /// within 5 feet of each other. Off the grid's squares a `move` to a creature can end with
    /// their middles a little over 5 feet apart, and that is beside it here too: "move there
    /// first" would otherwise ask for a move already made.
    fn hand_to_hand(
        &self,
        actor: &str,
        other: &str,
        verb: &str,
    ) -> Result<(Entity, Entity), ApiError> {
        if self.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                format!("{verb} is served out of combat only."),
            ));
        }
        let a = self.entity(actor)?;
        let b = self.entity(other)?;
        if a == b {
            return Err(rejected(
                RejectReason::InvalidTarget,
                format!("{actor} cannot {verb} with itself."),
            ));
        }
        let near = grid_distance_ft(&self.engine, a, b).is_some_and(|ft| ft <= REACH_FT)
            || self.beside(a, b);
        if !near {
            return Err(rejected(
                RejectReason::OutOfRange,
                format!("{actor} must be within 5 feet of {other}; move there first."),
            ));
        }
        Ok((a, b))
    }

    /// Whether `a` stands where a `move` to `b` would have left it.
    fn beside(&self, a: Entity, b: Entity) -> bool {
        let world = &self.engine.world;
        let feet = systems::geometry::get_foot_position(world, a);
        let target = TargetInstance::Entity {
            entity: EntityIdentifier::from_world(world, b),
            point_on_entity: None,
        };
        feet.zip(target.position(world))
            .is_some_and(|(feet, point)| self.stands_beside(a, &feet, &point))
    }

    pub(super) fn require_conscious(
        &self,
        entity: Entity,
        handle: &str,
        what: &str,
    ) -> Result<(), ApiError> {
        if !systems::health::is_alive(&self.engine.world, entity)
            || life_state_name(&self.engine, entity) != "normal"
        {
            return Err(rejected(
                RejectReason::ConditionPrevents,
                format!("{handle} is down and cannot {what}."),
            ));
        }
        Ok(())
    }

    /// Moves `what` from `from` to `to` through core, all or nothing; returns it as the ledger
    /// names it.
    fn move_goods(
        &mut self,
        from: Entity,
        to: Entity,
        what: &Goods,
    ) -> Result<LedgerGoods, ApiError> {
        goods_ok(what)?;
        match what {
            Goods::Coins { coins } => {
                let value = monetary(coins);
                let copper = copper_u32(value.total_in_copper())?;
                systems::inventory::give_money(&mut self.engine.world, from, to, value).map_err(
                    |_| {
                        rejected(
                            RejectReason::InsufficientFunds,
                            "The purse holds less than that, counted with change.",
                        )
                    },
                )?;
                Ok(LedgerGoods::Coins { copper })
            }
            Goods::Item { item } => {
                let id = core_item_id(item)?;
                if !systems::inventory::give_item(&mut self.engine.world, from, to, &id) {
                    return Err(rejected(
                        RejectReason::NotCarried,
                        format!(
                            "No {} is carried there (worn or wielded gear can't change hands).",
                            names::item_name(&id)
                        ),
                    ));
                }
                for holder in [from, to] {
                    systems::attunement::sync_carried(&mut self.engine, holder);
                }
                Ok(LedgerGoods::Item {
                    item: item.clone(),
                    quantity: 1,
                })
            }
        }
    }

    /// Logs one ledger entry; the session posts it to its journal (`nat20-ledger`) once the
    /// roll a theft cites has its logged id.
    pub(super) fn post(
        &mut self,
        from: &str,
        to: &str,
        what: LedgerGoods,
        reason: LedgerReason,
        roll_id: Option<RollId>,
        visibility: Visibility,
    ) {
        self.pending.push(Pending {
            round: None,
            visibility,
            kind: EventKind::Ledger {
                from: from.to_owned(),
                to: to.to_owned(),
                what,
                reason,
                roll_id,
            },
        });
    }
}

/// The pack of a creature, item by item; empty for one that has none.
fn carried_items(engine: &EngineState, entity: Entity) -> Vec<ItemId> {
    engine
        .world
        .get::<&Inventory>(entity)
        .map(|inventory| inventory.items().to_vec())
        .unwrap_or_default()
}

/// The items by kind, in the order the first of each comes, with how many there are.
fn stacks(items: &[ItemId]) -> Vec<(ItemId, u32)> {
    let mut stacks: Vec<(ItemId, u32)> = Vec::new();
    for item in items {
        match stacks.iter_mut().find(|(id, _)| id == item) {
            Some((_, n)) => *n += 1,
            None => stacks.push((item.clone(), 1)),
        }
    }
    stacks
}

/// A creature's purse as the sheet shows it.
pub fn purse(engine: &EngineState, entity: Entity) -> Purse {
    let Ok(inventory) = engine.world.get::<&Inventory>(entity) else {
        return Purse {
            coins: Coins::default(),
            total_cp: 0,
        };
    };
    let money = inventory.money();
    let held = |c: Currency| money.values.get(&c).copied().unwrap_or(0);
    Purse {
        coins: Coins {
            cp: held(Currency::Copper),
            sp: held(Currency::Silver),
            ep: held(Currency::Electrum),
            gp: held(Currency::Gold),
            pp: held(Currency::Platinum),
        },
        total_cp: money.total_in_copper(),
    }
}

/// The most of one item a scene, spawn, placement or NPC can give a creature to carry.
pub(crate) const MAX_CARRIED: u32 = 100;

/// Checks what a creature is to carry, before anything is spawned: every item exists, no more
/// than [`MAX_CARRIED`] of one item, and the coins fit in a purse.
pub fn check_carries(carries: &Carries) -> Result<(), String> {
    // Rows of the same item add up: the cap is per item, not per row.
    let mut totals: std::collections::BTreeMap<&str, u32> = std::collections::BTreeMap::new();
    for CarriedItem { item, quantity } in &carries.items {
        core_item_id(item).map_err(|e| e.message)?;
        let total = totals.entry(item.as_str()).or_default();
        *total = total.saturating_add(*quantity);
        if *total > MAX_CARRIED {
            return Err(format!(
                "carries {total} {item}; at most {MAX_CARRIED} of one item"
            ));
        }
    }
    Inventory::new()
        .checked_add_money(&monetary(&carries.coins))
        .map_err(|_| "carries more coins than a purse holds".to_string())
}

/// Gives a freshly spawned creature what its scene entry says it carries.
pub fn add_carries(
    engine: &mut EngineState,
    entity: Entity,
    carries: &Carries,
) -> Result<(), String> {
    check_carries(carries)?;
    ensure_inventory(engine, entity);
    for CarriedItem { item, quantity } in &carries.items {
        let id = core_item_id(item).map_err(|e| e.message)?;
        for _ in 0..*quantity {
            systems::inventory::add_item(&mut engine.world, entity, id.clone());
        }
    }
    systems::attunement::sync_carried(engine, entity);
    systems::helpers::get_component_mut::<Inventory>(&mut engine.world, entity)
        .checked_add_money(&monetary(&carries.coins))
        .map_err(|_| "carries more coins than a purse holds".to_string())
}

/// What the stat block alone put in the pack of a creature just spawned from `def`: all it
/// carries but what `def` gives it. Empty for a character, whose pregen is not a block.
pub fn block_pack(
    engine: &EngineState,
    entity: Entity,
    def: &nat20_api_contract::SceneCreature,
) -> Vec<ItemId> {
    if def.monster.is_none() {
        return Vec::new();
    }
    let mut pack = carried_items(engine, entity);
    for CarriedItem { item, quantity } in def.carries.iter().flat_map(|c| &c.items) {
        if let Ok(id) = core_item_id(item) {
            for _ in 0..*quantity {
                take_one(&mut pack, &id);
            }
        }
    }
    pack
}

/// Takes one `item` out of `pack`, when it is there.
pub fn take_one(pack: &mut Vec<ItemId>, item: &ItemId) {
    if let Some(at) = pack.iter().position(|id| id == item) {
        pack.remove(at);
    }
}

fn goods_ok(what: &Goods) -> Result<(), ApiError> {
    match what {
        Goods::Coins { coins } if monetary(coins).total_in_copper() == 0 => {
            Err(error(ErrorCode::BadRequest, "Name at least one coin."))
        }
        Goods::Item { item } => core_item_id(item).map(|_| ()),
        Goods::Coins { .. } => Ok(()),
    }
}

pub(crate) fn monetary(coins: &Coins) -> MonetaryValue {
    let mut value = MonetaryValue::new();
    for (currency, amount) in [
        (Currency::Copper, coins.cp),
        (Currency::Silver, coins.sp),
        (Currency::Electrum, coins.ep),
        (Currency::Gold, coins.gp),
        (Currency::Platinum, coins.pp),
    ] {
        if amount > 0 {
            value.add(currency, amount);
        }
    }
    value
}

fn copper_u32(copper: u64) -> Result<u32, ApiError> {
    u32::try_from(copper).map_err(|_| {
        error(
            ErrorCode::BadRequest,
            "That is more coin than one ledger entry carries.",
        )
    })
}

/// The core id of an item named as on the sheet (`potion_of_healing`).
pub(super) fn core_item_id(item: &str) -> Result<ItemId, ApiError> {
    let id = ItemId::new("nat20_core", format!("item.{item}"));
    if ItemsRegistry::get(&id).is_none() {
        return Err(error(
            ErrorCode::BadRequest,
            format!("There is no item {item}."),
        ));
    }
    Ok(id)
}

/// The sheet's name for a core item id: `nat20_core::item.potion_of_healing` is
/// `potion_of_healing`.
pub(super) fn short_item_id(item: &ItemId) -> String {
    let full = item.to_string();
    full.rsplit_once("item.")
        .map(|(_, short)| short.to_owned())
        .unwrap_or(full)
}

/// Distance on the grid in feet: the larger of the two level offsets (a diagonal square counts
/// 5 feet, SRD 5.2.1), plus the height difference.
fn grid_distance_ft(engine: &EngineState, a: Entity, b: Entity) -> Option<f32> {
    let pa = systems::geometry::get_foot_position(&engine.world, a)?;
    let pb = systems::geometry::get_foot_position(&engine.world, b)?;
    let d = pa - pb;
    let level = d.x.abs().max(d.z.abs());
    Some((level + d.y.abs()) / METERS_PER_FOOT)
}

/// Monsters spawn without an inventory; one that carries, gives or receives gets an empty one.
pub(super) fn ensure_inventory(engine: &mut EngineState, entity: Entity) {
    if engine.world.get::<&Inventory>(entity).is_err() {
        engine
            .world
            .insert_one(entity, Inventory::new())
            .expect("the creature exists");
    }
}

#[cfg(test)]
mod carries_tests {
    use super::*;
    use nat20_api_contract::Coins;

    fn carries(rows: &[u32]) -> Carries {
        Carries {
            coins: Coins::default(),
            items: rows
                .iter()
                .map(|&quantity| CarriedItem {
                    item: "potion_of_healing".into(),
                    quantity,
                })
                .collect(),
        }
    }

    #[test]
    fn the_cap_counts_every_row_of_one_item() {
        assert!(check_carries(&carries(&[MAX_CARRIED])).is_ok());
        let err = check_carries(&carries(&[MAX_CARRIED, MAX_CARRIED])).unwrap_err();
        assert!(err.contains("at most 100"), "{err}");
        assert!(check_carries(&carries(&[u32::MAX, 1])).is_err());
    }
}

#[cfg(test)]
mod hand_tests {
    use std::path::Path;

    use super::*;

    /// Whoever has just moved to a creature can hand it something, wherever the two stand: in a
    /// Yellow Flag game Bren stood 6 feet from Kit, was told to move there first, moved, stayed
    /// where he was and was refused again (MAP-71).
    #[test]
    fn a_creature_that_moved_to_another_is_near_enough_to_give() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "crowded_yard").unwrap();
        let Ok(mut game) = Game::load(None, &scene, &[], &[], None) else {
            panic!("crowded_yard loads");
        };
        let (bren, maren) = (game.entity("bren").unwrap(), game.entity("maren").unwrap());
        let hers = from_core_point(
            systems::geometry::get_foot_position(&game.engine.world, maren).unwrap(),
        );
        let six_feet_off = MoveTarget::Point {
            point: PointFt {
                x_ft: hers.x_ft - 1.2,
                y_ft: hers.y_ft - 6.0,
                z_ft: hers.z_ft,
            },
        };
        game.move_to("bren", &six_feet_off, false).unwrap();
        let to_maren = MoveTarget::Creature {
            handle: Handle("maren".to_owned()),
        };
        let (_, _, reached, _) = game.move_to("bren", &to_maren, false).unwrap();
        assert!(reached);
        assert!(
            grid_distance_ft(&game.engine, bren, maren).unwrap() > REACH_FT,
            "the walk ends over 5 feet from middle to middle, the case this test is for"
        );
        assert!(game.hand_to_hand("bren", "maren", "give").is_ok());
        assert!(game.hand_to_hand("maren", "bren", "give").is_ok());
    }

    /// Two creatures across a yard are still too far apart.
    #[test]
    fn a_creature_across_the_yard_is_out_of_reach() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "crowded_yard").unwrap();
        let Ok(game) = Game::load(None, &scene, &[], &[], None) else {
            panic!("crowded_yard loads");
        };
        let refused = game.hand_to_hand("bren", "maren", "give").unwrap_err();
        assert_eq!(refused.reason, Some(RejectReason::OutOfRange));
    }
}
