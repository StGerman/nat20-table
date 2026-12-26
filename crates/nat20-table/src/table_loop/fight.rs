//! The fight half of the loop (TS `loop.ts`): the AI players' turns and reactions, the DM's
//! narration part by part, a fight's end, and the AI players' lines between turns (party talk R1).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Instant;

use nat20_api_contract::{Awaiting, CommandResult, Event, EventKind, Handle, State};
use nat20_seat_contract::Language;
use serde_json::json;
use tokio::sync::{Notify, watch};

use super::{
    Bark, FightReaction, LoopState, PlayerTurn, TableLoop, Woke, ms_since, quiet, stop_of,
    stops_the_run,
};
use crate::agents::{PlayerWake, WakeError};
use crate::fight_words::used_words_line;
use crate::guide::reaction_label;
use crate::reactions::{declines, doer_after, may_react, trigger_in};
use crate::seat_data::event_names;
use crate::seat_lines::event_line;
use crate::state::About;
use crate::state::StopKind;
use crate::tools::{PlayerTools, ReactionFloor};
use crate::transcript::{DmWake, RecordKind};
use crate::view::reacting_to;

/// Cuts one bark short, with the reason the transcript gives; held weakly by the reaction floor.
type WeakCut = Weak<dyn Fn(&'static str) + Send + Sync>;

/// Still rounds before the DM is asked whether the fight is at a truce (AGT-193): two round starts
/// with no blow between them, a whole round.
const TRUCE_ROUNDS: u32 = 2;
/// What the DM is asked then.
const TRUCE_ASK: [&str; 2] = [
    "Nobody has struck a blow for a whole round. If both sides have stopped fighting (a truce, a parley that held, foes sparing the fallen), call end_combat with truce and nothing else: you tell how the fight ends when the table asks next.",
    "If anyone still means to fight, narrate the standoff in one sentence instead.",
];
/// The ask of a `bark` wake, after what just happened in the player's own view (R1 spec §5).
const BARK_ASK: &str = "Something just happened in the fight, and it isn't your turn. If you react aloud, say one short line with say; otherwise answer PASS. Call no other tool.";

/// The fight running in `events`, or else the one they ended: where it starts among them, its
/// events and its number in the run, `fights_over` being the fights over by now. `None` when no
/// round of a fight is in them.
fn fight_in(events: &[Event], fights_over: i64) -> Option<(usize, &[Event], i64)> {
    let overs: Vec<usize> = events
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e.kind, EventKind::CombatOver { .. }))
        .map(|(i, _)| i)
        .collect();
    let in_round = |fight: &[Event]| fight.iter().any(|e| e.round.is_some());
    let start = overs.last().map_or(0, |i| i + 1);
    if in_round(&events[start..]) {
        return Some((start, &events[start..], fights_over));
    }
    let (over, before) = overs.split_last()?;
    let start = before.last().map_or(0, |i| i + 1);
    in_round(&events[start..*over]).then_some((start, &events[start..*over], fights_over - 1))
}

impl LoopState {
    /// Keeps the rounds each fight went through, for the report.
    fn count_round(&mut self, event: &Event) {
        if matches!(event.kind, EventKind::CombatOver { .. }) {
            self.fights_over += 1;
        } else if let Some(round) = event.round {
            let key = format!(
                "{}:{}:{round}",
                self.fights_over,
                event.scene.as_deref().unwrap_or("")
            );
            if !self.fight_rounds.contains(&key) {
                self.fight_rounds.push(key);
            }
        }
    }
}

impl TableLoop {
    /// Whether the engine waits on `handle`'s action.
    pub(super) fn is_turn_of(&self, handle: &Handle) -> bool {
        matches!(self.awaiting(), Awaiting::Action { actor, .. } if &actor == handle)
    }

    /// Whether the turn `handle` had when the log stood at `since` is still running.
    pub(super) async fn same_turn(&self, handle: &Handle, since: u64) -> Result<bool, WakeError> {
        if !self.is_turn_of(handle) {
            return Ok(false);
        }
        Ok(!self.turn_over(handle, since).await?)
    }

    /// Whether a turn of `handle`'s has ended since the log stood at `since`.
    pub(super) async fn turn_over(&self, handle: &Handle, since: u64) -> Result<bool, WakeError> {
        if self.log_head() == since {
            return Ok(false);
        }
        let events = self.events_since(since).await?;
        Ok(events
            .iter()
            .any(|e| matches!(&e.kind, EventKind::TurnEnd { actor, .. } if actor == handle)))
    }

    /// An AI player's combat turn: one wake, one nudge, then the fallback (spec §6).
    pub(super) async fn player_turn(self: &Arc<Self>, handle: &Handle) -> Result<(), WakeError> {
        let agent = self.agent(handle).expect("a seat");
        let tools = self.tools[handle].clone();
        self.table(|s| s.reset_retries(&handle.0));
        let options = tools.legal_actions(agent.described()).await?;
        let briefing = self
            .player_briefing(
                handle,
                &[
                    "It is your turn in the fight. Your options:",
                    &options.text,
                    "Act with your tools: usually one submit_decision with end_turn: true.",
                ],
            )
            .await?;
        let since = self.log_head();
        let started = Instant::now();
        let mut wakes = 1;
        let woke = self
            .wake_player(agent.clone(), PlayerWake::CombatTurn, &briefing, None)
            .await?;
        let retries_left = self.table(|s| s.retries(&handle.0) < s.max_retries);
        if woke != Woke::Failed && retries_left && self.same_turn(handle, since).await? {
            let nudged = format!("{} didn't end its turn; nudged", handle.0);
            self.table(|s| s.retry(&handle.0, &nudged));
            wakes += 1;
            self.wake_player(agent, PlayerWake::CombatTurn, super::NUDGE, None)
                .await?;
        }
        let wall_ms = ms_since(started);
        self.st(|st| {
            st.player_turns.push(PlayerTurn {
                handle: handle.clone(),
                wall_ms,
                wakes,
            })
        });
        if self.same_turn(handle, since).await? {
            self.fall_back(handle, true).await?;
        }
        self.narrate_new(Some(handle)).await
    }

    /// An AI player's reaction: one wake, then the fallback declines it (spec §6).
    pub(super) async fn player_reaction(
        self: &Arc<Self>,
        handle: &Handle,
    ) -> Result<(), WakeError> {
        let Awaiting::Reaction {
            prompt_id,
            trigger,
            options,
            ..
        } = self.awaiting()
        else {
            return Ok(());
        };
        if self.decline_reaction_to_ally(handle, true).await? {
            return Ok(());
        }
        self.table(|s| s.reset_retries(&handle.0));
        let mut lines = vec![if reacting_to(&trigger.summary).as_ref() == Some(handle) {
            "You may add to what you just did:".to_owned()
        } else {
            format!("You may react now: {}", trigger.summary)
        }];
        lines.extend(options.iter().map(|o| {
            format!(
                "- {}: {}",
                o.choice,
                reaction_label(o, &o.name, Language::En)
            )
        }));
        lines.push("Call react with the choice number, or react with null to let it pass.".into());
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let briefing = self.player_briefing(handle, &lines).await?;
        let agent = self.agent(handle).expect("a seat");
        self.wake_player(agent, PlayerWake::Reaction, &briefing, None)
            .await?;
        let still =
            matches!(self.awaiting(), Awaiting::Reaction { prompt_id: p, .. } if p == prompt_id);
        if still {
            self.fall_back(handle, false).await?;
        }
        Ok(())
    }

    /// Declines `handle`'s pending reaction when nobody need be asked (`declines`); true if it
    /// did. `ai` is whether an AI player holds the seat.
    pub(super) async fn decline_reaction_to_ally(
        &self,
        handle: &Handle,
        ai: bool,
    ) -> Result<bool, WakeError> {
        let Awaiting::Reaction {
            actor,
            prompt_id,
            trigger,
            options,
        } = self.awaiting()
        else {
            return Ok(false);
        };
        if &actor != handle {
            return Ok(false);
        }
        let Some(about) = reacting_to(&trigger.summary) else {
            return Ok(false);
        };
        let party = self.table(|s| s.party());
        if !declines(handle, &about, &party, &options, ai) {
            return Ok(false);
        }
        let request =
            json!({"cmd": "react", "actor": handle, "prompt_id": prompt_id, "choice": null});
        let what = format!("declining {}'s reaction to {}", handle.0, about.0);
        self.insist(&handle.0, request, &what).await?;
        Ok(true)
    }

    /// The fallback never invents an action: it ends the turn or declines the reaction (spec §6).
    async fn fall_back(&self, handle: &Handle, end_turn: bool) -> Result<(), WakeError> {
        let a = self.awaiting();
        let cause = self.cause_of(&handle.0);
        let text = if end_turn {
            format!("{}'s turn ends", handle.0)
        } else {
            format!("{} lets the reaction pass", handle.0)
        };
        self.fell_back(cause, &text, &handle.0);
        let request = match a {
            Awaiting::Action { actor, prompt_id } if end_turn && &actor == handle => {
                json!({"cmd": "end_turn", "actor": handle, "prompt_id": prompt_id})
            }
            Awaiting::Reaction {
                actor, prompt_id, ..
            } if !end_turn && &actor == handle => {
                json!({"cmd": "react", "actor": handle, "prompt_id": prompt_id, "choice": null})
            }
            _ => return Ok(()),
        };
        let what = format!("the fallback for {}", handle.0);
        self.insist(&handle.0, request, &what).await
    }

    /// Sends `request` as `viewer`; a refusal of `what` fails the wake.
    pub(super) async fn insist(
        &self,
        viewer: &str,
        request: serde_json::Value,
        what: &str,
    ) -> Result<(), WakeError> {
        let r = self.observed(viewer, request).await?;
        if !r.ok {
            let why = r.error.map(|e| e.message).unwrap_or_default();
            return Err(WakeError::Failed(format!("{what} was refused: {why}")));
        }
        Ok(())
    }

    /// The fight is over: the DM wraps it up, and the loop is back in explore mode.
    pub(super) async fn combat_over(self: &Arc<Self>, event: &Event) -> Result<(), WakeError> {
        // Its last blow or a surrender gets its reactions too (party talk R1).
        self.start_reactions().await?;
        let lines = [
            format!("The fight is over: {}", event.text),
            // A road card's fight on the way to a place whose opening waits (AGT-100): the
            // opening tells the arrival.
            if self.st(|st| st.open_later.is_some()) {
                "Narrate how it ends.".to_string()
            } else {
                "Narrate how it ends, then go on with the scene.".to_string()
            },
        ];
        self.wake_dm(DmWake::CombatOver, None, &lines).await?;
        self.table(|s| s.fight_open = false);
        self.game.flush().await?;
        Ok(())
    }

    /// Creature names a fight has shown (AGT-166), kept for the whole fight, then every name the
    /// seat knows.
    fn fight_names(&self, part: &[Event]) -> Vec<String> {
        let found: Vec<String> = self.table(|s| {
            part.iter()
                .flat_map(|e| event_names(e, &s.names).into_values())
                .collect()
        });
        let mut seen = self.st(|st| {
            for name in found {
                if !st.fight_names_seen.contains(&name) {
                    st.fight_names_seen.push(name);
                }
            }
            st.fight_names_seen.clone()
        });
        seen.extend(self.table(|s| s.names.all()));
        seen
    }

    /// The DM narrates what happened since it last narrated (spec §3.3 step 6): after a PC's turn,
    /// that turn first and then the turns that followed it, each part on its own. A fight's end is
    /// kept for the `combat_over` wake.
    pub(super) async fn narrate_new(
        self: &Arc<Self>,
        pc: Option<&Handle>,
    ) -> Result<(), WakeError> {
        self.start_reactions().await?;
        let new = self.new_events("dm", "brief").await?;
        let new = self.tellable(&new);
        let mut events = self.st(|st| std::mem::take(&mut st.dm_backlog));
        events.extend(new);
        if let Some(over) = events
            .iter()
            .position(|e| matches!(e.kind, EventKind::CombatOver { .. }))
        {
            let backlog = events.split_off(over);
            self.st(|st| st.dm_backlog = backlog);
        }
        // A turn stopped at a reaction window hasn't done what it set out to do yet (AGT-53): its
        // lines wait for the window to close.
        if matches!(self.awaiting(), Awaiting::Reaction { .. }) {
            let ended = events
                .iter()
                .rposition(|e| matches!(e.kind, EventKind::TurnEnd { .. }))
                .map_or(0, |i| i + 1);
            let mut held = events.split_off(ended);
            self.st(|st| {
                held.append(&mut st.dm_backlog);
                st.dm_backlog = held;
            });
        }
        // A turn that has only opened as somebody else's waits for what the body does (AGT-199).
        if let Some(opened) = super::driven::only_opened(&events) {
            let mut held = events.split_off(opened);
            self.st(|st| {
                held.append(&mut st.dm_backlog);
                st.dm_backlog = held;
            });
        }
        let cut = pc.and_then(|pc| {
            events
                .iter()
                .position(|e| matches!(&e.kind, EventKind::TurnEnd { actor, .. } if actor == pc))
        });
        let parts = match cut {
            Some(cut) => {
                let rest = events.split_off(cut + 1);
                vec![events, rest]
            }
            None => vec![events],
        };
        // A fight's first narrated turn starts its record of words and names (AGT-166).
        let opened = self.table(|s| {
            let opened = !s.fight_open;
            if opened {
                s.fight_open = true;
                s.fight_narrations.clear();
            }
            opened
        });
        if opened {
            self.st(|st| st.fight_names_seen.clear());
        }
        for part in parts {
            if part.iter().all(quiet) {
                continue;
            }
            // The next turn's opening lines show after the narration of what came before them.
            let limit = part
                .iter()
                .rev()
                .find(|e| {
                    !matches!(
                        e.kind,
                        EventKind::TurnStart { .. } | EventKind::Round { .. }
                    )
                })
                .map(|e| e.seq);
            self.table(|s| s.flush_limit = limit);
            let mut lines =
                vec!["Narrate these events for the table in one to three sentences.".to_string()];
            let names = self.fight_names(&part);
            let said = self.table(|s| s.fight_narrations.clone());
            lines.extend(used_words_line(&said, &names));
            lines.extend(super::driven::telling_lines(&part));
            let woke = self.wake_dm(DmWake::Narrate, Some(part), &lines).await;
            let flushed = match woke {
                Ok(_) => self.game.flush().await.map_err(WakeError::from),
                Err(e) => Err(e),
            };
            self.table(|s| s.flush_limit = None);
            flushed?;
        }
        self.game.flush().await?;
        self.ask_truce().await
    }

    /// Once a whole round has passed with no blow, and every third still round after, asks the
    /// DM whether both sides have stopped, so a fight nobody fights can end in a truce (AGT-193):
    /// a quiet round is never narrated, so nothing else would wake it.
    pub(super) async fn ask_truce(self: &Arc<Self>) -> Result<(), WakeError> {
        let due = self.st(|st| {
            let due = st.still_rounds >= TRUCE_ROUNDS
                && (st.truce_asked == 0 || st.still_rounds > st.truce_asked + TRUCE_ROUNDS);
            if due {
                st.truce_asked = st.still_rounds;
            }
            due
        });
        if !due || self.ended() || self.table(|s| s.surrender.is_some()) {
            return Ok(());
        }
        let Some(State::Dm { encounters, .. }) = self.dm_state().await? else {
            return Ok(());
        };
        if !encounters.iter().any(|e| e.running && e.truce_available) {
            return Ok(());
        }
        self.wake_dm(DmWake::Narrate, None, &TRUCE_ASK.map(String::from))
            .await?;
        self.game.flush().await?;
        Ok(())
    }

    // --- Reactions in a fight (party talk §5 R1, AGT-34) -------------------------------------

    /// The AI players who may call out in a fight: whoever went their own way sees none of it
    /// (AGT-195).
    pub(super) fn reacting(&self) -> Vec<Handle> {
        let reacting = self.agents.iter().filter(|a| a.reacts());
        let mut handles: Vec<Handle> = reacting.map(|a| a.handle().clone()).collect();
        self.table(|s| handles.retain(|h| !s.is_away(h)));
        handles
    }

    /// On the most salient event since the last look, every AI player who may react gets a
    /// `bark` wake at once, at most once a round. Nothing waits for them: the first line is
    /// heard the moment it is ready, and the other wakes are cancelled then.
    pub(super) async fn start_reactions(self: &Arc<Self>) -> Result<(), WakeError> {
        let events = self.new_events("dm", "reactions").await?;
        let doer = self.st(|st| {
            let doer = st.doer.clone();
            st.doer = doer_after(&events, doer.clone());
            for e in &events {
                st.count_round(e);
                st.lost_turns.count(e);
            }
            doer
        });
        let running = fight_in(&events, self.st(|st| st.fights_over));
        let Some((start, fight, fight_index)) = running.filter(|_| !self.ended()) else {
            return Ok(());
        };
        let reacting = self.reacting();
        if reacting.is_empty() {
            return Ok(());
        }
        let r = self.observed("dm", json!({"cmd": "get_state"})).await?;
        let Some(CommandResult::GetState {
            state: State::Dm { creatures, .. },
        }) = r.result
        else {
            return Ok(());
        };
        let party: Vec<Handle> = creatures
            .iter()
            .filter(|c| c.side == nat20_api_contract::Side::Party)
            .map(|c| c.handle.clone())
            .collect();
        let before = doer_after(&events[..start], doer);
        let Some(trigger) = trigger_in(fight, &party, &reacting, before) else {
            return Ok(());
        };
        let scene = self.book(|b| b.scenes.last().cloned()).unwrap_or_default();
        let key = format!("{fight_index}:{scene}:{}", trigger.round);
        if self.st(|st| st.reacted_in.as_deref() == Some(key.as_str())) {
            return Ok(());
        }
        let conscious = creatures
            .iter()
            .filter(|c| c.life_state == nat20_api_contract::LifeState::Conscious)
            .map(|c| c.handle.clone())
            .collect();
        let next = match self.awaiting() {
            Awaiting::Action { actor, .. } | Awaiting::Reaction { actor, .. } => Some(actor),
            _ => None,
        };
        let barking: Vec<Handle> = self.barks().keys().cloned().collect();
        let busy = self.st(|st| st.busy.clone());
        let who: Vec<Handle> = may_react(&trigger, &reacting, &conscious, next.as_ref())
            .into_iter()
            .filter(|h| !barking.contains(h) && !busy.contains(h))
            .collect();
        if who.is_empty() {
            return Ok(());
        }
        self.st(|st| st.reacted_in = Some(key));
        // Every brief first: once the first wake starts, a line can be heard at any await.
        let briefs = self.bark_briefs(&who, fight[0].seq).await?;
        let record = Arc::new(Mutex::new(FightReaction {
            trigger: trigger.kind,
            round: trigger.round,
            woke: who.clone(),
            spoke: None,
            line_ms: None,
            passed: Vec::new(),
            beaten: Vec::new(),
            cut: Vec::new(),
        }));
        self.st(|st| st.reactions.push(record.clone()));
        let kind = crate::tools::value(&trigger.kind)
            .as_str()
            .unwrap_or("")
            .replacen('_', " ", 1);
        let names: Vec<&str> = who.iter().map(|h| h.0.as_str()).collect();
        self.system(&format!("reactions to {kind}: {}", names.join(", ")));
        self.wake_barks(who, briefs, &record);
        Ok(())
    }

    /// What each of `who` is told before a `bark`: what they saw of the fight since event `from`.
    async fn bark_briefs(&self, who: &[Handle], from: u64) -> Result<Vec<String>, WakeError> {
        let mut briefs = Vec::new();
        for handle in who {
            let seen = self
                .new_events(&handle.0, &format!("bark:{}", handle.0))
                .await?;
            let seen: Vec<Event> = self
                .tellable(&seen)
                .into_iter()
                .filter(|e| e.seq >= from)
                .collect();
            let mut brief = Vec::new();
            if !seen.is_empty() {
                brief.push("What just happened:".to_string());
                brief.extend(seen.iter().map(event_line));
            }
            brief.push(BARK_ASK.into());
            briefs.push(brief.join("\n"));
        }
        Ok(briefs)
    }

    /// Wakes every reacting player at once. The first line heard takes the floor, and the others
    /// are cut; `record` keeps who spoke, passed or was cut.
    fn wake_barks(
        self: &Arc<Self>,
        who: Vec<Handle>,
        briefs: Vec<String>,
        record: &Arc<Mutex<FightReaction>>,
    ) {
        let started = Instant::now();
        // The floor holds the cuts weakly: each cut holds its bark's tools and the tools hold the
        // floor, so a strong map would keep the floor, the tools and the game alive for good.
        let cuts: Arc<Mutex<HashMap<Handle, WeakCut>>> = Arc::default();
        let (heard_record, heard_cuts) = (record.clone(), cuts.clone());
        let floor = Arc::new(ReactionFloor::new(move |speaker: &Handle| {
            {
                let mut r = heard_record.lock().unwrap_or_else(PoisonError::into_inner);
                r.spoke = Some(speaker.clone());
                r.line_ms = Some(ms_since(started));
            }
            let cuts = heard_cuts
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone();
            for (handle, cut) in cuts {
                if &handle != speaker
                    && let Some(cut) = cut.upgrade()
                {
                    cut("beaten");
                }
            }
        }));
        let mut dones = Vec::new();
        // Every cut is in the floor's list before any bark wakes: one that spoke at once would
        // otherwise beat only the players registered before it.
        let (go, gate) = watch::channel(false);
        for (handle, brief) in who.into_iter().zip(briefs) {
            let tools = Arc::new(PlayerTools::bark(
                &handle.0,
                self.game.clone(),
                floor.clone(),
            ));
            let (cut, done) = self.bark(&handle, brief, tools, gate.clone());
            cuts.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(handle.clone(), Arc::downgrade(&cut));
            let (record, floor) = (record.clone(), floor.clone());
            dones.push(tokio::spawn(async move {
                let why = done.await.unwrap_or(None);
                if floor.speaker().as_ref() == Some(&handle) {
                    return;
                }
                let mut r = record.lock().unwrap_or_else(PoisonError::into_inner);
                if why == Some("beaten") || floor.late().contains(&handle) {
                    r.beaten.push(handle);
                } else if why == Some("cut") {
                    r.cut.push(handle);
                } else {
                    r.passed.push(handle);
                }
            }));
        }
        let _ = go.send(true);
        tokio::spawn(async move {
            for done in dones {
                let _ = done.await;
            }
            floor.close();
        });
    }

    fn barks(&self) -> std::sync::MutexGuard<'_, HashMap<Handle, Bark>> {
        self.barks.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// One AI player's `bark` wake, as a task of its own, started once `gate` opens. It ends
    /// when the player answers, when another's line is heard (`beaten`), or when its own next wake
    /// or the timeout cuts it (`cut`); then any line of its own is refused. A wake that panics
    /// stops the run as a crash. Gives back its cut and its end.
    #[allow(clippy::type_complexity)]
    fn bark(
        self: &Arc<Self>,
        handle: &Handle,
        briefing: String,
        tools: Arc<PlayerTools>,
        mut gate: watch::Receiver<bool>,
    ) -> (
        Arc<dyn Fn(&'static str) + Send + Sync>,
        tokio::sync::oneshot::Receiver<Option<&'static str>>,
    ) {
        let agent = self.agent(handle).expect("a seat");
        // Why it was cut, and whether it is over: both under one lock, so a cut either cancels
        // this wake before its end is published or does nothing. A cut that let go between the
        // two could cancel the player's next wake instead.
        let why: Arc<Mutex<(Option<&'static str>, bool)>> = Arc::default();
        let stopped = Arc::new(Notify::new());
        let cut: Arc<dyn Fn(&'static str) + Send + Sync> = {
            let (why, stopped, tools, agent) =
                (why.clone(), stopped.clone(), tools.clone(), agent.clone());
            Arc::new(move |reason| {
                let mut why = why.lock().unwrap_or_else(PoisonError::into_inner);
                let (cut_for, over) = &mut *why;
                if cut_for.is_some() || *over {
                    return;
                }
                *cut_for = Some(reason);
                tools.end();
                agent.cancel();
                drop(why);
                stopped.notify_one();
            })
        };
        self.table(|s| s.record_input(&handle.0, &briefing, false));
        let (finished, done) = tokio::sync::oneshot::channel();
        let (watch_tx, watch_rx) = watch::channel(false);
        self.barks().insert(
            handle.clone(),
            Bark {
                cut: {
                    let cut = cut.clone();
                    Arc::new(move || cut("cut"))
                },
                done: watch_rx,
            },
        );
        let me = self.clone();
        let (h, timeout) = (handle.clone(), self.bark_timeout);
        let timer_cut = cut.clone();
        tokio::spawn(async move {
            let _ = gate.wait_for(|open| *open).await;
            let cut_early = why
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .0
                .is_some();
            if !cut_early {
                let woke = {
                    let (me, h, tools) = (me.clone(), h.clone(), tools.clone());
                    tokio::spawn(async move {
                        match agent.wake(PlayerWake::Bark, &briefing, &tools).await {
                            Err(e) if stops_the_run(&e) => {
                                me.end(e.message(), Some(stop_of(&e)));
                            }
                            Err(WakeError::Timeout(_)) | Ok(_) => {}
                            Err(e) => me.log(
                                RecordKind::Error,
                                &format!("{} (bark) failed: {}", h.0, e.message()),
                                &h.0,
                                About::default(),
                            ),
                        }
                    })
                };
                tokio::select! {
                    woke = woke => {
                        if let Err(e) = woke {
                            me.end(&format!("{} (bark) panicked: {e}", h.0), Some(StopKind::Crash));
                        }
                    }
                    _ = stopped.notified() => {}
                    _ = tokio::time::sleep(timeout) => timer_cut("cut"),
                }
            }
            let why = {
                let mut why = why.lock().unwrap_or_else(PoisonError::into_inner);
                why.1 = true;
                why.0
            };
            tools.end();
            me.barks().remove(&h);
            let _ = watch_tx.send(true);
            let _ = finished.send(why);
        });
        (cut, done)
    }

    /// Before any other wake of `handle`: its reaction in flight gets the grace to finish, then
    /// is cancelled (R1 spec §6), since a session runs one turn at a time.
    pub(super) async fn quiet(&self, handle: &Handle) {
        let Some((cut, mut done)) = self
            .barks()
            .get(handle)
            .map(|b| (b.cut.clone(), b.done.clone()))
        else {
            return;
        };
        let _ = tokio::time::timeout(self.reaction_grace, done.wait_for(|d| *d)).await;
        cut();
        let _ = done.wait_for(|d| *d).await;
    }

    /// Cuts every reaction in flight and waits for each to end.
    pub(super) async fn cut_barks(&self) {
        let barks: Vec<_> = self
            .barks()
            .values()
            .map(|b| (b.cut.clone(), b.done.clone()))
            .collect();
        for (cut, mut done) in barks {
            cut();
            let _ = done.wait_for(|d| *d).await;
        }
    }
}
