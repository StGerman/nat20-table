//! A turn that is not its creature's own, as the session sees it (protocol §4.22): who may send
//! for the driven body, and whose name its deeds are written in (decision 0157: what a driven body
//! did is somebody else's doing).

use std::collections::BTreeMap;

use nat20_api_contract::{
    ApiError, Command, CommandResult, CompelledKind, ErrorCode, EventKind, Mode, ReleaseWhy,
};
use nat20_world as world;

use super::Session;
use crate::{errors::error, projection::Viewer};

/// Whose turn is driven now, and what the fight's driven turns were.
#[derive(Debug, Default)]
pub(super) struct DrivenTurns {
    /// The creature whose turn it isn't, and whoever drives it.
    now: Option<(String, String)>,
    /// By the deed's word, who drove a hero of the party in this fight.
    heroes: BTreeMap<&'static str, Vec<String>>,
}

impl DrivenTurns {
    /// In whose name `actor` acts now.
    pub(super) fn doer(&self, actor: &str) -> String {
        match &self.now {
            Some((driven, by)) if driven == actor => by.clone(),
            _ => actor.to_owned(),
        }
    }
}

/// The word of a kind of hold in its deed.
fn word(kind: CompelledKind) -> &'static str {
    match kind {
        CompelledKind::Possession => "possession",
        CompelledKind::Curse => "curse",
        CompelledKind::Word => "word",
    }
}

impl Session {
    /// Whether a fight is on.
    pub fn in_combat(&self) -> bool {
        self.game
            .as_ref()
            .is_some_and(|game| game.mode() == Mode::Combat)
    }

    /// Refuses what a player may not send for a creature whose turn is driven, and what nobody
    /// may: on a turn that is not its own a creature hands over, takes and wields nothing.
    pub fn check_driver(&self, command: &Command, viewer: &Viewer) -> Result<(), ApiError> {
        let Some(game) = self.game.as_ref() else {
            return Ok(());
        };
        match command {
            Command::Submit { actor, .. }
            | Command::EndTurn { actor, .. }
            | Command::Move { actor, .. } => match (game.driven(&actor.0), viewer) {
                (Some(driven), Viewer::Creature(_)) => Err(error(
                    ErrorCode::NotYourTurn,
                    format!(
                        "This turn is not {}'s own: {} drives it, and only dm sends for it.",
                        actor.0, driven.by.0
                    ),
                )),
                _ => Ok(()),
            },
            Command::Give { actor, .. }
            | Command::Steal { actor, .. }
            | Command::Search { actor, .. }
            | Command::Loot { actor, .. }
            | Command::Drop { actor, .. }
            | Command::Equip { actor, .. }
            | Command::Unequip { actor, .. } => game.refuse_while_held(&actor.0),
            _ => Ok(()),
        }
    }

    /// `release`: the DM says a hold the engine can't see the end of is over.
    pub fn release(&mut self, actor: &str, why: ReleaseWhy) -> Result<CommandResult, ApiError> {
        let result = self.game_mut()?.release(actor, why);
        self.after_decision(result)?;
        Ok(CommandResult::Release {})
    }

    /// Follows whose turn is driven, and returns the deeds of the fight that has just ended:
    /// `compelled_<kind>` by whoever drove a hero of the party, for the people who saw it. With
    /// nobody there to see, there is none.
    pub(super) fn follow_driven(&mut self, kind: &EventKind) -> Vec<(String, Vec<String>)> {
        match kind {
            EventKind::TurnDriven {
                actor, by, hold, ..
            } => {
                self.driven.now = Some((actor.0.clone(), by.0.clone()));
                let hero = self
                    .game
                    .as_ref()
                    .is_some_and(|g| g.is_of_the_party(&actor.0));
                if hero {
                    let drivers = self.driven.heroes.entry(word(*hold)).or_default();
                    if !drivers.contains(&by.0) {
                        drivers.push(by.0.clone());
                    }
                }
            }
            EventKind::TurnEnd { actor }
            | EventKind::EffectEnded {
                target: actor,
                reason: Some(_),
                ..
            } => {
                if self
                    .driven
                    .now
                    .as_ref()
                    .is_some_and(|(driven, _)| *driven == actor.0)
                {
                    self.driven.now = None;
                }
            }
            EventKind::CombatOver { .. } => {
                let heroes = std::mem::take(&mut self.driven).heroes;
                let seen = !self
                    .card_cast
                    .as_ref()
                    .unwrap_or(&self.npcs_here)
                    .is_empty();
                if seen {
                    return heroes
                        .into_iter()
                        .map(|(kind, by)| (world::compelled_deed(kind), by))
                        .collect();
                }
            }
            _ => {}
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use nat20_api_contract::{CombatOverReason, CompulsionEndReason, Handle, OptionId};

    use super::*;

    /// The word yard as the DM loads it: Bren, Maren and Ilsa, a Cultist Fanatic and a goblin.
    fn yard() -> Session {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let mut session = Session::new(data, "test", 3, None, None);
        session
            .load_scene("word_yard", &[], (&[], &[]), &[], &Viewer::Dm)
            .unwrap();
        session
    }

    fn drives(actor: &str, by: &str) -> EventKind {
        EventKind::TurnDriven {
            actor: Handle(actor.to_owned()),
            by: Handle(by.to_owned()),
            hold: CompelledKind::Possession,
            one_turn: false,
        }
    }

    fn over() -> EventKind {
        EventKind::CombatOver {
            winner: None,
            reason: CombatOverReason::Scenario,
        }
    }

    /// Design §16: the end of a fight writes who drove a hero, for the people who saw it. Nobody
    /// there, or no hero driven, and there is no deed.
    #[test]
    fn the_deed_of_a_driven_hero_is_its_drivers_and_needs_a_witness() {
        for (driven, witness, wanted) in [
            (
                "bren",
                true,
                vec![(
                    "compelled_possession".to_owned(),
                    vec!["fanatic".to_owned()],
                )],
            ),
            ("bren", false, Vec::new()),
            ("goblin", true, Vec::new()),
        ] {
            let mut session = yard();
            if witness {
                session.npcs_here.push("miller".to_owned());
            }
            for _ in 0..2 {
                assert!(session.follow_driven(&drives(driven, "fanatic")).is_empty());
            }
            assert_eq!(
                session.follow_driven(&over()),
                wanted,
                "{driven}, {witness}"
            );
            assert!(session.follow_driven(&over()).is_empty(), "told once");
        }
    }

    /// Rule C9: what a driven body does is in its driver's name, until the turn ends or the hold
    /// does.
    #[test]
    fn a_driven_blow_is_the_drivers() {
        let ends = [
            EventKind::TurnEnd {
                actor: Handle("bren".to_owned()),
            },
            EventKind::EffectEnded {
                target: Handle("bren".to_owned()),
                effect: "monster/possession".to_owned(),
                name: "Possession".to_owned(),
                roll: None,
                reason: Some(CompulsionEndReason::Released),
            },
        ];
        for end in ends {
            let mut session = yard();
            let blow = EventKind::Action {
                actor: Handle("bren".to_owned()),
                option_id: OptionId("melee_attack/longsword".to_owned()),
                name: "Longsword attack".to_owned(),
                targets: vec![Handle("ilsa".to_owned())],
                narrated: None,
            };
            session.follow_driven(&drives("bren", "fanatic"));
            session.follow_blows(&blow);
            assert_eq!(session.last_actor.as_deref(), Some("fanatic"));
            session.follow_driven(&end);
            session.follow_blows(&blow);
            assert_eq!(session.last_actor.as_deref(), Some("bren"), "{end:?}");
        }
    }
}
