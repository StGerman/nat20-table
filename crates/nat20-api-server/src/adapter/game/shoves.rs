//! Creatures shoved out of their place: a Push weapon's blow, Thunderwave, a hooves' kick
//! (CON-127). Core moves them over the next ticks and logs nothing, so the adapter watches the
//! ticks and logs a `moved` itself.

use super::*;

/// A creature pushed or pulled from where it stood.
pub(super) struct Shove {
    entity: Entity,
    from: Point3<f32>,
}

impl Game {
    /// One engine tick, noting who starts to fly in it.
    pub(super) fn tick(&mut self) {
        let before: Vec<Shove> = self
            .scene
            .creatures
            .iter()
            .filter(|c| !self.shoves.iter().any(|s| s.entity == c.entity))
            .filter_map(|c| {
                let from = systems::geometry::get_foot_position(&self.engine.world, c.entity)?;
                Some(Shove {
                    entity: c.entity,
                    from,
                })
            })
            .collect();
        self.engine.update(TICK_SECONDS);
        let engine = &self.engine;
        self.shoves.extend(before.into_iter().filter(|s| {
            engine
                .world
                .get::<&ActivityState>(s.entity)
                .is_ok_and(|state| matches!(*state, ActivityState::Displaced { .. }))
        }));
    }

    /// Logs each shove as a forced `moved` once the creature has landed, after what the batch
    /// already says of the blow.
    pub(super) fn log_shoves(&mut self, round: Option<u32>, entries: &mut Vec<Pending>) {
        for shove in std::mem::take(&mut self.shoves) {
            if self.is_busy(shove.entity) {
                self.shoves.push(shove);
                continue;
            }
            let landed = systems::geometry::get_foot_position(&self.engine.world, shove.entity);
            let Some(landed) = landed.filter(|at| (at - shove.from).norm() >= 0.05) else {
                continue;
            };
            entries.push(Pending::public(
                round,
                EventKind::Moved {
                    actor: Handle(self.handle_of(shove.entity)),
                    from: from_core_point(shove.from),
                    to: from_core_point(landed),
                    anchor: None,
                    forced: Some(true),
                },
            ));
        }
    }
}
