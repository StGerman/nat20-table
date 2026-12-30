//! Background reactions in a fight (party talk §5 R1, AGT-34; TS `game/src/table/reactions.ts`,
//! CON-53). Pure functions: which event in a batch the AI players may react to, and who may. The
//! loop wakes every one who may at once, and the first line is heard (spec D1 B).

use std::collections::HashSet;

use nat20_api_contract::{Event, EventKind, Handle, LifeState, ReactionOption, RollOutcome};
use serde::{Deserialize, Serialize};

use crate::seat_lines::Roll;

/// What happened, in the order a batch's triggers are taken: the first kind in it wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TriggerKind {
    /// One of the party went down or died.
    AllyDown,
    /// One of the party got up.
    AllyUp,
    /// Foes surrendered.
    Surrender,
    /// A foe went down or died.
    FoeDown,
    /// A critical hit by or on one of the party.
    Critical,
    /// An AI player took damage.
    Hit,
}

/// A trigger: its kind, the event it came from, and whose deed it was when the batch says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trigger {
    /// What happened.
    pub kind: TriggerKind,
    /// The event's `seq`.
    pub seq: u64,
    /// The combat round the event happened in.
    pub round: u32,
    /// The creature it happened to, when one did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<Handle>,
    /// Whose deed it was: the roller of a critical hit, else the creature that last acted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<Handle>,
}

// DEPRECATED(AGT-179): drop down to `may_react`: background reactions of AI players go to the agents
// (F35, Stas, 2026-12-11; decision 0123).
/// Who last acted after `events`: the actor of the latest `action` or `turn_start`, starting from
/// `doer`, the one who last acted before them. A fight's end leaves nobody (TS `doerAfter`).
pub fn doer_after(events: &[Event], mut doer: Option<Handle>) -> Option<Handle> {
    for event in events {
        doer = next_doer(event, doer);
    }
    doer
}

fn next_doer(event: &Event, doer: Option<Handle>) -> Option<Handle> {
    match &event.kind {
        EventKind::CombatOver { .. } => None,
        EventKind::TurnStart { actor } | EventKind::Action { actor, .. } => Some(actor.clone()),
        _ => doer,
    }
}

/// The trigger the AI players may react to in a batch of events, in the DM's view, or `None`:
/// the first of [`TriggerKind`]'s kinds the batch holds, the earliest event of that kind. `party`
/// is every character at the table, whoever plays it; `players` are the AI players; `doer` is who
/// last acted before the batch ([`doer_after`] of the batches before it), since a turn's own
/// events can come in a batch after its `turn_start`. A trigger is an event every player view
/// carries (a life state, a surrender, a roll's outcome, damage taken), so none depends on what
/// only the DM sees (TS `triggerIn`).
pub fn trigger_in(
    events: &[Event],
    party: &[Handle],
    players: &[Handle],
    mut doer: Option<Handle>,
) -> Option<Trigger> {
    let mut found: Vec<Trigger> = Vec::new();
    for event in events {
        doer = next_doer(event, doer);
        let Some(round) = event.round else { continue };
        let at = |kind, subject: Option<&Handle>| Trigger {
            kind,
            seq: event.seq,
            round,
            subject: subject.cloned(),
            by: doer.clone(),
        };
        match &event.kind {
            EventKind::LifeState { target, state } => {
                let ours = party.contains(target);
                let down = matches!(
                    state,
                    LifeState::Unconscious | LifeState::KnockedOut | LifeState::Dead
                );
                if ours && down {
                    found.push(at(TriggerKind::AllyDown, Some(target)));
                } else if ours && *state == LifeState::Conscious {
                    found.push(at(TriggerKind::AllyUp, Some(target)));
                } else if !ours && down {
                    found.push(at(TriggerKind::FoeDown, Some(target)));
                }
            }
            EventKind::Surrendered { .. } => found.push(at(TriggerKind::Surrender, None)),
            EventKind::Roll { roll } => {
                let roll = Roll::of(roll);
                if roll.outcome != RollOutcome::CriticalHit {
                    continue;
                }
                let target = roll
                    .target
                    .filter(|t| !t.is_empty())
                    .map(|t| Handle(t.into()));
                let roller = Handle(roll.roller.into());
                if party.contains(&roller) || target.as_ref().is_some_and(|t| party.contains(t)) {
                    found.push(Trigger {
                        by: Some(roller),
                        ..at(TriggerKind::Critical, target.as_ref())
                    });
                }
            }
            EventKind::DamageTaken { target, .. } if players.contains(target) => {
                found.push(at(TriggerKind::Hit, Some(target)));
            }
            _ => {}
        }
    }
    found.sort_by_key(|t| (t.kind, t.seq));
    found.into_iter().next()
}

/// The AI players who may react to `trigger`: conscious, not the creature whose turn comes
/// `next`, and not the one whose deed it was (its own critical hit or kill is for its own turn,
/// R0). The one it happened to may react, unless it is down (TS `mayReact`).
pub fn may_react(
    trigger: &Trigger,
    players: &[Handle],
    conscious: &HashSet<Handle>,
    next: Option<&Handle>,
) -> Vec<Handle> {
    players
        .iter()
        .filter(|h| conscious.contains(*h) && Some(*h) != next && Some(*h) != trigger.by.as_ref())
        .cloned()
        .collect()
}

/// Whether the table declines `me`'s reaction to `about` without asking: one to a companion always
/// (the engine offers a strike at any creature that leaves reach), and an AI player's (`ai`) to
/// their own hit or check when it spends nothing, as Reckless Attack, which is on the turn's own
/// list. Divine Smite and Tactical Mind spend, and a die a bard gave is gone once rolled
/// (`held_die`), and all three are only ever offered here, so they are asked.
pub fn declines(
    me: &Handle,
    about: &Handle,
    party: &[Handle],
    options: &[ReactionOption],
    ai: bool,
) -> bool {
    if me == about {
        return ai
            && options
                .iter()
                .all(|o| o.cost.is_none() && o.option_id.0 != "held_die");
    }
    party.contains(about)
}

#[cfg(test)]
mod tests {
    use nat20_api_contract::{ActionCost, OptionId};

    use super::*;

    fn offer(id: &str, spends: bool) -> ReactionOption {
        ReactionOption {
            choice: 0,
            option_id: OptionId(id.into()),
            name: id.into(),
            cost: spends.then_some(ActionCost {
                action: 0,
                bonus_action: 1,
                reaction: 0,
                movement_ft: 0,
                spell_slot: None,
                pool: None,
            }),
        }
    }

    #[test]
    fn a_smite_is_asked_and_a_companion_is_never_struck() {
        let [kit, bren, wolf] = ["kit", "bren", "wolf"].map(|h| Handle(h.into()));
        let party = [bren.clone(), kit.clone()];
        let smite = [offer("cast/divine_smite/1", true)];
        let reckless = [offer("barbarian/reckless_attack_reaction", false)];
        let strike = [offer("opportunity_attack", false)];
        assert!(!declines(&kit, &kit, &party, &smite, true));
        assert!(declines(&kit, &kit, &party, &reckless, true));
        assert!(!declines(
            &kit,
            &kit,
            &party,
            &[offer("held_die", false)],
            true
        ));
        assert!(!declines(&kit, &kit, &party, &reckless, false));
        assert!(declines(&kit, &bren, &party, &strike, true));
        assert!(declines(&kit, &bren, &party, &strike, false));
        assert!(!declines(&kit, &wolf, &party, &strike, true));
    }
}
