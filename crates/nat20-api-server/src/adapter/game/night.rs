//! A night on the road or at an inn (API-42): the inn fee, the day's food and the
//! Malnutrition save (ENG-29), and the Long Rest (ENG-30), all through core.

use nat20_api_contract::{Coins, Handle, LedgerGoods, LedgerReason};
use nat20_core::{components::items::inventory::Inventory, systems::exhaustion::Meal};

use super::*;

/// A day's food for one Small or Medium creature, in quarter pounds: what a ration or an inn's
/// board gives (SRD 5.2.1, Rations; Food Needs per Day).
pub const DAYS_FOOD_QUARTER_LB: u32 = 4;

impl Game {
    /// The coin in a creature's purse, counted in copper.
    pub fn purse_total_cp(&self, handle: &str) -> Result<u64, ApiError> {
        let entity = self.entity(handle)?;
        Ok(goods::purse(&self.engine, entity).total_cp)
    }

    /// Pays `copper` from a creature's purse to `world` with change, all or nothing, and logs
    /// the `ledger` entry (public).
    pub fn pay_world(
        &mut self,
        handle: &str,
        copper: u32,
        reason: LedgerReason,
    ) -> Result<(), ApiError> {
        let entity = self.entity(handle)?;
        let value = goods::monetary(&Coins {
            cp: copper,
            ..Coins::default()
        });
        systems::inventory::remove_money(&mut self.engine.world, entity, value).map_err(|_| {
            rejected(
                RejectReason::InsufficientFunds,
                format!("{handle}'s purse holds less than {copper} cp, counted with change."),
            )
        })?;
        self.post(
            handle,
            "world",
            LedgerGoods::Coins { copper },
            reason,
            None,
            Visibility::Public,
        );
        Ok(())
    }

    /// Ends a creature's day with `eaten_quarter_lb` of food: core runs the Malnutrition rules,
    /// and its saving throw, when one is due, is logged like any other. Returns whether the
    /// creature ate its full day's food.
    pub fn end_of_day(&mut self, handle: &str, eaten_quarter_lb: u32) -> Result<bool, ApiError> {
        let entity = self.entity(handle)?;
        self.drain();
        let meal = systems::exhaustion::end_of_day(&mut self.engine, entity, eaten_quarter_lb);
        self.engine.update(0.0);
        self.drain();
        self.log_unseen_changes();
        Ok(meal == Meal::Full)
    }

    /// A night of `minutes` for the party, with the Long Rest in its last `rest_minutes`: the
    /// hours before them pass first, as the party sets up camp and keeps the evening. Then
    /// those who can take a Long Rest (at least 1 Hit Point, 16 hours since their last) take
    /// one through core, the rest's hours pass for everyone in the scene, and the rest
    /// finishes. A night called in the afternoon thus sleeps from the evening, not from the
    /// moment it is called. Returns who rested and who could not.
    pub fn night(
        &mut self,
        party: &[Handle],
        minutes: u32,
        rest_minutes: u32,
    ) -> Result<(Vec<Handle>, Vec<Handle>), ApiError> {
        self.drain();
        self.close_finished_fight();
        let rest_minutes = rest_minutes.min(minutes);
        self.pass_minutes(minutes - rest_minutes);
        let mut rested = Vec::new();
        let mut not_rested = Vec::new();
        let mut entities = Vec::new();
        for handle in party {
            let entity = self.entity(&handle.0)?;
            if systems::health::is_alive(&self.engine.world, entity)
                && systems::time::long_rest_wait_left(&self.engine.world, entity) <= 0.0
            {
                rested.push(handle.clone());
                entities.push(entity);
            } else {
                not_rested.push(handle.clone());
            }
        }
        self.drain();
        if !entities.is_empty() {
            systems::time::start_rest(&mut self.engine, entities.clone(), &RestKind::Long)
                .map_err(|e| error(ErrorCode::Internal, format!("core refused the rest: {e:?}")))?;
        }
        self.pass_minutes(rest_minutes);
        if !entities.is_empty() {
            systems::time::finish_rest(&mut self.engine, entities)
                .map_err(|e| error(ErrorCode::Internal, format!("core refused the rest: {e:?}")))?;
        }
        self.engine.update(0.0);
        self.drain();
        self.log_unseen_changes();
        self.mornings = rested.iter().map(|h| h.0.clone()).collect();
        Ok((rested, not_rested))
    }

    /// Pays `copper` from the world into a creature's purse (a road card's gain) and logs the
    /// `ledger` entry (public).
    pub fn receive_world(
        &mut self,
        handle: &str,
        copper: u32,
        reason: LedgerReason,
    ) -> Result<(), ApiError> {
        self.receive("world", handle, copper, reason)
    }

    /// Pays `copper` into a creature's purse from a holder outside core (`world`, or a world
    /// NPC's purse as `npc:<id>`) and logs the `ledger` entry (public).
    pub fn receive(
        &mut self,
        from: &str,
        handle: &str,
        copper: u32,
        reason: LedgerReason,
    ) -> Result<(), ApiError> {
        let entity = self.entity(handle)?;
        goods::ensure_inventory(&mut self.engine, entity);
        let value = goods::monetary(&Coins {
            cp: copper,
            ..Coins::default()
        });
        systems::helpers::get_component_mut::<Inventory>(&mut self.engine.world, entity)
            .checked_add_money(&value)
            .map_err(|_| {
                error(
                    ErrorCode::Internal,
                    format!("{handle}'s purse cannot hold {copper} cp more."),
                )
            })?;
        self.post(
            from,
            handle,
            LedgerGoods::Coins { copper },
            reason,
            None,
            Visibility::Public,
        );
        Ok(())
    }

    /// Gives a creature `levels` Exhaustion levels through core; returns the new level.
    pub fn gain_exhaustion(&mut self, handle: &str, levels: u8) -> Result<u8, ApiError> {
        let entity = self.entity(handle)?;
        self.drain();
        let level = systems::exhaustion::gain(&mut self.engine, entity, levels);
        self.engine.update(0.0);
        self.drain();
        self.log_unseen_changes();
        Ok(level)
    }

    /// Whether the creature is alive and conscious: able to make a check or speak.
    pub fn is_up(&self, handle: &str) -> bool {
        self.entity(handle).is_ok_and(|entity| {
            systems::health::is_alive(&self.engine.world, entity)
                && life_state_name(&self.engine, entity) == "normal"
        })
    }

    /// The creature's Exhaustion level, from core.
    pub fn exhaustion_level(&self, handle: &str) -> Result<u8, ApiError> {
        let entity = self.entity(handle)?;
        Ok(systems::exhaustion::level(&self.engine.world, entity))
    }
}
