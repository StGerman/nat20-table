//! The living world's half of the loop (TS `loop.ts`, M9, AGT-80): the road's events, its cards
//! and the party's word on them, own moves and their falls, the night, the escort's pay and the
//! journey's end, the DM's road steps and the level-ups.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::{LazyLock, OnceLock};

use nat20_api_contract::{
    ArrivalPurse, CardDm, CardPlayer, CardTarget, CommandResult, DeedDm, Event, EventKind, Handle,
    LevelUpChoice, Lodging, OfferedCard, State, WorldDm, WorldPlayer, WorldPosition,
};
use nat20_seat_contract::{Choice, ChoiceAct, HumanPrompt, Language, PlayerIntent, TableEvent};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};

use super::{JourneyEnd, OwnMove, TableLoop, Woke};
use crate::agents::{PlayerAgent, PlayerWake, WakeError};
use crate::choices::{
    CardSeen, OWN_MOVE, SeatTalk, blank, card_choices, choice_lines, level_up_choices,
    road_choices, takes_move,
};
use crate::seat_data::{CardWords as SeatCardWords, card_data};
use crate::seat_lines::{CardOnSeat, coin_phrase, coins_ru};
use crate::state::{About, RoadStep, ToolOutcome};
use crate::tools::{AI_FALLS_MAX, CardWords, OWN_MOVE_RULE, card_drawn_line, send, value};
use crate::transcript::{DmWake, FallbackCause, RecordKind};
use crate::view::offered_line;

/// How a wake opens a road card (AGT-100), in the pick wake and the card wake alike.
pub(super) const CARD_OPENING: &str = "Open it in two to four sentences, on what the people in it do and want: do not retell the card's words, which the table shows next, and do not decide it or tell how a choice turns out. Narrate last.";

// DEPRECATED(AGT-164): drop down to `read_suggested`: the own-move invite and suggested cards go
// (decision 0124); `card_lines` and `preset_choice` are reworked for a drawn scene's decision,
// where the vote stays (0062).
/// The AI players' own-move line in a card briefing (AGT-99), while the card has no own move.
pub const OWN_MOVE_INVITE: &str = "The written choices are only the obvious ones: if your character would rather try something of their own (talk someone round, a trick, a skill they are good at), say it with own_move, in one sentence.";

/// The engine's limit on an own move's words (API-56).
const OWN_MOVE_MAX_CHARS: usize = 300;

/// The ask at a living world's end (AGT-91). The cards are for Stas to read, never loaded.
const SUGGEST_ASK: &str = concat!(
    "The journey is over. Suggest up to two new road cards that would carry on what this party did on it: a deed they wrote, a person they met, a choice that cost them. Stas reads them after the run; they are never loaded into play.\n",
    "Each card follows the deck file's format and the card tests: someone wants something, the stake is visible, two or three choices that each name an action and never its outcome, each choice different in what it changes.\n",
    r#"Your final answer is only this JSON, nothing else, and call no tool: {"cards": [{"id": "snake_case_id", "zone": "a road zone or a place id", "when": "road", "target": "blades", "text": "what the players read", "choices": [{"id": "snake_case", "text": "an action"}]}], "why": ["one line per card: what it carries on"]}"#,
);

/// The DM's suggested cards (AGT-91): up to two, each with its one-line reason, or the answer as
/// written when it was not JSON (TS `SuggestedCards`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SuggestedCards {
    /// The cards, in the deck file's format, never loaded.
    Cards {
        /// The cards.
        cards: Vec<Value>,
        /// One line per card.
        why: Vec<String>,
    },
    /// An answer that was not JSON.
    Unread {
        /// The answer.
        unread: String,
    },
}

/// The DM's answer to the suggest wake, as the run report keeps it (TS `readSuggested`).
pub fn read_suggested(answer: &str) -> SuggestedCards {
    static FENCE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^```(?:json)?[ \t\r\n]*\n((?s:.*?))\n```$").expect("fence"));
    let trimmed = str::trim(answer);
    let body = FENCE
        .captures(trimmed)
        .and_then(|c| c.get(1))
        .map_or(trimmed, |m| m.as_str());
    if let Ok(Value::Object(parsed)) = serde_json::from_str::<Value>(body) {
        let kept: Vec<Value> = parsed
            .get("cards")
            .and_then(Value::as_array)
            .map(|cards| cards.iter().filter(|c| c.is_object()).cloned().collect())
            .unwrap_or_default();
        if !kept.is_empty() {
            let why = parsed
                .get("why")
                .and_then(Value::as_array)
                .map(|why| why.iter().take(2).map(js_string).collect())
                .unwrap_or_default();
            return SuggestedCards::Cards {
                cards: kept.into_iter().take(2).collect(),
                why,
            };
        }
    }
    SuggestedCards::Unread {
        unread: answer.into(),
    }
}

/// JavaScript's `String(v)` on a JSON value.
fn js_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "null".into(),
        Value::Array(items) => items
            .iter()
            .map(|i| {
                if i.is_null() {
                    String::new()
                } else {
                    js_string(i)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
        other => other.to_string(),
    }
}

/// A card on the table, or a draw's cards offered for the DM's pick.
pub(super) fn card_waits(world: Option<&WorldDm>) -> bool {
    world.is_some_and(|w| w.card.is_some() || !w.offered.is_empty())
}

/// A road card met on the way (AGT-100): one a draw offers, or one on the table, from a road's
/// zone. A place's arrival card has the place's id as its zone (TS `roadCardAhead`).
pub fn road_card_ahead(world: Option<&WorldDm>) -> bool {
    let Some(world) = world else { return false };
    let on_road = |zone: &str| world.roads.iter().any(|r| r.zone == zone);
    world.offered.iter().any(|c| on_road(&c.zone))
        || world.card.as_ref().is_some_and(|c| on_road(&c.zone))
}

/// Words cut at a word to `max` characters (design §1.1): the transcript keeps them whole (TS
/// `cutAtWord`).
pub fn cut_at_word(words: &str, max: usize) -> String {
    let chars: Vec<char> = str::trim(words).chars().collect();
    if chars.len() <= max {
        return chars.into_iter().collect();
    }
    let cut: String = chars[..=max].iter().collect();
    let kept = match cut.rfind(' ') {
        Some(at) if at > 0 => cut[..at].to_string(),
        _ => chars[..max].iter().collect(),
    };
    kept.trim_end_matches(char::is_whitespace).to_string()
}

/// A skill or another engine word as its wire string.
fn word<T: Serialize>(t: &T) -> String {
    value(t).as_str().unwrap_or_default().to_string()
}

/// A road card for an AI player's briefing: its words, whose call it is, the choices and what
/// was said; `invite`: the own-move line, left out once the DM answered the seat's words (TS
/// `cardLines`).
fn card_lines(card: &CardPlayer, owner: bool, invite: bool, fallen: u32) -> Vec<String> {
    let whose = if owner {
        "the caravan's, and the caravan is yours: you make the call after the Blades' advice"
    } else if card.target == CardTarget::Caravan {
        "the caravan's: the merchant decides, and your word is advice"
    } else {
        "the Blades': you vote, and most votes win"
    };
    let choices: Vec<String> = card
        .choices
        .iter()
        .map(|c| match &card.own_move {
            Some(m) if c.id == OWN_MOVE => format!(
                "{}: {}'s own move, \"{}\" ({})",
                c.id,
                m.actor.0,
                c.text,
                word(&m.skill)
            ),
            _ => format!("{}: {}", c.id, c.text),
        })
        .collect();
    let mut lines = vec![
        format!("A road card waits for your word ({whose}): {}", card.text),
        format!("Choices: {}", choices.join(" | ")),
    ];
    if !card.said.is_empty() {
        let said: Vec<String> = card
            .said
            .iter()
            .map(|s| format!("{} {}", s.actor.0, s.choice))
            .collect();
        lines.push(format!("Said so far: {}.", said.join(", ")));
    }
    if fallen > 0 {
        let moves = if fallen == 1 {
            "One own move".to_string()
        } else {
            format!("{fallen} own moves")
        };
        let it = if fallen == 1 { "it" } else { "them" };
        let next =
            if takes_move(card.choices.iter().map(|c| c.id.as_str())) && fallen < AI_FALLS_MAX {
                " One more may be tried, another way."
            } else {
                " The card waits for a written choice."
            };
        lines.push(format!(
            "{moves} on this card came to nothing: no choice came of {it}.{next}"
        ));
    }
    // The invite is for a card no own move was tried on yet (decision 0081, rule 5).
    if card.own_move.is_none() && fallen == 0 && invite {
        lines.push(OWN_MOVE_INVITE.into());
    }
    lines
}

/// Whether words name a number no player may see (API-56): the engine takes them as said only
/// when they reach every player cleanly.
fn names_a_number(words: &str) -> bool {
    static NUMBER: OnceLock<Regex> = OnceLock::new();
    NUMBER
        .get_or_init(|| Regex::new(r"(^|[^A-Za-z0-9])(AC|DC) [0-9]").expect("number"))
        .is_match(words)
}

/// The choice `card_choices` presets: the one most of the others gave, else the first.
fn preset_choice(card: &CardDm) -> String {
    let seen = CardSeen::dm(card);
    let names = crate::seat_lines::SeatNames::new(Language::En, [], Default::default());
    let (choices, preset) = card_choices(&seen, crate::words::Seat(Language::En), None, &names);
    choices
        .get(preset as usize - 1)
        .and_then(|c| c.about.as_ref())
        .map(|a| a.id.clone())
        .unwrap_or_default()
}

/// The level-up choice an answer carries, if any.
pub(super) fn choice_of(outcome: &ToolOutcome) -> Option<LevelUpChoice> {
    let choice = outcome.data.as_ref()?.get("choice")?;
    serde_json::from_value(choice.clone()).ok()
}

/// What the DM is told of the escort's pay, and its ask. Whose purse paid decides the scene
/// (ENG-49, rule M4): a dead merchant pays nobody. `opened`: its last words told the arrival.
fn pay_told(destination: &str, purse: ArrivalPurse, text: &str, opened: bool) -> [String; 2] {
    let (what, scene) = match purse {
        ArrivalPurse::Owner => (
            format!(
                "The caravan reached {destination}, and the merchant paid the Blades what they are owed: {text}"
            ),
            "the merchant's words, the coin changing hands",
        ),
        ArrivalPurse::Carried => (
            format!(
                "The caravan reached {destination}; the merchant is dead, and the Blades were paid from the purse they carried in: {text}"
            ),
            "who counts the coin out of the dead merchant's purse, and who takes the wagon",
        ),
        ArrivalPurse::Shared => (
            format!(
                "The caravan reached {destination}; the merchant is dead, and the Blades shared the purse out on the road, so nobody pays them here: {text}"
            ),
            "the gate, the wagon with no merchant, and no one to pay",
        ),
    };
    let ask = if opened {
        format!(
            "Your last narration opened the arrival: don't tell it again. Narrate the pay alone as a scene, once, in two to four sentences: {scene}. Name an amount only as the engine's lines give it, never a sum of your own."
        )
    } else {
        format!(
            "Narrate the arrival and the pay as a scene, in two to four sentences: {scene}. Name an amount only as the engine's lines give it, never a sum of your own."
        )
    };
    [what, ask]
}

/// The road's lines numbered from 1, with `not_yet` after them.
fn with_not_yet(lines: Vec<Choice>, not_yet: &str) -> Vec<Choice> {
    let last = Choice {
        label: not_yet.into(),
        ..blank()
    };
    lines
        .into_iter()
        .chain([last])
        .zip(1..)
        .map(|(c, number)| Choice { number, ..c })
        .collect()
}

/// The line the human took: by its number, or its own text typed out, as in the round's options.
fn picked_line<'a>(choices: &'a [Choice], intent: &PlayerIntent) -> Option<&'a Choice> {
    match intent {
        PlayerIntent::Option { number } => choices.iter().find(|c| c.number == *number),
        PlayerIntent::Text { text, .. } => {
            let typed = str::trim(text).trim_end_matches(['.', '!']).to_lowercase();
            choices.iter().find(|c| c.label.to_lowercase() == typed)
        }
        _ => None,
    }
}

impl TableLoop {
    /// The world as the DM sees it, or none before the campaign starts.
    pub(super) async fn dm_world(&self) -> Result<Option<WorldDm>, WakeError> {
        let r = self.request("dm", json!({"cmd": "get_state"})).await?;
        Ok(match r.result {
            Some(CommandResult::GetState {
                state: State::Dm { world, .. },
            }) => world,
            _ => None,
        })
    }

    /// A place's name as the table knows it, for the human's lines.
    async fn place_words(&self, id: &str) -> Result<String, WakeError> {
        let world = self.dm_world().await?;
        let name = world
            .as_ref()
            .and_then(|w| w.places.iter().find(|p| p.id == id))
            .map(|p| p.name.clone());
        Ok(self.table(|s| s.names.place(id, name.as_deref())))
    }

    /// The caravan stands at the escort's destination and the pay waits for its arrival card
    /// (ENG-35, MAP-10): the opening still leaves the pay out, so the arrival is told once.
    pub(super) async fn pay_waits(&self) -> Result<bool, WakeError> {
        let world = self.dm_world().await?;
        Ok(world.is_some_and(|w| {
            w.escort.as_ref().is_some_and(|e| {
                !e.contract.done
                    && matches!(&w.at, WorldPosition::At { place } if *place == e.contract.destination)
            })
        }))
    }

    /// The held scene opens (AGT-100).
    pub(super) async fn open_held(self: &Arc<Self>) -> Result<(), WakeError> {
        let Some(held) = self.st(|st| st.open_later.take()) else {
            return Ok(());
        };
        self.open_scene(&held.scene_id, held.pay_next, &held.passed, held.first)
            .await
    }

    /// Starts the campaign (AGT-80) once the first scene is loaded: the party joins the caravan,
    /// and the contract's days are counted on the world clock.
    pub(super) async fn start_campaign(&self) -> Result<(), WakeError> {
        let Some(campaign) = &self.campaign else {
            return Ok(());
        };
        let human = self.table(|s| s.human.clone());
        let mut command = json!({"cmd": "start_campaign", "party": campaign.party});
        if let Some(human) = &human {
            command["human"] = json!(human);
        }
        let started = send(
            &self.game,
            "dm",
            command,
            |_| "the campaign started".into(),
            None,
            None,
        )
        .await?;
        if !started.ok {
            return Err(WakeError::Failed(format!(
                "the campaign didn't start: {}",
                started.text
            )));
        }
        // The contract's first day on the world clock: later than the pack's on a next contract.
        // `day_limit` is the pack's last day on its own clock, so it moves by as many days.
        let world = self.dm_world().await?;
        let first = world
            .as_ref()
            .map(|w| i64::from(w.clock.day))
            .or(campaign.start_day)
            .unwrap_or(1);
        let roster = world
            .as_ref()
            .map(|w| {
                w.npcs
                    .iter()
                    .map(|n| crate::mentions::RosterNames {
                        id: n.id.clone(),
                        names: if n.names.is_empty() {
                            vec![n.name.clone()]
                        } else {
                            n.names.clone()
                        },
                    })
                    .collect()
            })
            .unwrap_or_default();
        self.table(|s| s.roster = roster);
        let last = campaign
            .day_limit
            .map(|limit| limit + first - campaign.start_day.unwrap_or(1));
        self.st(|st| {
            st.first_day = Some(first);
            st.last_day = last;
        });
        let party: Vec<&str> = campaign.party.iter().map(|h| h.0.as_str()).collect();
        let until = match last {
            Some(day) if day != 0 => format!(", until the end of day {day}"),
            _ => String::new(),
        };
        self.system(&format!(
            "campaign started: {} with the caravan{until}",
            party.join(", ")
        ));
        if human.is_some() {
            let xp = self
                .human_sheet()
                .await?
                .and_then(|s| s.xp)
                .map(|x| i64::from(x.points));
            self.st(|st| st.start_xp = xp);
        }
        Ok(())
    }

    // DEPRECATED(AGT-164): drop: suggested cards go with the card format (F11; decision 0124).
    /// The DM's suggested cards (AGT-91), asked once the journey is over. Not a decision of the
    /// run: a failure is logged and counts no fallback.
    pub(super) async fn suggest_cards(self: &Arc<Self>) -> Option<SuggestedCards> {
        let lines = [SUGGEST_ASK.to_string()];
        let answer = match self
            .dm
            .wake(DmWake::Suggest, &lines.join("\n"), &self.dm_tools)
            .await
        {
            Ok(answer) => answer,
            Err(e) if super::stops_the_run(&e) => return None,
            Err(e) => {
                self.log(
                    RecordKind::Error,
                    &format!("dm (suggest) failed: {}", e.message()),
                    "dm",
                    About::default(),
                );
                return None;
            }
        };
        let answer = answer.filter(|a| !str::trim(a).is_empty())?;
        let suggested = read_suggested(&answer);
        let line = match &suggested {
            SuggestedCards::Unread { .. } => {
                "the DM's suggested cards were not JSON; kept as written".to_string()
            }
            SuggestedCards::Cards { cards, .. } => {
                format!("the DM suggested {} cards", cards.len())
            }
        };
        self.system(&line);
        Some(suggested)
    }

    /// The journey's end (B7): the DM's closing narration of the road behind and what is still
    /// open, then one end card for the human with what the journey earned, then the end.
    pub(super) async fn close_journey(
        self: &Arc<Self>,
        destination: &str,
    ) -> Result<(), WakeError> {
        self.st(|st| st.journey_end = None);
        let lines = [
            "The journey is over: the escort contract is done, and the story rests here.".to_string(),
            "Write the closing narration in three to five sentences: the road the party travelled, how they stand now, and what is still open in the world (a foe who got away, a promise, a road not taken). No new event: nothing happens after this.".to_string(),
        ];
        self.wake_dm(DmWake::Road, None, &lines).await?;
        self.settle().await?;
        if let Some(human) = self.table(|s| s.human.clone()) {
            let sheet = self.human_sheet().await?;
            let world = self.dm_world().await?;
            let blade = world
                .as_ref()
                .and_then(|w| w.escort.as_ref())
                .and_then(|e| e.contract.blades.iter().find(|b| b.handle == human))
                .cloned();
            let w = self.words();
            let mut lines = vec![w.contract_done(&self.place_words(destination).await?)];
            let xp = sheet.and_then(|s| s.xp);
            let gained = xp
                .as_ref()
                .zip(self.st(|st| st.start_xp))
                .map(|(xp, start)| i64::from(xp.points) - start)
                .filter(|g| *g != 0);
            let paid =
                |b: &nat20_api_contract::EscortBlade| u32::try_from(b.paid_cp).unwrap_or(u32::MAX);
            let wages = blade.as_ref().map(|b| {
                if self.language() == Language::Ru {
                    coins_ru(paid(b))
                } else {
                    coin_phrase(paid(b))
                }
            });
            // JS reads an empty wage string as none.
            let wages = wages.filter(|w| !w.is_empty());
            if wages.is_some() || gained.is_some() {
                lines.push(w.earned(wages.as_deref(), gained));
            }
            match xp {
                Some(xp) if xp.can_level_up => lines.push(w.enough_xp().into()),
                Some(xp) => {
                    if let Some(next) = xp.next_level {
                        lines.push(w.more_xp(i64::from(next) - i64::from(xp.points)));
                    }
                }
                None => {}
            }
            if self.campaign.as_ref().is_some_and(|c| c.keeps_party) {
                lines.push(w.party_kept().into());
            }
            self.info(w.journey_end(), &lines.join("\n"));
        }
        self.end("the escort contract is done", None);
        Ok(())
    }

    /// What the road did since the last look: a card settled, a night passed, the escort was
    /// paid. The DM tells each one; a night may end the run at its day limit; the paid escort
    /// ends it, the contract done.
    pub(super) async fn road_event(self: &Arc<Self>, event: &Event) -> Result<(), WakeError> {
        match &event.kind {
            EventKind::CardOwnMove { actor, words, .. } => {
                self.st(|st| {
                    st.own_move = Some(OwnMove {
                        card: None,
                        actor: actor.clone(),
                        words: Some(words.clone()),
                        skill: None,
                        success: None,
                    });
                });
            }
            EventKind::OwnMoveSet {
                card,
                actor,
                skill,
                success,
                ..
            } => {
                // card_own_move and own_move_set come as a pair in one response.
                self.st(|st| {
                    let words = st.own_move.take().and_then(|m| m.words);
                    st.own_move = Some(OwnMove {
                        card: Some(card.clone()),
                        actor: actor.clone(),
                        words,
                        skill: Some(word(skill)),
                        success: Some(success.clone()),
                    });
                });
            }
            EventKind::OwnMoveRan { card, choice, roll } => {
                if choice.is_none() {
                    self.own_move_fell(card, roll.is_some()).await?;
                }
            }
            EventKind::CardResolved { .. } => self.card_settled(event).await?,
            EventKind::Night { .. } => self.night_passed(event).await?,
            EventKind::EscortSettled { destination, purse } => {
                self.escort_settled(event, destination, *purse).await?;
            }
            _ => {}
        }
        Ok(())
    }

    /// A road card was settled: the DM tells what comes of it.
    async fn card_settled(self: &Arc<Self>, event: &Event) -> Result<(), WakeError> {
        // A fall the words left settled at once: the settled card's wake tells both.
        let fell = self.st(|st| {
            st.framed = None;
            st.fell_line = None;
            st.own_move = None;
            st.falls = None;
            st.fell_settled.take()
        });
        let mut lines = Vec::new();
        lines.extend(fell.clone());
        lines.push(format!("A road card was settled: {}", event.text));
        lines.push("The engine has already applied the card: any fight it brings has started and any creature it brings is placed. Narrate what comes of it in one to three sentences; never start the fight again. Name coin or a price only as the engine's lines give it, never a sum of your own.".into());
        if fell.is_some() {
            lines.push("Then tell how the card was settled.".into());
        }
        self.wake_dm(DmWake::Road, None, &lines).await?;
        self.settle().await
    }

    /// A night passed: the DM tells it, the night is saved, and the day limit may end the run.
    async fn night_passed(self: &Arc<Self>, event: &Event) -> Result<(), WakeError> {
        let next = self.dm_world().await?;
        let mut lines = vec![
            format!("The night passed: {}", event.text),
            "Narrate the night and the morning in one to three sentences: who slept well, who went hungry, as the engine says.".into(),
        ];
        if card_waits(next.as_ref()) {
            lines.push("A road card follows: do not close the night.".into());
        }
        self.wake_dm(DmWake::Road, None, &lines).await?;
        self.settle().await?;
        if let Some(on_night) = self.campaign.as_ref().and_then(|c| c.on_night.clone()) {
            on_night().await;
        }
        let day = self.dm_world().await?.map(|w| i64::from(w.clock.day));
        let last = self.st(|st| st.last_day);
        if let (Some(last), Some(day)) = (last, day)
            && day > last
        {
            self.end(&format!("the day limit: day {last} is over"), None);
        }
        Ok(())
    }

    /// The escort was paid at the destination: the DM tells the arrival and the pay, and the
    /// journey closes, after the human's last turn if there is one.
    async fn escort_settled(
        self: &Arc<Self>,
        event: &Event,
        destination: &str,
        purse: ArrivalPurse,
    ) -> Result<(), WakeError> {
        // The destination's arrival card is on the table (ENG-35): the party decides it
        // first. So does a scene whose opening waits for a road card met on the way.
        let held = self.st(|st| st.open_later.is_some());
        if held || card_waits(self.dm_world().await?.as_ref()) {
            self.st(|st| st.settled_later = Some(event.clone()));
            return Ok(());
        }
        let what = pay_told(
            destination,
            purse,
            &event.text,
            self.st(|st| st.arrival_opened),
        );
        self.wake_dm(DmWake::Road, None, &what).await?;
        self.st(|st| st.arrival_opened = false);
        self.settle().await?;
        // The human has one last turn at the destination before the closing (B7); a table
        // with no human closes at once.
        if self.table(|s| s.human.is_some()) && !self.in_combat() {
            self.st(|st| st.journey_end = Some(JourneyEnd::LastTurn));
            let w = self.words();
            let place = self.place_words(destination).await?;
            self.info(w.journey_end(), &w.last_turn(&place));
        } else {
            self.close_journey(destination).await?;
        }
        Ok(())
    }

    // DEPRECATED(AGT-164): drop down to `falls_line`: own move on a card goes (Stas's card
    // 2026-12-11 15:14Z; decision 0124).
    /// An own move with no failure fell (decision 0079, design §1.8): its roll failed, or nothing
    /// was rolled. The DM tells the fall in its own `road` wake; when the words left settled the
    /// card at once, the settled card's wake tells it instead.
    async fn own_move_fell(self: &Arc<Self>, id: &str, rolled: bool) -> Result<(), WakeError> {
        let world = self.dm_world().await?;
        let on_table = world
            .as_ref()
            .and_then(|w| w.card.as_ref())
            .filter(|c| c.id == id);
        // With no world to read, the fall is told as waiting: that never claims the card settled.
        let waits = world.is_none() || on_table.is_some();
        let card_actor = on_table
            .and_then(|c| c.own_move.as_ref())
            .map(|m| m.actor.clone());
        let mv = self.st(|st| {
            st.own_move
                .clone()
                .filter(|m| m.card.as_deref() == Some(id))
        });
        let known = mv.as_ref().map(|m| m.actor.clone()).or(card_actor);
        let actor = known
            .as_ref()
            .map_or_else(|| "the proposer".to_string(), |h| h.0.clone());
        // The words come from this run's log; a card carried over a save and load has none.
        let words = match mv.as_ref().and_then(|m| m.words.as_ref()) {
            Some(w) if !w.is_empty() => format!(" («{w}»)"),
            _ => String::new(),
        };
        let earlier = self.falls_line(id);
        self.st(|st| {
            if st.falls.as_ref().is_none_or(|f| f.card != id) {
                st.falls = Some(super::Falls {
                    card: id.into(),
                    moves: Vec::new(),
                });
            }
            if let Some(falls) = &mut st.falls {
                falls.moves.push(super::Fall {
                    actor: actor.clone(),
                    words: mv
                        .as_ref()
                        .and_then(|m| m.words.clone())
                        .filter(|w| !w.is_empty()),
                    skill: mv
                        .as_ref()
                        .and_then(|m| m.skill.clone())
                        .filter(|s| !s.is_empty()),
                    success: mv
                        .as_ref()
                        .and_then(|m| m.success.clone())
                        .filter(|s| !s.is_empty()),
                    rolled,
                });
            }
        });
        let text = if rolled {
            format!(
                "{actor}'s own move{words} failed its roll: tell how the attempt falls short, in one or two sentences. The scene still answers: a person on the card, if there is one, reacts to this try, going on from their answer to the last one: one step further, never to giving way or leaving; the card decides that. A companion may speak."
            )
        } else {
            let down = match &known {
                Some(h) => !self.is_up(h).await?,
                None => false,
            };
            let why = if down {
                format!("{actor} is down or not here")
            } else {
                "the attempt could not be made".into()
            };
            format!(
                "{actor}'s own move{words} was never tried ({why}): say so in one sentence, with no roll for the move."
            )
        };
        if !waits {
            self.st(|st| st.fell_settled = Some(text));
            return Ok(());
        }
        self.st(|st| st.fell_line = Some((id.into(), rolled)));
        let mut lines = vec![text];
        lines.extend(earlier);
        lines.push("Nothing else changes and nobody is worse off for it; the card still waits: do not decide it, and never tell or remember any of the card's choices happening.".into());
        self.wake_dm(DmWake::Road, None, &lines).await?;
        self.settle().await
    }

    /// Whether the card's own move fell in the log after `since`: an `own_move_ran` with no
    /// choice.
    async fn move_fell_since(&self, since: u64, card: &str) -> Result<bool, WakeError> {
        let events = self.events_since(since).await?;
        Ok(events.iter().any(
            |e| matches!(&e.kind, EventKind::OwnMoveRan { card: c, choice: None, .. } if c == card),
        ))
    }

    /// The moves that fell on card `id` so far, as one line for the DM; none when none did.
    fn falls_line(&self, id: &str) -> Option<String> {
        let told: Vec<String> = self.st(|st| {
            let moves = st
                .falls
                .as_ref()
                .filter(|f| f.card == id)
                .map(|f| f.moves.clone())
                .unwrap_or_default();
            moves
                .iter()
                .map(|m| {
                    let words = m
                        .words
                        .as_ref()
                        .map_or_else(String::new, |w| format!(" («{w}»)"));
                    let way = match (&m.skill, &m.success) {
                        (Some(skill), Some(success)) => format!(", {skill} toward {success}"),
                        _ => String::new(),
                    };
                    let how = if m.rolled {
                        "rolled and failed"
                    } else {
                        "never rolled"
                    };
                    format!("{}{words}{way}, {how}", m.actor)
                })
                .collect()
        });
        if told.is_empty() {
            return None;
        }
        Some(format!(
            "Own moves that already came to nothing on this card, in order: {}.",
            told.join("; ")
        ))
    }

    /// Whether `handle` is in the scene and conscious, as the engine's `table()` checks it.
    pub(super) async fn is_up(&self, handle: &Handle) -> Result<bool, WakeError> {
        Ok(match self.dm_state().await? {
            Some(State::Dm { creatures, .. }) => creatures.iter().any(|c| {
                &c.handle == handle && c.life_state == nat20_api_contract::LifeState::Conscious
            }),
            _ => false,
        })
    }

    // DEPRECATED(AGT-164): replace down to `human_card`: the card round becomes a drawn scene's
    // decision, put by the Narrator or forced before the road, then the vote with the human first
    // (0062); own move on a card goes (Stas's card 2026-12-11 15:14Z; decision 0124).
    /// A road card that waits for the party's word: the human is asked first, so their word can
    /// sway the AI Blades (AGT-87); then each AI player it waits for, one at a time. An AI player
    /// that gives no word goes with the others. Returns whether a card was asked about.
    pub(super) async fn card_round(self: &Arc<Self>) -> Result<bool, WakeError> {
        let mut world = self.dm_world().await?;
        // A draw that offered two or three cards waits for the DM's pick (API-53, AGT-88).
        let offered = world
            .as_ref()
            .map(|w| w.offered.clone())
            .unwrap_or_default();
        // A card is opened by its pick wake, else by a card wake; after a failed wake it shows
        // alone (0041).
        let mut frame = offered.is_empty();
        if !offered.is_empty() && !self.ended() {
            let deeds = world.map(|w| w.deeds).unwrap_or_default();
            (world, frame) = self.pick_offered(&offered, &deeds).await?;
        }
        let Some(world) = world else { return Ok(false) };
        let Some(card) = world.card.clone() else {
            return Ok(false);
        };
        // A player owner makes the caravan's call after every Blade's advice (S2).
        let owner = (card.target == CardTarget::Caravan && !world.caravan.owner.contains(':'))
            .then(|| Handle(world.caravan.owner.clone()));
        if card.waiting_for.is_empty() && owner.is_none() {
            return Ok(false);
        }
        // The same card still waiting after a full round of asking and a fallback: the engine
        // refuses every word, so the run can't go on.
        let asked = self.st(|st| st.card_asked.get(&card.id).copied());
        if asked == Some(self.log_head()) {
            let waiting: Vec<&str> = card.waiting_for.iter().map(|h| h.0.as_str()).collect();
            return Err(WakeError::Failed(format!(
                "the road card {} won't settle: still waiting for {}",
                card.id,
                waiting.join(", ")
            )));
        }
        self.open_card(&card, frame).await?;
        if self.ended() {
            return Ok(false);
        }
        self.system(&format!("card {} goes to the seats", card.id));
        self.game.flush().await?;
        if self.words_on_card(&card).await? {
            return Ok(true);
        }
        // A fall on the owner's call starts a fresh round too.
        if let Some(owner) = owner
            && self.owner_card(&card.id, &owner).await?
        {
            return Ok(true);
        }
        let head = self.log_head();
        self.st(|st| st.card_asked.insert(card.id.clone(), head));
        Ok(true)
    }

    /// The DM's pick between the cards a draw offered; the first card rolled when it picked none.
    /// Returns the world after the pick, and whether the card still has to be opened.
    async fn pick_offered(
        self: &Arc<Self>,
        offered: &[OfferedCard],
        deeds: &[DeedDm],
    ) -> Result<(Option<WorldDm>, bool), WakeError> {
        let mut lines = vec![
            "Pick a road card: a draw offered these, in the order they were rolled.".to_string(),
        ];
        lines.extend(
            offered
                .iter()
                .enumerate()
                .map(|(i, c)| offered_line(c, i + 1)),
        );
        lines.push(if deeds.is_empty() {
            "The world remembers no deeds yet.".into()
        } else {
            let names: Vec<&str> = deeds.iter().map(|d| d.deed.as_str()).collect();
            format!("Deeds the world remembers: {}.", names.join(", "))
        });
        let mut opening = CARD_OPENING.chars();
        let lowered: String = opening
            .next()
            .map(|c| c.to_lowercase().chain(opening).collect())
            .unwrap_or_default();
        lines.push(format!(
            "Call pick_card once, with the card's id and one line of why. Then {lowered}"
        ));
        self.wake_dm(DmWake::Pick, None, &lines).await?;
        let failed = self.st(|st| st.dm_wake_failed);
        let frame = !self.table(|s| s.wake_narrated) && !failed;
        let world = self.dm_world().await?;
        let first = world.as_ref().and_then(|w| w.offered.first()).cloned();
        let Some(first) = first.filter(|_| !self.ended()) else {
            return Ok((world, frame));
        };
        // A failed wake already counted its fallback; a wake that picked nothing counts
        // here.
        if !failed {
            self.table(|s| {
                s.fallbacks += 1;
                let about = About {
                    cause: Some(FallbackCause::Unanswered),
                    wake: Some(DmWake::Pick),
                    narrated: Some(false),
                    ..About::default()
                };
                let text = format!(
                    "the DM picked no road card: the table takes the first card rolled ({})",
                    first.id
                );
                s.log(RecordKind::Fallback, &text, "dm", about);
            });
        }
        let id = first.id.clone();
        let picked = send(
            &self.game,
            "dm",
            json!({"cmd": "pick_card", "card": id, "reason": "The table took the first card rolled.", "fallback": true}),
            |_| format!("the road card {id} is on the table"),
            None,
            None,
        )
        .await?;
        // A refused pick leaves the cards offered and every road move refused.
        if !picked.ok {
            return Err(WakeError::Failed(format!(
                "the table could not pick the road card {}: {}",
                first.id, picked.text
            )));
        }
        Ok((self.dm_world().await?, frame))
    }

    /// Opens the card before the seats see it: a card that came with no pick (`frame`) by a
    /// `card` wake. What is left of another card's own move and fall is dropped.
    async fn open_card(self: &Arc<Self>, card: &CardDm, frame: bool) -> Result<(), WakeError> {
        let framed = self.st(|st| st.framed.clone());
        if frame && framed.as_deref() != Some(card.id.as_str()) && !self.ended() {
            let mut lines = vec![
                "A road card is on the table.".to_string(),
                card_drawn_line(&value(card)),
            ];
            if self.st(|st| st.arrival_opened) {
                lines.push("The scene's opening told the arrival: open only the card.".into());
            }
            lines.push(CARD_OPENING.into());
            self.wake_dm_once(DmWake::Card, None, &lines).await?;
        }
        self.st(|st| {
            st.framed = Some(card.id.clone());
            // A fall's text for a settled card goes only in that card's own wake; a fall kept
            // for another card is stale once this one is framed.
            st.fell_settled = None;
            if st.fell_line.as_ref().is_some_and(|(c, _)| *c != card.id) {
                st.fell_line = None;
            }
            if st
                .own_move
                .as_ref()
                .and_then(|m| m.card.as_ref())
                .is_some_and(|c| *c != card.id)
            {
                st.own_move = None;
            }
            if st.falls.as_ref().is_some_and(|f| f.card != card.id) {
                st.falls = None;
            }
            // A move carried over a save and load has no card_own_move in this run.
            if let Some(m) = &card.own_move
                && st.own_move.as_ref().and_then(|o| o.card.as_ref()) != Some(&card.id)
            {
                st.own_move = Some(OwnMove {
                    card: Some(card.id.clone()),
                    actor: m.actor.clone(),
                    words: None,
                    skill: None,
                    success: None,
                });
            }
        });
        Ok(())
    }

    /// Every Blade's word on the card: the human's first, then each AI player's, then the silent
    /// go with the others. Returns whether an own move fell, which ends the round it fell in
    /// (decision 0079).
    async fn words_on_card(self: &Arc<Self>, card: &CardDm) -> Result<bool, WakeError> {
        let human = self.table(|s| s.human.clone());
        let since = self.log_head();
        if let Some(human) = &human
            && card.waiting_for.contains(human)
            && !self.ended()
        {
            self.human_card(card.clone(), false).await?;
        }
        if self.move_fell_since(since, &card.id).await? {
            return Ok(true);
        }
        for handle in &card.waiting_for {
            let Some(agent) = self.agent(handle) else {
                continue;
            };
            if self.ended() {
                continue;
            }
            let now = self.dm_world().await?.and_then(|w| w.card);
            if now.is_none_or(|n| n.id != card.id || !n.waiting_for.contains(handle)) {
                continue;
            }
            self.ai_card(agent, "Give your word", false).await?;
            if self.move_fell_since(since, &card.id).await? {
                return Ok(true);
            }
        }
        self.silent_go_along(card, human.as_ref(), since).await
    }

    /// Whoever is still silent goes with the others (a failed wake or a refusal). Returns whether
    /// an own move fell.
    async fn silent_go_along(
        self: &Arc<Self>,
        card: &CardDm,
        human: Option<&Handle>,
        since: u64,
    ) -> Result<bool, WakeError> {
        let now = self.dm_world().await?.and_then(|w| w.card);
        let Some(now) = now.filter(|n| n.id == card.id && !self.ended()) else {
            return Ok(false);
        };
        let choice = preset_choice(&now);
        for handle in &now.waiting_for {
            if Some(handle) == human {
                continue;
            }
            let cause = self.cause_of(&handle.0);
            self.table(|s| {
                s.fallbacks += 1;
                let about = About {
                    cause: Some(cause),
                    ..About::default()
                };
                let text = format!(
                    "{} gives no word on the road card: goes with the others ({choice})",
                    handle.0
                );
                s.log(RecordKind::Fallback, &text, &handle.0, about);
            });
            send(
                &self.game,
                &handle.0,
                json!({"cmd": "choose_card", "actor": handle, "choice": choice}),
                |_| format!("went with the others: {choice}"),
                None,
                None,
            )
            .await?;
            if self.move_fell_since(since, &card.id).await? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// A player owner's call on a caravan card, once every Blade has advised (S2): the human
    /// owner is asked as on any card, an AI owner is woken; an owner who gives no word goes with
    /// the advice.
    async fn owner_card(self: &Arc<Self>, id: &str, owner: &Handle) -> Result<bool, WakeError> {
        let ready = async || -> Result<Option<CardDm>, WakeError> {
            let now = self.dm_world().await?.and_then(|w| w.card);
            Ok(now.filter(|n| n.id == id && n.waiting_for.is_empty() && !self.ended()))
        };
        let Some(now) = ready().await? else {
            return Ok(false);
        };
        let since = self.log_head();
        let human = self.table(|s| s.human.clone());
        if human.as_ref() == Some(owner) {
            self.human_card(now, true).await?;
        } else if let Some(agent) = self.agent(owner) {
            self.ai_card(agent, "Make the caravan's call", true).await?;
        }
        // A call for an own move that fell gets no fallback in this round (decision 0079).
        if self.move_fell_since(since, id).await? {
            return Ok(true);
        }
        let Some(now) = ready().await? else {
            return Ok(false);
        };
        let choice = preset_choice(&now);
        let cause = self.cause_of(&owner.0);
        self.table(|s| {
            s.fallbacks += 1;
            let about = About {
                cause: Some(cause),
                ..About::default()
            };
            let text = format!(
                "{} makes no call on the road card: goes with the Blades' advice ({choice})",
                owner.0
            );
            s.log(RecordKind::Fallback, &text, &owner.0, about);
        });
        send(
            &self.game,
            &owner.0,
            json!({"cmd": "choose_card", "actor": owner, "choice": choice}),
            |_| format!("went with the advice: {choice}"),
            None,
            None,
        )
        .await?;
        // The fallback call can itself be the move that falls: a fresh round follows then.
        self.move_fell_since(since, id).await
    }

    /// An AI player's word on a road card, from its own view of the card (design §1.7). Its
    /// `own_move` words go to the DM once the wake returns; when they make no move, it is asked
    /// once more, with the DM's answer, before the loop's fallback.
    async fn ai_card(
        self: &Arc<Self>,
        agent: Arc<dyn PlayerAgent>,
        ask: &str,
        owner: bool,
    ) -> Result<(), WakeError> {
        let handle = agent.handle().clone();
        let tools = self.tools[&handle].clone();
        self.table(|s| s.reset_retries(&handle.0));
        let Some(card) = self.player_card(&handle).await? else {
            return Ok(());
        };
        tools.take_own_move();
        // An AI seat is offered no own move once `AI_FALLS_MAX` have fallen on the card (0081).
        let fallen = self.st(|st| match (&st.falls, &st.framed) {
            (Some(f), Some(framed)) if f.card == *framed => {
                u32::try_from(f.moves.len()).unwrap_or(u32::MAX)
            }
            _ => 0,
        });
        tools.own_moves_fell.store(fallen, Ordering::SeqCst);
        let offer =
            if takes_move(card.choices.iter().map(|c| c.id.as_str())) && fallen < AI_FALLS_MAX {
                format!(
                    ", or try something of your own{} with own_move",
                    if fallen > 0 { ", another way," } else { "" }
                )
            } else {
                String::new()
            };
        let mut lines = card_lines(&card, owner, true, fallen);
        lines.push(format!(
            "{ask} with choose_card, with a choice id{offer}. Say why in one line with say, if your character would."
        ));
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let briefing = self.player_briefing(&handle, &refs).await?;
        self.wake_player(agent.clone(), PlayerWake::Card, &briefing, None)
            .await?;
        let Some(said) = tools.take_own_move() else {
            return Ok(());
        };
        // A seat that also gave its word has spoken: its words were only said aloud.
        if said.chose {
            self.game.declare(&handle.0, &said.words).await?;
            return Ok(());
        }
        let (made, answer) = self.card_words(&handle, &said.words).await?;
        if made {
            return Ok(());
        }
        let now = self.player_card(&handle).await?;
        // A Blade is asked again while the card waits for it; an owner, while it waits for the
        // call.
        let waits = now.as_ref().is_some_and(|n| {
            if owner {
                n.text == card.text && n.waiting_for.is_empty()
            } else {
                n.waiting_for.contains(&handle)
            }
        });
        let Some(now) = now.filter(|_| waits && !self.ended()) else {
            return Ok(());
        };
        self.table(|s| s.reset_retries(&handle.0));
        let mut lines = Vec::new();
        if let Some(answer) = answer {
            lines.push(format!("The DM answered your words: {answer}"));
        }
        lines.extend(card_lines(&now, owner, false, fallen));
        lines.push(format!(
            "Your words made no choice of the card. {ask} with choose_card, with a choice id."
        ));
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let briefing = self.player_briefing(&handle, &refs).await?;
        self.wake_player(agent, PlayerWake::Card, &briefing, None)
            .await?;
        // Words a second time are only said aloud: the card wants a choice now.
        if let Some(again) = tools.take_own_move() {
            self.game.declare(&handle.0, &again.words).await?;
        }
        Ok(())
    }

    /// The road card as `handle` sees it (Rule 3: an AI player's briefing comes from its own
    /// view).
    async fn player_card(&self, handle: &Handle) -> Result<Option<CardPlayer>, WakeError> {
        let r = self
            .observed(&handle.0, json!({"cmd": "get_state"}))
            .await?;
        Ok(match r.result {
            Some(CommandResult::GetState {
                state: State::Player { world, .. },
            }) => world.and_then(|w| w.card),
            _ => None,
        })
    }

    /// A player's own words on the road card (API-56, design §1.1, §1.8): said aloud, then one
    /// `card_words` wake, in which the DM makes them an own move on the card or only answers them.
    /// Engine lines wait under the DM's narration. Gives back whether an own move went on the
    /// card, and the DM's answer.
    async fn card_words(
        self: &Arc<Self>,
        handle: &Handle,
        words: &str,
    ) -> Result<(bool, Option<String>), WakeError> {
        let said = self.game.declare(&handle.0, words).await?;
        if !said.ok {
            return Ok((false, None));
        }
        let Some(card) = self.dm_world().await?.and_then(|w| w.card) else {
            return Ok((false, None));
        };
        if self.ended() {
            return Ok((false, None));
        }
        // One own move at a time (decision 0081): while one is among the choices the words are
        // answered.
        let takes = takes_move(card.choices.iter().map(|c| c.id.as_str()));
        let answer_only = if !takes {
            Some("the card has an own move waiting for the table's word")
        } else if names_a_number(words) {
            Some("the words name a number no player may see")
        } else {
            None
        };
        let earlier = self.falls_line(&card.id);
        self.game.flush().await?;
        let head = i64::try_from(self.log_head()).unwrap_or(i64::MAX);
        self.dm_tools.set_card_words(Some(CardWords {
            actor: handle.clone(),
            words: cut_at_word(words, OWN_MOVE_MAX_CHARS),
            answer_only: answer_only.map(str::to_string),
        }));
        self.dm_tools.set_own_move_made(false);
        self.dm_tools.set_card_answer(None);
        self.table(|s| {
            s.hold = Some(Arc::new(move |e: &Event| super::seq(e) > head));
        });
        let mut lines = vec![
            format!(
                "A player's words on the road card: {} says or does: \"{words}\"",
                handle.0
            ),
            card_drawn_line(&value(&card)),
            match answer_only {
                Some(why) => format!(
                    "These words make no move ({why}): call own_move_or_answer with your narration only, one or two sentences, and the card waits. The scene still answers: a person on the card, if there is one, says what the plan would cost them or asks something back."
                ),
                None => OWN_MOVE_RULE.into(),
            },
        ];
        // After a fall (decision 0081): the earlier tries, the way rule, and what was said.
        if let Some(earlier) = earlier.filter(|_| answer_only.is_none()) {
            lines.push(earlier);
            lines.push("The same skill toward the same choice will be refused: a move must be another way. If these words are the same attempt again, make no move: a person in the scene says it has been tried.".into());
            lines.push("A later move goes on from what the earlier tries already said to a person on the card. If these words unsay it, answer them with that person holding the table to what it already said, and make no move.".into());
        }
        let woke = self.wake_dm(DmWake::CardWords, None, &lines).await;
        self.table(|s| s.hold = None);
        self.dm_tools.set_card_words(None);
        woke?;
        self.game.flush().await?;
        let made = self.dm_tools.own_move_made();
        let answer = self.dm_tools.card_answer();
        // The run report counts words a card took no move from (design §1.8).
        if !made && takes {
            self.system(&format!(
                "no fitting choice: {}'s words on the road card {} made no own move",
                handle.0, card.id
            ));
        }
        Ok((made, answer))
    }

    /// The human's word on a road card: a number, or their own words (AGT-99), which the DM may
    /// make an own move on the card. As a Blade the human speaks first (AGT-87); as the caravan's
    /// owner they call last.
    async fn human_card(self: &Arc<Self>, mut card: CardDm, owner: bool) -> Result<(), WakeError> {
        let human = self.human()?;
        let w = self.words();
        // The card's words once; after words said at the table only the choices again (AGT-96).
        let mut show_card = true;
        loop {
            if self.ended() {
                return Ok(());
            }
            let choices = self.show_card(&card, &human, owner, show_card).await?;
            show_card = false;
            let n = i64::try_from(choices.len()).unwrap_or(i64::MAX);
            // The prompt keeps "or your own words" after a move (design §1.8).
            let intent = self
                .ask(HumanPrompt::Card {
                    line: Some(w.card_prompt().into()),
                })
                .await;
            self.st(|st| st.card_list = None);
            let Some(intent) = intent? else {
                return Ok(());
            };
            match intent {
                PlayerIntent::Option { number } => {
                    let Some(picked) = choices.iter().find(|c| c.number == number) else {
                        self.info(w.no_such_number(), &w.still_waits(n));
                        continue;
                    };
                    if self.word_on_card(&card, &human, picked, owner).await? {
                        return Ok(());
                    }
                    show_card = true;
                }
                PlayerIntent::Text { text, .. } => {
                    // Words on the card: the DM makes them an own move, or answers them in the
                    // scene and the card still waits for a choice (AGT-96, AGT-99).
                    let (made, answer) = self.card_words(&human, &text).await?;
                    if made {
                        self.log(
                            RecordKind::Intent,
                            &format!("{} on the road card: own move \"{text}\"", human.0),
                            &human.0,
                            About::default(),
                        );
                        return Ok(());
                    }
                    if let Some(now) = self.dm_world().await?.and_then(|w| w.card) {
                        card = now;
                    }
                    // Only a wake that gave no answer says the road still waits (AGT-114).
                    if answer.is_none() {
                        self.info(w.said_at_table(), &w.still_waits(n));
                    }
                }
                _ => {
                    self.info(w.on_the_road(), &w.still_waits(n));
                }
            }
        }
    }

    /// Shows the human the card, its words first when `show_card`, and the numbered choices, which
    /// it returns.
    async fn show_card(
        &self,
        card: &CardDm,
        human: &Handle,
        owner: bool,
        show_card: bool,
    ) -> Result<Vec<Choice>, WakeError> {
        let w = self.words();
        // The card's words in the run's language, as the seat read them from its deck.
        let seen = self.table(|s| {
            s.card_on_seat()
                .filter(|c| c.id.as_deref() == Some(card.id.as_str()))
                .cloned()
        });
        let choices = self.choices_on_card(card, human, seen.as_ref());
        let decides = if owner {
            w.your_caravan()
        } else if card.target == CardTarget::Caravan {
            w.merchant_decides()
        } else {
            w.blades_decide()
        };
        // The card as the human's own world view has it, in the seat's words (AGT-140).
        let state = self.human_state().await?;
        let fell = self.st(|st| {
            st.fell_line
                .as_ref()
                .filter(|(c, _)| *c == card.id)
                .map(|(_, rolled)| w.own_move_fell(*rolled))
        });
        let viewed = match &state {
            Some(State::Player {
                world: Some(world), ..
            }) => world.card.clone(),
            _ => None,
        };
        let data = viewed.map(|v| {
            self.table(|s| {
                let words = SeatCardWords {
                    text: seen.as_ref().map(|c| c.text.clone()),
                    choices: seen.as_ref().map(|c| c.choices.clone()),
                    own_move: seen.as_ref().and_then(|c| c.own_move.clone()),
                };
                Box::new(card_data(&v, decides, &s.names, &words, fell))
            })
        });
        if show_card {
            let text = seen.as_ref().map_or(&card.text, |s| &s.text);
            self.show(TableEvent::Info {
                title: w.on_the_road().into(),
                text: [text.as_str(), decides].join("\n"),
                sheet: None,
                card: data.clone(),
            });
        }
        // The fall's one line, where the list it points at follows (decision 0079).
        if let Some(fell) = fell {
            self.info(w.on_the_road(), fell);
            self.st(|st| st.fell_line = None);
        }
        let mut lines = choice_lines(&choices);
        if takes_move(card.choices.iter().map(|c| c.id.as_str())) {
            lines.push(w.own_move_line().into());
        }
        let list = TableEvent::Options {
            title: Some(w.choices_title().into()),
            back: None,
            note: None,
            lines,
            choices: choices.clone(),
            budget: None,
            preset: None,
            unavailable: None,
            uses: None,
            card: data,
        };
        self.st(|st| st.card_list = Some(list.clone()));
        self.show(list);
        Ok(choices)
    }

    /// The card's choices, numbered, in the words the seat read from its deck.
    fn choices_on_card(
        &self,
        card: &CardDm,
        human: &Handle,
        seen: Option<&CardOnSeat>,
    ) -> Vec<Choice> {
        let shown_choices: Vec<(String, String)> = card
            .choices
            .iter()
            .map(|c| {
                let t = seen
                    .and_then(|s| s.choices.get(&c.id).cloned())
                    .unwrap_or_else(|| c.text.clone());
                (c.id.clone(), t)
            })
            .collect();
        self.table(|s| {
            let seen_card = CardSeen {
                choices: shown_choices
                    .iter()
                    .map(|(i, t)| (i.as_str(), t.as_str()))
                    .collect(),
                said: card
                    .said
                    .iter()
                    .map(|x| (&x.actor, x.choice.as_str()))
                    .collect(),
                own_move: card.own_move.as_ref().map(|m| (&m.actor, m.skill)),
            };
            card_choices(&seen_card, self.words(), Some(human), &s.names).0
        })
    }

    /// The human's word on the card, by its number. Returns whether the engine took it.
    async fn word_on_card(
        self: &Arc<Self>,
        card: &CardDm,
        human: &Handle,
        picked: &Choice,
        owner: bool,
    ) -> Result<bool, WakeError> {
        let since = self.log_head();
        let id = picked
            .about
            .as_ref()
            .map(|a| a.id.clone())
            .unwrap_or_default();
        let outcome = send(
            &self.game,
            &human.0,
            json!({"cmd": "choose_card", "actor": human, "choice": id}),
            |_| "your word is given".into(),
            None,
            None,
        )
        .await?;
        if !outcome.ok {
            self.human_rejected(&outcome, None);
            return Ok(false);
        }
        self.log(
            RecordKind::Intent,
            &format!("{} on the road card: {}", human.0, picked.label),
            &human.0,
            About::default(),
        );
        // A word for a move that fell was taken back (decision 0079): the fall's
        // wake tells it, not this line.
        let fell = id == OWN_MOVE && self.move_fell_since(since, &card.id).await?;
        if !fell {
            let gave = if owner {
                "made the caravan's call"
            } else {
                "gave their word"
            };
            let line = format!("{} {gave} on the road card: {}", human.0, picked.label);
            self.table(|s| s.tell_dm(&line));
        }
        Ok(true)
    }

    /// The human's level-up, one choice at a time: the recommended pick in one line first, then
    /// each option with its summary. A choice that wants several picks takes them one number at
    /// a time.
    pub(super) async fn human_level_up(self: &Arc<Self>, prompt_id: &str) -> Result<(), WakeError> {
        let human = self.human()?;
        let mut choice = self.st(|st| {
            st.level_choice
                .clone()
                .filter(|c| c.prompt_id.0 == prompt_id)
        });
        if choice.is_none() {
            // The engine gives the open choice again on a second level_up.
            let again = send(
                &self.game,
                &human.0,
                json!({"cmd": "level_up", "actor": human}),
                |_| "the open choice".into(),
                None,
                None,
            )
            .await?;
            choice = if again.ok { choice_of(&again) } else { None };
            if choice.as_ref().is_none_or(|c| c.prompt_id.0 != prompt_id) {
                return self.answer_level_up(&human, prompt_id, &[], None).await;
            }
        }
        let Some(choice) = choice else { return Ok(()) };
        let w = self.words();
        let mut picked: Vec<String> = Vec::new();
        loop {
            if self.ended() {
                return Ok(());
            }
            let (choices, title) = self.table(|s| {
                let talk = SeatTalk {
                    words: w,
                    names: &s.names,
                };
                let choices = level_up_choices(&choice, &picked, talk);
                let fallback = if s.names.language == Language::Ru {
                    "выбор"
                } else {
                    choice.label.as_str()
                };
                let label = s.names.thing(&choice.label, fallback);
                let more = i64::from(choice.picks) - i64::try_from(picked.len()).unwrap_or(0);
                let title = w.level_title(
                    i64::from(choice.level),
                    &label,
                    (choice.picks > 1).then_some(more),
                );
                (choices, title)
            });
            self.show(TableEvent::Options {
                title: Some(title),
                back: None,
                note: None,
                lines: choice_lines(&choices),
                choices: choices.clone(),
                budget: None,
                preset: Some(1),
                unavailable: None,
                uses: None,
                card: None,
            });
            let Some(intent) = self.ask(HumanPrompt::LevelUp {}).await? else {
                return Ok(());
            };
            let PlayerIntent::Option { number } = intent else {
                self.info(w.level_up(), w.level_up_hint());
                continue;
            };
            let Some(at) = choices.iter().find(|c| c.number == number) else {
                let n = i64::try_from(choices.len()).unwrap_or(i64::MAX);
                self.info(w.no_such_number(), &w.pick_range(n));
                continue;
            };
            let id = at.about.as_ref().map(|a| a.id.clone()).unwrap_or_default();
            if id == "recommended" {
                return self
                    .answer_level_up(&human, prompt_id, &[], Some(&choice))
                    .await;
            }
            picked.push(id);
            if picked.len() >= usize::from(choice.picks) {
                return self
                    .answer_level_up(&human, prompt_id, &picked, Some(&choice))
                    .await;
            }
        }
    }

    /// An AI player left its level-up open (a failed wake): the engine takes the recommended
    /// picks for it, straight to the engine, as the combat fallbacks go.
    pub(super) async fn recommended_level_up(
        &self,
        handle: &Handle,
        prompt_id: &str,
    ) -> Result<(), WakeError> {
        self.fell_back(
            self.cause_of(&handle.0),
            &format!(
                "{} left a level-up choice open: the recommended pick",
                handle.0
            ),
            &handle.0,
        );
        let r = self
            .observed(
                &handle.0,
                json!({"cmd": "answer_level_up", "actor": handle, "prompt_id": prompt_id, "picks": []}),
            )
            .await?;
        if !r.ok {
            let why = r.error.map(|e| e.message).unwrap_or_default();
            return Err(WakeError::Failed(format!(
                "{}'s level-up won't take its recommended pick: {why}",
                handle.0
            )));
        }
        self.settle().await
    }

    /// Sends one level-up answer as `handle`'s own viewer; empty `picks` takes the recommended.
    async fn answer_level_up(
        &self,
        handle: &Handle,
        prompt_id: &str,
        picks: &[String],
        choice: Option<&LevelUpChoice>,
    ) -> Result<(), WakeError> {
        let outcome = send(
            &self.game,
            &handle.0,
            json!({"cmd": "answer_level_up", "actor": handle, "prompt_id": prompt_id, "picks": picks}),
            |_| "answered".into(),
            None,
            None,
        )
        .await?;
        if self.table(|s| s.human.as_ref() == Some(handle)) {
            if !outcome.ok {
                self.st(|st| st.level_choice = None);
                // The choice stays open and is asked again (step), its words fetched anew.
                self.human_rejected(&outcome, None);
                return Ok(());
            }
            let next = choice_of(&outcome);
            self.st(|st| st.level_choice = next.clone());
            let name = |id: &String| {
                choice
                    .and_then(|c| c.options.iter().rfind(|o| &o.id == id))
                    .map_or_else(|| id.clone(), |o| o.name.clone())
            };
            let took = if picks.is_empty() {
                "the recommended".to_string()
            } else {
                picks.iter().map(name).collect::<Vec<_>>().join(", ")
            };
            self.log(
                RecordKind::Intent,
                &format!("{} levels up: {took}", handle.0),
                &handle.0,
                About::default(),
            );
            if next.is_none() {
                let line = format!("{} reached a new level.", handle.0);
                self.table(|s| s.tell_dm(&line));
            }
        } else if !outcome.ok {
            return Err(WakeError::Failed(format!(
                "{}'s level-up won't take its recommended pick: {}",
                handle.0, outcome.text
            )));
        }
        self.settle().await
    }

    /// A road step the DM proposed (AGT-80): whoever drives the caravan takes it, or not yet.
    pub(super) async fn answer_road(self: &Arc<Self>) -> Result<(), WakeError> {
        let Some(step) = self.table(|s| s.road.take()) else {
            return Ok(());
        };
        if self.in_combat() || self.campaign.is_none() {
            return Ok(());
        }
        let Some(owner) = self.dm_world().await?.map(|w| w.caravan.owner) else {
            return Ok(());
        };
        let npc_owned = owner.contains(':');
        let lodging = match step {
            RoadStep::Inn => Some(Lodging::Inn),
            RoadStep::Camp => Some(Lodging::Camp),
            RoadStep::MoveOn => None,
        };
        let human = self.table(|s| s.human.clone());
        if let Some(human) = human.filter(|h| h.0 == owner || npc_owned) {
            return self.human_road(&human, lodging).await;
        }
        let driver = if npc_owned {
            self.table(|s| s.players.first().cloned())
        } else {
            Some(Handle(owner))
        };
        let Some(agent) = driver.and_then(|d| self.agent(&d)) else {
            return Ok(());
        };
        let handle = agent.handle().clone();
        self.table(|s| s.reset_retries(&handle.0));
        let ask = if let Some(at) = lodging {
            let step_word = word(&at);
            format!(
                "The party is settling down for the night, as the DM tells it. You drive the caravan: end the day with rest_night with where {step_word}, or say in one line with say why your character keeps going."
            )
        } else {
            "The party is ready to move on, as the DM tells it. You drive the caravan: move it on with travel, or say in one line with say why your character waits.".to_string()
        };
        let briefing = self.player_briefing(&handle, &[ask.as_str()]).await?;
        let _: Woke = self
            .wake_player(agent, PlayerWake::Road, &briefing, None)
            .await?;
        Ok(())
    }

    /// The human's word on a road step: the lines that take it, or not yet. `lodging` is where
    /// the night is spent; with none the step is moving on.
    async fn human_road(
        self: &Arc<Self>,
        human: &Handle,
        lodging: Option<Lodging>,
    ) -> Result<(), WakeError> {
        let rest = lodging.is_some();
        let state = self.human_state().await?;
        let Some(State::Player {
            world: Some(world), ..
        }) = state
        else {
            return Ok(());
        };
        if !world.drives {
            return Ok(());
        }
        let w = self.words();
        let lines = self.road_lines(&world, human, rest);
        if !lines
            .iter()
            .any(|c| !matches!(c.act, Some(ChoiceAct::Scout {})))
        {
            let what = if rest {
                "end the day"
            } else {
                "move the caravan on"
            };
            let line = format!(
                "{} can't {what} now: nothing on the road offers it. Go on in fiction.",
                human.0
            );
            self.table(|s| s.tell_dm(&line));
            return Ok(());
        }
        let mut choices = with_not_yet(lines.clone(), w.not_yet());
        let preset = choices
            .iter()
            .position(
                |c| matches!(&c.act, Some(ChoiceAct::RestNight { at }) if Some(*at) == lodging),
            )
            .map_or(1, |i| u32::try_from(i + 1).unwrap_or(1));
        // The human has seen *Walk ahead as the scout*: the AI Blades may scout now.
        if lines
            .iter()
            .any(|c| matches!(c.act, Some(ChoiceAct::Scout {})))
        {
            self.table(|s| s.scout_offered = true);
        }
        self.game.flush().await?;
        let title = if rest { w.the_night() } else { w.the_road() };
        loop {
            if self.ended() {
                return Ok(());
            }
            self.show_road_list(title, &choices, preset);
            let Some(intent) = self.ask(HumanPrompt::Road {}).await? else {
                return Ok(());
            };
            // `/options` shows the road's own list again.
            if matches!(intent, PlayerIntent::Command { .. }) {
                continue;
            }
            let Some(picked) = picked_line(&choices, &intent).cloned() else {
                let n = i64::try_from(choices.len()).unwrap_or(i64::MAX);
                self.info(title, &w.pick_or_enter(n));
                continue;
            };
            let Some(act) = picked.act.clone() else {
                self.not_yet(human, rest);
                return Ok(());
            };
            let outcome = self.human_act(&act).await?;
            if !outcome.ok {
                self.human_rejected(&outcome, Some(&act));
                continue;
            }
            self.log(
                RecordKind::Intent,
                &format!("{} picked: {}", human.0, picked.label),
                &human.0,
                About::default(),
            );
            let line = format!("{} took an option: {}", human.0, picked.label);
            self.table(|s| s.tell_dm(&line));
            // Walking ahead isn't moving on: the road asks again, without the scout line.
            if !matches!(act, ChoiceAct::Scout {}) {
                return Ok(());
            }
            choices.retain(|c| !matches!(c.act, None | Some(ChoiceAct::Scout {})));
            choices = with_not_yet(choices, w.not_yet());
        }
    }

    /// The road's own lines for this step: the night, or moving on, where a Hired Blade may also
    /// walk ahead as the scout first (AGT-90).
    fn road_lines(&self, world: &WorldPlayer, human: &Handle, rest: bool) -> Vec<Choice> {
        let words = self.words();
        self.table(|s| {
            let talk = SeatTalk {
                words,
                names: &s.names,
            };
            road_choices(world, 1, Some(human), talk)
                .into_iter()
                .filter(|c| match &c.act {
                    Some(ChoiceAct::RestNight { .. }) => rest,
                    Some(ChoiceAct::Travel { .. } | ChoiceAct::Scout {}) => !rest,
                    _ => false,
                })
                .collect()
        })
    }

    /// Shows the road's list. The line Enter takes ends in the mark (AGT-101).
    fn show_road_list(&self, title: &str, choices: &[Choice], preset: u32) {
        let w = self.words();
        let marked: Vec<Choice> = choices
            .iter()
            .map(|c| {
                if c.number == preset {
                    Choice {
                        label: format!("{} {}", c.label, w.marked()),
                        ..c.clone()
                    }
                } else {
                    c.clone()
                }
            })
            .collect();
        self.show(TableEvent::Options {
            title: Some(title.into()),
            back: None,
            note: None,
            lines: choice_lines(&marked),
            choices: choices.to_vec(),
            budget: None,
            preset: Some(preset),
            unavailable: None,
            uses: None,
            card: None,
        });
    }

    /// The human puts the road step off: the DM goes on from there.
    fn not_yet(&self, human: &Handle, rest: bool) {
        self.log(
            RecordKind::Intent,
            &format!("{} picked: not yet", human.0),
            &human.0,
            About::default(),
        );
        let stays = if rest {
            "the party stays up"
        } else {
            "the caravan stays where it is"
        };
        let line = format!("{} says not yet: {stays}. Go on from there.", human.0);
        self.table(|s| s.tell_dm(&line));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_move_words_are_cut_at_a_word() {
        assert_eq!(cut_at_word("  short words  ", 300), "short words");
        let long = "word ".repeat(80);
        let cut = cut_at_word(&long, 300);
        assert!(cut.chars().count() <= 300);
        assert!(cut.ends_with("word"));
        let one = "x".repeat(400);
        assert_eq!(cut_at_word(&one, 300).chars().count(), 300);
    }

    #[test]
    fn suggested_cards_are_read_from_json_or_kept_as_written() {
        let read = read_suggested(
            "```json\n{\"cards\": [{\"id\": \"a\"}, 3, {\"id\": \"b\"}, {\"id\": \"c\"}], \"why\": [\"x\", 2, \"z\"]}\n```",
        );
        assert_eq!(
            read,
            SuggestedCards::Cards {
                cards: vec![json!({"id": "a"}), json!({"id": "b"})],
                why: vec!["x".into(), "2".into()],
            }
        );
        assert_eq!(
            read_suggested("no cards"),
            SuggestedCards::Unread {
                unread: "no cards".into()
            }
        );
        assert_eq!(
            read_suggested("{\"cards\": []}"),
            SuggestedCards::Unread {
                unread: "{\"cards\": []}".into()
            }
        );
    }

    #[test]
    fn a_number_no_player_may_see_is_found() {
        assert!(names_a_number("I beat DC 12 easily"));
        assert!(names_a_number("AC 15"));
        assert!(!names_a_number("ADC 12"));
        assert!(!names_a_number("DC twelve"));
    }
}
