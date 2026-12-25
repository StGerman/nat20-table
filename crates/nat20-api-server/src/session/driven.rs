//! A turn that is not its creature's own, as the session sees it (protocol §4.22): who may send
//! for the driven body, and whose name its deeds are written in (decision 0157: what a driven body
//! did is somebody else's doing).

use std::collections::BTreeMap;

use nat20_api_contract::{
    ApiError, Command, CommandResult, CompelledKind, ErrorCode, EventKind, ReleaseWhy,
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
            EventKind::TurnDriven { actor, by, hold } => {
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
