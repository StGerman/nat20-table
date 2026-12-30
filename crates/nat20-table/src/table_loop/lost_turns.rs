//! The driven turns of a run and the attacks in them, for its report (decision 0157, design
//! `tier-one-in-the-world-design.md` §5, rule C11).

use std::collections::HashMap;

use nat20_api_contract::{Event, EventKind, Handle, RollKind};
use serde::{Deserialize, Serialize};

use crate::seat_lines::Roll;

/// The human's driven turns in one fight past which the report says so.
const MANY: u32 = 2;

/// The driven turns of a run, by seat, and the two signs that they went wrong.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DrivenTurns {
    /// Each seat that lost a turn, in the order they first did.
    pub seats: Vec<DrivenSeat>,
    /// The human lost more than two turns in one fight.
    pub human_lost_many: bool,
    /// Bodies were driven, and none of them attacked.
    pub no_attack: bool,
}

/// One seat's driven turns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrivenSeat {
    /// Whose body.
    pub handle: Handle,
    /// The turns whose driver could attack.
    pub turns: u32,
    /// The attacks rolled in them.
    pub attacks: u32,
    /// The turns that held no attack by the rules, counted apart: a Suggestion's, and Command's.
    pub bound_turns: u32,
    /// The most turns of either kind lost in one fight.
    pub most_in_a_fight: u32,
}

/// Counts driven turns as the fights' events come.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(super) struct LostTurns {
    seats: Vec<DrivenSeat>,
    /// Whoever a Suggestion holds.
    suggested: HashMap<Handle, String>,
    /// Whose driven turn is running, and whether it can hold an attack.
    now: Option<(Handle, bool)>,
    /// Each seat's driven turns in the running fight.
    in_fight: HashMap<Handle, u32>,
}

impl LostTurns {
    /// Counts what `event` adds.
    pub(super) fn count(&mut self, event: &Event) {
        match &event.kind {
            EventKind::EffectStarted {
                target,
                effect,
                compelled: Some(hold),
                ..
            } if hold.words.is_some() || effect.contains("suggestion") => {
                self.suggested.insert(target.clone(), effect.clone());
            }
            EventKind::EffectEnded {
                target,
                effect,
                reason,
                ..
            } => {
                // The hold let go in the middle of its turn: the rest is their own.
                if reason.is_some() && self.now.as_ref().is_some_and(|(who, _)| who == target) {
                    self.now = None;
                }
                if self.suggested.get(target) == Some(effect) {
                    self.suggested.remove(target);
                }
            }
            EventKind::TurnDriven {
                actor, one_turn, ..
            } => self.lost(actor, *one_turn || self.suggested.contains_key(actor)),
            EventKind::Roll { roll } => {
                let roll = Roll::of(roll);
                let strikes = roll.kind == RollKind::Attack
                    && matches!(&self.now, Some((who, true)) if who.0 == roll.roller);
                if strikes {
                    let handle = Handle(roll.roller.into());
                    self.seat(&handle).attacks += 1;
                }
            }
            EventKind::TurnEnd { .. } => self.now = None,
            EventKind::CombatOver { .. } => {
                self.now = None;
                self.in_fight.clear();
                self.suggested.clear();
            }
            _ => {}
        }
    }

    /// `actor` lost a turn; `bound`: to a hold that leaves it no attack.
    fn lost(&mut self, actor: &Handle, bound: bool) {
        let fight = self.in_fight.entry(actor.clone()).or_default();
        *fight += 1;
        let fight = *fight;
        self.now = Some((actor.clone(), !bound));
        let seat = self.seat(actor);
        seat.most_in_a_fight = seat.most_in_a_fight.max(fight);
        if bound {
            seat.bound_turns += 1;
        } else {
            seat.turns += 1;
        }
    }

    fn seat(&mut self, handle: &Handle) -> &mut DrivenSeat {
        let at = self.seats.iter().position(|s| s.handle == *handle);
        let at = at.unwrap_or_else(|| {
            self.seats.push(DrivenSeat {
                handle: handle.clone(),
                turns: 0,
                attacks: 0,
                bound_turns: 0,
                most_in_a_fight: 0,
            });
            self.seats.len() - 1
        });
        &mut self.seats[at]
    }

    /// The report for the seats of `party`, or none when nobody there lost a turn.
    pub(super) fn report(&self, party: &[Handle], human: Option<&Handle>) -> Option<DrivenTurns> {
        let ours = |s: &&DrivenSeat| party.contains(&s.handle);
        let seats: Vec<DrivenSeat> = self.seats.iter().filter(ours).cloned().collect();
        if seats.is_empty() {
            return None;
        }
        let many = |s: &DrivenSeat| Some(&s.handle) == human && s.most_in_a_fight > MANY;
        Some(DrivenTurns {
            human_lost_many: seats.iter().any(many),
            no_attack: seats.iter().any(|s| s.turns > 0) && seats.iter().all(|s| s.attacks == 0),
            seats,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn event(kind: Value) -> Event {
        let mut event = json!({"seq": 1, "text": "", "visibility": {"scope": "public"}});
        for (key, value) in kind.as_object().expect("fields") {
            event[key] = value.clone();
        }
        serde_json::from_value(event).expect("an event")
    }

    fn driven(who: &str, one_turn: bool) -> Value {
        json!({"kind": "turn_driven", "actor": who, "by": "ghost", "hold": "possession", "one_turn": one_turn})
    }

    fn strike(who: &str) -> Value {
        json!({"kind": "roll", "roll": {"view": "player", "id": "r1", "kind": "attack", "label": "Longsword", "roller": who,
            "target": "maren", "dice": [], "modifiers": [], "total": 12, "outcome": "hit", "advantage": "normal"}})
    }

    fn end(who: &str) -> Value {
        json!({"kind": "turn_end", "actor": who})
    }

    fn counted(kinds: Vec<Value>) -> Option<DrivenTurns> {
        let mut lost = LostTurns::default();
        for kind in kinds {
            lost.count(&event(kind));
        }
        let party = ["bren", "maren"].map(|h| Handle(h.into()));
        lost.report(&party, Some(&party[0]))
    }

    /// The attacks of a driven turn are its own; a free turn's are nobody's to count.
    #[test]
    fn a_driven_turns_attacks_are_counted_and_a_free_ones_are_not() {
        let report = counted(vec![
            strike("bren"),
            driven("bren", false),
            strike("bren"),
            strike("maren"),
            end("bren"),
            strike("bren"),
        ])
        .expect("a report");
        assert_eq!((report.seats[0].turns, report.seats[0].attacks), (1, 1));
        assert!(!report.no_attack && !report.human_lost_many);
    }

    /// A hold that ends in the middle of a turn leaves the rest of it free: a blow struck then is
    /// the hero's own, and hides no sign.
    #[test]
    fn a_blow_struck_after_the_hold_ends_is_the_heros_own() {
        let ended = |who: &str, reason: Value| {
            json!({"kind": "effect_ended", "target": who, "effect": "monster/possession",
                "name": "Possession", "reason": reason})
        };
        let after = |end: Value| {
            let report = counted(vec![driven("bren", false), end, strike("bren")]);
            let report = report.expect("a report");
            assert_eq!(report.seats[0].turns, 1, "the turn was lost all the same");
            (report.seats[0].attacks, report.no_attack)
        };
        assert_eq!(after(ended("bren", json!("resisted"))), (0, true));
        assert_eq!(after(ended("maren", json!("resisted"))), (1, false));
        assert_eq!(after(ended("bren", Value::Null)), (1, false), "no hold");
    }

    /// Both signs: three of the human's turns in one fight, and no blow in any.
    #[test]
    fn three_lost_turns_in_one_fight_and_no_blow_are_said() {
        let three = || (0..3).flat_map(|_| [driven("bren", false), end("bren")]);
        let report = counted(three().collect()).expect("a report");
        assert!(report.human_lost_many && report.no_attack);
        let over = json!({"kind": "combat_over", "reason": "side_down"});
        let two_fights = [driven("bren", false), driven("bren", false), over];
        let mut kinds = two_fights.to_vec();
        kinds.extend([driven("bren", false)]);
        assert!(!counted(kinds).expect("a report").human_lost_many);
    }

    /// A Suggestion's turns and Command's hold no attack by the rules: they are counted apart, and
    /// their quiet is no sign.
    #[test]
    fn a_word_that_leaves_no_attack_is_counted_apart() {
        let report = counted(vec![
            json!({"kind": "effect_started", "target": "maren", "source": "ghost", "effect": "spell/suggestion", "name": "Suggestion",
                "compelled": {"kind": "word", "words": "Go home."}}),
            driven("maren", false),
            end("maren"),
            driven("bren", true),
        ])
        .expect("a report");
        assert!(!report.no_attack);
        assert!(
            report
                .seats
                .iter()
                .all(|s| (s.turns, s.bound_turns) == (0, 1))
        );
        assert_eq!(counted(vec![driven("goblin", false)]), None, "a foe's turn");
    }
}
