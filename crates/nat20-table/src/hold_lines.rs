//! The seat's own lines about a hero whose body is not theirs (protocol §4.22, decision 0157): the
//! seven of `docs/design/tier-one-in-the-world-design.md` §10, and Command's own, which takes one
//! turn and promises no other try. The Narrator tells what the body does; these only frame it.

use std::collections::{HashMap, HashSet};

use nat20_api_contract::{CompelledKind, CompulsionEndReason, Event, EventKind, Handle, RollKind};
use nat20_seat_contract::Language;
use serde::{Deserialize, Serialize};

use crate::arrivals::Pronoun;
use crate::seat_lines::{Roll, SeatNames};

/// The option a held hero's turn opens with (protocol §4.22).
pub const RESIST: &str = "resist";

/// The move's name, and what it is for: design §10, line 2.
pub fn resist_words(language: Language) -> (&'static str, &'static str) {
    match language {
        Language::En => (
            "Resist",
            "Try to break free. If it works, this turn is yours.",
        ),
        Language::Ru => (
            "Сопротивляться",
            "Попробовать вырваться. Получится — этот ход твой.",
        ),
    }
}

/// What the seat says over a held hero's one move.
pub fn not_yours_yet(language: Language) -> &'static str {
    match language {
        Language::En => "Your body isn't yours yet.",
        Language::Ru => "Тело пока не твоё.",
    }
}

/// What the seat says of an event, as the holds on the party go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HoldTold {
    /// It is no event of a hold: its usual line stands.
    Other,
    /// An event of a hold the seat says nothing of: a foe's, or one another line tells.
    Nothing,
    /// The line in place of the event's own.
    Line(String),
    /// The line that comes before the event's own.
    Before(String),
}

/// Whom the seat's lines are written for.
#[derive(Debug, Clone, Copy)]
pub struct HoldSeat<'a> {
    /// The run's names.
    pub names: &'a SeatNames,
    /// The human's character.
    pub human: Option<&'a Handle>,
    /// The party: only its heroes' holds have lines.
    pub party: &'a [Handle],
    /// Whose turn the screen is in.
    pub turn: Option<&'a Handle>,
}

/// The holds on the party's heroes, as the seat was told of them.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Holds {
    /// By hero, whether each hold on them takes one turn only.
    held: HashMap<Handle, bool>,
    /// The held heroes a blow has just hit: their next save is one more try.
    struck: HashSet<Handle>,
}

impl Holds {
    /// What the seat says of `event`.
    pub fn tell(&mut self, event: &Event, seat: &HoldSeat) -> HoldTold {
        match &event.kind {
            EventKind::EffectStarted {
                target,
                source,
                compelled: Some(hold),
                ..
            } => {
                if !seat.party.contains(target) {
                    return HoldTold::Nothing;
                }
                self.held.insert(target.clone(), hold.one_turn);
                if hold.one_turn {
                    return HoldTold::Nothing;
                }
                HoldTold::Line(laid(seat.names, target, source, hold.kind))
            }
            EventKind::TurnDriven {
                actor,
                by,
                hold,
                one_turn,
            } => {
                if !seat.party.contains(actor) {
                    return HoldTold::Nothing;
                }
                HoldTold::Line(if *one_turn {
                    told_to(seat.names, actor)
                } else {
                    lost(seat.names, actor, by, *hold)
                })
            }
            EventKind::EffectEnded {
                target,
                reason: Some(reason),
                ..
            } => {
                self.held.remove(target);
                self.struck.remove(target);
                let own = seat.turn == Some(target) && seat.human == Some(target);
                match ended(seat.names, target, *reason, own) {
                    Some(line) if seat.party.contains(target) => HoldTold::Line(line),
                    _ => HoldTold::Nothing,
                }
            }
            EventKind::Action {
                actor, option_id, ..
            } => match obeys(seat.names, actor, &option_id.0) {
                Some(line) => HoldTold::Line(line),
                None => HoldTold::Other,
            },
            EventKind::DamageTaken { target, .. } => {
                if self.held.get(target) == Some(&false) {
                    self.struck.insert(target.clone());
                }
                HoldTold::Other
            }
            EventKind::TurnStart { actor } => {
                self.struck.remove(actor);
                HoldTold::Other
            }
            EventKind::Roll { roll } => {
                let roll = Roll::of(roll);
                let again = roll.kind == RollKind::SavingThrow
                    && !roll.label.ends_with("Concentration")
                    && self.struck.remove(&Handle(roll.roller.into()));
                if again {
                    HoldTold::Before(shaken(seat.names, roll.roller))
                } else {
                    HoldTold::Other
                }
            }
            _ => HoldTold::Other,
        }
    }
}

/// A pronoun's forms in an English line.
struct Forms {
    subject: &'static str,
    own: &'static str,
    reflexive: &'static str,
    /// The verb endings that go with it: "gets", "is", "was".
    gets: &'static str,
    is: &'static str,
    was: &'static str,
}

fn forms(pronoun: Option<Pronoun>) -> Forms {
    match pronoun {
        Some(Pronoun::He) => Forms {
            subject: "He",
            own: "his",
            reflexive: "himself",
            gets: "gets",
            is: "is",
            was: "he was",
        },
        Some(Pronoun::She) => Forms {
            subject: "She",
            own: "her",
            reflexive: "herself",
            gets: "gets",
            is: "is",
            was: "she was",
        },
        Some(Pronoun::They) | None => Forms {
            subject: "They",
            own: "their",
            reflexive: "themselves",
            gets: "get",
            is: "are",
            was: "they were",
        },
    }
}

/// Lines 1 and 7: a hold is laid. A curse stands its hero up again.
fn laid(names: &SeatNames, target: &Handle, source: &Handle, kind: CompelledKind) -> String {
    let (name, by) = (names.person(&target.0), names.person(&source.0));
    let pronoun = names.pronoun(&target.0);
    let f = forms(pronoun);
    let she = pronoun == Some(Pronoun::She);
    let what = match (names.language, kind) {
        (Language::En, CompelledKind::Possession) => format!("{by} has taken {name}'s body."),
        (Language::En, CompelledKind::Word) => format!("{by} speaks, and {name}'s body obeys."),
        (Language::En, CompelledKind::Curse) => format!(
            "{name} should have fallen. {} {} up instead, and {} not quite {}.",
            f.subject, f.gets, f.is, f.reflexive
        ),
        (Language::Ru, CompelledKind::Possession) => {
            let inside = names.who(&source.0);
            format!(
                "{name} себе больше не {}: в теле {inside}.",
                master(pronoun)
            )
        }
        (Language::Ru, CompelledKind::Word) => format!("{by} говорит, и {name} слушается."),
        (Language::Ru, CompelledKind::Curse) if she => {
            format!("{name} должна была упасть. Но она встаёт, и это уже не совсем она.")
        }
        (Language::Ru, CompelledKind::Curse) => {
            format!("{name} должен был упасть. Но он встаёт, и это уже не совсем он.")
        }
    };
    match names.language {
        Language::En => format!(
            "{what} On each of {} turns {name} can try to break free.",
            f.own
        ),
        Language::Ru => format!("{what} В каждый свой ход {name} может попробовать вырваться."),
    }
}

/// Who is their own master, in Russian.
fn master(pronoun: Option<Pronoun>) -> &'static str {
    if pronoun == Some(Pronoun::She) {
        "хозяйка"
    } else {
        "хозяин"
    }
}

/// Line 4: the try failed, and this turn is not theirs.
fn lost(names: &SeatNames, actor: &Handle, by: &Handle, kind: CompelledKind) -> String {
    let (name, by) = (names.person(&actor.0), names.person(&by.0));
    let pronoun = names.pronoun(&actor.0);
    match names.language {
        Language::En => {
            let by = if kind == CompelledKind::Curse {
                "The curse".to_owned()
            } else {
                by
            };
            format!(
                "{by} holds on. This turn {name} is not {} own; next turn, another try.",
                forms(pronoun).own
            )
        }
        Language::Ru => {
            let by = if kind == CompelledKind::Curse {
                "Проклятие".to_owned()
            } else {
                by
            };
            format!(
                "{by} не отпускает. В этот ход {name} себе не {}; в следующий — новая попытка.",
                master(pronoun)
            )
        }
    }
}

/// Command's own line: this one turn is spoken for.
fn told_to(names: &SeatNames, actor: &Handle) -> String {
    let name = names.person(&actor.0);
    match names.language {
        Language::En => format!(
            "This one turn {name} does only what {} told.",
            forms(names.pronoun(&actor.0)).was
        ),
        Language::Ru => format!("В этот один ход {name} делает только то, что велено."),
    }
}

/// The try, and what a word has the body do, as something seen rather than an option used.
fn obeys(names: &SeatNames, actor: &Handle, option: &str) -> Option<String> {
    let name = names.person(&actor.0);
    Some(match (names.language, option) {
        (Language::En, RESIST) => format!("{name} tries to break free."),
        (Language::Ru, RESIST) => format!("{name} пробует вырваться."),
        (Language::En, "grovel") => format!("{name} goes face down on the ground."),
        (Language::Ru, "grovel") => format!("{name} падает ниц."),
        (Language::En, "drop") => format!("{name} lets go of everything in hand."),
        (Language::Ru, "drop") => format!("{name} выпускает всё из рук."),
        _ => return None,
    })
}

/// Lines 3 and 5, and a hold that ends any other way; `own` is the human's own turn. A hero at 0
/// Hit Points has a line of their own already.
fn ended(
    names: &SeatNames,
    target: &Handle,
    reason: CompulsionEndReason,
    own: bool,
) -> Option<String> {
    let name = names.person(&target.0);
    let f = forms(names.pronoun(&target.0));
    Some(match (names.language, reason) {
        (_, CompulsionEndReason::ZeroHitPoints) => return None,
        (Language::En, CompulsionEndReason::Resisted) if own => {
            format!("{name} breaks free. This turn is yours.")
        }
        (Language::En, CompulsionEndReason::Resisted) => format!("{name} breaks free."),
        (Language::Ru, CompulsionEndReason::Resisted) if own => {
            format!("{name} вырывается. Этот ход твой.")
        }
        (Language::Ru, CompulsionEndReason::Resisted) => format!("{name} вырывается."),
        (Language::En, CompulsionEndReason::FightOver) => {
            format!("The fight is over, and {name} is {} own again.", f.own)
        }
        (Language::Ru, CompulsionEndReason::FightOver) => {
            format!(
                "Бой окончен, и {name} снова себе {}.",
                master(names.pronoun(&target.0))
            )
        }
        (Language::En, _) => format!("{name} is {} own again.", f.own),
        (Language::Ru, _) => format!("{name} снова себе {}.", master(names.pronoun(&target.0))),
    })
}

/// Line 6: a blow gives one more try.
fn shaken(names: &SeatNames, target: &str) -> String {
    let name = names.person(target);
    match names.language {
        Language::En => format!("The blow shakes {name}: one more try."),
        Language::Ru => format!("Удар, и {name} встряхивается: ещё одна попытка."),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::seat_lines::{PartyPerson, PeopleBook};

    fn names(language: Language) -> SeatNames {
        let person = |handle: &str, pronouns: Option<&str>| PartyPerson {
            handle: handle.into(),
            names: vec![],
            pronouns: pronouns.map(String::from),
            ..PartyPerson::default()
        };
        let people = PeopleBook {
            party: vec![person("bren", None), person("maren", Some("she/her"))],
            ..PeopleBook::default()
        };
        let ru = [
            ("bren", "Брен"),
            ("maren", "Марен"),
            ("ghost", "призрак"),
            ("rat", "крысолюд"),
        ];
        let ru = ru.map(|(id, name)| (id.to_string(), name.to_string()));
        SeatNames::new(language, ru, people)
    }

    fn event(mut kind: Value) -> Event {
        for (key, value) in [
            ("seq", json!(1)),
            ("scene", json!("yard")),
            ("text", json!("")),
            ("visibility", json!({"scope": "public"})),
        ] {
            kind[key] = value;
        }
        serde_json::from_value(kind).expect("an event")
    }

    fn started(target: &str, source: &str, hold: Value) -> Value {
        json!({"kind": "effect_started", "target": target, "source": source, "effect": "e",
            "name": "E", "compelled": hold})
    }

    fn let_go(target: &str, reason: &str) -> Value {
        json!({"kind": "effect_ended", "target": target, "effect": "e", "name": "E",
            "reason": reason})
    }

    fn save(roller: &str, label: &str) -> Value {
        json!({"kind": "roll", "roll": {"view": "player", "id": "r1", "kind": "saving_throw",
            "label": label, "roller": roller, "dice": [], "modifiers": [], "advantage": "normal",
            "total": 9, "outcome": "failure"}})
    }

    /// Each event told at a table with Bren, the human's, on `turn`'s turn, by the same seat.
    fn told(language: Language, turn: &str, events: &[Value]) -> Vec<HoldTold> {
        let names = names(language);
        let (bren, turn) = (Handle("bren".into()), Handle(turn.into()));
        let party = [bren.clone(), Handle("maren".into())];
        let seat = HoldSeat {
            names: &names,
            human: Some(&bren),
            party: &party,
            turn: Some(&turn),
        };
        let mut holds = Holds::default();
        events
            .iter()
            .map(|e| holds.tell(&event(e.clone()), &seat))
            .collect()
    }

    fn line(language: Language, turn: &str, kind: Value) -> String {
        match told(language, turn, &[kind]).remove(0) {
            HoldTold::Line(line) => line,
            other => panic!("no line of its own: {other:?}"),
        }
    }

    /// Design §10's lines as the seat says them, with the hero's own pronoun, and Command's,
    /// which promises no other try.
    #[test]
    fn the_seat_frames_a_hero_who_is_not_their_own() {
        use Language::{En, Ru};
        let possession = || json!({"kind": "possession"});
        let driven = |actor: &str, one_turn: bool| {
            json!({"kind": "turn_driven", "actor": actor, "by": "ghost", "hold": "possession",
                "one_turn": one_turn})
        };
        let curse = || started("maren", "rat", json!({"kind": "curse"}));
        for (language, turn, kind, wanted) in [
            (
                En,
                "ghost",
                started("maren", "ghost", possession()),
                "Ghost has taken Maren's body. On each of her turns Maren can try to break free.",
            ),
            (
                Ru,
                "ghost",
                started("bren", "ghost", possession()),
                "Брен себе больше не хозяин: в теле призрак. В каждый свой ход Брен может попробовать вырваться.",
            ),
            (
                En,
                "bren",
                let_go("bren", "resisted"),
                "Bren breaks free. This turn is yours.",
            ),
            (
                En,
                "maren",
                let_go("maren", "resisted"),
                "Maren breaks free.",
            ),
            (Ru, "ghost", let_go("bren", "resisted"), "Брен вырывается."),
            (
                Ru,
                "bren",
                let_go("bren", "resisted"),
                "Брен вырывается. Этот ход твой.",
            ),
            (
                En,
                "bren",
                driven("bren", false),
                "Ghost holds on. This turn Bren is not their own; next turn, another try.",
            ),
            (
                Ru,
                "maren",
                driven("maren", false),
                "Призрак не отпускает. В этот ход Марен себе не хозяйка; в следующий — новая попытка.",
            ),
            (
                En,
                "bren",
                driven("bren", true),
                "This one turn Bren does only what they were told.",
            ),
            (
                Ru,
                "bren",
                driven("bren", true),
                "В этот один ход Брен делает только то, что велено.",
            ),
            (
                En,
                "maren",
                let_go("maren", "fight_over"),
                "The fight is over, and Maren is her own again.",
            ),
            (
                Ru,
                "bren",
                let_go("bren", "source_gone"),
                "Брен снова себе хозяин.",
            ),
            (
                En,
                "rat",
                curse(),
                "Maren should have fallen. She gets up instead, and is not quite herself. On each of her turns Maren can try to break free.",
            ),
            (
                Ru,
                "rat",
                curse(),
                "Марен должна была упасть. Но она встаёт, и это уже не совсем она. В каждый свой ход Марен может попробовать вырваться.",
            ),
        ] {
            assert_eq!(line(language, turn, kind), wanted);
        }
    }

    /// The try and an obeyed word are told as something seen, not as an option used.
    #[test]
    fn an_obeyed_word_is_told_as_something_seen() {
        let does = |option: &str| {
            json!({"kind": "action", "actor": "bren", "option_id": option, "name": option,
                "targets": ["bren"]})
        };
        for (language, option, wanted) in [
            (Language::En, "resist", "Bren tries to break free."),
            (Language::Ru, "resist", "Брен пробует вырваться."),
            (Language::En, "grovel", "Bren goes face down on the ground."),
            (Language::Ru, "drop", "Брен выпускает всё из рук."),
        ] {
            assert_eq!(line(language, "bren", does(option)), wanted);
        }
        let dodge = told(Language::En, "bren", &[does("dodge")]);
        assert_eq!(dodge, [HoldTold::Other]);
    }

    /// A foe under a hero's word, a Command as it is spoken and a hero who falls have no line of
    /// a hold's.
    #[test]
    fn some_holds_are_left_to_the_other_lines() {
        let events = [
            started("goblin", "bren", json!({"kind": "word"})),
            started("bren", "ghost", json!({"kind": "word", "one_turn": true})),
            let_go("bren", "zero_hit_points"),
        ];
        let nothing = vec![HoldTold::Nothing; 3];
        assert_eq!(told(Language::En, "ghost", &events), nothing);
    }

    /// The save after a blow is one more try; the one for Concentration is not, nor is a save
    /// with no blow before it.
    #[test]
    fn a_blow_gives_a_held_hero_one_more_try() {
        let blow = || {
            json!({"kind": "damage_taken", "target": "bren", "source": "maren", "amount": 4,
                "damage_type": "slashing"})
        };
        let wisdom = || save("bren", "a Wisdom saving throw");
        let events = [
            wisdom(),
            blow(),
            wisdom(),
            started("bren", "ghost", json!({"kind": "possession"})),
            wisdom(),
            blow(),
            save("bren", "a Constitution saving throw to keep Concentration"),
            wisdom(),
            wisdom(),
        ];
        let told = told(Language::En, "maren", &events);
        let again = HoldTold::Before("The blow shakes Bren: one more try.".into());
        let at: Vec<usize> = (0..told.len()).filter(|i| told[*i] == again).collect();
        assert_eq!(at, [7], "{told:?}");
    }
}
