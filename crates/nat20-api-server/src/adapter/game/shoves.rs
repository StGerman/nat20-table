//! Creatures shoved out of their place: a Push weapon's blow, Thunderwave, a hooves' kick
//! (CON-127). Core moves them over the next ticks and logs nothing, so the adapter watches the
//! ticks and logs a `moved` itself. A creature that vanishes here to appear there (Misty Step,
//! API-101) is logged the same way, as a move of its own. So the ticks also show who a spell
//! sets walking (Dissonant Whispers, DAT-15), whose walk is logged as any other.

use super::*;

/// A creature that leaves where it stood without a walk.
pub(super) struct Shove {
    entity: Entity,
    from: Point3<f32>,
    /// The anchor it went to by its own will; `forced` is false then.
    anchor: Option<String>,
    /// A blow or a spell pushed or pulled it.
    forced: bool,
    /// It was drawn toward whoever moved it (API-108).
    pulled: bool,
}

impl Game {
    /// One engine tick, noting who starts to fly in it and who a spell sets walking.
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
                    anchor: None,
                    forced: true,
                    pulled: false,
                })
            })
            .collect();
        self.engine.update(TICK_SECONDS);
        self.note_flights(&before);
        let engine = &self.engine;
        self.shoves.extend(before.into_iter().filter_map(|shove| {
            let state = engine.world.get::<&ActivityState>(shove.entity).ok()?;
            match *state {
                ActivityState::Displaced { pulled, .. } => Some(Shove { pulled, ..shove }),
                _ => None,
            }
        }));
    }

    /// A creature that walks though no command, script or option of its own sent it: one that
    /// flees from Dissonant Whispers. Its walk is logged after what the spell did to it.
    fn note_flights(&mut self, before: &[Shove]) {
        let mover = self.provokers.as_ref().map(|(mover, _)| *mover);
        for stood in before {
            let walking = self
                .engine
                .world
                .get::<&ActivityState>(stood.entity)
                .is_ok_and(|state| matches!(*state, ActivityState::Moving { .. }));
            let sent = mover == Some(stood.entity)
                || self.walks.iter().any(|walk| walk.entity == stood.entity);
            if walking && !sent {
                self.walks.push(Walk {
                    entity: stood.entity,
                    from: stood.from,
                    after_reaction: true,
                    anchor: None,
                });
            }
        }
    }

    /// `entity` about to take an option that carries it to a free space, from where it stands;
    /// `None` for any other option.
    pub(super) fn leap_of(
        &self,
        entity: Entity,
        option: &ActionOption,
        aim: Option<&Aim>,
    ) -> Option<Shove> {
        if option.targeting != Targeting::Point {
            return None;
        }
        Some(Shove {
            entity,
            from: systems::geometry::get_foot_position(&self.engine.world, entity)?,
            anchor: match aim {
                Some(Aim::Anchor { anchor }) => Some(anchor.clone()),
                _ => None,
            },
            forced: false,
            pulled: false,
        })
    }

    /// Logs each shove as a `moved`, `forced` unless the creature went by itself, once the creature has landed, after what the batch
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
                    anchor: shove.anchor,
                    mark: None,
                    forced: shove.forced.then_some(true),
                    pulled: shove.pulled.then_some(true),
                },
            ));
        }
    }
}
