//! Experience and level-ups in play (API-44): the XP a fight earns (ENG-31, API-117) and core's
//! `LevelUpSession`, asked one choice at a time of the levelling character's player. The change of
//! ready spells a Long Rest allows (API-111) is asked the same way.

use nat20_api_contract::{LevelUpChoice, PregenFile, PromptId, RosterChoice, XpReason};
use nat20_core::{
    components::{level::CharacterLevels, level_up::LevelUpPrompt},
    systems::level_up::{LevelUpDecision, LevelUpSession},
};

use super::*;
use crate::adapter::choices::{self, Offer, Steps, book};

/// A level-up in progress, or a morning's change of ready spells: core's session and the choice
/// the player is asked.
pub(super) struct OpenLevelUp {
    entity: Entity,
    handle: String,
    /// The level it reaches; the one it has when `after_a_rest`.
    level: u8,
    /// A morning's change of ready spells, not a level-up.
    after_a_rest: bool,
    /// What has been traded this morning, for the roster.
    trades: Vec<RosterChoice>,
    session: LevelUpSession,
    /// What the player has said so far of a choice asked in steps, until core has all of it.
    steps: Steps,
    /// The choice asked now, with core's options in wire order.
    asked: Option<Asked>,
}

impl OpenLevelUp {
    /// The levelling character.
    pub(super) fn handle(&self) -> &str {
        &self.handle
    }

    /// The level it reaches.
    pub(super) fn level(&self) -> u8 {
        self.level
    }

    /// Whether it is a morning's change of ready spells.
    pub(super) fn after_a_rest(&self) -> bool {
        self.after_a_rest
    }

    /// What is open, in words: "ilsa's level-up".
    pub(super) fn what(&self) -> String {
        let what = if self.after_a_rest {
            "change of spells"
        } else {
            "level-up"
        };
        format!("{}'s {what}", self.handle)
    }
}

struct Asked {
    choice: LevelUpChoice,
    /// Core's prompt, and it as offered, with core's options.
    prompt: LevelUpPrompt,
    offer: Offer,
}

/// What each foe has paid in Experience Points this session (rule X2): a person of the story
/// under their `npc` id, whatever scene they come back in, and anyone else as the creature they
/// are, which a new scene leaves behind.
#[derive(Default)]
pub(super) struct Paid {
    people: HashMap<String, u32>,
    creatures: HashMap<Entity, u32>,
}

/// How a fight ended for one foe in it (rule X1).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ended {
    /// Dead, at 0 Hit Points or surrendered.
    Defeated,
    /// It left the fight, or stood when the fighting stopped.
    GotAway,
    /// It stood when the scene cut the fight short.
    CutShort,
}

impl Game {
    /// A fight the party did not lose earns each of its characters an even share of what the
    /// hostile creatures in it pay (SRD 5.2.1; rules X1 to X4): each by how the fight ended for
    /// it, [`Game::pays`]. Applies it through core and returns the `xp_awarded` entries (owner and
    /// DM), to log after `combat_over`. They carry no round: the fight is over when they are
    /// logged.
    pub(super) fn award_xp(
        &mut self,
        participants: &[Entity],
        winner: Option<Side>,
        reason: CombatOverReason,
        surrendering: &[Entity],
    ) -> Vec<Pending> {
        // Neither side wins a truce or a fight the scene cuts short, and the fallen still pay.
        let unbeaten = winner == Some(Side::Party)
            || matches!(reason, CombatOverReason::Truce | CombatOverReason::Scenario);
        if !unbeaten {
            return Vec::new();
        }
        let party: Vec<Entity> = participants
            .iter()
            .copied()
            .filter(|e| self.side_of(*e) == Some(Side::Party))
            .filter(|e| self.engine.world.get::<&CharacterLevels>(*e).is_ok())
            .collect();
        if party.is_empty() {
            return Vec::new();
        }
        // In the scene's order, so the lists read the same whoever won Initiative.
        let foes: Vec<Entity> = self
            .scene
            .creatures
            .iter()
            .filter(|c| {
                c.side == Side::Hostile && participants.contains(&c.entity)
                    || self.leavers.yielded.contains(&c.entity)
            })
            .map(|c| c.entity)
            .collect();
        let (mut sum, mut half_for, mut rest_for) = (0, Vec::new(), Vec::new());
        for foe in foes {
            let gave_up = surrendering.contains(&foe) || self.leavers.yielded.contains(&foe);
            let ended = if gave_up || life_state_name(&self.engine, foe) != "normal" {
                Ended::Defeated
            } else if reason == CombatOverReason::Scenario {
                Ended::CutShort
            } else {
                Ended::GotAway
            };
            let (npc, worth) = (
                self.npc_of(foe),
                systems::experience::worth(&self.engine.world, foe),
            );
            let (pays, before) = self.pays(foe, npc, worth, ended);
            if pays > 0 && ended == Ended::GotAway {
                half_for.push(Handle(self.handle_of(foe)));
            } else if pays > 0 && before > 0 {
                rest_for.push(Handle(self.handle_of(foe)));
            }
            sum += pays;
        }
        // Whoever got away before the end is no longer there to be found (API-131).
        for gone in std::mem::take(&mut self.leavers.ran) {
            let (pays, _) = self.pays(gone.entity, gone.npc.clone(), gone.worth, Ended::GotAway);
            if pays > 0 {
                half_for.push(Handle(gone.handle.clone()));
            }
            sum += pays;
            self.leavers.ran.push(gone);
        }
        if sum == 0 {
            return Vec::new();
        }
        let share = systems::experience::award(&mut self.engine, &party, sum);
        party
            .iter()
            .map(|e| {
                let handle = Handle(self.handle_of(*e));
                Pending {
                    round: None,
                    visibility: Visibility::Owner {
                        handle: handle.clone(),
                        also: None,
                    },
                    kind: EventKind::XpAwarded {
                        actor: handle,
                        xp: share,
                        total: systems::experience::experience(&self.engine.world, *e),
                        can_level_up: systems::experience::can_level_up(&self.engine.world, *e),
                        reason: None,
                        half_for: half_for.clone(),
                        rest_for: rest_for.clone(),
                    },
                }
            })
            .collect()
    }

    /// What `foe`, the person `npc` and worth `worth`, pays for a fight that ended so for it, and
    /// what it had paid before. The
    /// defeated pay whatever is left of their worth; one that got away pays half its worth,
    /// rounded down, once (rules X1 and X3). Core's own award on defeat skips monsters:
    /// `monster::spawn` marks them `ExperienceAwarded`.
    fn pays(&mut self, foe: Entity, npc: Option<String>, worth: u32, ended: Ended) -> (u32, u32) {
        let paid = match npc {
            Some(npc) => self.paid.people.entry(npc).or_default(),
            None => self.paid.creatures.entry(foe).or_default(),
        };
        let before = *paid;
        let owes = match ended {
            Ended::Defeated => worth,
            Ended::GotAway => worth / 2,
            Ended::CutShort => 0,
        };
        *paid = before.max(owes);
        (*paid - before, before)
    }

    /// The Experience Points this creature has paid so far (rule X2).
    pub(super) fn paid_by(&self, creature: &SceneCreature) -> u32 {
        let paid = match &creature.npc {
            Some(npc) => self.paid.people.get(npc),
            None => self.paid.creatures.get(&creature.entity),
        };
        paid.copied().unwrap_or_default()
    }

    /// A creature back in its scene has paid what it had paid when the party left it.
    pub(super) fn keep_paid(&mut self, creature: Entity, npc: Option<&str>, xp: u32) {
        let paid = match npc {
            Some(npc) => self.paid.people.entry(npc.to_owned()).or_default(),
            None => self.paid.creatures.entry(creature).or_default(),
        };
        *paid = xp.max(*paid);
    }

    /// A scene's written ending gives each party character in the scene its story XP (API-79,
    /// own-hero design §6.3), the full amount each, not a share. Applies it through core and
    /// returns the `xp_awarded` entries (owner and DM) with reason `story`, and the handles
    /// that gained it, in scene order.
    pub fn award_story_xp(&mut self, xp: u32) -> (Vec<Pending>, Vec<String>) {
        let party: Vec<Entity> = self
            .scene
            .creatures
            .iter()
            .map(|c| c.entity)
            .filter(|e| self.side_of(*e) == Some(Side::Party))
            .filter(|e| self.engine.world.get::<&CharacterLevels>(*e).is_ok())
            .collect();
        let mut entries = Vec::new();
        let mut handles = Vec::new();
        for e in party {
            systems::experience::award(&mut self.engine, &[e], xp);
            let handle = Handle(self.handle_of(e));
            handles.push(handle.0.clone());
            entries.push(Pending {
                round: None,
                visibility: Visibility::Owner {
                    handle: handle.clone(),
                    also: None,
                },
                kind: EventKind::XpAwarded {
                    actor: handle,
                    xp,
                    total: systems::experience::experience(&self.engine.world, e),
                    can_level_up: systems::experience::can_level_up(&self.engine.world, e),
                    reason: Some(XpReason::Story),
                    half_for: Vec::new(),
                    rest_for: Vec::new(),
                },
            });
        }
        (entries, handles)
    }

    /// `level_up`: opens a level-up for a character with the XP for its next level, out of
    /// combat, and returns the first choice its player makes; `None` once it is done. Sent
    /// again while it is open, it returns the open choice.
    pub fn level_up(&mut self, handle: &str) -> Result<Option<LevelUpChoice>, ApiError> {
        let entity = self.entity(handle)?;
        if let Some(open) = &self.level_up {
            if open.entity == entity {
                return Ok(open.asked.as_ref().map(|a| a.choice.clone()));
            }
            return Err(one_at_a_time(open));
        }
        if self.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "A fight is running; level up once it is over.",
            ));
        }
        let (points, next, ready, level) = {
            let Ok(levels) = self.engine.world.get::<&CharacterLevels>(entity) else {
                return Err(rejected(
                    RejectReason::NotEnoughXp,
                    format!("{handle} has no character levels to gain."),
                ));
            };
            (
                levels.experience(),
                levels.experience_for_next_level(),
                levels.can_level_up(),
                levels.total_level() + 1,
            )
        };
        if !ready {
            return Err(rejected(
                RejectReason::NotEnoughXp,
                match next {
                    None => format!("{handle} is level 20, the highest level."),
                    Some(next) => {
                        format!("{handle} has {points} XP; level {level} needs {next}.")
                    }
                },
            ));
        }
        self.close_finished_fight();
        self.level_up = Some(OpenLevelUp {
            entity,
            handle: handle.to_owned(),
            level,
            after_a_rest: false,
            trades: Vec::new(),
            session: LevelUpSession::new(&self.engine.world, entity),
            steps: Steps::default(),
            asked: None,
        });
        self.next_level_up_choice()
    }

    /// `prepare_spells`: opens the change of ready spells for a character the last night's Long
    /// Rest gives one, out of combat, and returns the first choice. Sent again while it is open, it
    /// returns the open choice.
    pub fn prepare_spells(&mut self, handle: &str) -> Result<Option<LevelUpChoice>, ApiError> {
        let entity = self.entity(handle)?;
        if let Some(open) = &self.level_up {
            if open.entity == entity && open.after_a_rest {
                return Ok(open.asked.as_ref().map(|a| a.choice.clone()));
            }
            return Err(one_at_a_time(open));
        }
        if self.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "A fight is running; spells are changed in the morning, after a night's rest.",
            ));
        }
        let Some(session) = self.morning_of(handle, entity) else {
            return Err(rejected(
                RejectReason::NotAfterARest,
                format!(
                    "{handle} has no spells to change now: a caster who finished a Long Rest changes them once, before the party travels or fights."
                ),
            ));
        };
        self.close_finished_fight();
        let level = systems::helpers::level(&self.engine.world, entity)
            .map_or(0, |level| level.total_level());
        self.level_up = Some(OpenLevelUp {
            entity,
            handle: handle.to_owned(),
            level,
            after_a_rest: true,
            trades: Vec::new(),
            session,
            steps: Steps::after_a_rest(),
            asked: None,
        });
        self.next_level_up_choice()
    }

    /// The change of ready spells open to a character now (rules M1 to M3): core's session, when
    /// the night's Long Rest gives them one with something to trade.
    pub(super) fn morning_of(&self, handle: &str, entity: Entity) -> Option<LevelUpSession> {
        if !self.mornings.contains(handle) {
            return None;
        }
        let session = LevelUpSession::after_a_long_rest(&self.engine.world, entity)?;
        let steps = Steps::after_a_rest();
        let mut prompts = session.pending_prompts().iter();
        let something = prompts.any(|p| choices::swaps::offer(p, &steps).is_some());
        something.then_some(session)
    }

    /// The party travels or fights: the morning is over, and with it the change of ready spells,
    /// an open one too (rule M2).
    pub fn morning_over(&mut self) {
        self.mornings.clear();
        self.level_up.take_if(|open| open.after_a_rest);
    }

    /// `answer_level_up`: answers the open choice and returns the next one; `None` once the
    /// level-up is done. No `picks` takes the recommended ones.
    pub fn answer_level_up(
        &mut self,
        handle: &str,
        prompt_id: &str,
        picks: &[String],
    ) -> Result<Option<LevelUpChoice>, ApiError> {
        self.entity(handle)?;
        if self.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "A fight is running; finish the level-up once it is over.",
            ));
        }
        let Some((asked, steps)) = self
            .level_up
            .as_mut()
            .filter(|open| open.handle == handle)
            .and_then(|open| Some((open.asked.as_ref()?, &mut open.steps)))
        else {
            return Err(rejected(
                RejectReason::NoLevelUp,
                format!("{handle} has no level-up open; level_up opens one."),
            ));
        };
        if asked.choice.prompt_id.0 != prompt_id {
            return Err(error(
                ErrorCode::StalePrompt,
                format!(
                    "Prompt {prompt_id} is not the open level-up choice; it is {}.",
                    asked.choice.prompt_id.0
                ),
            ));
        }
        let picks: Vec<String> = if picks.is_empty() {
            asked.choice.recommended.clone()
        } else {
            picks.to_vec()
        };
        let Some(chosen) = choices::pick(&asked.offer, &picks) else {
            return Err(bad_picks(&asked.choice));
        };
        let decision = choices::decision(&asked.prompt, &asked.offer, &chosen, steps);
        let made = RosterChoice {
            level: asked.choice.level,
            prompt_id: asked.offer.id.clone(),
            picks,
        };
        let traded = decision.as_ref().map(choices::swaps::trades);
        if let Some(Err(e)) = decision.map(|d| self.advance_level_up(&d)) {
            self.level_up = None;
            return Err(e);
        }
        match self.level_up.as_mut().filter(|open| open.after_a_rest) {
            // The roster keeps a morning's trades, once all are made.
            Some(open) => {
                let level = open.level;
                let trades = traded.into_iter().flatten();
                open.trades
                    .extend(trades.map(|(prompt_id, picks)| RosterChoice {
                        level,
                        prompt_id: prompt_id.to_owned(),
                        picks,
                    }));
            }
            None => self
                .history
                .entry(handle.to_owned())
                .or_default()
                .push(made),
        }
        self.next_level_up_choice()
    }

    /// Asks the next choice; a level-up that cannot go on is closed, so it never blocks the next.
    fn next_level_up_choice(&mut self) -> Result<Option<LevelUpChoice>, ApiError> {
        let next = self.continue_level_up();
        if next.is_err() {
            self.level_up = None;
        }
        next
    }

    /// The level-up open now: its character and prompt id, for `awaiting`.
    pub fn open_level_up(&self) -> Option<(String, String)> {
        let open = self.level_up.as_ref()?;
        let asked = open.asked.as_ref()?;
        Some((open.handle.clone(), asked.choice.prompt_id.0.clone()))
    }

    /// What is open now, in words, for a command that waits for it.
    pub fn open_choice(&self) -> Option<String> {
        self.level_up.as_ref().map(OpenLevelUp::what)
    }

    fn advance_level_up(&mut self, decision: &LevelUpDecision) -> Result<(), ApiError> {
        let mut open = self.level_up.take().expect("a level-up is open");
        let result = open.session.advance(&mut self.engine, decision);
        let handle = open.handle.clone();
        self.level_up = Some(open);
        result.map_err(|e| {
            crate::log::log_line!("level-up of {handle}: core refused {decision:?}: {e:?}");
            error(
                ErrorCode::Internal,
                format!("Core refused an answer in {handle}'s level-up."),
            )
        })
    }

    /// Answers every prompt that needs no player (the class, a choice with one option) and
    /// asks the first that does. When nothing is left, closes it and logs what it was.
    fn continue_level_up(&mut self) -> Result<Option<LevelUpChoice>, ApiError> {
        loop {
            let open = self.level_up.as_ref().expect("a level-up is open");
            let Some(prompt) = choices::next(&open.session).cloned() else {
                let open = self.level_up.take().expect("a level-up is open");
                self.close_level_up(open);
                return Ok(None);
            };
            if let Some(decision) = self.automatic(&prompt)? {
                self.advance_level_up(&decision)?;
                continue;
            }
            let asked = self.ask(&prompt);
            let choice = asked.choice.clone();
            self.level_up.as_mut().expect("a level-up is open").asked = Some(asked);
            return Ok(Some(choice));
        }
    }

    /// Logs `leveled_up`; after a morning's change, `spells_prepared` when it traded anything. A
    /// character who kept everything may still change their mind this morning.
    fn close_level_up(&mut self, open: OpenLevelUp) {
        self.drain();
        let actor = Handle(open.handle.clone());
        if !open.after_a_rest {
            let level = open.level;
            self.pending
                .push(Pending::public(None, EventKind::LeveledUp { actor, level }));
        } else if !open.trades.is_empty() {
            self.mornings.remove(&open.handle);
            self.history
                .entry(open.handle)
                .or_default()
                .extend(open.trades);
            self.pending.push(Pending {
                round: None,
                visibility: Visibility::Owner {
                    handle: actor.clone(),
                    also: None,
                },
                kind: EventKind::SpellsPrepared { actor },
            });
        }
    }

    /// The answer to a prompt that has only one, or `None` when the player chooses.
    fn automatic(&self, prompt: &LevelUpPrompt) -> Result<Option<LevelUpDecision>, ApiError> {
        let open = self.level_up.as_ref().expect("a level-up is open");
        choices::automatic(&self.engine.world, open.entity, prompt).map_err(|why| {
            error(
                ErrorCode::NotImplemented,
                format!("{}'s level-up cannot go on: {why}.", open.handle),
            )
        })
    }

    /// The choice the player answers for `prompt`, with its recommended picks.
    fn ask(&mut self, prompt: &LevelUpPrompt) -> Asked {
        self.level_up_prompts += 1;
        let open = self.level_up.as_ref().expect("a level-up is open");
        let offer = choices::offer(&self.engine.world, open.entity, prompt, &open.steps);
        let options: Vec<_> = offer.options.iter().map(|(o, _)| o.clone()).collect();
        let recommended = self.recommended(open, &offer, &options);
        Asked {
            choice: LevelUpChoice {
                prompt_id: PromptId(format!("l{}", self.level_up_prompts)),
                actor: Handle(open.handle.clone()),
                level: open.level,
                after_a_rest: open.after_a_rest,
                label: offer.label.clone(),
                picks: offer.picks,
                options,
                recommended,
            },
            prompt: prompt.clone(),
            offer,
        }
    }

    /// The pregen file's recommended picks for this level and prompt, when they are options;
    /// else the rule's pick ([`choices::recommended`]), else the first options. What goes into a
    /// spellbook, and what of it is ready, has more to go by ([`Self::of_the_book`]).
    fn recommended(
        &self,
        open: &OpenLevelUp,
        offer: &Offer,
        options: &[nat20_api_contract::LevelUpOption],
    ) -> Vec<String> {
        let file = self
            .pregen_of(open.entity)
            .and_then(|id| pregen::read(&id).ok());
        let from_file = file
            .as_ref()
            .and_then(|file| {
                file.recommended
                    .iter()
                    .find(|r| r.level == open.level && r.prompt_id == offer.id)
            })
            .map(|r| r.picks.clone());
        if let Some(asks) = offer.asks_of_the_book() {
            let own = from_file.unwrap_or_default();
            let wishes = own.into_iter().chain(self.of_the_book(open, asks, file));
            return book::fill(&offer.ids(), offer.picks, wishes);
        }
        let from_file = from_file.filter(|p| {
            p.len() == usize::from(offer.picks)
                && p.iter().all(|id| options.iter().any(|o| o.id == *id))
        });
        let by_rule = || {
            choices::recommended(&self.engine.world, open.entity, offer, &open.steps)
                .filter(|_| offer.picks == 1)
                .map(|id| vec![id])
        };
        from_file.or_else(by_rule).unwrap_or_else(|| {
            options
                .iter()
                .take(usize::from(offer.picks))
                .map(|o| o.id.clone())
                .collect()
        })
    }

    /// What to write into the book where the file doesn't say: the spells it recommends to have
    /// ready from this level on. And what to have ready: a spell this level wrote.
    fn of_the_book(
        &self,
        open: &OpenLevelUp,
        asks: book::Asks,
        file: Option<PregenFile>,
    ) -> Vec<String> {
        match asks {
            book::Asks::Write => file
                .map(|file| book::readied_from(&file, open.level))
                .unwrap_or_default(),
            book::Asks::Ready => self
                .history
                .get(&open.handle)
                .into_iter()
                .flatten()
                .filter(|c| c.level == open.level)
                .flat_map(|c| c.picks.clone())
                .collect(),
        }
    }
}

fn one_at_a_time(open: &OpenLevelUp) -> ApiError {
    rejected(
        RejectReason::LevelUpOpen,
        format!("{} is open; one at a time.", open.what()),
    )
}

fn bad_picks(choice: &LevelUpChoice) -> ApiError {
    let ids: Vec<&str> = choice.options.iter().map(|o| o.id.as_str()).collect();
    rejected(
        RejectReason::BadPicks,
        format!(
            "Pick {} different option{} of {}: {}.",
            choice.picks,
            if choice.picks == 1 { "" } else { "s" },
            choice.label,
            ids.join(", ")
        ),
    )
}
