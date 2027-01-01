//! Leaving a creature alive (SRD 5.2.1, Knocking Out a Creature; API-119, what-never-worked design
//! rules K1 to K3). Core knocks it out; here is who meant to, and what the log says of it.

use super::*;

/// Whether some phase of the option deals damage.
fn deals_damage(action: &ActionId, variant: Option<&ActionVariantId>) -> bool {
    systems::actions::get_action(action).is_some_and(|action| {
        action.kind.phases(variant).iter().any(|phase| {
            let parts = phase.payload.components();
            parts
                .iter()
                .any(|part| matches!(part, ActionPayloadComponent::Damage { .. }))
        })
    })
}

/// The refusal of an attack that can't leave its target alive.
fn cannot_spare(attack: &str) -> ApiError {
    rejected(
        RejectReason::CannotSpare,
        format!("{attack} can't be held back: only a melee attack can leave its target alive."),
    )
}

impl Game {
    /// Refuses `spare` on an option that deals damage and is no melee attack, before anything is
    /// spent. One that deals none has nothing to hold back, and the word changes nothing.
    pub(super) fn may_spare(
        &mut self,
        actor: Entity,
        option: &OptionEntry,
        variant: Option<&ActionVariantId>,
        spare: bool,
    ) -> Result<(), ApiError> {
        if !spare || !deals_damage(&option.action_id, variant) {
            return Ok(());
        }
        let contexts = match ActionBuilder::available(&self.engine, actor).state() {
            Ok(ActionBuilderState::Action { actions }) => actions.get(&option.action_id).cloned(),
            _ => None,
        };
        let can = contexts
            .as_ref()
            .and_then(|contexts| contexts.get(option.context))
            .is_some_and(|(context, _)| {
                systems::knock_out::can_spare(
                    &self.engine.world,
                    actor,
                    &option.action_id,
                    variant,
                    context,
                )
            });
        if can {
            return Ok(());
        }
        Err(cannot_spare(&option.option.name))
    }

    /// Takes the reactor's word on whom it means to leave alive to the creatures the reaction
    /// strikes, or refuses one that can't be held back, before anything is spent. Returns whose
    /// word changed, and what it was.
    pub(super) fn mean_in_reaction(
        &mut self,
        actor: Entity,
        reaction: &ActionData,
        spare: &[Handle],
    ) -> Result<Vec<(Entity, bool)>, ApiError> {
        if !deals_damage(&reaction.action_id, reaction.variant.as_ref()) {
            return Ok(Vec::new());
        }
        let struck: Vec<(Entity, bool)> = reaction
            .targets
            .iter()
            .filter_map(|target| match target {
                TargetInstance::Entity { entity, .. } => Some(entity.id()),
                TargetInstance::Point(_) => None,
            })
            .map(|entity| (entity, spare.iter().any(|h| h.0 == self.handle_of(entity))))
            .collect();
        let held_back = struck.iter().any(|&(_, spared)| spared);
        if held_back
            && !systems::knock_out::can_spare(
                &self.engine.world,
                actor,
                &reaction.action_id,
                reaction.variant.as_ref(),
                &reaction.context,
            )
        {
            let (_, name) =
                names::option_for(&self.engine, actor, &reaction.action_id, &reaction.context);
            return Err(cannot_spare(&name));
        }
        let mut changed = Vec::new();
        for (target, spared) in struck {
            let news = self.mean_to_spare(actor, &[target], spared);
            changed.extend(news.into_iter().map(|target| (target, !spared)));
        }
        Ok(changed)
    }

    /// Whether the option does a creature that was knocked out no harm: binding it or waking it
    /// once the fight is over starts no new one.
    pub(super) fn tends_the_fallen(
        &self,
        option: &OptionEntry,
        variant: Option<&ActionVariantId>,
        target: Entity,
    ) -> bool {
        systems::knock_out::is_knocked_out(&self.engine.world, target)
            && !deals_damage(&option.action_id, variant)
    }

    /// Whether `target` lies helpless but alive: knocked out, or unconscious at 0 Hit Points.
    pub(super) fn is_down_alive(&self, target: Entity) -> bool {
        matches!(
            life_state_name(&self.engine, target),
            "knocked_out" | "unconscious" | "stable"
        )
    }

    /// Whether `actor` means to leave each of `targets` alive, from this option on: an
    /// Opportunity Attack that follows holds to the last word on that creature. Returns those it
    /// meant otherwise for until now.
    pub(super) fn mean_to_spare(
        &mut self,
        actor: Entity,
        targets: &[Entity],
        spare: bool,
    ) -> Vec<Entity> {
        let mut changed = Vec::new();
        for &target in targets {
            let news = if spare {
                self.spared.insert((actor, target))
            } else {
                self.spared.remove(&(actor, target))
            };
            if news {
                systems::knock_out::spare(&mut self.engine.world, actor, target, spare);
                changed.push(target);
            }
        }
        changed
    }

    /// The creatures of the fight's surrender condition that ended it knocked out: alive in the
    /// party's hands, as one that gave up is, so an `on_end` surrender rule counts them.
    pub(super) fn taken_alive(&self, encounter: &Encounter) -> Vec<String> {
        let could = encounter.surrender.iter().flat_map(|s| &s.creatures);
        could
            .filter(|h| {
                self.entity(&h.0)
                    .is_ok_and(|e| systems::knock_out::is_knocked_out(&self.engine.world, e))
            })
            .map(|h| h.0.clone())
            .collect()
    }

    /// Logs the `life_state` of a creature that was knocked out, or has come to. Core keeps its
    /// life state as it was, above 0 Hit Points, so it logs neither. One brought to 0 while it
    /// lay there has its own entry.
    pub(super) fn log_knock_out(
        &mut self,
        entity: Entity,
        target: &Handle,
        before: bool,
        now: bool,
    ) {
        if before == now || (!now && life_state_name(&self.engine, entity) != "normal") {
            return;
        }
        let state = if now {
            nat20_api_contract::LifeState::KnockedOut
        } else {
            nat20_api_contract::LifeState::Conscious
        };
        self.insert_after(
            None,
            Visibility::Public,
            EventKind::LifeState {
                target: target.clone(),
                state,
            },
        );
    }
}
