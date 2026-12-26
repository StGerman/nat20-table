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
    /// out, after the turn entry that ran it out.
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
            (FormReason::Taken, None)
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
