//! The human's half of the loop (TS `loop.ts`): their combat turn, reaction and surrender
//! answer, the numbered lists, the slash commands and the situation panel. Every number picked
//! becomes a complete command with no model call (D5).

use std::sync::Arc;

use nat20_api_contract::{
    ActionOption, ApiError, Awaiting, CommandResult, Event, EventKind, Handle, MoveTarget, Sheet,
    State, TurnBudget,
};
use nat20_seat_contract::{
    Choice, ChoiceAct, ChoicePick, HumanPrompt, Language, PlayerIntent, SeatCommand, TableEvent,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{ListData, LoopState, TableLoop};
use crate::agents::{PlayerWake, WakeError};
use crate::briefing::BriefingLine;
use crate::choices::{
    Listing, SeatTalk, about_id, blank, build_choices, choice_lines, condition_refusal,
    mark_strong_side, road_choices,
};
use crate::floor::{NamingLine, named_in, surrender_answer};
use crate::guide::reaction_label;
use crate::revealed_lines;
use crate::seat_data::{positions_of, road_data, sheet_data, unavailable_of, uses_of};
use crate::seat_views::{map_lines_ru, sheet_ru, state_ru};
use crate::situation::situation_of;
use crate::state::{About, HoldFn, Surrender, ToolOutcome};
use crate::tools::{Terms, moved_text, send};
use crate::transcript::{DmWake, RecordKind};
use crate::view::{MapForm, format_options, format_sheet, format_state, map_lines, reacting_to};
use crate::words::{Ui, refused_ru};

/// How many times in a row a level owed before a scene is asked for one choice that no answer
/// moves, before the run stops (rule H5): the scene never opens over an open level.
const LEVEL_TRIES: usize = 12;

/// The human's last `legal_actions`, as the lists read it.
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Listed {
    options: Vec<ActionOption>,
    unavailable: Vec<nat20_api_contract::UnavailableOption>,
    can_end_turn: bool,
    budget: Option<TurnBudget>,
}

impl Listed {
    fn of(result: Option<CommandResult>) -> Option<Listed> {
        match result {
            Some(CommandResult::LegalActions {
                options,
                unavailable,
                can_end_turn,
                budget,
                ..
            }) => Some(Listed {
                options,
                unavailable,
                can_end_turn,
                budget,
            }),
            _ => None,
        }
    }

    fn listing<'a>(&'a self, actor: &'a Handle) -> Listing<'a> {
        Listing {
            actor,
            options: &self.options,
            can_end_turn: self.can_end_turn,
            budget: self.budget.as_ref(),
        }
    }
}

impl TableLoop {
    /// The human's combat turn: numbers act directly, words go to the DM to map (D5).
    pub(super) async fn human_turn(self: &Arc<Self>) -> Result<(), WakeError> {
        let human = self.human()?;
        self.show(TableEvent::Status {
            text: self.words().your_turn().into(),
        });
        let since = self.log_head();
        self.offer_choices(true).await?;
        self.told_of_the_fire();
        while !self.ended() && self.same_turn(&human, since).await? {
            let prompt = if self.st(|st| st.on_top()) {
                HumanPrompt::CombatTurn {}
            } else {
                HumanPrompt::Pick {}
            };
            let Some(intent) = self.ask(prompt).await? else {
                break;
            };
            match intent {
                PlayerIntent::Back {} => self.back(true),
                PlayerIntent::Option { number } => {
                    let Some((act, _)) = self.pick_choice(number) else {
                        continue;
                    };
                    let outcome = self.human_act(&act).await?;
                    if !outcome.ok {
                        self.human_rejected(&outcome, Some(&act));
                    }
                    if self.same_turn(&human, since).await? {
                        self.offer_choices(true).await?;
                    }
                }
                PlayerIntent::Text { text, .. } => self.map_human_words(&text, since).await?,
                _ => {
                    let w = self.words();
                    self.info(w.nothing_to_react(), w.pick_or_say());
                }
            }
        }
        self.narrate_new(Some(&human)).await
    }

    /// Resolves a number on the list on screen. A line that opens a follow-up pick shows it and
    /// gives none; a number not on the list says so.
    pub(super) fn pick_choice(&self, number: u32) -> Option<(ChoiceAct, String)> {
        let choice = self.st(|st| st.shown().iter().find(|c| c.number == number).cloned());
        let Some(choice) = choice else {
            let w = self.words();
            self.info(w.no_such_number(), &w.no_such_on_list(i64::from(number)));
            return None;
        };
        if let Some(choices) = choice.next {
            let pick = match choice.pick {
                Some(head) => OpenPick { head, choices },
                None => OpenPick::titled(choice.label, choices),
            };
            self.show(pick.event());
            self.st(|st| st.picks.push(pick));
            return None;
        }
        self.st(LoopState::back_on_top);
        choice.act.map(|act| (act, choice.label))
    }

    /// The turn's own list as an options event.
    fn top_options(&self, budget: Option<TurnBudget>) -> TableEvent {
        let (top, data) = self.st(|st| (st.top.clone(), st.list_data.clone()));
        TableEvent::Options {
            title: None,
            back: None,
            note: None,
            lines: choice_lines(&top),
            choices: top,
            budget: budget.map(Box::new),
            preset: None,
            unavailable: data.unavailable,
            uses: data.uses,
            card: None,
        }
    }

    /// Leaves a follow-up pick for the list it was opened from: the pick above it, or the turn's
    /// own options (AGT-48 Q5, CON-111).
    pub(super) fn back(&self, combat: bool) {
        if self.st(|st| st.picks.pop()).is_none() {
            return;
        }
        let list = match self.st(|st| st.picks.last().map(OpenPick::event)) {
            Some(above) => above,
            None => {
                let budget = self.st(|st| st.last_options.as_ref().and_then(|o| o.budget.clone()));
                self.top_options(budget.filter(|_| combat))
            }
        };
        self.show(list);
    }

    /// Opens a level-up or a morning's change of spells for the human, and keeps its first choice.
    async fn open_choice(
        &self,
        h: &str,
        cmd: &str,
        text: &'static str,
    ) -> Result<ToolOutcome, WakeError> {
        let v = json!({"cmd": cmd, "actor": h});
        let outcome = send(&self.game, h, v, |_| text.into(), None, None).await?;
        if outcome.ok {
            let choice = super::road::choice_of(&outcome);
            self.st(|st| st.level_choice = choice);
        }
        Ok(outcome)
    }

    /// A level the human's character has the experience for and has not taken is offered before
    /// the scene opens (rule H5 of the prologue party design): the hero comes to the adventure
    /// that follows with what the one before gave.
    pub(super) async fn level_up_owed(self: &Arc<Self>) -> Result<(), WakeError> {
        let Ok(human) = self.human() else {
            return self.heros_level_owed().await;
        };
        let read = self
            .observed(&human.0, json!({"cmd": "get_sheet", "actor": human}))
            .await?;
        let xp = sheet_of(read.result).and_then(|sheet| sheet.xp);
        if !xp.is_some_and(|xp| xp.can_level_up) {
            return Ok(());
        }
        let text = "the new level starts";
        if !self.open_choice(&human.0, "level_up", text).await?.ok {
            return Ok(());
        }
        self.system("a level is owed: it is offered before the scene opens");
        // Each answer brings the level's next choice or closes it, and the human is asked until
        // it is closed. A choice no answer moves stops the run: its story goes on from here.
        let mut stuck = 0;
        while let Awaiting::LevelUp { actor, prompt_id } = self.awaiting() {
            if actor != human || self.ended() {
                break;
            }
            self.human_level_up(&prompt_id.0).await?;
            let open = |now: &Awaiting| matches!(now, Awaiting::LevelUp { prompt_id: p, .. } if *p == prompt_id);
            stuck = if open(&self.awaiting()) { stuck + 1 } else { 0 };
            if stuck == LEVEL_TRIES {
                let why = "the level owed before the scene was not answered";
                self.end(why, Some(crate::state::StopKind::Stalled));
            }
        }
        Ok(())
    }

    /// At a table with no human the made hero is an AI player's (CON-92), and no turn is theirs
    /// before the scene opens: a level the hero is owed is taken there on the recommended picks.
    /// The player was never asked, so no fallback is counted, as one is for a level-up a woken
    /// player left open.
    async fn heros_level_owed(&self) -> Result<(), WakeError> {
        let Some(hero) = self.hero_seat.clone() else {
            return Ok(());
        };
        let asked = json!({"cmd": "get_sheet", "actor": hero});
        let read = self.observed(&hero.0, asked).await?;
        let xp = sheet_of(read.result).and_then(|sheet| sheet.xp);
        if !xp.is_some_and(|xp| xp.can_level_up) {
            return Ok(());
        }
        let opened = json!({"cmd": "level_up", "actor": hero});
        if !self.observed(&hero.0, opened).await?.ok {
            return Ok(());
        }
        self.system("a level is owed: the hero's player takes it before the scene opens");
        // One answer a choice; a level has fewer choices than this.
        for _ in 0..LEVEL_TRIES {
            let Awaiting::LevelUp { actor, prompt_id } = self.awaiting() else {
                break;
            };
            if actor != hero || self.ended() {
                break;
            }
            self.takes_recommended(&actor, &prompt_id.0).await?;
        }
        Ok(())
    }

    /// Sends what a number stands for, as the human's own viewer.
    pub(super) async fn human_act(&self, act: &ChoiceAct) -> Result<ToolOutcome, WakeError> {
        let human = self.human()?;
        let prompt_id = match self.awaiting() {
            Awaiting::Action { actor, prompt_id } if actor == human => {
                Some(crate::tools::value(&prompt_id))
            }
            _ => None,
        };
        let with_prompt = |mut v: Value| {
            if let Some(p) = &prompt_id {
                v["prompt_id"] = p.clone();
            }
            v
        };
        // The human's own decisions have no retry budget (spec §6): only their count is kept.
        self.table(|s| s.reset_retries(&human.0));
        if let Some(late) = self.late_deed(&human, act).await? {
            return Ok(late);
        }
        let h = human.0.as_str();
        let game = &self.game;
        let outcome = match act {
            ChoiceAct::Submit { decision } => {
                let mut v = with_prompt(json!({"cmd": "submit", "actor": h}));
                if let (Value::Object(map), Value::Object(d)) =
                    (&mut v, crate::tools::value(decision))
                {
                    map.extend(d);
                }
                send(game, h, v, |_| "accepted".into(), None, None).await?
            }
            ChoiceAct::Move { to } => {
                let v = with_prompt(json!({"cmd": "move", "actor": h, "to": to, "partial": true}));
                send(game, h, v, moved_text, None, None).await?
            }
            // Two decisions on one number: the Dash or the Disengage takes this prompt, the walk
            // the next.
            ChoiceAct::DashMove { to } => {
                let v = with_prompt(json!({"cmd": "submit", "actor": h, "option_id": "dash"}));
                self.act_and_walk(&human, v, "dashed", to).await?
            }
            ChoiceAct::DisengageMove { to } => {
                let v = with_prompt(json!({"cmd": "submit", "actor": h, "option_id": "disengage"}));
                self.act_and_walk(&human, v, "disengaged", to).await?
            }
            ChoiceAct::EndTurn {} => {
                let Some(prompt_id) = &prompt_id else {
                    return Ok(ToolOutcome {
                        ok: false,
                        retryable: None,
                        text: "There is no turn to end.".into(),
                        data: None,
                    });
                };
                let v = json!({"cmd": "end_turn", "actor": h, "prompt_id": prompt_id});
                send(game, h, v, |_| "turn ended".into(), None, None).await?
            }
            ChoiceAct::Travel { pace, to } => {
                let mut v = json!({"cmd": "travel", "actor": h, "pace": pace});
                if let Some(to) = to {
                    v["to"] = json!(to);
                }
                send(game, h, v, |_| "the caravan moves on".into(), None, None).await?
            }
            ChoiceAct::RestNight { at } => {
                let v = json!({"cmd": "rest_night", "actor": h, "where": at});
                send(game, h, v, |_| "the night passes".into(), None, None).await?
            }
            ChoiceAct::Scout {} => {
                let v = json!({"cmd": "scout", "actor": h});
                let text = "you walk ahead of the caravan as the scout";
                send(game, h, v, |_| text.into(), None, None).await?
            }
            ChoiceAct::LevelUp {} => {
                self.open_choice(h, "level_up", "the new level starts")
                    .await?
            }
            ChoiceAct::PrepareSpells {} => {
                let text = "you think over the spells you have ready";
                self.open_choice(h, "prepare_spells", text).await?
            }
            ChoiceAct::AcceptSurrender { handles } => {
                self.accept_surrender(h, handles, &Terms::Written).await?
            }
            // The arrivals book's own acts: its visit reads the number, never a game.
            ChoiceAct::OwnWords {} | ChoiceAct::Strike { .. } => {
                return Ok(ToolOutcome {
                    ok: false,
                    retryable: None,
                    text: "That belongs to the arrivals book.".into(),
                    data: None,
                });
            }
        };
        // The human sees their own action's lines at once. What follows their turn waits for the
        // DM to narrate the turn first.
        self.game.flush_holding(Some(turn_over(&human))).await?;
        self.tell_short_walk(&outcome);
        Ok(outcome)
    }

    /// The refusal of a second quick deed picked before a fight that waits (rule P4).
    async fn late_deed(
        &self,
        human: &Handle,
        act: &ChoiceAct,
    ) -> Result<Option<ToolOutcome>, WakeError> {
        let to = match act {
            ChoiceAct::Submit { .. } => None,
            ChoiceAct::Move { to } => Some(crate::tools::value(to)),
            _ => return Ok(None),
        };
        Ok(self.dm_tools.one_quick_deed(&human.0, to.as_ref()).await?)
    }

    /// An action that opens a walk, then the walk to `to` on the next prompt, as far as it goes.
    async fn act_and_walk(
        &self,
        human: &Handle,
        action: Value,
        done: &'static str,
        to: &MoveTarget,
    ) -> Result<ToolOutcome, WakeError> {
        let (game, h) = (&self.game, human.0.as_str());
        let first = send(game, h, action, |_| done.into(), None, None).await?;
        match self.awaiting() {
            Awaiting::Action { actor, prompt_id } if first.ok && actor == *human => {
                let v = json!({"cmd": "move", "actor": h, "prompt_id": prompt_id, "to": to, "partial": true});
                let walk = send(game, h, v, moved_text, None, None).await?;
                if !walk.ok {
                    return Ok(walk);
                }
                Ok(ToolOutcome {
                    text: format!("{done}, {}", walk.text),
                    ..walk
                })
            }
            _ => Ok(first),
        }
    }

    /// The engine's line says only that the character moved: a walk that stopped short says so.
    fn tell_short_walk(&self, outcome: &ToolOutcome) {
        let moved = outcome.data.as_ref().filter(|_| outcome.ok);
        let Some(moved) = moved.filter(|m| m["cmd"] == "move" && m["reached"] == false) else {
            return;
        };
        let text = if self.language() == Language::En {
            format!("You {}.", outcome.text)
        } else {
            let feet = f64::round(moved["moved_ft"].as_f64().unwrap_or(0.0));
            let provoked: Vec<Handle> =
                serde_json::from_value(moved["provoked"].clone()).unwrap_or_default();
            let list = self.table(|s| s.names.list(&provoked));
            #[allow(clippy::cast_possible_truncation)]
            let feet = feet as i64;
            self.words()
                .moved_short(feet, &list, moved["taken"] == true)
        };
        self.info(self.words().stopped_short(), &text);
    }

    /// `who`, the human or the companion they left it to, refuses the surrender of `named`, or the
    /// terms with them.
    fn fight_on(&self, who: &str, named: &str, terms: &Terms) {
        let what = terms.named();
        self.table(|s| {
            s.surrender = None;
            s.log(
                RecordKind::System,
                &format!("{who} fights on"),
                who,
                About::default(),
            );
            s.tell_dm(&format!("{who} refused {what} {named}: the fight goes on. Narrate the refusal with what happens next."));
        });
    }

    /// The human's `words` answering the surrender of `named` name companions who are up («Кит,
    /// тебе решать»): each says whether it was left to them, until one decides, and that answer is
    /// the table's (decision 0162). None when they were only spoken of or asked for a view.
    async fn companion_decides(
        &self,
        words: &str,
        named: &str,
    ) -> Result<Option<(Handle, bool)>, WakeError> {
        let mut players = self.handles();
        self.table(|s| players.retain(|h| !s.is_away(h)));
        let line = NamingLine {
            text: words.into(),
            address_only: false,
        };
        let ask = BriefingLine::SurrenderLeftToYou { foes: named.into() };
        for companion in named_in(&[line], &players, &self.names) {
            if !self.is_up(&companion).await? {
                continue;
            }
            self.table(|s| s.reset_retries(&companion.0));
            let briefing = self.player_briefing(&companion, [ask.clone()]).await?;
            let agent = self.agent(&companion).expect("a seat");
            let answer = self
                .wake_player(agent, PlayerWake::Declare, &briefing, None)
                .await?;
            if let Some(spares) = answer.text().and_then(surrender_answer) {
                return Ok(Some((companion, spares)));
            }
        }
        Ok(None)
    }

    /// The human, or the companion they left it to, accepts what `handles` offer: the surrender
    /// the scene wrote and a deal end the fight, and one foe's own surrender takes it out of it.
    async fn accept_surrender(
        &self,
        h: &str,
        handles: &[Handle],
        terms: &Terms,
    ) -> Result<ToolOutcome, WakeError> {
        self.table(|s| {
            s.surrender = None;
            let line = format!("{h} accepts {} {}", terms.named(), joined(handles));
            s.log(RecordKind::System, &line, h, About::default());
            // The table's own decision: a Narrator wake that spent its retries must not stop it.
            s.reset_retries("dm");
        });
        let v = terms.command(handles);
        Ok(send(&self.game, "dm", v, |_| "done".into(), None, None).await?)
    }

    /// The human's turn begins with their character on fire: what they can do about it.
    fn told_of_the_fire(&self) {
        let offered = |id: &str| {
            self.st(|st| {
                st.last_options
                    .as_ref()
                    .is_some_and(|l| l.options.iter().any(|o| o.option_id.0 == id))
            })
        };
        if offered("extinguish_burning") {
            let w = self.words();
            self.info(
                w.you_burn(),
                &w.how_to_put_out(offered("item/put_out_fire")),
            );
        }
    }

    /// The human's choice was refused: counted, logged and shown.
    /// `act` is the numbered line that was picked, when one was: a refusal a creature's
    /// condition explains names that creature (CON-72).
    pub(super) fn human_rejected(&self, outcome: &ToolOutcome, act: Option<&ChoiceAct>) {
        let human = self
            .table(|s| s.human.clone().map(|h| h.0))
            .unwrap_or_default();
        let error = outcome.data.as_ref();
        let message = error
            .and_then(|e| e["message"].as_str())
            .unwrap_or(&outcome.text)
            .to_string();
        let decision = self.human_decision();
        let w = self.words();
        let reason = error.and_then(|e| serde_json::from_value(e["reason"].clone()).ok());
        let sources = self.st(|st| st.hero_sources.clone());
        let held = self.table(|s| {
            let talk = SeatTalk {
                words: w,
                names: &s.names,
                down: &[],
            };
            condition_refusal(reason, act, &sources, talk)
        });
        let struck_early = matches!(act, Some(ChoiceAct::Submit { .. }))
            && error.is_some_and(|e| e["code"] == "wrong_mode");
        let text = if let Some(line) = held {
            line
        } else if error.is_some_and(|e| e["code"] == crate::tools::ONE_QUICK_DEED) {
            w.one_quick_deed().to_string()
        } else if struck_early {
            w.strike_waits().to_string()
        } else if let Some(line) =
            reason.and_then(|r| crate::words::cannot_spare(self.language(), r))
        {
            line.to_string()
        } else if self.language() == Language::En {
            message.clone()
        } else if let Some(error) = error {
            let code = serde_json::from_value(error["code"].clone()).ok();
            refused_ru(code, reason).to_string()
        } else {
            w.not_now().to_string()
        };
        self.table(|s| {
            s.human_rejections += 1;
            let about = About {
                decision: Some(decision),
                ..About::default()
            };
            let line = format!("{human}'s choice was not accepted: {message}");
            s.log(RecordKind::Retry, &line, &human, about);
        });
        self.info(w.not_accepted(), &text);
    }

    /// The decision the human is making now (M7 design §3.3).
    pub(super) fn human_decision(&self) -> String {
        match self.awaiting() {
            Awaiting::Action { prompt_id, .. } | Awaiting::Reaction { prompt_id, .. } => {
                crate::tools::value(&prompt_id)
                    .as_str()
                    .unwrap_or("")
                    .to_string()
            }
            _ => format!("explore:{}", self.st(|st| st.explore_rounds)),
        }
    }

    /// The human typed words on their combat turn: the DM maps them to the human's decisions (D5).
    async fn map_human_words(self: &Arc<Self>, text: &str, since: u64) -> Result<(), WakeError> {
        let human = self.human()?;
        self.game.declare(&human.0, text).await?;
        let (acted, answered) = self.table(|s| (s.acted, s.dm_to_human));
        let options = self.st(|st| st.last_options.clone()).map_or_else(
            || "(call legal_actions)".to_string(),
            |o| format_options(&human, &o.options, o.budget.as_ref(), o.can_end_turn, None),
        );
        let lines = vec![BriefingLine::MapCombat {
            human: human.0.clone(),
            options,
        }];
        self.answer_words(&human, lines).await?;
        let still = self.same_turn(&human, since).await?;
        let unchanged = self.table(|s| s.acted == acted && s.dm_to_human == answered);
        if unchanged && still && !self.st(|st| st.dm_wake_failed) {
            let decision = self.human_decision();
            self.table(|s| {
                s.fallbacks += 1;
                let about = About {
                    cause: Some(crate::transcript::FallbackCause::Unmapped),
                    decision: Some(decision),
                    ..About::default()
                };
                let line = format!("the DM didn't map {}'s words; back to the human", human.0);
                s.log(RecordKind::Fallback, &line, "dm", about);
            });
            let w = self.words();
            self.info(w.not_understood(), w.not_understood_text());
        }
        if still {
            self.offer_choices(true).await?;
        }
        Ok(())
    }

    /// Wakes the Narrator for the words `who` said on their turn in a fight, with `lines` under
    /// them.
    pub(super) async fn answer_words(
        self: &Arc<Self>,
        who: &Handle,
        lines: Vec<BriefingLine>,
    ) -> Result<(), WakeError> {
        let narrated = self.table(|s| s.narrated_to);
        // The DM's narration in this wake is about this turn: what follows waits for its own.
        self.table(|s| s.hold = Some(turn_over(who)));
        let woke = self.wake_dm(DmWake::MapCombat, None, lines).await;
        self.table(|s| s.hold = None);
        woke?;
        self.game.flush_holding(Some(turn_over(who))).await?;
        if self.table(|s| s.narrated_to) != narrated {
            // What the DM's narration came after is told; the rest is narrated with the turn's end.
            let new = self.new_events("dm", "brief").await?;
            let told = self.table(|s| s.narrated_to);
            let later: Vec<Event> = self
                .tellable(&new)
                .into_iter()
                .filter(|e| super::seq(e) > told)
                .collect();
            self.st(|st| st.dm_backlog.extend(later));
        }
        Ok(())
    }

    /// The human's reaction: a numbered choice. A reaction to a party member is declined without
    /// asking (ENG-22, D2).
    pub(super) async fn human_reaction(self: &Arc<Self>) -> Result<(), WakeError> {
        let human = self.human()?;
        self.game.flush().await?;
        let Awaiting::Reaction {
            actor,
            prompt_id,
            trigger,
            options,
        } = self.awaiting()
        else {
            return Ok(());
        };
        if actor != human || self.decline_reaction_to_ally(&human, false).await? {
            return Ok(());
        }
        let ru = self.language() == Language::Ru;
        let to = reacting_to(&trigger.summary);
        let own = to.as_ref() == Some(&human);
        let words = self.words();
        let lang = self.language();
        let (summary, names) = self.table(|s| {
            let summary = if own {
                words.add_to_own().to_owned()
            } else if ru {
                match &to {
                    Some(to) => format!("можно ответить: {}.", s.names.who(&to.0)),
                    None => "можно ответить.".to_string(),
                }
            } else {
                trigger.summary.clone()
            };
            let names: Vec<String> = options
                .iter()
                .map(|o| {
                    let name = s.names.option(&o.option_id.0, &o.name);
                    reaction_label(o, &name, lang)
                })
                .collect();
            (summary, names)
        });
        self.show(TableEvent::Reaction {
            summary,
            options: names,
        });
        let mut intent = self.ask(HumanPrompt::Reaction {}).await?;
        // A number that isn't one of the reactions shown asks again.
        while let Some(PlayerIntent::Option { number }) = &intent {
            let n = usize::try_from(*number).unwrap_or(0);
            if n >= 1 && n <= options.len() {
                break;
            }
            let w = self.words();
            let count = i64::try_from(options.len()).unwrap_or(0);
            self.info(
                w.no_such_reaction(),
                &w.no_such_reaction_text(i64::from(*number), count),
            );
            intent = self.ask(HumanPrompt::Reaction {}).await?;
        }
        let Some(intent) = intent else {
            return Ok(());
        };
        let take = match &intent {
            PlayerIntent::Reaction { take } => *take,
            PlayerIntent::Option { .. } => true,
            PlayerIntent::Text { text, .. } => text.trim_start().starts_with(['y', 'Y']),
            _ => false,
        };
        let option = match &intent {
            PlayerIntent::Option { number } => options.get(*number as usize - 1),
            _ => options.first(),
        };
        let choice = option.filter(|_| take).map(|o| json!(o.choice));
        self.table(|s| s.reset_retries(&human.0));
        let v = json!({"cmd": "react", "actor": human, "prompt_id": prompt_id, "choice": choice});
        let outcome = send(&self.game, &human.0, v, |_| "done".into(), None, None).await?;
        if !outcome.ok {
            self.human_rejected(&outcome, None);
        }
        Ok(())
    }

    /// The human answers the DM's surrender offer (AGT-30).
    pub(super) async fn answer_surrender(self: &Arc<Self>) -> Result<(), WakeError> {
        let human = self.human()?;
        loop {
            let Some(Surrender {
                handles,
                terms,
                rest,
                ..
            }) = self.table(|s| s.surrender.clone().filter(|_| s.ended.is_none()))
            else {
                return Ok(());
            };
            if !self.in_combat() {
                self.table(|s| s.surrender = None);
                return Ok(());
            }
            self.game.flush().await?;
            // An AI's blow may have left one foe of a kind: name it as it stands now.
            let state = self.human_state().await?;
            self.see_standing(state.as_ref());
            let w = self.words();
            let list = self.table(|s| s.names.list(&handles));
            let (title, choices) = offer_pick(w, &terms, rest, &list);
            self.show(OpenPick::titled(title.clone(), choices).event());
            let Some(intent) = self.ask(HumanPrompt::Surrender {}).await? else {
                return Ok(());
            };
            let named = joined(&handles);
            let h = &human.0;
            match intent {
                PlayerIntent::Option {
                    number: number @ (1 | 2),
                } => {
                    if number == 2 {
                        self.fight_on(h, &named, &terms);
                        return Ok(());
                    }
                    let outcome = self.accept_surrender(h, &handles, &terms).await?;
                    if !outcome.ok {
                        self.human_rejected(&outcome, None);
                    }
                    return Ok(());
                }
                PlayerIntent::Text { text, .. } => {
                    self.game.declare(h, &text).await?;
                    if let Some((companion, spares)) = self.companion_decides(&text, &named).await?
                    {
                        if !spares {
                            self.fight_on(&companion.0, &named, &terms);
                            return Ok(());
                        }
                        let outcome = self
                            .accept_surrender(&companion.0, &handles, &terms)
                            .await?;
                        if outcome.ok {
                            // The DM hears whose word it was: the companion may have said nothing.
                            self.table(|s| {
                                s.tell_dm(&format!(
                                    "{h} left it to {}, who accepted {} {named}.",
                                    companion.0,
                                    terms.named()
                                ));
                            });
                        } else {
                            self.human_rejected(&outcome, None);
                        }
                        return Ok(());
                    }
                    self.table(|s| {
                        if let Some(o) = s.surrender.as_mut() {
                            o.words = true;
                        }
                    });
                    let lines = vec![BriefingLine::SurrenderAnswered {
                        human: h.to_string(),
                        foes: named.clone(),
                    }];
                    let woke = self.wake_dm_once(DmWake::SurrenderWords, None, lines).await;
                    self.table(|s| {
                        if let Some(o) = s.surrender.as_mut() {
                            o.words = false;
                        }
                    });
                    woke?;
                }
                _ => {
                    let w = self.words();
                    self.info(&title, w.surrender_hint());
                }
            }
        }
    }

    /// Asks the human, answering slash commands until something else comes back. None when the
    /// run ended meanwhile.
    pub(super) async fn ask(
        self: &Arc<Self>,
        prompt: HumanPrompt,
    ) -> Result<Option<PlayerIntent>, WakeError> {
        let human = self.human()?;
        let Some(seat) = self.seat.clone() else {
            return Err(WakeError::Failed("this table has no human seat".into()));
        };
        loop {
            if self.ended() {
                return Ok(None);
            }
            // The seat has seen everything shown before it is asked.
            self.delivered().await?;
            let intent = self.ask_with_moves(seat.as_ref(), &prompt).await;
            self.table(|s| {
                let ui = Ui(if s.names.language == Language::En {
                    Language::En
                } else {
                    Language::Ru
                });
                let text = s.echo(&intent, ui);
                s.show(
                    TableEvent::Said {
                        intent: intent.clone(),
                        text,
                    },
                    false,
                );
                if matches!(
                    intent,
                    PlayerIntent::Text { .. } | PlayerIntent::Option { .. }
                ) {
                    let line = serde_json::to_string(&intent).unwrap_or_default();
                    s.record_input(&human.0, &line, true);
                }
            });
            let PlayerIntent::Command { name } = intent else {
                return Ok(Some(intent));
            };
            // A level-up and the road question show their own lists: `/options` goes back to that
            // list, never to the round's options, whose numbers the next answer would not mean.
            if name == SeatCommand::Options
                && matches!(prompt, HumanPrompt::LevelUp {} | HumanPrompt::Road {})
            {
                return Ok(Some(PlayerIntent::Command { name }));
            }
            self.delivered().await?;
            seat.answering(true).await;
            let answered = self.command(name).await;
            self.delivered().await?;
            seat.answering(false).await;
            answered?;
        }
    }

    /// A slash command the human typed.
    async fn command(self: &Arc<Self>, name: SeatCommand) -> Result<(), WakeError> {
        let human = self.human()?;
        let w = self.words();
        let en = self.language() == Language::En;
        match name {
            SeatCommand::Sheet => {
                let r = self
                    .observed(&human.0, json!({"cmd": "get_sheet", "actor": human}))
                    .await?;
                let sheet = sheet_of(r.result);
                let (text, data) = self.table(|s| match &sheet {
                    Some(sheet) => {
                        let text = if en {
                            format_sheet(sheet)
                        } else {
                            sheet_ru(sheet, &s.names)
                        };
                        (text, Some(Box::new(sheet_data(sheet, &s.names, &s.taken))))
                    }
                    None => {
                        let text = match &r.error {
                            Some(e) if !en => refused_ru(Some(e.code), None).to_string(),
                            Some(e) => e.message.clone(),
                            None => String::new(),
                        };
                        (text, None)
                    }
                });
                self.show(TableEvent::Info {
                    title: w.sheet().into(),
                    text,
                    sheet: data,
                    card: None,
                });
            }
            SeatCommand::Where => {
                let state = self.human_state().await?;
                let text = match &state {
                    Some(state) if en => format_state(state),
                    Some(state) => self.table(|s| state_ru(state, &s.names)),
                    None => String::new(),
                };
                self.info(w.where_(), &text);
            }
            SeatCommand::Map => {
                let state = self.human_state().await?;
                let text = match &state {
                    Some(State::Player {
                        world: Some(world), ..
                    }) => {
                        let lines = if en {
                            map_lines(world, MapForm::Wide)
                        } else {
                            self.table(|s| map_lines_ru(world, &s.names, MapForm::Wide))
                        };
                        lines.join("\n")
                    }
                    _ => w.no_map().into(),
                };
                self.info(w.map(), &text);
            }
            SeatCommand::Options => {
                // On a road card the card's choices are the human's options (run 2026-11-13).
                if let Some(list) = self.st(|st| st.card_list.clone()) {
                    self.show(list);
                } else if self.is_turn_of(&human) {
                    self.st(LoopState::back_on_top);
                    self.show(self.top_options(None));
                } else if self.in_combat() {
                    self.info(w.options(), w.not_your_turn());
                } else {
                    self.offer_choices(false).await?;
                    self.info(w.options(), w.options_hint());
                }
            }
            SeatCommand::Log => {
                let text = self.table(|s| s.recent.join("\n"));
                self.info(w.log(), &text);
            }
            SeatCommand::Usage => self.info(w.usage(), ""),
            SeatCommand::Suggest => {
                let on = self.st(|st| {
                    st.suggest_off = !st.suggest_off;
                    !st.suggest_off
                });
                let line = if on {
                    "suggestions on"
                } else {
                    "suggestions off"
                };
                self.log(RecordKind::System, line, &human.0, About::default());
                let text = if on { w.suggest_on() } else { w.suggest_off() };
                self.show(TableEvent::Status { text: text.into() });
            }
            SeatCommand::Quit => self.end("the human quit", Some(crate::state::StopKind::Operator)),
        }
        Ok(())
    }

    /// The human's situation panel, from the human's own state (and, on their turn, their own
    /// options for who is in reach).
    pub(super) async fn show_situation(
        &self,
        state: Option<State>,
        options: Option<&[ActionOption]>,
    ) -> Result<(), WakeError> {
        let Some(human) = self.table(|s| s.human.clone()) else {
            return Ok(());
        };
        if !self.situation || self.ended() {
            return Ok(());
        }
        let seen = match state {
            Some(state) => Some(state),
            None => self.human_state().await?,
        };
        let turn = match self.awaiting() {
            Awaiting::Action { actor, .. } => Some(actor),
            _ => None,
        };
        let options = options.filter(|_| turn.as_ref() == Some(&human));
        let down = match &seen {
            Some(State::Player { me, .. })
                if me.life_state != nat20_api_contract::LifeState::Conscious =>
            {
                self.human_sheet().await?
            }
            _ => None,
        };
        let scene = self.book(|b| b.scenes.last().cloned()).unwrap_or_default();
        let player = seen
            .as_ref()
            .filter(|st| matches!(st, State::Player { .. }));
        let place = self.place_now(&scene, player);
        let map = self.map_changed(player, &scene).await?;
        let event = self.table(|s| {
            let seen = seen.as_ref();
            if let Some(state) = seen {
                s.met.sees(&s.names.people, state);
            }
            let situation =
                seen.and_then(|st| situation_of(st, turn.as_ref(), options, &s.names, &s.met));
            let player = seen.filter(|st| matches!(st, State::Player { .. }));
            let road = match player {
                Some(State::Player {
                    world: Some(world), ..
                }) => Some(Box::new(road_data(world, &s.names))),
                _ => None,
            };
            if let Some(State::Player { round: Some(r), .. }) = player
                && *r > 0
            {
                s.search_said = false;
            }
            let search = player
                .filter(|p| !s.search_said && unsearched(p, &s.searched))
                .map(|_| crate::things::search_line(s.names.language));
            let light = match player {
                Some(State::Player { light, .. }) => *light,
                _ => None,
            };
            TableEvent::Situation {
                search,
                light,
                situation: situation.map(Box::new),
                positions: player
                    .and_then(|p| positions_of(p, &s.names, &s.came))
                    .map(Box::new),
                road,
                death_saves: down
                    .map(|d| crate::tools::value(&d.death_saves))
                    .and_then(|v| serde_json::from_value(v).ok()),
                place: place.map(Box::new),
                map: map.map(Box::new),
            }
        });
        self.show(event);
        Ok(())
    }

    /// A foe alone of its kind is named without its number from here on (Stas, 2026-12-05).
    fn see_standing(&self, state: Option<&State>) {
        if let Some(State::Player { others, .. }) = state {
            let up: Vec<Handle> = others
                .iter()
                .filter(|c| c.health != nat20_api_contract::HealthBand::Down)
                .map(|c| c.handle.clone())
                .collect();
            self.table(|s| s.names.seeing(&up));
        }
    }

    /// The human's own view of the state.
    pub(super) async fn human_state(&self) -> Result<Option<State>, WakeError> {
        let human = self.human()?;
        let r = self.observed(&human.0, json!({"cmd": "get_state"})).await?;
        Ok(match r.result {
            Some(CommandResult::GetState { mut state }) => {
                // The engine keeps a companion who went their own way where they last stood; the
                // human no longer sees them (AGT-195).
                if let State::Player { others, .. } = &mut state {
                    self.table(|s| others.retain(|c| !s.is_away(&c.handle)));
                }
                Some(state)
            }
            _ => None,
        })
    }

    /// The human's own sheet (owner view).
    pub(super) async fn human_sheet(&self) -> Result<Option<Sheet>, WakeError> {
        let human = self.human()?;
        let r = self
            .request(&human.0, json!({"cmd": "get_sheet", "actor": human}))
            .await?;
        Ok(sheet_of(r.result))
    }

    /// Says what the hero has just learned of another creature (CON-113): the engine puts it on
    /// their sheet alone, so no event tells it. A Divine Sense says
    /// all it finds as it begins, or that it finds nobody.
    pub(super) fn tell_revealed(&self, sheet: &Sheet, seq: u64) {
        let senses = revealed_lines::senses(sheet);
        let (news, begun) = self.st(|st| {
            let begun = senses && !st.senses_told;
            st.senses_told = senses;
            if begun {
                st.revealed_told.retain(|r| r.creature_type.is_none());
            }
            (
                revealed_lines::news(&mut st.revealed_told, &sheet.revealed),
                begun,
            )
        });
        let mut lines = self.table(|s| revealed_lines::learned_lines(&news, &s.names));
        let nobody = sheet.revealed.iter().all(|r| r.creature_type.is_none());
        if begun && nobody {
            lines.push(revealed_lines::nobody_sensed(self.language()));
        }
        for text in lines {
            self.show(TableEvent::Engine {
                text,
                seq,
                roll: None,
                own: Some(true),
                event: None,
                names: None,
            });
        }
    }

    /// A new scene: a handle told of in the last one may be another creature here.
    pub(super) fn forget_quarries(&self) {
        self.st(|st| {
            st.revealed_told.clear();
            st.senses_told = false;
        });
    }

    /// Shows the human's numbered options: their own `legal_actions` and state, projected for them.
    pub(super) async fn offer_choices(&self, combat: bool) -> Result<(), WakeError> {
        let human = self.human()?;
        let listed = self
            .observed(&human.0, json!({"cmd": "legal_actions", "actor": human}))
            .await?;
        let state = if combat || self.situation || self.campaign.is_some() {
            self.human_state().await?
        } else {
            None
        };
        let error = listed.error.clone();
        let Some(listing) = Listed::of(listed.result).filter(|_| listed.ok) else {
            self.no_options(error);
            return Ok(());
        };
        self.see_standing(state.as_ref());
        let mut top = self.listed_choices(&human, &listing, state.as_ref(), combat);
        let read = self
            .observed(&human.0, json!({"cmd": "get_sheet", "actor": human}))
            .await?;
        let sheet = sheet_of(read.result);
        if let Some(sheet) = &sheet {
            mark_strong_side(&mut top, sheet, self.words());
            self.tell_revealed(sheet, read.log_head);
        }
        let sources = sheet
            .as_ref()
            .map(|s| s.condition_sources.clone())
            .unwrap_or_default();
        self.st(|st| st.hero_sources = sources);
        if combat {
            self.offer_to_spare(&mut top).await?;
        } else {
            top.extend(self.level_up_choice(sheet.as_ref(), top.len() + 1));
            top.extend(self.prepare_spells_choice(sheet.as_ref(), top.len() + 1));
        }
        let data = self.table(|s| {
            let unavailable = unavailable_of(
                &listing.unavailable,
                listing.budget.as_ref(),
                &s.names,
                sheet.as_ref(),
            );
            ListData {
                unavailable: (!unavailable.is_empty()).then_some(unavailable),
                uses: sheet.as_ref().map(|sheet| uses_of(sheet, &s.names)),
            }
        });
        let budget = listing.budget.clone();
        self.st(|st| {
            st.top = top;
            st.back_on_top();
            st.list_data = data;
            st.last_options = Some(listing.clone());
        });
        if let Some(state) = state {
            self.show_situation(Some(state), Some(&listing.options))
                .await?;
        }
        self.show(self.top_options(budget));
        Ok(())
    }

    /// The engine listed nothing for the human: the lists are cleared, and the screen says why.
    fn no_options(&self, error: Option<ApiError>) {
        self.st(LoopState::clear_lists);
        let w = self.words();
        let text = match error {
            Some(e) if self.language() == Language::En => e.message,
            _ => w.no_options().into(),
        };
        self.info(w.options(), &text);
    }

    /// The numbered choices of the engine's listing, with the road's out of a fight.
    fn listed_choices(
        &self,
        human: &Handle,
        listing: &Listed,
        state: Option<&State>,
        combat: bool,
    ) -> Vec<Choice> {
        // At full Hit Points on the road (their own sheet) healing has no use (AGT-114).
        let rested =
            !combat && matches!(state, Some(State::Player { me, .. }) if me.hp >= me.hp_max);
        let w = self.words();
        let kinds = match state {
            Some(State::Player { scene_id, .. }) => scene_id
                .as_ref()
                .and_then(|id| self.pictures.get(id))
                .map(|place| &place.anchors),
            _ => None,
        };
        self.table(|s| {
            let talk = SeatTalk {
                words: w,
                names: &s.names,
                down: &[],
            };
            let shown_state = state.filter(|_| combat);
            let mut top = build_choices(
                &listing.listing(human),
                shown_state,
                combat,
                kinds,
                talk,
                rested,
            );
            // Out of a fight, whoever may drive the caravan can move it on or end the day (AGT-80).
            if let (
                false,
                Some(State::Player {
                    world: Some(world), ..
                }),
            ) = (combat, state)
            {
                let first = u32::try_from(top.len() + 1).unwrap_or(u32::MAX);
                let road = road_choices(world, first, Some(human), talk);
                if !road.is_empty() {
                    s.scout_offered = true;
                }
                top.extend(road);
            }
            top
        })
    }

    /// Foes ready to give up are the human's to spare, as the first move of the turn (AGT-30).
    async fn offer_to_spare(&self, top: &mut Vec<Choice>) -> Result<(), WakeError> {
        let handles = self.surrendering().await?;
        if handles.is_empty() {
            return Ok(());
        }
        let list = self.table(|s| s.names.list(&handles));
        let spare = Choice {
            act: Some(ChoiceAct::AcceptSurrender { handles }),
            about: Some(about_id("accept_surrender")),
            ..choice(0, self.words().accept_surrender(&list))
        };
        top.insert(0, spare);
        for (i, c) in top.iter_mut().enumerate() {
            c.number = u32::try_from(i + 1).unwrap_or(u32::MAX);
        }
        Ok(())
    }

    /// The line that opens a new level, numbered `number`, once the sheet's experience allows it.
    fn level_up_choice(&self, sheet: Option<&Sheet>, number: usize) -> Option<Choice> {
        let sheet = sheet?;
        sheet.xp.as_ref().filter(|xp| xp.can_level_up)?;
        let level = i64::from(sheet.level.unwrap_or(0)) + 1;
        Some(Choice {
            act: Some(ChoiceAct::LevelUp {}),
            about: Some(about_id("level_up")),
            ..choice(
                u32::try_from(number).unwrap_or(u32::MAX),
                self.words().level_up_line(level),
            )
        })
    }

    /// The line that opens the morning's change of ready spells, numbered `number`, while the sheet
    /// says there is one (API-111).
    fn prepare_spells_choice(&self, sheet: Option<&Sheet>, number: usize) -> Option<Choice> {
        sheet.filter(|s| s.can_change_spells)?;
        Some(Choice {
            act: Some(ChoiceAct::PrepareSpells {}),
            about: Some(about_id("prepare_spells")),
            ..choice(
                u32::try_from(number).unwrap_or(u32::MAX),
                self.words().prepare_spells_line().into(),
            )
        })
    }

    /// The creatures the running fight's surrender would spare now, from the DM view.
    async fn surrendering(&self) -> Result<Vec<Handle>, WakeError> {
        let Some(State::Dm { encounters, .. }) = self.dm_state().await? else {
            return Ok(Vec::new());
        };
        Ok(encounters
            .into_iter()
            .find(|e| e.running && e.surrender_available)
            .map(|e| e.surrendering)
            .unwrap_or_default())
    }
}

/// A numbered line with only its label.
fn choice(number: u32, label: String) -> Choice {
    Choice {
        number,
        label,
        ..blank()
    }
}

/// A follow-up pick on screen: how it is headed, and its lines.
#[derive(Serialize, Deserialize)]
pub(super) struct OpenPick {
    head: ChoicePick,
    choices: Vec<Choice>,
}

impl OpenPick {
    /// `choices` under `title`, with nothing else.
    fn titled(title: String, choices: Vec<Choice>) -> Self {
        let head = ChoicePick {
            title,
            back: None,
            note: None,
        };
        Self { head, choices }
    }

    fn event(&self) -> TableEvent {
        TableEvent::Options {
            title: Some(self.head.title.clone()),
            back: self.head.back.clone(),
            note: self.head.note.clone(),
            lines: choice_lines(&self.choices),
            choices: self.choices.clone(),
            budget: None,
            preset: None,
            unavailable: None,
            uses: None,
            card: None,
        }
    }
}

/// The sheet in a `get_sheet` result.
pub(super) fn sheet_of(result: Option<CommandResult>) -> Option<Sheet> {
    match result {
        Some(CommandResult::GetSheet { sheet }) => Some(sheet),
        _ => None,
    }
}

/// Handles as one comma-separated line.
fn joined(handles: &[Handle]) -> String {
    handles
        .iter()
        .map(|h| h.0.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

impl LoopState {
    /// Whether the turn's own list is on screen, not a follow-up pick.
    pub(super) fn on_top(&self) -> bool {
        self.picks.is_empty()
    }

    /// The lines on screen.
    pub(super) fn shown(&self) -> &[Choice] {
        self.picks.last().map_or(&self.top, |pick| &pick.choices)
    }

    /// Shows the turn's own list again.
    fn back_on_top(&mut self) {
        self.picks.clear();
    }

    /// Forgets the human's lists.
    pub(super) fn clear_lists(&mut self) {
        self.top.clear();
        self.picks.clear();
        self.list_data = ListData::default();
    }
}

/// Holds the lines from the end of `human`'s turn, or the fight's end, for the DM's narration.
fn turn_over(human: &Handle) -> HoldFn {
    let human = human.clone();
    Arc::new(move |e: &Event| match &e.kind {
        EventKind::CombatOver { .. } => true,
        EventKind::TurnEnd { actor, .. } => actor == &human,
        _ => false,
    })
}

/// Whether a fallen foe lies in the human's place, out of a fight, that the human has not
/// searched (CON-58, nat20-app `docs/inventory-design.md` §4.2): dead or at 0 Hit Points. A
/// foe that surrendered and stands is not offered: the player can still say it in words.
fn unsearched(
    state: &State,
    searched: &std::collections::HashSet<nat20_api_contract::Handle>,
) -> bool {
    let State::Player { others, round, .. } = state else {
        return false;
    };
    if round.is_some_and(|r| r > 0) {
        return false;
    }
    others.iter().any(|c| {
        c.side == nat20_api_contract::Side::Hostile
            && c.health == nat20_api_contract::HealthBand::Down
            && !searched.contains(&c.handle)
    })
}

/// The pick an offer puts before the human: its title and its two lines.
fn offer_pick(
    w: crate::words::Seat,
    terms: &Terms,
    rest: bool,
    list: &str,
) -> (String, Vec<Choice>) {
    let (title, accept, refuse) = match terms {
        Terms::Deal(_) => (w.terms().to_owned(), w.accept_terms().into(), w.fight_on()),
        // The fight goes on either way, so each line says what becomes of this foe.
        Terms::Yield(_) if rest => {
            let title = format!("{}: {list}", w.surrender());
            (title, w.spare_and_fight().into(), w.no_quarter())
        }
        _ => (
            w.surrender().to_owned(),
            w.accept_surrender(list),
            w.fight_on(),
        ),
    };
    (title, vec![choice(1, accept), choice(2, refuse.into())])
}

#[cfg(test)]
mod tests {
    use nat20_seat_contract::GoPurpose;

    use super::*;
    use crate::agents::Seat;
    use crate::engine::GameEngine;
    use crate::scripted::{ScriptedSeat, SeatPolicy, TrailDm};
    use crate::state::{GameState, TableOptions};
    use crate::table_loop::LoopOptions;

    /// The Mill's yard fight on the human's first turn, the human next to goblin 3 and the one
    /// friend at the gate, with its place record's kinds.
    async fn yard_turn() -> (Arc<TableLoop>, Arc<ScriptedSeat>) {
        let dir = crate::pack::studio().join("scenarios/the_silent_mill");
        let engine = GameEngine::start("table", &dir, Some(1))
            .await
            .expect("the engine");
        let mut options = TableOptions::new(Arc::new(engine), Some(Handle("bren".into())), vec![]);
        options.seated = true;
        let (game, _emits) = GameState::new(options);
        let seat = Arc::new(ScriptedSeat::new("bren", vec![], SeatPolicy::Pass, &[]));
        let mut lo = LoopOptions::new(
            game,
            Arc::new(TrailDm::default()),
            vec![],
            Some(seat.clone() as Arc<dyn Seat>),
        );
        let adventure = &crate::pack::read::read_pack(&dir)
            .expect("the pack")
            .adventure;
        lo.pictures =
            crate::pack::pick::read_scene_pictures(&dir, adventure, false).expect("the places");
        let table = TableLoop::new(lo);
        for command in [
            json!({"cmd": "load_scene", "scene_id": "s1_village_green"}),
            json!({"cmd": "load_scene", "scene_id": "s3_mill_yard", "party": ["bren", "torva"]}),
            json!({"cmd": "move", "actor": "bren", "to": {"kind": "creature", "handle": "goblin_3"}}),
            json!({"cmd": "start_combat", "encounter_id": "yard_fight"}),
        ] {
            let answer = table.observed("dm", command).await.expect("the yard");
            assert!(answer.ok, "{answer:?}");
        }
        for _ in 0..40 {
            let command = match table.awaiting() {
                Awaiting::Action { actor, .. } if actor.0 == "bren" => break,
                Awaiting::Action { actor, prompt_id } => {
                    json!({"cmd": "end_turn", "actor": actor, "prompt_id": prompt_id})
                }
                other => panic!("the fight waits for {other:?}"),
            };
            let answer = table.observed("dm", command).await.expect("a turn");
            assert!(answer.ok, "{answer:?}");
        }
        (table, seat)
    }

    /// The number of the first line on screen that `wanted` picks out.
    fn number(table: &TableLoop, wanted: impl Fn(&Choice) -> bool) -> u32 {
        table
            .st(|st| st.shown().iter().find(|c| wanted(c)).map(|c| c.number))
            .expect("the line on the list")
    }

    fn goes(choice: &Choice, purpose: GoPurpose) -> bool {
        choice.go.as_ref().is_some_and(|go| go.purpose == purpose)
    }

    /// "Go" asks what for, then where, and `back` leaves one step at a time (CON-111). The picks
    /// the window is shown are the ones `contract/seat/go-tape.jsonl` holds.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn go_asks_what_for_then_where_and_back_goes_one_step_up() {
        let (table, _seat) = yard_turn().await;
        table.offer_choices(true).await.expect("the options");
        let title = || table.st(|st| st.picks.last().map(|p| p.head.title.clone()));
        let go = number(&table, |c| c.pick.is_some());
        assert!(table.pick_choice(go).is_none());
        let what_for = table.st(|st| st.picks.last().map(OpenPick::event));
        let foe = number(&table, |c| goes(c, GoPurpose::Foe));
        assert!(table.pick_choice(foe).is_none());
        let which = table.st(|st| st.picks.last().map(OpenPick::event));
        assert_eq!(title().as_deref(), Some("Which one?"));

        let tape = include_str!("../../../../contract/seat/go-tape.jsonl");
        let told: Vec<Value> = tape
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("a tape line"))
            .filter(|line| line["event"]["kind"] == "options")
            .map(|line| line["event"].clone())
            .collect();
        let shown = [&what_for, &which, &what_for].map(|e| json!(e));
        assert_eq!(told, shown);

        table.back(true);
        assert_eq!(title().as_deref(), Some("Go. What for?"));
        table.back(true);
        assert!(table.st(|st| st.on_top()));
    }

    /// "Step back safely" is one number for two decisions: the Disengage, then the walk, so the
    /// goblin beside the human gets no blow in the back (CON-111).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn stepping_back_disengages_and_then_walks() {
        let (table, _seat) = yard_turn().await;
        table.offer_choices(true).await.expect("the options");
        table.pick_choice(number(&table, |c| c.pick.is_some()));
        let back = number(&table, |c| goes(c, GoPurpose::StepBack));
        let (act, _) = table
            .pick_choice(back)
            .expect("one place, so it goes at once");
        assert!(matches!(act, ChoiceAct::DisengageMove { .. }), "{act:?}");
        let outcome = table.human_act(&act).await.expect("the walk");
        assert!(outcome.ok, "{outcome:?}");
        assert!(
            outcome.text.starts_with("disengaged, moved ") && !outcome.text.contains("provoked"),
            "{outcome:?}"
        );
        assert!(matches!(table.awaiting(), Awaiting::Action { actor, .. } if actor.0 == "bren"));
    }
}
