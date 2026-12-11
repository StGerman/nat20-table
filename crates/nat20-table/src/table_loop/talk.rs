//! The loop out of combat (TS `loop.ts`): the explore round, the AI players' talk round on the
//! floor (party talk §4, decisions 0039, 0040, 0049, 0050) and the actions the DM grants.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use nat20_api_contract::Handle;
use nat20_seat_contract::{HumanPrompt, PlayerIntent};

use super::{TableLoop, TalkRound, Woke, hand_kind, ms_since, waiting_line};
use crate::agents::{PlayerWake, WakeError};
use crate::floor::{
    Address, Hand, HandedOff, NamingLine, hand_answer, hand_off, named_in, speaking_order,
};
use crate::state::{About, StopKind};
use crate::transcript::{DmWake, FallbackCause, RecordKind};

const TABLE_TURN: &str = "The table has spoken (above). Resolve it: call checks and moves, grant AI players their own options, answer in fiction, or ask the human a question. Then narrate.";
const AI_TABLE_TURN: &str = "The table has spoken (above). Resolve it: call checks and moves, grant AI players their own options, or answer in fiction. Then narrate.";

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
        let same = self.log_head() == head;
        let quiet = self.st(|st| {
            st.quiet_rounds = if same { st.quiet_rounds + 1 } else { 0 };
            st.quiet_rounds
        });
        if self.stall_rounds > 0 && quiet >= self.stall_rounds && !self.ended() {
            let why =
                format!("stalled: {quiet} explore rounds in a row changed nothing in the engine");
            self.end(&why, Some(StopKind::Stalled));
        }
        Ok(())
    }

    /// A round out of combat at a table with no human (AGT-40).
    async fn ai_round(self: &Arc<Self>) -> Result<(), WakeError> {
        self.game.flush().await?;
        self.talk_round("").await?;
        let mut lines = vec![AI_TABLE_TURN.to_string()];
        lines.extend(self.st(|st| waiting_line(&st.carried)));
        self.wake_dm(DmWake::TableTurn, None, &lines).await?;
        self.granted_actions().await?;
        self.settle().await
    }

    /// Words that name a line on screen are that line: its own text typed out, or its number
    /// while the DM's question is open.
    fn typed_option(&self, intent: PlayerIntent) -> PlayerIntent {
        let PlayerIntent::Text { text, .. } = &intent else {
            return intent;
        };
        let text = crate::js::trim(text)
            .trim_end_matches(['.', '!'])
            .to_lowercase();
        let question = self.table(|s| s.question.is_some());
        let line = self.st(|st| {
            let by_number =
                (question && !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()))
                    .then(|| text.parse::<u32>().ok())
                    .flatten()
                    .and_then(|n| st.shown.iter().find(|c| c.number == n));
            let by_label = st.shown.iter().find(|c| c.label.to_lowercase() == text);
            by_number.or(by_label).map(|c| c.number)
        });
        match line {
            Some(number) => PlayerIntent::Option { number },
            None => intent,
        }
    }

    async fn explore_round_body(self: &Arc<Self>, human: &Handle) -> Result<(), WakeError> {
        self.game.flush().await?;
        self.st(|st| {
            st.top.clear();
            st.shown.clear();
            st.on_top = true;
            st.list_data = super::ListData::default();
        });
        let line;
        loop {
            let prompt = if self.table(|s| s.question.is_some()) {
                HumanPrompt::Answer {}
            } else if !self.st(|st| st.on_top) {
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
                PlayerIntent::Back {} => self.back_to_top(false),
                PlayerIntent::Option { number } => {
                    if self.st(|st| st.top.is_empty()) {
                        self.offer_choices(false).await?;
                    }
                    let Some((act, label)) = self.pick_choice(number) else {
                        continue;
                    };
                    let outcome = self.human_act(&act).await?;
                    if !outcome.ok {
                        self.human_rejected(&outcome);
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
                    // The road's own lines move the day on; a level-up asks its own choices next.
                    use nat20_seat_contract::ChoiceAct;
                    if matches!(
                        act,
                        ChoiceAct::Travel { .. }
                            | ChoiceAct::RestNight { .. }
                            | ChoiceAct::LevelUp {}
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
        self.talk_round(&line).await?;
        let mut lines = vec![TABLE_TURN.to_string()];
        lines.extend(self.st(|st| waiting_line(&st.carried)));
        self.wake_dm(DmWake::TableTurn, None, &lines).await?;
        self.granted_actions().await?;
        self.settle().await
    }

    /// The AI players' part of a round out of combat (step 3; party talk §4.2, §4.3, decisions
    /// 0039, 0049): the named have the floor first, every other one answers a hand wake meanwhile,
    /// then every raised hand has the floor, one at a time. A line spoken to a companion hands it
    /// the floor next, once a round (§4.4, decision 0040).
    async fn talk_round(self: &Arc<Self>, human_line: &str) -> Result<(), WakeError> {
        let started = Instant::now();
        let handles = self.handles();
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
        let mut lines = vec![NamingLine {
            text: human_line.into(),
            address_only: false,
        }];
        lines.extend(narrations.into_iter().map(|text| NamingLine {
            text,
            address_only: true,
        }));
        let by_name = named_in(&lines, &handles, &self.names);
        let addresses = self.table(|s| s.take_addresses());
        let carried_before: Vec<Handle> =
            self.st(|st| st.carried.iter().map(|(h, _)| h.clone()).collect());
        let mut named: Vec<Handle> = Vec::new();
        let first = hand_off(&addresses, &[], &handles, true).carried;
        for h in by_name.iter().chain(&carried_before).chain(&first) {
            if !named.contains(h) {
                named.push(h.clone());
            }
        }
        self.st(|st| st.carried.clear());
        let raising: Vec<Handle> = handles
            .iter()
            .filter(|h| !named.contains(h))
            .cloned()
            .collect();
        let mut floor_wakes = 0;
        let mut had_floor: Vec<Handle> = Vec::new();
        // Every hand wake's brief is built before any wake runs.
        let mut asks = Vec::new();
        for handle in &raising {
            asks.push(
                self.player_briefing(handle, &["Do you raise your hand? Answer SPEAK, BOTH, ACT: and what you do without a word, or PASS. Call no tool."])
                    .await?,
            );
        }
        let named_first = async {
            let mut addresses: Vec<Address> = Vec::new();
            let mut wakes = 0;
            for (i, handle) in named.iter().enumerate() {
                if self.ended() {
                    break;
                }
                wakes += 1;
                let why = if by_name.contains(handle) {
                    "you were named"
                } else {
                    "a companion spoke to you, and you haven't answered yet"
                };
                let ask = format!(
                    "You have the floor first: {why}. Answer: say your line with say if you have one, and answer with what you set out to do in one sentence, or PASS."
                );
                self.take_floor(handle, &ask).await?;
                let taken = self.table(|s| s.take_addresses());
                addresses.extend(taken.into_iter().filter(|a| heard_by_now(&named, i, &a.to)));
            }
            Ok::<_, WakeError>((addresses, wakes))
        };
        let hands_up =
            futures_util::future::join_all(raising.iter().zip(&asks).map(|(handle, ask)| {
                let agent = self.agent(handle).expect("a seat");
                let tools = self.hand_tools.get(handle).cloned();
                self.wake_player(agent, PlayerWake::Hand, ask, tools)
            }));
        let (first, answers) = futures_util::future::join(named_first, hands_up).await;
        let (named_addresses, named_wakes) = first?;
        floor_wakes += named_wakes;
        had_floor.extend(named.iter().take(named_wakes as usize).cloned());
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
                Hand::Speak { why } | Hand::Both { why } | Hand::Pass { why } => why.clone(),
            };
            let word = hand_kind(&hand).to_uppercase();
            self.table(|s| s.log_hand(&handle.0, &word, &said));
            hands.push((handle.clone(), hand));
        }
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
        let mut talk = Talk::default();
        let mut first_addresses = named_addresses;
        first_addresses.extend(self.table(|s| s.take_addresses()));
        talk.heard(first_addresses, &mut queue, &handles);
        while !queue.is_empty() && !self.ended() {
            let handle = queue.remove(0);
            let handed = talk.pending.take_if(|p| p.to == handle);
            floor_wakes += 1;
            had_floor.push(handle.clone());
            if handed.is_some() {
                handed_wake = Some(handle.clone());
            }
            let why = match &handed {
                None => "you raised your hand".to_string(),
                Some(h) => format!(
                    "{} spoke to you{}",
                    h.from.0,
                    if h.raised {
                        ", and you raised your hand"
                    } else {
                        ""
                    }
                ),
            };
            let ask = format!(
                "You have the floor: {why}. Say your line with say if it still needs saying, and answer with what you set out to do in one sentence, or PASS."
            );
            self.take_floor(&handle, &ask).await?;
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
        for handle in &lapsed {
            self.log(
                RecordKind::Hand,
                "lapsed: the table ended before its floor",
                &handle.0,
                About::default(),
            );
        }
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

    /// An AI player has the floor: one declare wake, its line heard at once, its intent declared.
    async fn take_floor(&self, handle: &Handle, ask: &str) -> Result<(), WakeError> {
        let briefing = self.player_briefing(handle, &[ask]).await?;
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
            .map(|t| crate::js::trim(t).to_string())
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
                let cause = self.cause_of(&handle.0);
                self.table(|s| {
                    s.fallbacks += 1;
                    let about = About {
                        cause: Some(cause),
                        ..About::default()
                    };
                    let line = format!("{}'s declaration is dropped: {}", handle.0, outcome.text);
                    s.log(RecordKind::Fallback, &line, &handle.0, about);
                });
                return Ok(());
            }
            let briefing = self
                .player_briefing(
                    handle,
                    &[
                        &format!("Your declaration: {}", outcome.text),
                        "Declare again in one sentence, or PASS.",
                    ],
                )
                .await?;
            let agent = self.agent(handle).expect("a seat");
            intent = self
                .wake_player(agent, PlayerWake::Declare, &briefing, None)
                .await?;
        }
        // A wake that spent its retries on refusals and then passed still fell back.
        if !self.ended() && self.table(|s| s.exhausted(&handle.0)) {
            self.table(|s| {
                s.fallbacks += 1;
                let about = About {
                    cause: Some(FallbackCause::Retries),
                    ..About::default()
                };
                let line = format!("{}'s declaration is dropped", handle.0);
                s.log(RecordKind::Fallback, &line, &handle.0, about);
            });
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
                    &[
                        "The DM lets you act now. Your options:",
                        &options.text,
                        "Take one with submit_decision.",
                    ],
                )
                .await?;
            self.wake_player(agent.clone(), PlayerWake::Granted, &briefing, None)
                .await?;
            if self.table(|s| s.grants.remove(&handle)) {
                let cause = self.cause_of(&handle.0);
                self.table(|s| {
                    s.fallbacks += 1;
                    let about = About {
                        cause: Some(cause),
                        ..About::default()
                    };
                    let line = format!("{} passes on the action it was granted", handle.0);
                    s.log(RecordKind::Fallback, &line, &handle.0, about);
                });
            }
            acted |= self.table(|s| s.acted) > before;
        }
        if acted {
            let lines =
                ["Narrate what the players just did, in one to three sentences.".to_string()];
            self.wake_dm(DmWake::Narrate, None, &lines).await?;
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
    use super::*;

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
