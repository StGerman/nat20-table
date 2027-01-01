//! A Beast's shape in the log (Wild Shape, CON-114). Core lays the shape and lifts it with no
//! event of its own, so the change is found against what the log last showed, as a condition's is.

use nat20_api_contract::FormReason;

use super::*;

/// What a creature in no Beast's shape can't have: a shape falls away with any of these.
const HELPLESS: [Condition; 5] = [
    Condition::Incapacitated,
    Condition::Paralyzed,
    Condition::Petrified,
    Condition::Stunned,
    Condition::Unconscious,
];

/// Whether the shape `entity` is in keeps it from `option`: no Beast casts a spell.
pub(super) fn forbids(engine: &EngineState, entity: Entity, option: &str) -> bool {
    option.starts_with("cast/") && conditions::form_of(engine, entity).is_some()
}

impl Game {
    /// Logs `form_changed` when `actor`'s shape is another than the log last showed. A shape that
    /// fell away stands after what laid the creature low, so the fall is told first; one that ran
    /// out, after the turn entry that ran it out; one just taken, before the Temporary Hit Points
    /// it brings.
    pub(super) fn log_form_change(
        &mut self,
        actor: &Handle,
        before: &conditions::Snapshot,
        now: &conditions::Snapshot,
    ) {
        let was = before.form.as_ref().map(|f| f.form.clone());
        let form = now.form.as_ref().map(|f| f.form.clone());
        if was == form {
            return;
        }
        let (reason, anchor) = if form.is_some() {
            (FormReason::Taken, self.before_own_hit_points(actor))
        } else if let Some(fall) = self.fall_of(actor, now) {
            (FormReason::Dropped, fall)
        } else if self.left_by_choice(actor) {
            (FormReason::Left, None)
        } else {
            let ran_out = before.form.as_ref().and_then(|f| f.ends_at);
            (
                FormReason::Expired,
                ran_out.and_then(|end| self.turn_entry(end)),
            )
        };
        self.insert_after(
            anchor,
            Visibility::Public,
            EventKind::FormChanged {
                actor: actor.clone(),
                form,
                was,
                reason,
            },
        );
    }

    /// The entry before `actor`'s `hit_points`, when that is the last entry so far.
    fn before_own_hit_points(&self, actor: &Handle) -> Option<usize> {
        let last = self.pending.last()?;
        matches!(&last.kind, EventKind::HitPoints { target, .. } if target == actor)
            .then(|| self.pending.len().checked_sub(2))?
    }

    /// Whether `actor` can't act or is dead now, and the entry that says so, when one does.
    fn fall_of(&self, actor: &Handle, now: &conditions::Snapshot) -> Option<Option<usize>> {
        let says = |kind: &EventKind| match kind {
            EventKind::LifeState { target, state } => {
                target == actor && *state != nat20_api_contract::LifeState::Conscious
            }
            EventKind::ConditionAdded {
                target, condition, ..
            } => target == actor && HELPLESS.contains(condition),
            _ => false,
        };
        let entry = self.pending.iter().rposition(|e| says(&e.kind));
        let helpless = now.conditions.iter().any(|c| HELPLESS.contains(c));
        (helpless || entry.is_some()).then_some(entry)
    }

    /// Whether `actor` took the action that ends the shape since the last look.
    fn left_by_choice(&self, actor: &Handle) -> bool {
        self.pending.iter().any(|e| {
            matches!(&e.kind, EventKind::Action { actor: who, option_id, .. }
                if who == actor && option_id.0.ends_with("leave_wild_shape"))
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use nat20_core::components::{
        actions::action::ActionConditionResolution,
        effects::effect::{EffectEntiyReference, EffectInstanceTemplate, EffectLifetimeTemplate},
        time::TimeDuration,
    };

    use super::*;

    const HOUR: f32 = 3600.0;
    const RING: &str = "item.ring_of_mind_shielding";

    /// The word yard before its fight.
    fn yard() -> Game {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let mut scene = scene::read(&data, "word_yard").unwrap();
        scene.encounters[0].participants = ["bren", "fanatic"]
            .iter()
            .map(|w| Handle((*w).to_owned()))
            .collect();
        crate::adapter::seed_dice(3);
        let Ok(mut game) = Game::load(None, &scene, &[], &[], None) else {
            panic!("word_yard loads");
        };
        game.take_entries();
        game
    }

    /// Bren takes the shape of `beast` for `lasts`, as Wild Shape's variant lays it.
    fn shift(game: &mut Game, beast: &str, lasts: TimeDuration) {
        let bren = game.entity("bren").unwrap();
        systems::effects::add_effect_template(
            &mut game.engine,
            bren,
            bren,
            ModifierSource::Custom("Test".into()),
            &EffectInstanceTemplate {
                effect_id: EffectId::new("nat20_core", format!("effect.druid.wild_shape_{beast}")),
                lifetime: EffectLifetimeTemplate::TurnBoundary {
                    entity: EffectEntiyReference::Applier,
                    boundary: TurnBoundary::Start,
                    duration: lasts,
                },
                end_condition: None,
                grapple: None,
            },
            None,
            ActionConditionResolution::Unconditional,
        );
        game.engine.update(0.0);
        game.drain();
        game.log_unseen_changes();
    }

    /// The changes of shape in `entries`: the Beast now, the Beast before, why.
    fn changes(entries: &[Pending]) -> Vec<(Option<String>, Option<String>, FormReason)> {
        entries
            .iter()
            .filter_map(|e| match &e.kind {
                EventKind::FormChanged {
                    form, was, reason, ..
                } => Some((
                    form.as_ref().map(|f| f.id.clone()),
                    was.as_ref().map(|f| f.id.clone()),
                    *reason,
                )),
                _ => None,
            })
            .collect()
    }

    /// A shape ends with its hours, and one Beast's gives way to the next in one event.
    #[test]
    fn a_shape_runs_out_and_another_takes_its_place() {
        let mut game = yard();
        let some = |id: &str| Some(id.to_owned());
        shift(&mut game, "wolf", TimeDuration::from_seconds(HOUR));
        shift(&mut game, "rat", TimeDuration::from_seconds(HOUR));
        assert_eq!(
            changes(&game.take_entries()),
            [
                (some("wolf"), None, FormReason::Taken),
                (some("rat"), some("wolf"), FormReason::Taken),
            ]
        );
        game.pass_minutes(30);
        assert_eq!(changes(&game.take_entries()), []);
        game.pass_minutes(31);
        assert_eq!(
            changes(&game.take_entries()),
            [(None, some("rat"), FormReason::Expired)]
        );
    }

    /// In a fight a shape that runs out goes right after the turn that ran it out begins.
    #[test]
    fn a_shape_that_runs_out_in_a_fight_follows_its_turn() {
        let mut game = yard();
        shift(&mut game, "wolf", TimeDuration::from_turns(1));
        game.start_combat("yard").unwrap();
        let mut entries = game.take_entries();
        for _ in 0..12 {
            if !changes(&entries).iter().all(|c| c.2 == FormReason::Taken) {
                break;
            }
            match game.awaiting() {
                Awaiting::Action { actor } => {
                    let who = game.handle_of(actor);
                    game.end_turn(&who).unwrap();
                }
                other => panic!("the fight stops at {other:?}"),
            }
            entries.extend(game.take_entries());
        }
        let at = entries
            .iter()
            .position(|e| matches!(&e.kind, EventKind::FormChanged { form: None, .. }))
            .expect("the shape runs out");
        assert!(
            matches!(&entries[at - 1].kind, EventKind::TurnStart { actor } if actor.0 == "bren"),
            "{:?}",
            entries[at - 1].kind
        );
    }

    /// A party saved while one of it is a Beast keeps what that hero wears, carries and is
    /// attuned to, and nothing of the Beast's. A Beast puts nothing on.
    #[test]
    fn a_hero_in_a_shape_is_saved_with_their_own_things() {
        let mut game = yard();
        let bren = game.entity("bren").unwrap();
        let ring = ItemId::new("nat20_core", RING);
        systems::inventory::add_item(&mut game.engine.world, bren, ring.clone());
        systems::attunement::attune(&mut game.engine, bren, &ring).unwrap();
        let own = game.roster_characters(None);
        let saved = own.iter().find(|c| c.handle.0 == "bren").unwrap();
        assert_eq!(saved.attuned, [ring.to_string()]);
        shift(&mut game, "wolf", TimeDuration::from_seconds(HOUR));
        assert_eq!(game.roster_characters(None), own);
        let refused = game.equip("bren", "longsword").unwrap_err();
        assert_eq!(refused.reason, Some(RejectReason::InBeastShape));
    }
}
