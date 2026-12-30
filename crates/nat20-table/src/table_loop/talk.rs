//! The loop out of combat (TS `loop.ts`): the explore round, the AI players' talk round on the
//! floor (party talk §4, decisions 0039, 0040, 0049, 0050) and the actions the DM grants.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use nat20_api_contract::Handle;
use nat20_seat_contract::{HumanPrompt, PlayerIntent};
use serde_json::json;

use super::{TableLoop, TalkRound, Woke, hand_kind, ms_since, waiting_line};
use crate::agents::player::declaration;
use crate::agents::{PlayerWake, WakeError};
use crate::briefing::BriefingLine;
use crate::floor::{
    Address, Hand, HandedOff, NamingLine, closing_question, hand_answer, hand_off, named_in,
    speaking_order,
};
use crate::state::{About, StopKind};
use crate::transcript::{DmWake, FallbackCause, RecordKind};

impl TableLoop {
    /// One round out of combat (spec §3.3): the human, the AI players' declarations, the DM.
    pub(super) async fn explore_round(self: &Arc<Self>) -> Result<(), WakeError> {
        let human = self.table(|s| s.human.clone());
        self.st(|st| st.explore_rounds += 1);
        let head = self.log_head();
        match human {
            Some(human) => self.explore_round_body(&human).await?,
            None => self.ai_round().await?,
        }
        self.st(|st| {
            if st.journey_end == Some(super::JourneyEnd::LastTurn) {
                st.journey_end = Some(super::JourneyEnd::Closing);
            }
        });
        // Out of combat the engine logs no turn bookkeeping, so a round that left the log as it
        // was changed nothing (M7 design §3.1).
        self.talk_still(self.log_head() == head);
        Ok(())
    }

    /// Counts a round out of combat that left the engine's log as it was (`same`), and stops an
    /// all-AI run as stalled at `stall_rounds` of them in a row. A human's table plays on: a long
    /// talk is their game, never a stall (AGT-207).
    pub(super) fn talk_still(&self, same: bool) {
        let quiet = self.st(|st| {
            st.quiet_rounds = if same { st.quiet_rounds + 1 } else { 0 };
            st.quiet_rounds
        });
        if self.stall_rounds == 0
            || quiet < self.stall_rounds
            || self.ended()
            || self.table(|s| s.human.is_some())
        {
            return;
        }
        let why = format!("stalled: {quiet} explore rounds in a row changed nothing in the engine");
        self.end(&why, Some(StopKind::Stalled));
    }

    /// A round out of combat at a table with no human (AGT-40).
    async fn ai_round(self: &Arc<Self>) -> Result<(), WakeError> {
        self.game.flush().await?;
        self.table_turn("", BriefingLine::TableTurnNoHuman).await
    }

    /// The rest of a round out of combat after `line`: the talk round, the DM's `ask` and the
    /// actions it granted.
    async fn table_turn(self: &Arc<Self>, line: &str, ask: BriefingLine) -> Result<(), WakeError> {
        self.talk_round(line).await?;
        let mut lines = vec![ask];
        lines.extend(self.st(|st| waiting_line(&st.carried)));
        self.wake_dm(DmWake::TableTurn, None, lines).await?;
        self.granted_actions().await?;
        self.settle().await
    }

    /// Words that name a line on screen are that line: its own text typed out, or its number
    /// while the DM's question is open.
    fn typed_option(&self, intent: PlayerIntent) -> PlayerIntent {
        let PlayerIntent::Text { text, .. } = &intent else {
            return intent;
        };
        let text = str::trim(text).trim_end_matches(['.', '!']).to_lowercase();
        let question = self.table(|s| s.question.is_some());
        let line = self.st(|st| {
            let by_number =
                (question && !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()))
                    .then(|| text.parse::<u32>().ok())
                    .flatten()
                    .and_then(|n| st.shown().iter().find(|c| c.number == n));
            let by_label = st.shown().iter().find(|c| c.label.to_lowercase() == text);
            by_number.or(by_label).map(|c| c.number)
        });
        match line {
            Some(number) => PlayerIntent::Option { number },
            None => intent,
        }
    }

    async fn explore_round_body(self: &Arc<Self>, human: &Handle) -> Result<(), WakeError> {
        self.game.flush().await?;
        self.st(super::LoopState::clear_lists);
        self.answer_the_close(human).await?;
        let line;
        loop {
            let prompt = if self.table(|s| s.question.is_some()) {
                HumanPrompt::Answer {}
            } else if !self.st(|st| st.on_top()) {
                HumanPrompt::Pick {}
            } else {
                HumanPrompt::Explore {}
            };
            let Some(asked) = self.ask(prompt).await? else {
                return Ok(());
            };
            match self.typed_option(asked) {
                PlayerIntent::Text { text, .. } => {
                    self.table(|s| s.question = None);
                    self.game.declare(&human.0, &text).await?;
                    line = text;
                    break;
                }
                PlayerIntent::Back {} => self.back(false),
                PlayerIntent::Option { number } => {
                    if self.st(|st| st.top.is_empty()) {
                        self.offer_choices(false).await?;
                    }
                    let Some((act, label)) = self.pick_choice(number) else {
                        continue;
                    };
                    let outcome = self.human_act(&act).await?;
                    if !outcome.ok {
                        self.human_rejected(&outcome, Some(&act));
                        continue;
                    }
                    self.table(|s| {
                        s.question = None;
                        let h = &human.0;
                        s.log(
                            RecordKind::Intent,
                            &format!("{h} picked: {label}"),
                            h,
                            About::default(),
                        );
                        s.tell_dm(&format!("{h} took an option: {label}"));
                    });
                    // The road's own lines move the day on; a level-up and a change of
                    // spells ask their own choices next.
                    use nat20_seat_contract::ChoiceAct;
                    if matches!(
                        act,
                        ChoiceAct::Travel { .. }
                            | ChoiceAct::RestNight { .. }
                            | ChoiceAct::LevelUp {}
                            | ChoiceAct::PrepareSpells {}
                    ) {
                        return Ok(());
                    }
                    line = label;
                    break;
                }
                _ => {
                    let w = self.words();
                    self.info(w.nothing_to_react(), w.say_or_options());
                }
            }
        }
        self.table_turn(&line, BriefingLine::TableTurn).await
    }

    /// The companions the Narrator's last line asks by name in its closing question answer before
    /// the human is asked for a line, so nobody has to speak for them (decision 0162). What they
    /// set out to do still waits for the human's move and the Narrator, as every declaration
    /// does. A question that names the human's character too is the human's to answer first.
    async fn answer_the_close(&self, human: &Handle) -> Result<(), WakeError> {
        let asked = self.table(|s| {
            if s.question.is_some() {
                return Vec::new();
            }
            let mut players = self.handles();
            players.retain(|h| !s.is_away(h));
            players.push(human.clone());
            let Some(told) = s.last_narration() else {
                return Vec::new();
            };
            let Some((before, question)) = closing_question(told) else {
                return Vec::new();
            };
            let line = NamingLine {
                text: question.into(),
                address_only: true,
            };
            let asked = named_in(&[line], &players, &self.names);
            if asked.is_empty() || asked.contains(human) {
                return Vec::new();
            }
            // Answered now, the question names nobody again in the talk round after the human.
            *told = before.to_string();
            asked
        });
        if !asked.is_empty() {
            // Who spoke in the last round no longer matters: this answer must reach the screen.
            self.table(crate::state::TableState::begin_talk);
        }
        for handle in asked {
            if self.ended() {
                break;
            }
            self.table(|s| s.reset_retries(&handle.0));
            self.take_floor(&handle, BriefingLine::FloorAsked).await?;
        }
        Ok(())
    }

    /// The AI players' part of a round out of combat (step 3; party talk §4.2, §4.3, decisions
    /// 0039, 0049): the named have the floor first, every other one answers a hand wake meanwhile,
    /// then every raised hand is heard, one at a time: the round's first line as it came with the
    /// hand (decision 0167), the others on the floor. A line spoken to a companion hands it the
    /// floor next, once a round (§4.4, decision 0040).
    async fn talk_round(self: &Arc<Self>, human_line: &str) -> Result<(), WakeError> {
        let started = Instant::now();
        // Whoever went their own way has no floor (AGT-195).
        let mut handles = self.handles();
        self.table(|s| handles.retain(|h| !s.is_away(h)));
        // The DM's narration names the characters it tells about; only one it speaks to counts.
        let narrations = self.table(|s| s.take_narrations());
        // A table with no AI player has no talk round, and the report counts none.
        if handles.is_empty() {
            return Ok(());
        }
        self.table(|s| {
            s.begin_talk();
            for h in &handles {
                s.reset_retries(&h.0);
            }
        });
        let (named, by_name) = self.named_first(human_line, narrations, &handles);
        self.st(|st| st.carried.clear());
        let raising: Vec<Handle> = handles
            .iter()
            .filter(|h| !named.contains(h))
            .cloned()
            .collect();
        let mut had_floor: Vec<Handle> = Vec::new();
        let (named_addresses, mut floor_wakes, hands) =
            self.open_talk(&named, &by_name, &raising).await?;
        had_floor.extend(named.iter().take(floor_wakes as usize).cloned());
        for (handle, hand) in &hands {
            if let Hand::Act { intent, .. } = hand
                && !self.ended()
            {
                self.declare_for(handle, Woke::Said(Some(intent.clone())))
                    .await?;
            }
        }
        let hand_map: HashMap<Handle, Hand> = hands.iter().cloned().collect();
        let round = i64::try_from(self.st(|st| st.talk_rounds.len())).unwrap_or(0);
        // Lines spoken to a companion on the floor may hand it the floor next (§4.4).
        let mut queue = speaking_order(&hand_map, &handles, round);
        let mut handed_wake: Option<Handle> = None;
        let mut hand_lines = 0;
        let mut talk = Talk::default();
        let mut first_addresses = named_addresses;
        first_addresses.extend(self.table(|s| s.take_addresses()));
        talk.heard(first_addresses, &mut queue, &handles);
        while !queue.is_empty() && !self.ended() {
            let handle = queue.remove(0);
            had_floor.push(handle.clone());
            let handed = talk.pending.take_if(|p| p.to == handle);
            if handed.is_some() {
                handed_wake = Some(handle.clone());
            }
            // A line was written before anybody spoke: once somebody has, its player hears them
            // first, and says it or drops it.
            let spoken = self.table(|s| !s.talk_so_far().spoke.is_empty());
            let ready = hand_map.get(&handle).filter(|_| !spoken);
            if self.say_from_hand(&handle, ready).await? {
                hand_lines += 1;
            } else {
                floor_wakes += 1;
                self.take_raised_floor(&handle, handed).await?;
            }
            let taken = self.table(|s| s.take_addresses());
            talk.heard(taken, &mut queue, &handles);
        }
        let carried = talk.carried;
        self.st(|st| st.carried = carried.clone());
        // Only a table that ended mid-round leaves a named player or a raised hand without the floor.
        let lapsed: Vec<Handle> = named
            .iter()
            .chain(&speaking_order(&hand_map, &handles, round))
            .filter(|h| !had_floor.contains(h))
            .cloned()
            .collect();
        self.log_lapsed(&lapsed);
        let so_far = self.table(|s| s.talk_so_far());
        let silent = handles
            .iter()
            .filter(|h| !so_far.spoke.contains(h) && !so_far.declared.contains(h))
            .cloned()
            .collect();
        let wall_ms = ms_since(started);
        self.st(|st| {
            st.talk_rounds.push(TalkRound {
                named,
                hands: hands
                    .iter()
                    .map(|(h, hand)| (h.clone(), hand_kind(hand)))
                    .collect(),
                floor_wakes,
                hand_lines,
                lapsed,
                handed_to: handed_wake,
                carried: carried.into_iter().map(|(h, _)| h).collect(),
                spoke: so_far.spoke,
                declared: so_far.declared,
                silent,
                first_line_ms: so_far.first_line_ms,
                wall_ms,
            })
        });
        Ok(())
    }

    /// The first part of a talk round: the named speak one at a time while every other one answers
    /// a hand wake. Returns the lines spoken to a companion, how many of the named were woken, and
    /// the hands.
    async fn open_talk(
        self: &Arc<Self>,
        named: &[Handle],
        by_name: &[Handle],
        raising: &[Handle],
    ) -> Result<(Vec<Address>, u32, Vec<(Handle, Hand)>), WakeError> {
        // Every hand wake's brief is built before any wake runs.
        let mut asks = Vec::new();
        for handle in raising {
            asks.push(
                self.player_briefing(handle, [BriefingLine::RaiseHand])
                    .await?,
            );
        }
        let hands_up =
            futures_util::future::join_all(raising.iter().zip(&asks).map(|(handle, ask)| {
                let agent = self.agent(handle).expect("a seat");
                let tools = self.hand_tools.get(handle).cloned();
                self.wake_player(agent, PlayerWake::Hand, ask, tools)
            }));
        let named_first = self.hear_named(named, by_name);
        let (first, answers) = futures_util::future::join(named_first, hands_up).await;
        let (addresses, named_wakes) = first?;
        Ok((addresses, named_wakes, self.read_hands(raising, answers)?))
    }

    /// The table ended before `lapsed` had the floor.
    fn log_lapsed(&self, lapsed: &[Handle]) {
        for handle in lapsed {
            self.log(
                RecordKind::Hand,
                "lapsed: the table ended before its floor",
                &handle.0,
                About::default(),
            );
        }
    }

    /// Who has the floor before any hand is raised: the players the lines name, whoever a
    /// companion's line still waits on, and whoever was just spoken to. The second list is those
    /// the lines name.
    fn named_first(
        &self,
        human_line: &str,
        narrations: Vec<String>,
        handles: &[Handle],
    ) -> (Vec<Handle>, Vec<Handle>) {
        let mut lines = vec![NamingLine {
            text: human_line.into(),
            address_only: false,
        }];
        lines.extend(narrations.into_iter().map(|text| NamingLine {
            text,
            address_only: true,
        }));
        let by_name = named_in(&lines, handles, &self.names);
        let addresses = self.table(|s| s.take_addresses());
        let carried_before: Vec<Handle> =
            self.st(|st| st.carried.iter().map(|(h, _)| h.clone()).collect());
        let carried_before = carried_before.into_iter().filter(|h| handles.contains(h));
        let carried_before: Vec<Handle> = carried_before.collect();
        let mut named: Vec<Handle> = Vec::new();
        let first = hand_off(&addresses, &[], handles, true).carried;
        for h in by_name.iter().chain(&carried_before).chain(&first) {
            if !named.contains(h) {
                named.push(h.clone());
            }
        }
        (named, by_name)
    }

    /// The named players' turns on the floor, one at a time. Returns the lines spoken to a
    /// companion who has had no floor since, and how many players were woken.
    async fn hear_named(
        self: &Arc<Self>,
        named: &[Handle],
        by_name: &[Handle],
    ) -> Result<(Vec<Address>, u32), WakeError> {
        let mut addresses: Vec<Address> = Vec::new();
        let mut wakes = 0;
        for (i, handle) in named.iter().enumerate() {
            if self.ended() {
                break;
            }
            wakes += 1;
            let ask = if by_name.contains(handle) {
                BriefingLine::FloorNamed
            } else {
                BriefingLine::FloorUnanswered
            };
            self.take_floor(handle, ask).await?;
            let taken = self.table(|s| s.take_addresses());
            addresses.extend(taken.into_iter().filter(|a| heard_by_now(named, i, &a.to)));
        }
        Ok((addresses, wakes))
    }

    /// The raised hands as the players answered, each kept in the transcript.
    fn read_hands(
        &self,
        raising: &[Handle],
        answers: Vec<Result<Woke, WakeError>>,
    ) -> Result<Vec<(Handle, Hand)>, WakeError> {
        let mut hands: Vec<(Handle, Hand)> = Vec::new();
        for (handle, answer) in raising.iter().zip(answers) {
            let hand = match answer? {
                Woke::Said(Some(text)) => hand_answer(&text),
                Woke::Said(None) => Hand::Unread {
                    text: String::new(),
                },
                Woke::Failed => Hand::Unread {
                    text: "(the wake failed)".into(),
                },
            };
            let said = match &hand {
                Hand::Unread { text } => text.clone(),
                Hand::Act { intent, why } => [intent.as_str(), why.as_str()]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" / "),
                Hand::Speak { line } => line.as_ref().map(|l| l.text.clone()).unwrap_or_default(),
                Hand::Both { line, deed } => line
                    .iter()
                    .map(|l| l.text.as_str())
                    .chain([deed.as_str()])
                    .collect::<Vec<_>>()
                    .join(" / "),
                Hand::Pass { why } => why.clone(),
            };
            let word = hand_kind(&hand).to_uppercase();
            self.table(|s| s.log_hand(&handle.0, &word, &said));
            hands.push((handle.clone(), hand));
        }
        Ok(hands)
    }

    /// Says the line a raised hand came with and declares its deed, with no wake (decision 0167).
    /// False when there is no line, or the table refused it: then the player has the floor.
    async fn say_from_hand(&self, handle: &Handle, hand: Option<&Hand>) -> Result<bool, WakeError> {
        let Some((line, deed)) = hand.and_then(Hand::ready) else {
            return Ok(false);
        };
        // A player may write a companion's name for their handle, in any of its forms.
        let to = line.to.as_deref().map(|to| {
            let is_theirs = |form: &String| form.to_lowercase() == to.to_lowercase();
            let mut party = self.names.iter();
            let companion = party.find(|(_, forms)| forms.iter().any(is_theirs));
            companion.map_or(to, |(handle, _)| handle.0.as_str())
        });
        let said = self.game.speak(&handle.0, &line.text, to, false).await?;
        if said.ok {
            self.declare_for(handle, Woke::Said(deed.and_then(declaration)))
                .await?;
        }
        Ok(said.ok)
    }

    /// The floor for a raised hand, or for the companion a line was `handed` to.
    async fn take_raised_floor(
        self: &Arc<Self>,
        handle: &Handle,
        handed: Option<HandedOff>,
    ) -> Result<(), WakeError> {
        let ask = match handed {
            None => BriefingLine::FloorRaised,
            Some(h) if h.raised => BriefingLine::FloorSpokenToAndRaised { by: h.from.0 },
            Some(h) => BriefingLine::FloorSpokenTo { by: h.from.0 },
        };
        self.take_floor(handle, ask).await
    }

    /// Whether this is an AI player's first floor since the night, and the morning lets them change
    /// the spells they have ready: they are told so once (API-111).
    pub(super) async fn may_change_spells(&self, handle: &Handle) -> Result<bool, WakeError> {
        if !self.st(|st| st.slept.remove(handle)) {
            return Ok(false);
        }
        let read = self
            .request(&handle.0, json!({"cmd": "get_sheet", "actor": handle}))
            .await?;
        Ok(super::human::sheet_of(read.result).is_some_and(|sheet| sheet.can_change_spells))
    }

    /// An AI player has the floor: one declare wake, its line heard at once, its intent declared.
    async fn take_floor(&self, handle: &Handle, ask: BriefingLine) -> Result<(), WakeError> {
        let morning = self.may_change_spells(handle).await?;
        let lines = morning.then_some(BriefingLine::MorningSpells);
        let briefing = self
            .player_briefing(handle, lines.into_iter().chain([ask]))
            .await?;
        let agent = self.agent(handle).expect("a seat");
        let declared = self
            .wake_player(agent, PlayerWake::Declare, &briefing, None)
            .await?;
        self.declare_for(handle, declared).await
    }

    /// Declares what an AI player sets out to do. A refused declaration goes back to its player,
    /// who declares again while it has retries (spec §6).
    async fn declare_for(&self, handle: &Handle, mut intent: Woke) -> Result<(), WakeError> {
        while let Some(text) = intent
            .text()
            .map(|t| str::trim(t).to_string())
            .filter(|t| !t.is_empty())
        {
            if self.ended() {
                break;
            }
            let outcome = self.game.declare(&handle.0, &text).await?;
            if outcome.ok {
                return Ok(());
            }
            if outcome.retryable != Some(true) {
                let line = format!("{}'s declaration is dropped: {}", handle.0, outcome.text);
                self.fell_back(self.cause_of(&handle.0), &line, &handle.0);
                return Ok(());
            }
            let briefing = self
                .player_briefing(
                    handle,
                    [BriefingLine::DeclareAgain {
                        refusal: outcome.text,
                    }],
                )
                .await?;
            let agent = self.agent(handle).expect("a seat");
            intent = self
                .wake_player(agent, PlayerWake::Declare, &briefing, None)
                .await?;
        }
        // A wake that spent its retries on refusals and then passed still fell back.
        if !self.ended() && self.table(|s| s.exhausted(&handle.0)) {
            let line = format!("{}'s declaration is dropped", handle.0);
            self.fell_back(FallbackCause::Retries, &line, &handle.0);
        }
        Ok(())
    }

    /// AI players the DM granted an action take it now, one after another (step 4).
    async fn granted_actions(self: &Arc<Self>) -> Result<(), WakeError> {
        let mut acted = false;
        for agent in &self.agents {
            let handle = agent.handle().clone();
            if !self.table(|s| s.grants.contains(&handle)) {
                continue;
            }
            if self.ended() {
                return Ok(());
            }
            self.table(|s| s.reset_retries(&handle.0));
            let options = self.tools[&handle].legal_actions(agent.described()).await?;
            let before = self.table(|s| s.acted);
            let briefing = self
                .player_briefing(
                    &handle,
                    [BriefingLine::Granted {
                        options: options.text,
                    }],
                )
                .await?;
            self.wake_player(agent.clone(), PlayerWake::Granted, &briefing, None)
                .await?;
            if self.table(|s| s.grants.remove(&handle)) {
                let line = format!("{} passes on the action it was granted", handle.0);
                self.fell_back(self.cause_of(&handle.0), &line, &handle.0);
            }
            acted |= self.table(|s| s.acted) > before;
        }
        // A fight the Narrator called waited for these deeds: it is asked again, whatever they did.
        if acted || self.dm_tools.holds_a_fight() {
            self.wake_dm(DmWake::Narrate, None, vec![BriefingLine::NarrateActions])
                .await?;
        }
        Ok(())
    }
}

/// A talk round's hand-off so far (party talk §4.4).
#[derive(Default)]
struct Talk {
    used: bool,
    pending: Option<HandedOff>,
    carried: Vec<(Handle, Vec<Handle>)>,
}

impl Talk {
    /// What the addresses made in one floor wake do to the rest of the round.
    fn heard(&mut self, addresses: Vec<Address>, queue: &mut Vec<Handle>, players: &[Handle]) {
        let after = hand_off(&addresses, queue, players, self.used);
        *queue = after.queue;
        if let Some(to) = after.handed_to {
            self.used = true;
            self.pending = Some(to);
        }
        for handle in after.carried {
            let from = addresses
                .iter()
                .filter(|a| a.to == handle && a.from != handle)
                .map(|a| a.from.clone());
            let at = match self.carried.iter().position(|(h, _)| h == &handle) {
                Some(at) => at,
                None => {
                    self.carried.push((handle.clone(), Vec::new()));
                    self.carried.len() - 1
                }
            };
            for f in from {
                if !self.carried[at].1.contains(&f) {
                    self.carried[at].1.push(f);
                }
            }
        }
    }
}

/// Whether an address made during the `i`-th named floor is heard with the named floors' lines:
/// any address to a player outside the named, or to a named one whose floor has passed. One to a
/// named player still waiting is that player's own floor to answer. TS's `indexOf(to) <= i` keeps
/// the outside ones through its -1.
fn heard_by_now(named: &[Handle], i: usize, to: &Handle) -> bool {
    named.iter().position(|n| n == to).is_none_or(|at| at <= i)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use nat20_seat_contract::{HumanPrompt, PlayerIntent, TableEvent};
    use serde_json::json;
    use tokio::sync::Barrier;

    use super::*;
    use crate::agents::{BoxFuture, PlayerAgent, Seat, WakeResult};
    use crate::engine::GameEngine;
    use crate::guards;
    use crate::scripted::TrailDm;
    use crate::seat::Waits;
    use crate::state::{GameState, TableOptions};
    use crate::table_loop::LoopOptions;
    use crate::tools::PlayerTools;

    /// An AI player whose every wake ends only once all three of the party's are in flight.
    struct Together(Handle, Arc<Barrier>);

    impl PlayerAgent for Together {
        fn handle(&self) -> &Handle {
            &self.0
        }

        fn wake<'a>(
            &'a self,
            _wake: PlayerWake,
            _briefing: &'a [BriefingLine],
            _tools: &'a Arc<PlayerTools>,
        ) -> BoxFuture<'a, WakeResult> {
            Box::pin(async {
                self.1.wait().await;
                Ok(Some("PASS".into()))
            })
        }
    }

    /// The human's seat, keeping who it was told the table waits on.
    #[derive(Default)]
    struct Told(Mutex<Vec<Waits>>);

    impl Seat for Told {
        fn show(&self, _event: TableEvent) -> BoxFuture<'_, ()> {
            Box::pin(async {})
        }

        fn ask(&self, prompt: HumanPrompt) -> BoxFuture<'_, PlayerIntent> {
            panic!("nobody asks the human here: {prompt:?}")
        }

        fn busy(&self, waits: Waits) -> BoxFuture<'_, ()> {
            self.0.lock().unwrap().push(waits);
            Box::pin(async {})
        }
    }

    /// What the seat was told since the last call: the fullest wait first, then the last.
    fn told(seat: &Told) -> (Waits, Vec<Waits>) {
        let mut all = std::mem::take(&mut *seat.0.lock().unwrap());
        assert_eq!(
            all.pop(),
            Some(Waits::default()),
            "a wait was left standing"
        );
        let mut fullest = all.iter().max_by_key(|w| w.who.len()).unwrap().clone();
        fullest.who.sort();
        (fullest, all)
    }

    /// While Torva, named by the human, has the floor, Kit and Ilsa decide whether to raise a
    /// hand: the seat hears that all three think, and that the line to come is Torva's. At the
    /// scene's end all three write their notes, and no line is to come (CON-119).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_seat_hears_who_thinks_and_whose_line_lands() {
        let dir = crate::pack::studio().join("scenarios/the_silent_mill");
        let engine = GameEngine::start("table", &dir, Some(1))
            .await
            .expect("the engine");
        let ais = ["torva", "kit", "ilsa"].map(|h| Handle(h.into()));
        let mut options =
            TableOptions::new(Arc::new(engine), Some(Handle("bren".into())), ais.to_vec());
        options.seated = true;
        let (game, _emits) = GameState::new(options);
        let together = Arc::new(Barrier::new(ais.len()));
        let players = ais
            .iter()
            .map(|h| Arc::new(Together(h.clone(), together.clone())) as Arc<dyn PlayerAgent>)
            .collect();
        let seat = Arc::new(Told::default());
        let table = TableLoop::new(LoopOptions::new(
            game,
            Arc::new(TrailDm::default()),
            players,
            Some(seat.clone() as Arc<dyn Seat>),
        ));
        let load = json!({"cmd": "load_scene", "scene_id": "s1_village_green"});
        let answer = table.observed("dm", load).await.expect("the green");
        assert!(answer.ok, "{answer:?}");

        table
            .talk_round("Torva, what do you make of him?")
            .await
            .expect("the round");
        let (fullest, all) = told(&seat);
        let everyone: Vec<String> = ["ilsa", "kit", "torva"].map(String::from).to_vec();
        assert_eq!(fullest.who, everyone);
        for waits in all {
            let floor = waits.who.iter().any(|h| h == "torva");
            assert_eq!(
                waits.lands.as_deref(),
                floor.then_some("torva"),
                "{waits:?}"
            );
            assert_eq!(waits.on.as_deref() == Some("Torva is thinking"), floor);
        }

        table.close_scene().await.expect("the notes");
        let (fullest, all) = told(&seat);
        assert_eq!(fullest.who, everyone);
        assert!(all.iter().any(|w| w.who == ["dm"]), "the Narrator's notes");
        assert!(all.iter().all(|w| w.lands.is_none()), "{all:?}");
    }

    /// What happened at the table, in order: whom a wake woke and how, whose line the human heard
    /// and whose intent they saw, and each time the human was asked for a line.
    type Order = Arc<Mutex<Vec<String>>>;

    /// An AI player who answers a hand wake with the last string, and acts without a word when
    /// asked, keeping each wake.
    struct Quiet(Handle, Order, String);

    impl PlayerAgent for Quiet {
        fn handle(&self) -> &Handle {
            &self.0
        }

        fn wake<'a>(
            &'a self,
            wake: PlayerWake,
            _briefing: &'a [BriefingLine],
            _tools: &'a Arc<PlayerTools>,
        ) -> BoxFuture<'a, WakeResult> {
            let line = format!("{} {}", self.0.0, wake.name());
            self.1.lock().unwrap().push(line);
            let answer = match wake {
                PlayerWake::Hand => self.2.as_str(),
                _ => "I count out ten coins.",
            };
            Box::pin(async move { Ok(Some(answer.into())) })
        }
    }

    /// A human who says one plain line whenever asked.
    struct Says(Order);

    impl Seat for Says {
        fn show(&self, event: TableEvent) -> BoxFuture<'_, ()> {
            let line = match event {
                TableEvent::Intent { speaker, .. } => Some(format!("{} shown", speaker.0)),
                TableEvent::Speech { speaker, text, .. } => Some(format!("{}: {text}", speaker.0)),
                _ => None,
            };
            self.0.lock().unwrap().extend(line);
            Box::pin(async {})
        }

        fn ask(&self, _prompt: HumanPrompt) -> BoxFuture<'_, PlayerIntent> {
            self.0.lock().unwrap().push("the human".into());
            Box::pin(async {
                serde_json::from_value(json!({"kind": "text", "text": "All right."}))
                    .expect("a line")
            })
        }
    }

    /// A round at the Mill's green after the Narrator told `line`, with Torva the human's and Kit
    /// and Ilsa AI players who raise no hand: who was woken, seen and asked, in order.
    async fn round_after(line: &str) -> Vec<String> {
        round_with(line, "PASS", "PASS").await.0
    }

    /// The same round with Kit and Ilsa answering their hand wakes with `kits` and `ilsas`, and
    /// what the report keeps of it.
    async fn round_with(line: &str, kits: &str, ilsas: &str) -> (Vec<String>, TalkRound) {
        let dir = crate::pack::studio().join("scenarios/the_silent_mill");
        let engine = GameEngine::start("table", &dir, Some(1))
            .await
            .expect("the engine");
        let [torva, kit, ilsa] = ["torva", "kit", "ilsa"].map(|h| Handle(h.into()));
        let ais = [kit.clone(), ilsa.clone()];
        let mut options = TableOptions::new(Arc::new(engine), Some(torva.clone()), ais.to_vec());
        options.seated = true;
        options.speech_guard = Some(guards::speech_guard(Default::default(), None));
        let (game, emits) = GameState::new(options);
        let order = Order::default();
        let seat = Arc::new(Says(order.clone())) as Arc<dyn Seat>;
        // An ask waits until what was shown has been written.
        let _writer = tokio::spawn(crate::state::write_out(
            emits,
            None,
            None,
            Some(seat.clone()),
        ));
        let players = [(&kit, kits), (&ilsa, ilsas)]
            .map(|(h, hand)| Quiet(h.clone(), order.clone(), hand.into()))
            .map(|player| Arc::new(player) as Arc<dyn PlayerAgent>)
            .to_vec();
        let mut lo = LoopOptions::new(game, Arc::new(TrailDm::default()), players, Some(seat));
        lo.names = HashMap::from([
            (torva, vec!["torva".into(), "Торва".into()]),
            (kit, vec!["kit".into(), "Кит".into()]),
            (ilsa, vec!["ilsa".into(), "Ильза".into()]),
        ]);
        let table = TableLoop::new(lo);
        let load = json!({"cmd": "load_scene", "scene_id": "s1_village_green"});
        let answer = table.observed("dm", load).await.expect("the green");
        assert!(answer.ok, "{answer:?}");
        // Kit spoke in the round before.
        let spoke = table.game.speak("kit", "Evening.", None, false).await;
        assert!(spoke.expect("a line").ok);
        assert!(table.game.narrate(line, None).await.expect("a line").ok);
        table.game.delivered().await.expect("the writer");
        order.lock().unwrap().clear();
        table.explore_round().await.expect("the round");
        table.game.delivered().await.expect("the writer");
        let round = table.st(|st| st.talk_rounds.pop()).expect("a talk round");
        (order.lock().unwrap().clone(), round)
    }

    /// The Mill of 2026-12-25: the Narrator closed on «Кит, сколько … ты передаёшь?» and the table
    /// asked the human. Kit answers first and once, where the human sees it, then the human has a
    /// line, then the hands go up (decision 0162).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_companion_the_narrator_asks_answers_before_the_human() {
        let mut order = round_after(
            "Бертил перестаёт перекатывать монеты в ладони; Кит, сколько ты передаёшь ему на жёрнов?",
        )
        .await;
        order[3..].sort();
        assert_eq!(
            order,
            [
                "kit declare",
                "kit shown",
                "the human",
                "ilsa hand",
                "kit hand"
            ]
        );
    }

    /// The human goes first as before when the Narrator tells about a companion, when a person in
    /// the story asks one, and when the question is for the human too.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_human_goes_first_otherwise() {
        for line in [
            "Кит отсчитывает монеты.",
            "Гоблин косится на саблю: «Кит, ты скажешь ей, чтоб не била?»",
            "Торва, Кит, что вы делаете?",
        ] {
            assert_eq!(round_after(line).await[0], "the human", "{line}");
        }
    }

    /// Kit and Ilsa answer their hand wakes with `kits` and `ilsas`: what the human saw of it once
    /// both hands were in, and the round's report.
    async fn heard_after(kits: &str, ilsas: &str) -> (Vec<String>, TalkRound) {
        let (order, round) = round_with("The rain is over.", kits, ilsas).await;
        assert_eq!(order[0], "the human");
        (order[3..].to_vec(), round)
    }

    /// The round's first line is heard as it came with the hand, the deed beside it goes to the
    /// Narrator, and nobody is woken a second time (decision 0167).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_first_line_needs_no_floor_wake() {
        let both = "BOTH: I'll hold the light.\nIlsa raises her staff.";
        let (heard, round) = heard_after("PASS", both).await;
        assert_eq!(heard, ["ilsa: I'll hold the light."]);
        assert_eq!(round.declared, [Handle("ilsa".into())]);
        assert_eq!((round.hand_lines, round.floor_wakes), (1, 0));
    }

    /// The test game of 2026-12-27: four companions wrote the same line at the same moment. After
    /// the first, whether it was spoken to them or not, a player hears it on the floor.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn whoever_comes_after_a_line_hears_it_first() {
        for kits in [
            "SPEAK: Under the alders.",
            "SPEAK to ilsa: Under the alders.",
        ] {
            let (mut heard, round) = heard_after(kits, "SPEAK: The alders, then.").await;
            // Kit's line reaches the human's seat while Ilsa is already being woken.
            heard.sort();
            assert_eq!(
                heard,
                ["ilsa declare", "ilsa shown", "kit: Under the alders."]
            );
            assert_eq!((round.hand_lines, round.floor_wakes), (1, 1), "{kits}");
        }
    }

    /// A companion called by name in the hand's answer hears the line as theirs and has the floor.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_line_from_the_hand_finds_its_companion_by_name() {
        for to in ["ilsa", "Ильза"] {
            let kits = format!("SPEAK to {to}: Which way?");
            let (heard, round) = heard_after(&kits, "PASS").await;
            assert!(heard.contains(&"ilsa declare".into()), "{to}: {heard:?}");
            assert_eq!((round.hand_lines, round.floor_wakes), (1, 1), "{to}");
        }
    }

    /// A hand with no line, and one whose line the guard refuses, still get the floor.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_hand_with_no_line_to_hear_gets_the_floor() {
        for hand in ["SPEAK", "SPEAK: I have 3 HP left."] {
            let (heard, round) = heard_after(hand, "PASS").await;
            assert_eq!(heard, ["kit declare", "kit shown"], "{hand}");
            assert_eq!((round.hand_lines, round.floor_wakes), (0, 1), "{hand}");
        }
    }

    /// Copilot on table #686: Torva has the named floor and turns to Ilsa, who passed on her
    /// hand. The address is heard, not dropped; one to Maren, named after Torva, waits for her.
    #[test]
    fn an_address_outside_the_named_is_heard() {
        let h = |s: &str| Handle(s.into());
        let named = [h("torva"), h("maren")];
        assert!(heard_by_now(&named, 0, &h("ilsa")));
        assert!(heard_by_now(&named, 0, &h("torva")));
        assert!(!heard_by_now(&named, 0, &h("maren")));
        assert!(heard_by_now(&named, 1, &h("maren")));
    }
}
