//! The first cut of the Godmother's gate G0 (ENG-67): a scripted party plays a stand-in for fight 2
//! under the oak through the engine API, seed after seed, with no model, and the sweep counts how
//! often every sleeper is saved, how often the fight is lost and in which round the Godmother
//! falls.
//!
//! What is the engine's: every creature, every roll, the monsters' own scripted policy, the Giant
//! Spider's Web, the round-3 arrival, the surprise and the fight's end (the Godmother down is a
//! surrender, `leader_down`). Nothing here rolls (Rule 4).
//!
//! What is a stand-in, because the engine has none of it yet: the cocoons and their count (`held`,
//! API-75). A cocoon is a place in the scene. A party member who stands within 5 feet of it and
//! gives up the turn's action there has cut at it once; `cut_actions` cuts free the sleeper (the
//! real web has AC 10 and 5 Hit Points, so one swing usually does it and two nearly always). At
//! the end of round `FROM_ROUND` and of every round after it, while the Godmother is conscious,
//! the first sleeper still in a cocoon dies (design §6 rule 3).
//!
//! Also not what the pack will ship: the party is the four level 2 pregens (the pack is drawn for
//! level 3); Nell is a plain Cultist, since core has no Cultist Fanatic, so no Hold Person, Command
//! or Spiritual Weapon; and the Godmother stays on the floor, since Climb is ENG-69.
//!
//! The party's two policies (design §14). Both heal a downed ally first, drink a potion at a third
//! of their Hit Points, rage, bless, and cut themselves out of a web before anything else.
//! "All on the Godmother": everyone attacks her when she is in reach, walks toward her otherwise,
//! and strikes the weakest foe in reach only on a turn that cannot reach her. "Cut first": the
//! Cleric and the Wizard cut cocoons, first in the count first, until none stands, while the
//! Fighter and the Barbarian go for the Godmother; then all four do.

use nat20_api_contract::{
    ActionOption, Aim, AnchorView, Awaiting, CheckSpec, Command, CommandResult, CreatureFull,
    Handle, HitDiceSpend, LifeState, MoveTarget, OptionId, PointFt, PromptId, Response, Side,
    State, Targeting, TurnBudget,
};
use nat20_api_server::Server;
use serde::{Deserialize, Serialize};

use crate::client::Client;

/// The pregens, in seat order.
pub const PARTY: [&str; 4] = ["bren", "torva", "maren", "ilsa"];
/// Who cuts under "cut first".
const CUTTERS: [&str; 2] = ["maren", "ilsa"];
/// The creature whose fall ends the fight.
const GODMOTHER: &str = "godmother";
/// The fight's id in both scenes.
const ENCOUNTER: &str = "under_the_oak";
/// The first round at whose end a sleeper dies (design §6 rule 13).
pub const FROM_ROUND: u32 = 4;

/// The spells that heal the creature they target.
const HEALING_SPELLS: [&str; 2] = ["healing_word", "cure_wounds"];
/// The pregens' spells that harm the creature they target.
const HARMFUL_SPELLS: [&str; 6] = [
    "acid_splash",
    "fire_bolt",
    "guiding_bolt",
    "ice_knife",
    "ray_of_frost",
    "sacred_flame",
];
/// The pregens' area spells that harm what they catch.
const AREA_SPELLS: [&str; 2] = ["burning_hands", "thunderwave"];
/// Commands a creature may send in one turn before the policy ends it: a refused command never
/// loops.
const COMMANDS_PER_TURN: usize = 16;
/// Turns before a fight counts as a stalemate.
const TURNS_PER_FIGHT: usize = 600;

/// What the party does with its turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// Everyone goes for the Godmother and nobody cuts.
    AllOnHer,
    /// Two cut cocoons until none stands, two go for the Godmother.
    CutFirst,
}

/// One cell of the table: the party's policy and the fight's variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setup {
    pub policy: Policy,
    /// The hostile side is surprised (the way in by the back).
    pub surprise: bool,
    /// Two more Giant Wolf Spiders arrive in round 3 (the signal fire was lit).
    pub arrival: bool,
    /// The Godmother holds the far wall: she never moves, webs the nearest of the company when
    /// her Web is ready and bites what comes into her reach. Otherwise she is the engine's
    /// scripted monster like the rest, and that policy walks her to the company.
    pub holds: bool,
    /// Sleepers in cocoons: three, or four.
    pub sleepers: u32,
    /// Actions that cut one sleeper free (the stand-in for the web's AC 10 and 5 Hit Points).
    pub cut_actions: u32,
}

/// One seeded fight.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FightResult {
    pub seed: u32,
    /// The Godmother fell with someone in the party standing.
    pub won: bool,
    /// The fight never ended within the policy's turn budget.
    pub stalemate: bool,
    /// The round the Godmother fell in, if she did.
    pub fell_in_round: Option<u32>,
    pub rounds: u32,
    /// Sleepers alive at a won fight's end; none at a lost one (design §6 rule 11).
    pub saved: u32,
    /// Sleepers the count took while the fight ran.
    pub lost_to_count: u32,
    /// Party members at 0 Hit Points or dead when the fight ended.
    pub party_down: u32,
    /// Turns a party member spent cutting itself out of a web.
    pub web_turns: u32,
}

/// Plays the fight once at `seed`.
pub fn run_fight(setup: Setup, seed: u32) -> FightResult {
    let mut table = Table {
        client: Client::with_id_prefix(Server::new(), "g"),
        setup,
        cut: vec![0; setup.sleepers as usize],
        dead: vec![false; setup.sleepers as usize],
        web_turns: 0,
    };
    let new_session = table.dm(Command::NewSession {
        seed: Some(seed),
        roster: None,
        site: None,
        resume: None,
    });
    assert!(new_session.ok, "new_session: {:?}", new_session.error);
    table.level_three();
    table.load(
        match (setup.arrival, setup.holds) {
            (false, false) => "g0_oak",
            (true, false) => "g0_oak_arrival",
            (false, true) => "g0_oak_holds",
            (true, true) => "g0_oak_arrival_holds",
        },
        &PARTY,
    );
    if setup.surprise {
        // DC 1: the engine rolls it and the Cleric's Perception cannot fail it, so the flag is set
        // by the engine's own check and not by this harness.
        let check = table.dm(Command::RequestCheck {
            actor: Handle("maren".into()),
            check: CheckSpec::Scenario {
                check_id: "back_way".into(),
                tool: None,
            },
            because: None,
        });
        assert!(
            matches!(
                check.result,
                Some(CommandResult::RequestCheck { success: true, .. })
            ),
            "check back_way: {check:?}"
        );
    }
    table.fight(seed)
}

struct Table {
    client: Client,
    setup: Setup,
    /// Cuts made at each cocoon so far.
    cut: Vec<u32>,
    /// The sleepers the count took.
    dead: Vec<bool>,
    web_turns: u32,
}

impl Table {
    fn dm(&mut self, command: Command) -> Response {
        self.client.send("dm", command)
    }

    fn load(&mut self, scene: &str, party: &[&str]) {
        let response = self.dm(Command::LoadScene {
            scene_id: scene.into(),
            cast: Vec::new(),
            join: Vec::new(),
            party: party.iter().map(|h| Handle((*h).into())).collect(),
            released: vec![],
        });
        assert!(response.ok, "load_scene {scene}: {:?}", response.error);
    }

    /// Takes the four level 2 pregens to level 3 by the engine's own road: a fight the other side
    /// runs from before a blow lands pays the XP, each character levels up with the picks the
    /// engine recommends, and a short rest spends Hit Point Dice up to the new maximum.
    fn level_three(&mut self) {
        self.load("g0_road", &[]);
        let started = self.dm(Command::StartCombat {
            encounter_id: "road_rout".into(),
            alerted: false,
        });
        assert!(started.ok, "start_combat road_rout: {:?}", started.error);
        let ended = self.dm(Command::EndCombat {
            reason: nat20_api_contract::EndCombatReason::Fled,
            why: None,
        });
        assert!(ended.ok, "end_combat road_rout: {:?}", ended.error);
        for handle in PARTY {
            let actor = Handle(handle.into());
            let mut response = self.client.send(
                handle,
                Command::LevelUp {
                    actor: actor.clone(),
                },
            );
            assert!(response.ok, "level_up {handle}: {:?}", response.error);
            for _ in 0..COMMANDS_PER_TURN {
                let choice = match response.result {
                    Some(
                        CommandResult::LevelUp { choice, .. }
                        | CommandResult::AnswerLevelUp { choice, .. },
                    ) => choice,
                    other => panic!("level_up {handle}: {other:?}"),
                };
                let Some(choice) = choice else { break };
                response = self.client.send(
                    handle,
                    Command::AnswerLevelUp {
                        actor: actor.clone(),
                        prompt_id: choice.prompt_id,
                        picks: Vec::new(),
                    },
                );
                assert!(
                    response.ok,
                    "answer_level_up {handle}: {:?}",
                    response.error
                );
            }
            let sheet = match self.dm(Command::GetSheet { actor }).result {
                Some(CommandResult::GetSheet { sheet }) => sheet,
                other => panic!("get_sheet {handle}: {other:?}"),
            };
            assert_eq!(sheet.level, Some(3), "{handle} reaches level 3");
        }
        let party: Vec<CreatureFull> = self
            .creatures()
            .into_iter()
            .filter(|c| PARTY.contains(&c.handle.0.as_str()))
            .collect();
        let mut hit_dice = Vec::new();
        for c in &party {
            let missing = c.hp_max - c.hp;
            let sheet = match self
                .dm(Command::GetSheet {
                    actor: c.handle.clone(),
                })
                .result
            {
                Some(CommandResult::GetSheet { sheet }) => sheet,
                other => panic!("get_sheet: {other:?}"),
            };
            let Some(pool) = sheet.hit_dice.first() else {
                continue;
            };
            // A die averages half its size plus a half, and the Constitution modifier adds to it.
            let average = (u32::from(pool.die) / 2 + 1).max(1);
            let count = missing.div_ceil(average).min(pool.remaining);
            if count > 0 {
                hit_dice.push(HitDiceSpend {
                    handle: c.handle.clone(),
                    count,
                });
            }
        }
        let rest = self.dm(Command::ShortRest {
            participants: party.iter().map(|c| c.handle.clone()).collect(),
            hit_dice,
        });
        assert!(rest.ok, "short_rest: {:?}", rest.error);
    }

    fn state(&mut self) -> State {
        match self.dm(Command::GetState).result {
            Some(CommandResult::GetState { state }) => state,
            other => panic!("get_state: {other:?}"),
        }
    }

    fn creatures(&mut self) -> Vec<CreatureFull> {
        match self.state() {
            State::Dm { creatures, .. } => creatures,
            State::Player { .. } => unreachable!("the DM's view"),
        }
    }

    /// The cocoons that still hold a living sleeper, first in the count first.
    fn standing(&self) -> Vec<usize> {
        (0..self.cut.len())
            .filter(|&i| !self.dead[i] && self.cut[i] < self.setup.cut_actions)
            .collect()
    }

    /// The actor's options and turn budget, and the prompt they answer (each accepted command on a
    /// turn opens a new one).
    fn options(&mut self, actor: &str) -> (Vec<ActionOption>, Option<TurnBudget>, PromptId) {
        match self
            .dm(Command::LegalActions {
                actor: Handle(actor.into()),
            })
            .result
        {
            Some(CommandResult::LegalActions {
                options,
                budget,
                prompt_id,
                ..
            }) => (options, budget, prompt_id),
            _ => (Vec::new(), None, PromptId(String::new())),
        }
    }

    fn submit(
        &mut self,
        actor: &str,
        prompt_id: Option<&PromptId>,
        option: &OptionId,
        targets: Vec<Handle>,
        aim: Option<Aim>,
    ) -> bool {
        let response = self.dm(Command::Submit {
            actor: Handle(actor.into()),
            prompt_id: prompt_id.cloned(),
            option_id: option.clone(),
            targets,
            point: None,
            aim,
            variant: None,
            words: None,
            spare: false,
        });
        response.ok && self.settle(response).ok
    }

    /// Answers the reaction prompts `response` leaves pending: the first reaction offered, unless
    /// it answers a party member (an Opportunity Attack on an ally walking away, which the rules
    /// allow and no player takes).
    fn settle(&mut self, mut response: Response) -> Response {
        while let Awaiting::Reaction {
            prompt_id,
            actor,
            trigger,
            ..
        } = response.awaiting.clone()
        {
            let on_ally = PARTY
                .iter()
                .any(|h| trigger.summary.ends_with(&format!(" react to {h}.")));
            response = self.dm(Command::React {
                actor,
                prompt_id,
                choice: if on_ally { None } else { Some(0) },
                spare: None,
            });
            if !response.ok {
                break;
            }
        }
        response
    }

    /// The count, at the end of each round from `last` up to the one before `now`: from round
    /// `FROM_ROUND` on, while the Godmother is conscious, the first sleeper still in a cocoon dies.
    fn count(&mut self, last: u32, now: u32, godmother_up: bool) {
        for ended in last..now {
            if ended >= FROM_ROUND
                && godmother_up
                && let Some(&first) = self.standing().first()
            {
                self.dead[first] = true;
            }
        }
    }

    /// Starts the fight and plays the party until it ends.
    fn fight(&mut self, seed: u32) -> FightResult {
        let mut response = self.dm(Command::StartCombat {
            encounter_id: ENCOUNTER.into(),
            alerted: false,
        });
        assert!(response.ok, "start_combat: {:?}", response.error);
        let mut stalemate = true;
        let mut round = 1;
        let mut fell_in_round = None;
        for _ in 0..TURNS_PER_FIGHT {
            let State::Dm {
                encounters,
                round: now,
                creatures,
                ..
            } = self.state()
            else {
                unreachable!("the DM's view")
            };
            let godmother_up = creatures
                .iter()
                .any(|c| c.handle.0 == GODMOTHER && c.life_state == LifeState::Conscious);
            let now = now.unwrap_or(round);
            if !godmother_up && fell_in_round.is_none() {
                // She fell on a turn of the round the last prompt belonged to.
                fell_in_round = Some(round.max(1));
            }
            self.count(round, now, godmother_up);
            round = round.max(now);
            let surrender = encounters
                .iter()
                .any(|e| e.running && e.surrender_available);
            match response.awaiting.clone() {
                Awaiting::Reaction { .. } => response = self.settle(response),
                Awaiting::Action { prompt_id, actor } => {
                    // The fight ends when the Godmother is down (design §7.4): the engine shows
                    // the surrender and the DM takes it.
                    if surrender {
                        response = self.dm(Command::EndCombat {
                            reason: nat20_api_contract::EndCombatReason::Surrender,
                            why: None,
                        });
                        continue;
                    }
                    response = if actor.0 == GODMOTHER {
                        self.godmother_turn(&prompt_id, &creatures)
                    } else {
                        self.turn(&actor.0, &prompt_id)
                    };
                }
                Awaiting::CombatOver { .. }
                | Awaiting::Idle
                | Awaiting::LevelUp { .. }
                | Awaiting::NoSession => {
                    stalemate = false;
                    break;
                }
            }
        }
        if stalemate {
            self.dm(Command::EndCombat {
                reason: nat20_api_contract::EndCombatReason::Scenario,
                why: None,
            });
        }
        let creatures = self.creatures();
        let party: Vec<&CreatureFull> = creatures
            .iter()
            .filter(|c| PARTY.contains(&c.handle.0.as_str()))
            .collect();
        let standing = party.iter().any(|c| c.life_state == LifeState::Conscious);
        let won = !stalemate && standing && fell_in_round.is_some();
        let lost_to_count = self.dead.iter().filter(|d| **d).count() as u32;
        FightResult {
            seed,
            won,
            stalemate,
            fell_in_round: fell_in_round.filter(|_| won),
            rounds: round,
            // A fight the company loses leaves every sleeper still in a web dead; the first cut
            // counts a lost fight as no sleeper saved.
            saved: if won {
                self.setup.sleepers - lost_to_count
            } else {
                0
            },
            lost_to_count,
            party_down: party
                .iter()
                .filter(|c| c.life_state != LifeState::Conscious)
                .count() as u32,
            web_turns: self.web_turns,
        }
    }

    /// The Godmother's turn when she holds the far wall (`Setup::holds`): the Web on the nearest
    /// of the company it reaches, when it is ready; else a bite on whoever in her reach has the
    /// fewest Hit Points. She never moves.
    fn godmother_turn(&mut self, first_prompt: &PromptId, creatures: &[CreatureFull]) -> Response {
        let me = creatures
            .iter()
            .find(|c| c.handle.0 == GODMOTHER)
            .expect("the Godmother is in the scene")
            .clone();
        let (options, _, prompt) = self.options(GODMOTHER);
        let prompt = if prompt.0.is_empty() {
            first_prompt.clone()
        } else {
            prompt
        };
        let company = |o: &ActionOption| -> Vec<&CreatureFull> {
            o.targets
                .iter()
                .filter(|t| t.side == Side::Party && t.in_range)
                .filter_map(|t| creatures.iter().find(|c| c.handle == t.handle))
                .filter(|c| c.life_state == LifeState::Conscious)
                .collect()
        };
        let web = options
            .iter()
            .filter(|o| o.option_id.0.ends_with("giant_spider_web"))
            .find_map(|o| {
                company(o)
                    .into_iter()
                    .min_by(|a, b| {
                        distance(&me.position_ft, &a.position_ft)
                            .total_cmp(&distance(&me.position_ft, &b.position_ft))
                    })
                    .map(|c| (o.option_id.clone(), c.handle.clone()))
            });
        let bite = || {
            options
                .iter()
                .filter(|o| o.targeting == Targeting::Single && o.option_id.0.contains("bite"))
                .find_map(|o| {
                    company(o)
                        .into_iter()
                        .min_by_key(|c| c.hp)
                        .map(|c| (o.option_id.clone(), c.handle.clone()))
                })
        };
        if let Some((option, target)) = web.or_else(bite) {
            let response = self.dm(Command::Submit {
                actor: Handle(GODMOTHER.into()),
                prompt_id: Some(prompt.clone()),
                option_id: option,
                targets: vec![target],
                point: None,
                aim: None,
                variant: None,
                words: None,
                spare: false,
            });
            if response.ok {
                let settled = self.settle(response);
                // Her action is spent: the prompt the engine now waits on ends her turn.
                if let Awaiting::Action { prompt_id, actor } = &settled.awaiting
                    && actor.0 == GODMOTHER
                {
                    return self.end_turn(GODMOTHER, prompt_id.clone());
                }
                return settled;
            }
        }
        self.end_turn(GODMOTHER, prompt)
    }

    /// One party member's turn, by the policy in the module comment. Returns the response that
    /// ends it.
    fn turn(&mut self, actor: &str, first_prompt: &PromptId) -> Response {
        let mut turn = Turn {
            actor,
            used: Vec::new(),
            walks: 0,
            cutting: None,
            anchors: match self.state() {
                State::Dm { anchors, .. } => anchors,
                State::Player { .. } => unreachable!("the DM's view"),
            },
        };
        let mut pending = first_prompt.clone();
        for _ in 0..COMMANDS_PER_TURN {
            let Some(look) = self.look(actor) else { break };
            pending = look.prompt.clone();
            if !self.step(&mut turn, &look) {
                break;
            }
        }
        self.end_turn(actor, pending)
    }

    /// What the actor sees before each command, or `None` when the turn is over.
    fn look(&mut self, actor: &str) -> Option<Look> {
        let creatures = self.creatures();
        let me = creatures
            .iter()
            .find(|c| c.handle.0 == actor)
            .expect("the actor is in the scene")
            .clone();
        let (options, budget, prompt) = self.options(actor);
        Some(Look {
            me,
            creatures,
            options,
            budget: budget?,
            prompt,
        })
    }

    /// The first thing of the policy that can be done now. False when nothing is left to do.
    fn step(&mut self, turn: &mut Turn, look: &Look) -> bool {
        // In a web: cut myself out before anything else. A downed ally first, then my own wounds.
        if self.cut_web(turn, look) || self.raise_ally(turn, look) || self.drink(turn, look) {
            return true;
        }
        let Some(godmother) = look.foes().find(|c| c.handle.0 == GODMOTHER) else {
            return false;
        };
        if self.cut_cocoon(turn, look) || self.steel_myself(turn, look) {
            return true;
        }
        if turn.cutting.is_some() {
            // The action is spent on the cocoon; what is left of the turn is free things only.
            return false;
        }
        self.bless(turn, look)
            || self.cast_area(turn, look)
            // The Godmother when an attack reaches her.
            || self.strike(turn, look, |h| (h.0 == GODMOTHER).then_some(godmother.hp))
            // Out of actions: Action Surge gives another.
            || (look.budget.action == 0 && self.use_feature(turn, look, "/action_surge"))
            || self.walk_to_her(turn, look, godmother)
            // She is out of reach this turn: the weakest foe in reach takes the blow.
            || self.strike(turn, look, |h| {
                look.foes().find(|f| &f.handle == h).map(|f| f.hp)
            })
    }

    fn cut_web(&mut self, turn: &mut Turn, look: &Look) -> bool {
        let Some(web) = look
            .options
            .iter()
            .find(|o| o.action.ends_with("attack_web") && !turn.tried(&o.option_id))
        else {
            return false;
        };
        let targets = web
            .targets
            .iter()
            .filter(|t| t.in_range)
            .take(web.max_targets.max(1) as usize)
            .map(|t| t.handle.clone())
            .collect();
        let cut = self.attempt(turn, look, web, targets);
        self.web_turns += u32::from(cut);
        cut
    }

    /// A healing spell or a potion for a downed ally, if one reaches them.
    fn raise_ally(&mut self, turn: &mut Turn, look: &Look) -> bool {
        if turn.cutting.is_some() {
            return false;
        }
        let healed = look
            .creatures
            .iter()
            .filter(|c| c.side == Side::Party && c.hp == 0 && c.life_state != LifeState::Dead)
            .find_map(|d| {
                heal_option(&look.options, &d.handle)
                    .filter(|id| !turn.tried(id))
                    .map(|id| (id, d.handle.clone()))
            });
        let Some((option, target)) = healed else {
            return false;
        };
        let option = look.options.iter().find(|o| o.option_id == option).unwrap();
        self.attempt(turn, look, option, vec![target])
    }

    /// A third of my Hit Points or less: a potion.
    fn drink(&mut self, turn: &mut Turn, look: &Look) -> bool {
        let me = &look.me;
        if turn.cutting.is_some() || me.hp * 3 > me.hp_max {
            return false;
        }
        look.options
            .iter()
            .find(|o| {
                o.item.as_ref().is_some_and(|i| i.id.contains("potion"))
                    && o.targets.iter().any(|t| t.handle == me.handle)
                    && !turn.tried(&o.option_id)
            })
            .is_some_and(|potion| self.attempt(turn, look, potion, vec![me.handle.clone()]))
    }

    /// Cut first: a cutter with the action still in hand walks to the first cocoon nobody else is
    /// at and gives the action to it.
    fn cut_cocoon(&mut self, turn: &mut Turn, look: &Look) -> bool {
        if self.setup.policy != Policy::CutFirst
            || !CUTTERS.contains(&turn.actor)
            || turn.cutting.is_some()
            || look.budget.action == 0
        {
            return false;
        }
        let standing = self.standing();
        let mine = CUTTERS.iter().position(|h| *h == turn.actor).unwrap_or(0);
        // The first cutter takes the first cocoon in the count, the second the next; one cocoon
        // left is everybody's.
        let Some(&cocoon) = standing.get(mine).or(standing.first()) else {
            return false;
        };
        let away = distance(&look.me.position_ft, &turn.cocoon_at(cocoon));
        if away > 5.0 && turn.walks < 2 {
            turn.walks += 1;
            let moved = self.dm(Command::Move {
                actor: Handle(turn.actor.into()),
                to: MoveTarget::Anchor {
                    anchor: format!("cocoon_{}", cocoon + 1),
                },
                prompt_id: Some(look.prompt.clone()),
                partial: true,
            });
            if moved.ok && self.settle(moved).ok {
                return true;
            }
        }
        // Out of reach of the cocoon this turn: the action is not thrown away.
        if away > 5.0 {
            return false;
        }
        self.cut[cocoon] += 1;
        turn.cutting = Some(cocoon);
        true
    }

    /// Rage, then Second Wind at half Hit Points or less.
    fn steel_myself(&mut self, turn: &mut Turn, look: &Look) -> bool {
        self.use_feature(turn, look, "/rage")
            || (look.me.hp * 2 <= look.me.hp_max && self.use_feature(turn, look, "/second_wind"))
    }

    fn use_feature(&mut self, turn: &mut Turn, look: &Look, id: &str) -> bool {
        look.options
            .iter()
            .find(|o| o.option_id.0.ends_with(id) && !turn.tried(&o.option_id))
            .is_some_and(|option| self.attempt(turn, look, option, Vec::new()))
    }

    /// Bless three allies before the first blow, once.
    fn bless(&mut self, turn: &mut Turn, look: &Look) -> bool {
        if look.me.concentration.is_some() {
            return false;
        }
        let Some(bless) = look.options.iter().find(|o| {
            o.spell.as_ref().is_some_and(|sp| sp.id == "bless") && !turn.tried(&o.option_id)
        }) else {
            return false;
        };
        let mut allies: Vec<Handle> = bless
            .targets
            .iter()
            .filter(|t| t.side == Side::Party && t.in_range && t.handle != look.me.handle)
            .map(|t| t.handle.clone())
            .collect();
        allies.push(look.me.handle.clone());
        allies.truncate(bless.max_targets.max(1) as usize);
        allies.len() >= 3 && self.attempt(turn, look, bless, allies)
    }

    /// An area spell where it catches two foes or more and no ally.
    fn cast_area(&mut self, turn: &mut Turn, look: &Look) -> bool {
        let side_of = |h: &Handle| {
            look.creatures
                .iter()
                .find(|c| &c.handle == h)
                .map(|c| c.side)
        };
        let area = look
            .options
            .iter()
            .filter(|o| o.targeting == Targeting::Area && !turn.tried(&o.option_id))
            .filter(|o| {
                o.spell
                    .as_ref()
                    .is_some_and(|sp| AREA_SPELLS.contains(&sp.id.as_str()))
            })
            .flat_map(|o| {
                o.area
                    .iter()
                    .flat_map(move |a| a.aims.iter().map(move |aim| (o, aim)))
            })
            .filter(|(_, aim)| {
                aim.catches
                    .iter()
                    .all(|h| side_of(h) == Some(Side::Hostile))
                    && aim.catches.len() >= 2
            })
            .max_by_key(|(_, aim)| aim.catches.len());
        let Some((option, aim)) = area else {
            return false;
        };
        turn.used.push(option.option_id.0.clone());
        self.submit(
            turn.actor,
            Some(&look.prompt),
            &option.option_id,
            Vec::new(),
            Some(aim.aim.clone()),
        )
    }

    /// The best attack on the foe `hp_of` ranks first.
    fn strike(
        &mut self,
        turn: &mut Turn,
        look: &Look,
        hp_of: impl Fn(&Handle) -> Option<u32>,
    ) -> bool {
        best_attack(&look.options, hp_of)
            .is_some_and(|(option, target)| self.attempt(turn, look, option, vec![target]))
    }

    /// Walk toward her as far as movement allows.
    fn walk_to_her(&mut self, turn: &mut Turn, look: &Look, godmother: &CreatureFull) -> bool {
        if look.budget.movement_ft < 5 || look.budget.action == 0 || turn.walks >= 2 {
            return false;
        }
        turn.walks += 1;
        self.walk_toward(turn.actor, &look.prompt, godmother)
    }

    /// Ends the actor's turn on the prompt the policy last saw; `legal_actions` is the engine's
    /// slowest answer, so it is asked again only if that prompt has gone stale.
    fn end_turn(&mut self, actor: &str, prompt_id: PromptId) -> Response {
        let ended = self.dm(Command::EndTurn {
            actor: Handle(actor.into()),
            prompt_id,
        });
        if ended.ok {
            return ended;
        }
        let (_, _, prompt_id) = self.options(actor);
        self.dm(Command::EndTurn {
            actor: Handle(actor.into()),
            prompt_id,
        })
    }

    /// Submits one option on the actor's turn and remembers it was tried, so a refused one isn't
    /// tried again this turn.
    fn attempt(
        &mut self,
        turn: &mut Turn,
        look: &Look,
        option: &ActionOption,
        targets: Vec<Handle>,
    ) -> bool {
        turn.used.push(option.option_id.0.clone());
        self.submit(
            turn.actor,
            Some(&look.prompt),
            &option.option_id,
            targets,
            None,
        )
    }

    /// Walks toward `foe`, next to it if the movement left reaches, else as far as it goes
    /// (`partial`, API-35). Whether the route is open is the engine's call.
    fn walk_toward(&mut self, actor: &str, prompt_id: &PromptId, foe: &CreatureFull) -> bool {
        let moved = self.dm(Command::Move {
            actor: Handle(actor.into()),
            to: MoveTarget::Creature {
                handle: foe.handle.clone(),
            },
            prompt_id: Some(prompt_id.clone()),
            partial: true,
        });
        let walked =
            matches!(moved.result, Some(CommandResult::Move { moved_ft, .. }) if moved_ft > 0.0);
        moved.ok && self.settle(moved).ok && walked
    }
}

/// One party member's turn so far.
struct Turn<'a> {
    actor: &'a str,
    /// The options already tried this turn.
    used: Vec<String>,
    walks: u32,
    /// This turn's action goes to a cocoon: nothing else that costs an action is taken.
    cutting: Option<usize>,
    anchors: Vec<AnchorView>,
}

impl Turn<'_> {
    fn tried(&self, id: &OptionId) -> bool {
        self.used.contains(&id.0)
    }

    fn cocoon_at(&self, i: usize) -> PointFt {
        self.anchors
            .iter()
            .find(|a| a.id == format!("cocoon_{}", i + 1))
            .map(|a| a.position_ft)
            .expect("the scene has an anchor for each cocoon")
    }
}

/// The scene as the actor finds it before a command.
struct Look {
    me: CreatureFull,
    creatures: Vec<CreatureFull>,
    options: Vec<ActionOption>,
    budget: TurnBudget,
    prompt: PromptId,
}

impl Look {
    fn foes(&self) -> impl Iterator<Item = &CreatureFull> {
        self.creatures
            .iter()
            .filter(|c| c.side == Side::Hostile && c.life_state == LifeState::Conscious)
    }
}

/// The attack to make: on the foe in reach that `hp_of` knows, the one with the fewest Hit Points,
/// a weapon before an unarmed strike, then before a spell. A healer keeps its spell slots for
/// healing.
fn best_attack(
    options: &[ActionOption],
    hp_of: impl Fn(&Handle) -> Option<u32>,
) -> Option<(&ActionOption, Handle)> {
    let hp_of = &hp_of;
    usable_attacks(options)
        .flat_map(move |o| {
            o.targets
                .iter()
                .filter(|t| t.side == Side::Hostile && t.in_range)
                .filter_map(move |t| hp_of(&t.handle).map(|hp| (o, t.handle.clone(), hp)))
        })
        .min_by_key(|(o, _, hp)| (*hp, u8::from(unarmed(o)), u8::from(o.spell.is_some())))
        .map(|(o, t, _)| (o, t))
}

/// Whether an option strikes unarmed: the plain Unarmed Strike, or a feature's attack made with
/// no weapon (Torva's Reckless Attack lists one per weapon, and one unarmed).
fn unarmed(option: &ActionOption) -> bool {
    option.action.ends_with(".unarmed_attack") || option.name.ends_with("(Unarmed)")
}

/// The options that harm a foe and that the actor would spend on it: a healer's spell slots go to
/// healing.
fn usable_attacks(options: &[ActionOption]) -> impl Iterator<Item = &ActionOption> {
    let healer = options.iter().any(|o| {
        o.spell
            .as_ref()
            .is_some_and(|sp| HEALING_SPELLS.contains(&sp.id.as_str()))
    });
    options
        .iter()
        .filter(move |o| harms(o) && !(healer && o.cost.spell_slot.is_some()))
}

/// The option that heals `target` from here: a healing spell first, else a potion.
fn heal_option(options: &[ActionOption], target: &Handle) -> Option<OptionId> {
    let reaches = |o: &ActionOption| o.targets.iter().any(|t| &t.handle == target && t.in_range);
    options
        .iter()
        .find(|o| {
            o.spell
                .as_ref()
                .is_some_and(|s| HEALING_SPELLS.contains(&s.id.as_str()))
                && reaches(o)
        })
        .or_else(|| {
            options
                .iter()
                .find(|o| o.item.as_ref().is_some_and(|i| i.id.contains("potion")) && reaches(o))
        })
        .map(|o| o.option_id.clone())
}

/// Whether an option damages the one creature it targets: a weapon attack or a damaging spell.
fn harms(option: &ActionOption) -> bool {
    if option.targeting != Targeting::Single
        || !option.variants.is_empty()
        || option.item.is_some()
        || option.action.ends_with("attack_web")
    {
        return false;
    }
    match &option.spell {
        Some(spell) => HARMFUL_SPELLS.contains(&spell.id.as_str()),
        None => !option.option_id.0.starts_with("help/"),
    }
}

fn distance(a: &PointFt, b: &PointFt) -> f32 {
    ((a.x_ft - b.x_ft).powi(2) + (a.y_ft - b.y_ft).powi(2) + (a.z_ft - b.z_ft).powi(2)).sqrt()
}

/// Every row of the first table: the Godmother coming or holding, both policies, with and without
/// the round-3 arrival, with and without surprise, three and four sleepers, one action a cocoon;
/// then "cut first" at two actions a cocoon.
pub fn setups() -> Vec<Setup> {
    let mut all = Vec::new();
    for holds in [false, true] {
        for policy in [Policy::AllOnHer, Policy::CutFirst] {
            for arrival in [false, true] {
                for surprise in [false, true] {
                    for sleepers in [3, 4] {
                        all.push(Setup {
                            policy,
                            surprise,
                            arrival,
                            holds,
                            sleepers,
                            cut_actions: 1,
                        });
                    }
                }
            }
        }
        // What a second swing at each web costs "cut first", on the fight's heaviest count.
        for arrival in [false, true] {
            all.push(Setup {
                policy: Policy::CutFirst,
                surprise: false,
                arrival,
                holds,
                sleepers: 4,
                cut_actions: 2,
            });
        }
    }
    all
}

/// "All on the Godmother" never cuts, so its fight is the same fight with three sleepers and with
/// four: it is played once, with four, and the row for three is read from it.
fn shared(setup: &Setup) -> bool {
    setup.policy == Policy::AllOnHer && setup.sleepers == 3
}

/// The rows of `setups()` that are played; the others are read from a played row's fights.
pub fn played() -> Vec<usize> {
    let setups = setups();
    (0..setups.len()).filter(|&i| !shared(&setups[i])).collect()
}

/// The Markdown table of `seeds` fights a row from seed `from`; `fights` gives the fights of a
/// played row of `setups()` by its index.
pub fn table(from: u32, seeds: u32, fights: impl Fn(usize) -> Vec<FightResult>) -> String {
    let mut out = format!(
        "Seeds {from} to {}, {seeds} fights a row. The count starts at the end of round {FROM_ROUND}.\n\n",
        from + seeds - 1
    );
    out.push_str("| The Godmother | Policy | Cut costs | Arrival | Surprise | Sleepers | Every sleeper saved | Fight lost | She falls before the count | Round she falls (median) | Sleepers saved (mean) | Party down at the end (mean) | Turns spent in a web (mean) |\n");
    out.push_str("|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    let setups = setups();
    for (i, setup) in setups.iter().enumerate() {
        let results = if shared(setup) {
            let four = Setup {
                sleepers: 4,
                ..*setup
            };
            let j = setups
                .iter()
                .position(|s| *s == four)
                .expect("the row with four sleepers is played");
            fights(j).iter().map(|r| with_sleepers(r, 3, 4)).collect()
        } else {
            fights(i)
        };
        out.push_str(&row(*setup, &results));
    }
    out
}

/// The same fight of a policy that never cuts, counted with `sleepers` in the web where it was
/// played with `played`: the count takes one a round, so it takes the smaller of the two numbers.
fn with_sleepers(result: &FightResult, sleepers: u32, played: u32) -> FightResult {
    debug_assert!(sleepers <= played);
    let lost_to_count = result.lost_to_count.min(sleepers);
    FightResult {
        lost_to_count,
        saved: if result.won {
            sleepers - lost_to_count
        } else {
            0
        },
        ..result.clone()
    }
}

/// One row of the table.
pub fn row(setup: Setup, results: &[FightResult]) -> String {
    let n = results.len().max(1);
    let share = |k: usize| format!("{k} ({:.0}%)", 100.0 * k as f32 / n as f32);
    let mean = |f: &dyn Fn(&FightResult) -> u32| {
        results.iter().map(|r| f(r) as f32).sum::<f32>() / n as f32
    };
    let mut fell: Vec<u32> = results.iter().filter_map(|r| r.fell_in_round).collect();
    fell.sort_unstable();
    let median = fell
        .get(fell.len() / 2)
        .map_or("never".to_string(), |r| r.to_string());
    let yes_no = |b: bool| if b { "yes" } else { "no" };
    format!(
        "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {:.1} | {:.1} | {:.1} |\n",
        if setup.holds {
            "holds the far wall"
        } else {
            "comes (engine's policy)"
        },
        match setup.policy {
            Policy::AllOnHer => "all on the Godmother",
            Policy::CutFirst => "cut first",
        },
        match setup.policy {
            Policy::AllOnHer => "-".to_string(),
            Policy::CutFirst => format!("{} a cocoon", setup.cut_actions),
        },
        yes_no(setup.arrival),
        yes_no(setup.surprise),
        setup.sleepers,
        share(
            results
                .iter()
                .filter(|r| r.won && r.saved == setup.sleepers)
                .count()
        ),
        share(results.iter().filter(|r| !r.won).count()),
        share(
            results
                .iter()
                .filter(|r| r.fell_in_round.is_some_and(|f| f <= FROM_ROUND))
                .count()
        ),
        median,
        mean(&|r| r.saved),
        mean(&|r| r.party_down),
        mean(&|r| r.web_turns),
    )
}
