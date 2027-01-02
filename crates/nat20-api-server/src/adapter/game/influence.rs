//! Moving a creature with words (SRD 5.2.1, Influence), and the facts that give a check
//! Advantage (design `trust-the-narrator` §4.1, decision 0182): `request_check`'s `influence`
//! and its `because`.

use nat20_api_contract::Skill;
use nat20_core::{
    components::{
        ability::{Ability as CoreAbility, AbilityScoreMap},
        modifier::KeyedFlatModifiable,
    },
    systems::d20::{CheckActionError, CheckTerms},
};

use super::*;

/// The lowest DC of an Influence check (SRD 5.2.1): higher only with the target's Intelligence.
const HESITANT: u8 = 15;
/// The lowest DC for a creature with much to lose (rule I1).
const MUCH_TO_LOSE: u8 = 20;
/// The skills of the SRD's Influence Checks table.
const WORDS: [Skill; 5] = [
    Skill::AnimalHandling,
    Skill::Deception,
    Skill::Intimidation,
    Skill::Performance,
    Skill::Persuasion,
];

/// The fact a caller gives Advantage for, with the roll found by the session.
pub enum Fact<'a> {
    /// The roll `id`; its local key, if the log has such a roll.
    Roll { id: &'a str, key: Option<&'a str> },
    /// One of the target's side who is out of it.
    Down { handle: &'a str },
    /// The actor's side is twice the target's.
    Outnumbered,
}

/// The creature an `influence` check is to move.
pub(super) struct Urged {
    entity: Entity,
    handle: String,
    skill: Skill,
    pub(super) dc: u8,
    attitude: Attitude,
}

/// What a check is rolled on besides its test and its DC.
#[derive(Default)]
pub(super) struct RollTerms<'a> {
    /// The tool it is made with.
    pub(super) tool: Option<&'a ItemId>,
    /// Who it is made against, for the log.
    pub(super) foe: Option<&'a str>,
    /// What gives it Advantage, besides what the engine knows of the roller.
    pub(super) advantage: Option<String>,
    disadvantage: Option<String>,
}

impl<'a> RollTerms<'a> {
    /// The terms of a check against `foe`, whose attitude weighs on it, with the fact the caller
    /// named.
    pub(super) fn of(
        tool: Option<&'a ItemId>,
        foe: Option<&'a Urged>,
        fact: Option<String>,
    ) -> Self {
        let when = |attitude: Attitude, word: &str| {
            foe.filter(|foe| foe.attitude == attitude)
                .map(|foe| format!("{} is {word}", foe.handle))
        };
        let sources: Vec<String> = when(Attitude::Friendly, "friendly")
            .into_iter()
            .chain(fact)
            .collect();
        RollTerms {
            tool,
            foe: foe.map(|foe| foe.handle.as_str()),
            advantage: (!sources.is_empty()).then(|| sources.join(", ")),
            disadvantage: when(Attitude::Hostile, "hostile"),
        }
    }

    pub(super) fn in_core(&self) -> CheckTerms<'static> {
        CheckTerms {
            advantage: self.advantage.clone().map(ModifierSource::Custom),
            disadvantage: self.disadvantage.clone().map(ModifierSource::Custom),
            ..CheckTerms::default()
        }
    }
}

impl Game {
    /// Who `actor` would move with `skill`, and how hard it is.
    pub(super) fn urged(
        &self,
        actor: Entity,
        target: &str,
        skill: Skill,
        much_to_lose: bool,
    ) -> Result<Urged, ApiError> {
        if !WORDS.contains(&skill) {
            return Err(error(
                ErrorCode::BadRequest,
                "An influence check is deception, intimidation, persuasion, performance or animal_handling.",
            ));
        }
        let entity = self.entity(target)?;
        if entity == actor {
            return Err(error(ErrorCode::BadRequest, "Nobody urges themselves."));
        }
        let creature = self.scene.creatures.iter().find(|c| c.entity == entity);
        if creature.is_some_and(|c| c.side == Side::Party && c.pregen.is_some()) {
            return Err(error(
                ErrorCode::BadRequest,
                format!(
                    "{target} is a player's character: what moves them is the player's to say."
                ),
            ));
        }
        if life_state_name(&self.engine, entity) != "normal" {
            return Err(rejected(
                RejectReason::InvalidTarget,
                format!("{target} is down and hears nobody."),
            ));
        }
        if self.scene.unmoved.contains(&(entity, skill)) {
            return Err(rejected(
                RejectReason::AlreadyAttempted,
                format!(
                    "{} has failed on {target} in this scene; another way may still move them.",
                    sheet::skill_word(skill)
                ),
            ));
        }
        let world = &self.engine.world;
        let intelligence = world
            .get::<&AbilityScoreMap>(entity)
            .map(|scores| scores.total(&CoreAbility::Intelligence))
            .unwrap_or(0);
        let floor = if much_to_lose { MUCH_TO_LOSE } else { HESITANT };
        Ok(Urged {
            entity,
            handle: target.to_owned(),
            skill,
            dc: floor.max(u8::try_from(intelligence).unwrap_or(0)),
            attitude: systems::factions::attitude_from_to(world, entity, actor),
        })
    }

    /// Checks `because` against the record and says it in the words the roll keeps.
    pub(super) fn fact(
        &self,
        actor: Entity,
        test: &CheckTest,
        foe: Option<&Urged>,
        because: &Fact<'_>,
    ) -> Result<String, ApiError> {
        if matches!(test, CheckTest::Save { .. }) {
            return Err(error(
                ErrorCode::BadRequest,
                "A saving throw takes no `because`.",
            ));
        }
        let Fact::Roll { id, key } = because else {
            return self.fact_about(actor, foe, because);
        };
        let side = self.side_of(actor);
        let told = key.is_some_and(|key| {
            self.scene
                .told
                .iter()
                .any(|(told, by)| told == key && Some(*by) == side)
        });
        if !told {
            return Err(rejected(
                RejectReason::ConditionNotMet,
                format!(
                    "{id} gives no Advantage: it must be a check of the actor's side that succeeded in this scene and has given none yet."
                ),
            ));
        }
        Ok(format!("the check {id} succeeded"))
    }

    /// A fact about the foe's side: it holds only for somebody who was on one.
    fn fact_about(
        &self,
        actor: Entity,
        foe: Option<&Urged>,
        because: &Fact<'_>,
    ) -> Result<String, ApiError> {
        let Some(foe) = foe else {
            return Err(error(
                ErrorCode::BadRequest,
                "Only a roll gives Advantage to a check that urges nobody.",
            ));
        };
        let refuse = |why: String| Err(rejected(RejectReason::ConditionNotMet, why));
        if !self.was_foe(foe.entity) || self.side_of(actor) != Some(Side::Party) {
            return refuse(format!("{} is no foe of the actor's.", foe.handle));
        }
        if let Fact::Down { handle } = because {
            if self.leavers.ran(handle) {
                return Ok(format!("{handle} ran"));
            }
            let fallen = self.entity(handle)?;
            let out =
                self.yielded.contains(&fallen) || life_state_name(&self.engine, fallen) != "normal";
            if fallen == foe.entity || !self.was_foe(fallen) || !out {
                return refuse(format!(
                    "{handle} gives no Advantage: it must be another of {}'s side who is down, ran or has given up.",
                    foe.handle
                ));
            }
            return Ok(format!("{handle} is out of the fight"));
        }
        let fighting = self.mode() == Mode::Combat;
        let standing = |side: Side| {
            self.scene
                .creatures
                .iter()
                .filter(|c| c.side == side)
                .filter(|c| !fighting || systems::combat::is_in_combat(&self.engine, c.entity))
                .filter(|c| life_state_name(&self.engine, c.entity) == "normal")
                .count()
        };
        let (ours, theirs) = (standing(Side::Party), standing(Side::Hostile));
        if ours < 2 * theirs.max(1) {
            return refuse(format!(
                "{} is not outnumbered two to one: {ours} against {theirs} on their feet.",
                foe.handle
            ));
        }
        Ok(format!("{ours} against {theirs}"))
    }

    /// Whether the creature is a foe, or was one until it gave up.
    fn was_foe(&self, entity: Entity) -> bool {
        self.yielded.contains(&entity) || self.side_of(entity) == Some(Side::Hostile)
    }

    /// In a fight an ability check is the actor's action, on its own turn. A saving throw takes
    /// none, and waits only for an open reaction to be answered.
    pub(super) fn take_check_action(
        &mut self,
        entity: Entity,
        actor: &str,
        test: &CheckTest,
    ) -> Result<(), ApiError> {
        if matches!(test, CheckTest::Save { .. }) {
            return match self.awaiting() {
                Awaiting::Action { .. } => Ok(()),
                other => Err(error(
                    ErrorCode::NotYourTurn,
                    format!(
                        "No saving throw now: the engine is {}.",
                        self.describe(&other)
                    ),
                )),
            };
        }
        self.require_action_prompt(entity)?;
        self.require_resisted(entity, actor)?;
        systems::d20::spend_action_on_check(&mut self.engine, entity).map_err(|why| match why {
            CheckActionError::NotItsTurn { .. } => {
                error(ErrorCode::NotYourTurn, format!("It is not {actor}'s turn."))
            }
            CheckActionError::NoAction => rejected(
                RejectReason::ActionAlreadyUsed,
                format!("A check in a fight takes an action, and {actor} has none left this turn."),
            ),
            CheckActionError::Refused(why) => rejected(RejectReason::ConditionPrevents, why),
        })
    }

    /// Keeps what the check leaves for the next ones: a success can give Advantage once, and a
    /// creature not moved is not moved that way again.
    pub(super) fn remember_check(
        &mut self,
        roller: Entity,
        test: &CheckTest,
        because: Option<&Fact<'_>>,
        foe: Option<(Entity, Skill)>,
        key: &str,
        success: bool,
    ) {
        if let Some(Fact::Roll {
            key: Some(spent), ..
        }) = because
        {
            self.scene.told.retain(|(told, _)| told != spent);
        }
        if let (true, CheckTest::Skill { .. }, Some(side)) = (success, test, self.side_of(roller)) {
            self.scene.told.push((key.to_owned(), side));
        }
        self.scene.unmoved.extend(foe.filter(|_| !success));
    }

    /// The skills that failed to move the creature in this scene.
    pub(super) fn unmoved_by(&self, entity: Entity) -> Vec<Skill> {
        self.scene
            .unmoved
            .iter()
            .filter(|(who, _)| *who == entity)
            .map(|(_, skill)| *skill)
            .collect()
    }
}

impl Urged {
    pub(super) fn try_made(&self) -> (Entity, Skill) {
        (self.entity, self.skill)
    }
}
