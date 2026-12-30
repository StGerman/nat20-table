//! What the DM's tools remind the Narrator of before a step that would lose something (design
//! `what-never-worked-design.md` §9): the deeds declared before a fight the foes don't expect
//! (rules P1 to P5), a turn ended on a deed the engine refused (F7) and a captive nobody has
//! asked about (C5). Each refuses once, with its reason, and the same call goes through after it.

use nat20_api_contract::{CommandResult, Event, RollKind, RollOutcome, RollView};
use nat20_api_server::adapter::names::said_aloud;

use super::*;

/// The code a second quick deed before a fight is refused with, for the seat's own words on it.
pub const ONE_QUICK_DEED: &str = "one_quick_deed";

/// The option ids of a spell start with this.
const CAST: &str = "cast/";

/// A fight the Narrator called while its foes are about to be surprised, held for the party's
/// last quick deeds. It starts at the next call that nothing holds back.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct BeforeFight {
    /// The start as it was called.
    pub start: Start,
    /// The log's length when the window opened: whoever acted or walked since has had their one
    /// quick deed.
    since: u64,
    /// What the AI players had declared by then, each in its own words: a talk round that opens
    /// while the fight is held forgets it.
    declared: Vec<(Handle, String)>,
    /// The Narrator was asked for the noise check once.
    noise_asked: bool,
    /// The start was called in the running wake.
    pub called: bool,
}

/// A call that starts a fight.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) enum Start {
    /// `start_combat`, one of the scene's encounters.
    Encounter(String),
    /// `start_fight`, among these with these terms.
    Fight(Vec<String>, FightTerms),
}

impl Start {
    /// The call as the Narrator makes it.
    fn call(&self) -> String {
        match self {
            Start::Encounter(id) => format!("start_combat {id}"),
            Start::Fight(..) => "start_fight".into(),
        }
    }
}

/// Whether a start may go to the engine now.
enum Ready {
    /// It may.
    Go {
        /// The foes heard a spell said aloud, so nobody is surprised (rule P5).
        alerted: bool,
        /// The heroes whose deed came of something.
        done: Vec<Handle>,
    },
    /// Not yet, and why.
    Not(ToolOutcome),
}

/// What the heroes did before a fight.
#[derive(Default)]
pub(super) struct Quick {
    /// Who acted or walked since the window opened.
    done: Vec<Handle>,
    /// The spells cast in this scene since its last fight, each with its caster and its option: one
    /// said while the party lay in wait is as loud as one said at the signal (rule P5).
    pub(super) cast: Vec<(Handle, String)>,
    /// Whether the spells went unheard, when that was checked. One failed Stealth check by a
    /// caster settles it, even one rolled just before the spell: it is not rolled again.
    pub(super) noise: Option<bool>,
}

impl DmTools {
    /// Starts the fight `start` calls with `cmd`, once nothing holds it back. `sides` are the
    /// participants of a `start_fight`, whose two sides are checked first.
    pub(super) async fn starts(
        &self,
        start: Start,
        cmd: Value,
        sides: Option<&[String]>,
    ) -> Outcome {
        let on = |_: &Response| "the fight is on; initiative rolled".to_owned();
        let done: Mutex<Vec<Handle>> = Mutex::default();
        let mut alarmed = cmd.clone();
        let guard: SendGuard<'_> = Box::pin(async {
            if let Some(sides) = sides
                && let Some(refused) = self.no_sides(sides).await?
            {
                return Ok(Some(refused));
            }
            match self.ready_to_start(start).await? {
                Ready::Not(why) => Ok(Some(why)),
                Ready::Go { alerted, done: who } => {
                    *done.lock().unwrap_or_else(PoisonError::into_inner) = who;
                    if !alerted {
                        return Ok(None);
                    }
                    if let Some(fields) = alarmed.as_object_mut()
                        && fields.remove("surprised").is_none()
                    {
                        fields.insert("alerted".into(), json!(true));
                    }
                    let begun = send_now(&self.game, "dm", alarmed, on, None).await?;
                    Ok(Some(begun))
                }
            }
        });
        let begun = send(&self.game, "dm", cmd, on, Some(guard), None).await?;
        if begun.ok {
            let done = done.into_inner().unwrap_or_else(PoisonError::into_inner);
            let held = self.with(|d| d.before_fight.take());
            let before = held.map_or_else(Vec::new, |b| b.declared);
            self.game.with(|s| s.keep_undone(before, &done));
        }
        Ok(begun)
    }

    /// Whether the scene or the terms say the foes of the fight `start` calls are about to be
    /// surprised.
    async fn surprises(&self, start: &Start) -> Result<bool, String> {
        Ok(match start {
            Start::Fight(_, terms) => terms.surprised.as_deref() == Some("foes"),
            Start::Encounter(id) => {
                let state = self.dm_state_value().await?.unwrap_or_default();
                items(&state["encounters"])
                    .any(|e| e["id"] == id.as_str() && e["surprises"] == "hostile")
            }
        })
    }

    /// Whether the fight `start` calls may begin now. With no surprise there is no window: a
    /// declared deed is its hero's first turn (rule P1).
    async fn ready_to_start(&self, start: Start) -> Result<Ready, String> {
        let surprise = self.surprises(&start).await?;
        let declared = self.game.with(|s| s.declared());
        let (first, since) = self.with(|d| {
            let first = d.before_fight.is_none();
            let since = d.before_fight.as_ref().map_or(d.woke_at, |b| b.since);
            if surprise {
                let held = d.before_fight.take();
                let noise_asked = held.as_ref().is_some_and(|b| b.noise_asked);
                let declared = held.map_or(declared, |b| b.declared);
                d.before_fight = Some(BeforeFight {
                    start: start.clone(),
                    since,
                    declared,
                    noise_asked,
                    called: true,
                });
            }
            (first, since)
        });
        let quick = self.quick(since).await?;
        if !surprise {
            return Ok(Ready::Go {
                alerted: false,
                done: quick.done,
            });
        }
        let granted = self.granted();
        if !granted.is_empty() {
            return Ok(Ready::Not(not_now(&format!(
                "{} may still take the action you granted, and that happens once this answer is over. End it here; the table wakes you again before the fight, and then you call {}",
                named(&granted),
                start.call()
            ))));
        }
        let left: Vec<Handle> = self
            .game
            .with(|s| s.talk_so_far().declared)
            .into_iter()
            .filter(|h| first && !quick.done.contains(h))
            .collect();
        if !left.is_empty() {
            return Ok(Ready::Not(self.before_it_starts(&left, &start)));
        }
        if let Some(caster) = Self::heard(&quick) {
            let asked = self.with(|d| {
                d.before_fight
                    .as_mut()
                    .is_some_and(|b| std::mem::replace(&mut b.noise_asked, true))
            });
            if !asked {
                return Ok(Ready::Not(not_now(&format!(
                    "{0} said a spell aloud within earshot of foes who expect nothing: request_check first, {0} with stealth and a DC from the ladder by how near they are, then call {1} again. On a failure nobody is surprised any more, and you say both what had earned the surprise and what lost it",
                    caster.0,
                    start.call()
                ))));
            }
        }
        Ok(Ready::Go {
            alerted: quick.noise == Some(false),
            done: quick.done,
        })
    }

    /// The refusal that names who declared something nothing came of.
    fn before_it_starts(&self, left: &[Handle], start: &Start) -> ToolOutcome {
        let human = self.game.with(|s| s.human.clone());
        let human = human.map_or_else(String::new, |h| {
            format!(
                " If {0}'s words held such a deed too, submit or move does it.",
                h.0
            )
        });
        not_now(&format!(
            "the foes expect nothing yet, and {} declared something nothing has come of. Before the first blow each hero has time for one quick thing: a walk no longer than their Speed (move), or one option of their own aimed at no enemy (grant_action, and they take it).{human} A strike waits for Initiative. Do what was declared, then call {} again; what is left undone is that hero's to do on their first turn",
            named(left),
            start.call()
        ))
    }

    /// The AI players who have a granted action still to take, in seat order.
    fn granted(&self) -> Vec<Handle> {
        self.game.with(|s| {
            let granted = |h: &&Handle| s.grants.contains(*h);
            s.players.iter().filter(granted).cloned().collect()
        })
    }

    /// What the heroes did by the engine's log: their deeds since `since`, and their spells and
    /// the noise check since the scene began or its last fight ended.
    pub(super) async fn quick(&self, since: u64) -> Result<Quick, String> {
        let heroes: Vec<Handle> = self
            .game
            .with(|s| s.human.iter().chain(&s.players).cloned().collect());
        let mut quick = Quick::default();
        let mut given_away: Vec<Handle> = Vec::new();
        for event in self.log_since(0).await? {
            let lately = event.seq > since;
            match event.kind {
                EventKind::SceneLoaded { .. } | EventKind::CombatOver { .. } => {
                    quick.cast.clear();
                    quick.noise = None;
                    given_away.clear();
                }
                EventKind::Action {
                    actor, option_id, ..
                } if heroes.contains(&actor) => {
                    if option_id.0.starts_with(CAST) {
                        quick.cast.push((actor.clone(), option_id.0));
                    }
                    if lately {
                        quick.done.push(actor);
                    }
                }
                EventKind::Moved {
                    actor,
                    forced: None,
                    pulled: None,
                    ..
                } if lately && heroes.contains(&actor) => quick.done.push(actor),
                EventKind::Roll {
                    roll:
                        RollView::Full {
                            roller,
                            kind: RollKind::SkillCheck,
                            label,
                            outcome,
                            ..
                        },
                } if label.contains("Stealth") => {
                    if outcome != RollOutcome::Success {
                        given_away.push(roller);
                    } else if quick.cast.iter().any(|(c, _)| *c == roller) {
                        quick.noise = Some(true);
                    }
                }
                _ => {}
            }
        }
        if quick.cast.iter().any(|(c, _)| given_away.contains(c)) {
            quick.noise = Some(false);
        }
        Ok(quick)
    }

    /// The engine's log from `since` on, as the DM reads it.
    pub(super) async fn log_since(&self, since: u64) -> Result<Vec<Event>, String> {
        let ask = Command::Events { since };
        let answer = self.game.engine.request("dm", ask).await?;
        Ok(match answer.result {
            Some(CommandResult::Events { events, .. }) => events,
            _ => Vec::new(),
        })
    }

    /// Whose spell was said aloud with no check for the noise yet, if anyone's was.
    fn heard(quick: &Quick) -> Option<Handle> {
        let aloud = |(_, option): &&(Handle, String)| said_aloud(option);
        let unchecked = quick.noise.is_none();
        let (caster, _) = quick.cast.iter().find(aloud).filter(|_| unchecked)?;
        Some(caster.clone())
    }

    /// The refusal of a second quick deed before the fight (rule P4), or of a walk too long for
    /// one (P1); none when `actor` may do it.
    pub(crate) async fn one_quick_deed(
        &self,
        actor: &str,
        to: Option<&Value>,
    ) -> Result<Option<ToolOutcome>, String> {
        let hero = Handle(actor.into());
        let theirs = self.game.with(|s| {
            !s.in_combat() && (s.human.as_ref() == Some(&hero) || s.players.contains(&hero))
        });
        let since = self.with(|d| d.before_fight.as_ref().map(|b| b.since));
        let Some(since) = since.filter(|_| theirs) else {
            return Ok(None);
        };
        if self.granted().contains(&hero) || self.quick(since).await?.done.contains(&hero) {
            let late = format!(
                "{actor} has had the one quick thing there was time for before the fight: this one waits for their turn. Say so if they asked for it"
            );
            return Ok(Some(only_one(&late)));
        }
        let Some(to) = to else {
            return Ok(None);
        };
        let state = self.dm_state_value().await?.unwrap_or_default();
        Ok(too_far(&state, actor, to).map(|ft| {
            only_one(&format!(
                "that is {ft} feet, more than {actor} walks before the fight begins: somewhere nearer, or it waits for their turn"
            ))
        }))
    }

    /// What the held fight waits for, for the Narrator's next wake; nothing when no fight is held.
    pub(crate) async fn fight_waits(&self) -> Result<Vec<BriefingLine>, String> {
        if self.game.with(|s| s.in_combat() || s.ended.is_some()) {
            self.with(|d| d.before_fight = None);
        }
        let Some(held) = self.with(|d| d.before_fight.clone()) else {
            return Ok(Vec::new());
        };
        let call = held.start.call();
        let heard = Self::heard(&self.quick(held.since).await?);
        let mut lines = vec![BriefingLine::FightWaits { call }];
        lines.extend(heard.map(|caster| BriefingLine::SpellHeard { caster: caster.0 }));
        Ok(lines)
    }

    /// Whether a fight is held.
    pub(crate) fn holds_a_fight(&self) -> bool {
        self.with(|d| d.before_fight.is_some())
    }

    /// The Narrator's wake is over with a fight held. While an action it granted or a question it
    /// asked is open, the fight waits. Otherwise it starts as it was called when the wake broke
    /// (`broke`), and is let go when the wake went by without calling it again.
    pub(crate) async fn after_the_wake(&self, broke: bool) -> Result<(), String> {
        let waits = !self.granted().is_empty() || self.game.with(|s| s.question.is_some());
        let Some(held) = self.with(|d| d.before_fight.clone()).filter(|_| !waits) else {
            return Ok(());
        };
        if !broke {
            if !held.called {
                self.with(|d| d.before_fight = None);
                self.log(&format!(
                    "the Narrator went on without the fight it had called: {}",
                    held.start.call()
                ));
            }
            return Ok(());
        }
        self.log(&format!(
            "the Narrator did not answer, so the fight starts as it was called: {}",
            held.start.call()
        ));
        self.game.with(|s| s.reset_retries("dm"));
        // It heard what the fight waited for, or never will: nothing holds it back now.
        self.with(|d| {
            if let Some(b) = &mut d.before_fight {
                b.noise_asked = true;
            }
        });
        match held.start {
            Start::Encounter(id) => self.start_combat(&id).await?,
            Start::Fight(who, terms) => self.start_fight(&who, &terms).await?,
        };
        Ok(())
    }

    /// The human's turn would end on a deed the engine refused in this wake: said once a turn
    /// (rule F7).
    pub(super) fn lost_deed(&self, prompt: &Value) -> Option<ToolOutcome> {
        let refused = self.with(|d| {
            let refused = d.refused_deed.take()?;
            (d.told_lost.as_ref() != Some(prompt)).then_some(refused)
        })?;
        self.with(|d| d.told_lost = Some(prompt.clone()));
        let human = self.human_name();
        Some(not_now(&format!(
            "{human} asked for a deed the engine refused ({refused}), and nothing was spent on it. Say in the story what is missing and ask {human} what they do instead (ask_human): the turn is still theirs. Call end_turn again only if they have said they are done"
        )))
    }

    /// The scene's captives whom nobody has decided about: living, on their word alone, neither
    /// taken along nor let go (rule C5). Said once a scene.
    pub(super) async fn unasked_captives(
        &self,
        party: &[String],
        released: &[String],
    ) -> Result<Option<ToolOutcome>, String> {
        let Some(scene) = self.current() else {
            return Ok(None);
        };
        if self.with(|d| d.captives_asked.contains(&scene)) {
            return Ok(None);
        }
        let state = self.dm_state_value().await?.unwrap_or_default();
        let bound = |h: &str| {
            creatures(&state).any(|c| {
                c["handle"] == h && items(&c["in_plain_sight"]).any(|s| s["kind"] == "bound")
            })
        };
        let left: Vec<Handle> = strs(&state["captives"])
            .into_iter()
            .filter(|h| !bound(h))
            .filter(|h| !party.iter().chain(released).any(|p| p == h))
            .map(|h| Handle(h.into()))
            .collect();
        if left.is_empty() {
            return Ok(None);
        }
        self.with(|d| d.captives_asked.insert(scene));
        let whom = self.human().map_or_else(
            || "Settle it by what the party said".to_owned(),
            |h| {
                format!(
                    "Ask whoever gave a promise, or else {} (ask_human), and name the promise",
                    h.0
                )
            },
        );
        Ok(Some(not_now(&format!(
            "{} gave up and nobody has said what becomes of them. {whom}: take them along, only where this exit carries captives (then name them in party); tie them up and leave them; or let them go (then name them in released). If that was settled already, call load_scene again as it was settled: whoever is in neither list stays here with free hands",
            named(&left)
        ))))
    }
}

/// A quick deed there is no time for before the fight.
fn only_one(why: &str) -> ToolOutcome {
    ToolOutcome {
        data: Some(json!({"code": ONE_QUICK_DEED, "message": why})),
        ..not_now(why)
    }
}

/// How far `to` is from `actor` in feet when that is more than one walk; none when it is within
/// the actor's Speed, or the state doesn't say.
fn too_far(state: &Value, actor: &str, to: &Value) -> Option<i64> {
    let me = creatures(state).find(|c| c["handle"] == actor)?;
    // A walk to somebody or to a mark ends five feet short of it.
    let (spot, short) = match str_of(&to["kind"]) {
        "anchor" => (
            items(&state["anchors"]).find(|a| a["id"] == to["anchor"])?,
            0.0,
        ),
        "creature" => (creatures(state).find(|c| c["handle"] == to["handle"])?, 5.0),
        "mark" => (
            items(&state["marks"]).find(|m| m["handle"] == to["mark"])?,
            5.0,
        ),
        "point" => (to, 0.0),
        _ => return None,
    };
    let spot = [&spot["position_ft"], &spot["point"]]
        .into_iter()
        .find(|p| p.is_object())?;
    let across = |axis: &str| Some(me["position_ft"][axis].as_f64()? - spot[axis].as_f64()?);
    let feet = across("x_ft")?.hypot(across("y_ft")?);
    // A hair more is still the same walk.
    (feet > me["speed_ft"].as_f64()? + short + 0.5).then_some(feet.round() as i64)
}

/// "kit has" or "kit and ilsa have", as the refusals above go on.
fn named(who: &[Handle]) -> String {
    let names: Vec<&str> = who.iter().map(|h| h.0.as_str()).collect();
    names.join(" and ")
}
