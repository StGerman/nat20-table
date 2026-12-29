//! Copying the engine's new events into the log: one batch of entries, with what the engine's
//! events don't say (an item gone off the ground, a walk, a dropped option) put in its place.

use super::*;

/// Puts "combat begins" first within one batch, and each round header right before the first turn
/// that starts after it: the writer stamps the whole batch with the round the engine is in now, so
/// what comes before the header belongs to the round before.
fn put_rounds_in_order(entries: &mut Vec<Pending>) {
    entries.sort_by_key(|e| !matches!(e.kind, EventKind::CombatStarted { .. }));
    let headers: Vec<Pending> = entries
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Round { .. }))
        .cloned()
        .collect();
    entries.retain(|e| !matches!(e.kind, EventKind::Round { .. }));
    for mut header in headers {
        let EventKind::Round { number } = header.kind else {
            continue;
        };
        header.round = Some(number);
        let at = entries
            .iter()
            .position(|e| {
                matches!(e.kind, EventKind::TurnStart { .. }) && e.round.is_none_or(|r| r >= number)
            })
            .unwrap_or(entries.len());
        for entry in &mut entries[..at] {
            if entry.round.is_some_and(|r| r >= number) {
                entry.round = Some(number.saturating_sub(1).max(1));
            }
        }
        entries.insert(at, header);
    }
}

/// Where in `entries` `actor`'s `action` is, if it acted.
fn action_of(entries: &[Pending], actor: &Handle) -> Option<usize> {
    entries
        .iter()
        .position(|e| matches!(&e.kind, EventKind::Action { actor: a, .. } if a == actor))
}

impl Game {
    /// Copies new engine events into the pending log.
    pub(super) fn drain(&mut self) {
        // A reaction prompt holds every walker where it is until it is answered.
        let held = matches!(self.awaiting(), Awaiting::Reaction { .. });
        let engine = &self.engine;
        let encounter = self.encounter.and_then(|id| engine.encounter(&id));
        let round = encounter.map(|e| e.round() as u32);
        let initiative = encounter
            .map(|e| {
                e.initiative_order()
                    .iter()
                    .map(|(entity, _)| self.handle_of(*entity))
                    .collect()
            })
            .unwrap_or_default();
        // Items on the ground answer to their handles too: a `pick_up`'s `action` names the item
        // it takes (§4.19).
        let mut named = self.scene.handles.clone();
        named.extend(
            self.scene
                .ground
                .iter()
                .map(|g| (g.entity, g.handle.clone())),
        );
        let mut writer = LogWriter {
            engine,
            handles: &named,
            round,
            hp: &mut self.hp,
            keys: &mut self.keys,
            initiative,
            concentration: Default::default(),
            area_targets: &self.area_caught,
            rule_dc: false,
        };

        // One engine log holds the encounter's events and the rest, in the order they happened.
        let events = &engine.event_log.events;
        let new_events = &events[self.global_seen.min(events.len())..];
        self.global_seen = events.len();
        let mut entries = Vec::new();
        for event in new_events {
            entries.extend(writer.entries(event));
        }
        let takers: Vec<Entity> = new_events
            .iter()
            .filter_map(|event| match &event.kind {
                EngineKind::ItemPickedUp { entity, .. } => Some(entity.id()),
                _ => None,
            })
            .collect();

        let let_go = new_events
            .iter()
            .filter_map(|event| match &event.kind {
                EngineKind::CompulsionEnded {
                    entity,
                    effect,
                    reason,
                    ..
                } => Some((entity.id(), effect.clone(), *reason)),
                _ => None,
            })
            .collect();
        let dropper = new_events.iter().rev().find_map(|event| match &event.kind {
            EngineKind::ActionRequested { action }
                if action.action_id == systems::compelled::drop_action() =>
            {
                Some(action.actor.id())
            }
            _ => None,
        });

        self.note_ends(let_go);
        self.find_dropped(dropper, round, &mut entries);
        self.take_off_the_ground(&takers, round, &mut entries);
        self.log_walks(held, round, &mut entries);
        self.log_shoves(round, &mut entries);
        self.log_dropped_option(round, &mut entries);
        put_rounds_in_order(&mut entries);
        self.agree_on_hit_points(round, &mut entries);
        self.pending.extend(entries);
    }

    /// An item taken off the ground (`pick_up`, in a fight or out of one) leaves the scene's
    /// ground; core has despawned its world item by now (§4.19).
    fn take_off_the_ground(
        &mut self,
        takers: &[Entity],
        round: Option<u32>,
        entries: &mut Vec<Pending>,
    ) {
        for taker in takers {
            let Some(index) = self
                .scene
                .ground
                .iter()
                .position(|g| !self.engine.world.contains(g.entity))
            else {
                continue;
            };
            let taken = self.scene.ground.remove(index);
            entries.push(Pending::public(
                round,
                EventKind::ItemPickedUp {
                    actor: Handle(self.handle_of(*taker)),
                    item: goods::short_item_id(&taken.item),
                    handle: Handle(taken.handle),
                },
            ));
        }
    }

    /// Whether `entity` is still doing something, a walk included.
    pub(super) fn is_busy(&self, entity: Entity) -> bool {
        self.engine
            .world
            .get::<&ActivityState>(entity)
            .is_ok_and(|s| !s.is_idle())
    }

    /// A walk core made for an option is logged as a `move` is, once the walker has stopped:
    /// right before its `action` when it got to act, else first, or last for a walk on after
    /// a reaction (API-32, ENG-22). The `action` ends the walk even while a reaction keeps the
    /// walker busy. A walker a reaction holds mid-walk has its walk so far logged now, so the
    /// reaction can name it (protocol §3), and walks on from there; any other walk still under
    /// way waits for the next batch.
    fn log_walks(&mut self, held: bool, round: Option<u32>, entries: &mut Vec<Pending>) {
        for walk in std::mem::take(&mut self.walks) {
            let actor = Handle(self.handle_of(walk.entity));
            let acted = action_of(entries, &actor);
            let walking = self.is_busy(walk.entity);
            let Some(landed) =
                systems::geometry::get_foot_position(&self.engine.world, walk.entity)
            else {
                continue;
            };
            let walked = (landed - walk.from).norm() >= 0.05;
            if walking && acted.is_none() {
                if held && walked {
                    self.walks.push(Walk {
                        entity: walk.entity,
                        from: landed,
                        after_reaction: true,
                        anchor: walk.anchor.clone(),
                    });
                } else {
                    self.walks.push(walk);
                    continue;
                }
            } else if !walked {
                continue;
            }
            let last = entries.len();
            let at = acted.unwrap_or(if walk.after_reaction { last } else { 0 });
            entries.insert(
                at,
                Pending::public(
                    round,
                    EventKind::Moved {
                        actor,
                        from: from_core_point(walk.from),
                        to: from_core_point(landed),
                        anchor: walk
                            .anchor
                            .filter(|(_, end)| (landed - end).norm() < 0.05)
                            .map(|(anchor, _)| anchor),
                        mark: None,
                        forced: None,
                        pulled: None,
                    },
                ),
            );
        }
    }

    /// A walk that stopped without the option it walked for: the opportunity attack it
    /// provoked dropped the walker (protocol §4.1), or the option couldn't be taken where the
    /// walk ended, and core drops the option it carried (API-31).
    fn log_dropped_option(&mut self, round: Option<u32>, entries: &mut Vec<Pending>) {
        let Some(walk) = self.walk_then_act.take() else {
            return;
        };
        if action_of(entries, &walk.actor).is_some() {
            return;
        }
        if self.is_busy(walk.entity) {
            self.walk_then_act = Some(walk);
            return;
        }
        entries.push(Pending::public(
            round,
            EventKind::ActionDropped {
                actor: walk.actor,
                option_id: walk.option_id,
                name: walk.name,
                targets: walk.targets,
            },
        ));
    }

    /// The HP tracker must agree with the engine once the batch is written. A creature the
    /// engine keeps up where the damage alone put it down (Undead Fortitude's 1 Hit Point)
    /// gets a closing `hit_points` with the engine's numbers, so the log never leaves a living
    /// creature at 0. So does one whose Temporary Hit Points changed with no blow or healing to
    /// say so (a Druid's beast shape; API-113). Other drift (a level's new
    /// maximum) is fixed silently.
    fn agree_on_hit_points(&mut self, round: Option<u32>, entries: &mut Vec<Pending>) {
        for c in &self.scene.creatures {
            let actual = hit_points(&self.engine, c.entity);
            let Some(tracked) = self.hp.insert(c.entity, actual) else {
                continue;
            };
            if tracked == actual {
                continue;
            }
            let only_temp = tracked.2 != actual.2 && (tracked.0, tracked.1) == (actual.0, actual.1);
            if !only_temp {
                crate::log::log_line!(
                    "nat20-api-server: HP tracker for {} drifted to {tracked:?}, engine has {actual:?}",
                    c.handle
                );
                if tracked.0 > 0 || actual.0 == 0 {
                    continue;
                }
            }
            let (hp, hp_max, temp_hp) = actual;
            entries.push(Pending {
                round,
                visibility: Visibility::Owner {
                    handle: Handle(c.handle.clone()),
                    also: None,
                },
                kind: EventKind::HitPoints {
                    target: Handle(c.handle.clone()),
                    hp,
                    hp_max,
                    temp_hp,
                },
            });
        }
    }
}
