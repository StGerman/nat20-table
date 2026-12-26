//! The human asked with three suggested moves (AGT-181; nat20-app `docs/picture-book-design.md`
//! §7.1): when the suggester is asked, what the seat is sent, and the line `suggestions.jsonl`
//! gets once the question closes. The rows are asked for as soon as the Narrator's line stands
//! ([`TableLoop::with_moves_ahead`]), and again at the question if the story went on after it.
//! The question never waits for them, and rows that come after the answer are dropped.

use std::pin::pin;
use std::time::Instant;

use futures_util::FutureExt;
use futures_util::future::{Either, select};
use nat20_api_contract::{CommandResult, Response};
use nat20_seat_contract::{HumanPrompt, PlayerIntent, SuggestState};
use serde_json::json;

use super::{TableLoop, ms_since};
use crate::agents::{Seat, WakeError};
use crate::suggest::{NoRows, Rows, Suggester, Suggestion, Written, seat_of, sent_of};
use crate::tools::sheet_text;
use crate::view::format_state;

impl TableLoop {
    /// Plays `game`, and meanwhile asks for rows each time the Narrator's line stands: his turn
    /// goes on for some seconds after it, and most of the time nothing more happens in them.
    pub(super) async fn with_moves_ahead<T>(&self, game: impl Future<Output = T>) -> T {
        let ended = match select(pin!(game), pin!(self.write_ahead())).await {
            Either::Left((ended, _)) => ended,
            Either::Right(((), game)) => game.await,
        };
        if let Some(suggester) = &self.suggester {
            self.put_down(suggester).await;
        }
        ended
    }

    /// Asks for rows after each line of the Narrator's, for as long as it is polled.
    async fn write_ahead(&self) {
        let Some(suggester) = &self.suggester else {
            return;
        };
        let told = self.table(|s| s.told.clone());
        loop {
            told.notified().await;
            let asks = self.table(|s| s.question.is_none() && s.ended.is_none());
            if asks && self.suggests_at(&HumanPrompt::Explore {}).is_some() {
                // What the engine refuses here the question will meet, and say so.
                let _ = self.moves_for(suggester, None).await;
            }
        }
    }

    /// Asks the human. At an open question out of a fight, three moves go with it.
    pub(super) async fn ask_with_moves(
        &self,
        seat: &dyn Seat,
        prompt: &HumanPrompt,
    ) -> PlayerIntent {
        let Some(suggester) = self.suggests_at(prompt) else {
            return seat.ask(prompt.clone()).await;
        };
        let asked = Instant::now();
        let open = seat.ask_open(prompt.clone()).await;
        let mut answer = open.answer;
        let mut question = suggester.question(&open.id, self.book(|b| b.scenes.last().cloned()));
        let first = tokio::select! {
            biased;
            answer = &mut answer => Some(answer),
            offered = self.offer_moves(seat, suggester, asked, &mut question) => {
                match offered {
                    Ok(rows) => {
                        question.rows_ms = Some(ms_since(asked));
                        question.rows = Some(rows);
                    }
                    Err(why) => question.none = Some(why),
                }
                None
            }
        };
        if first.is_some() {
            question.none = Some(NoRows::Late);
        }
        // Chosen silence stands for its moment as rows do: asked again, it costs no call.
        if question.rows.is_none() && question.none != Some(NoRows::Quiet) {
            self.put_down(suggester).await;
        }
        let answer = match first {
            Some(answer) => answer,
            None => answer.await,
        };
        question.answer_ms = ms_since(asked);
        question.sent = sent_of(&answer.intent);
        if let Some(met) = answer.suggestions {
            question.seen = Some(met.seen);
            question.tapped = Some(met.tapped);
        }
        suggester.log(&question);
        answer.intent
    }

    /// The suggester, when this prompt gets moves: an open question, out of a fight, with the
    /// suggestions on.
    pub(super) fn suggests_at(&self, prompt: &HumanPrompt) -> Option<&Suggester> {
        let open = matches!(prompt, HumanPrompt::Explore {})
            && !self.in_combat()
            && !self.st(|st| st.suggest_off);
        self.suggester.as_ref().filter(|_| open)
    }

    /// Sends the seat the rows for the open `question`, asked at `asked`, or none. Rows that are
    /// there already are sent at once: written ahead, or those of the same moment asked again.
    async fn offer_moves(
        &self,
        seat: &dyn Seat,
        suggester: &Suggester,
        asked: Instant,
        question: &mut Suggestion,
    ) -> Rows {
        let offered = match self.moves_for(suggester, Some(&question.ask)).await {
            Err(_) => Err(NoRows::Error),
            Ok(moves) => {
                question.rows_from = moves.ask.filter(|ask| *ask != question.ask);
                if question.rows_from.is_none() {
                    let ahead = asked.checked_duration_since(moves.since);
                    question.ahead_ms = ahead.map(|d| u64::try_from(d.as_millis()).unwrap_or(0));
                }
                let rows = match moves.rows.clone().now_or_never() {
                    Some(rows) => rows,
                    None => {
                        seat.suggest(SuggestState::Waiting, None).await;
                        let end = tokio::time::Instant::from_std(asked + suggester.limit());
                        let rows = tokio::time::timeout_at(end, moves.rows).await;
                        rows.unwrap_or(Err(NoRows::Timeout))
                    }
                };
                // They are the table's words to the player, guarded as a companion's are.
                rows.and_then(|rows| {
                    let refused = self.table(|s| rows.iter().any(|r| s.guarded(r).is_some()));
                    if refused {
                        Err(NoRows::Unusable)
                    } else {
                        Ok(rows)
                    }
                })
            }
        };
        match &offered {
            Ok(rows) => {
                if question.rows_from.is_none() {
                    suggester.sent(rows);
                }
                seat.suggest(SuggestState::Rows, Some(rows.clone())).await;
            }
            Err(_) => seat.suggest(SuggestState::None, None).await,
        }
        offered
    }

    /// The rows for the story as it stands, asked for now unless they were already; for the
    /// question `ask` once one is open.
    async fn moves_for(
        &self,
        suggester: &Suggester,
        ask: Option<&str>,
    ) -> Result<Written, WakeError> {
        let mut last = suggester.written.lock().await;
        let (sheet, sees, heard) = self.moment(suggester).await?;
        let moment = suggester.message(&sheet, &sees, &[], &heard);
        let same = last.take_if(|w| w.moment == moment);
        let mut moves = match same {
            Some(moves) => moves,
            None => {
                self.unread(suggester, last.take());
                let offered = suggester.offered();
                let message = suggester.message(&sheet, &sees, &offered, &heard);
                suggester.write(moment, message)
            }
        };
        if moves.ask.is_none()
            && let Some(ask) = ask
        {
            self.record_moves(suggester, &moves.message, Some(ask));
            moves.ask = Some(ask.into());
        }
        *last = Some(moves.clone());
        Ok(moves)
    }

    /// Cuts the call still out and forgets the rows: the next question asks for its own.
    async fn put_down(&self, suggester: &Suggester) {
        let last = suggester.written.lock().await.take();
        self.unread(suggester, last);
    }

    /// Rows no question was given were still written by a model that read the message: it goes to
    /// the run's inputs too, for the leak scan.
    fn unread(&self, suggester: &Suggester, moves: Option<Written>) {
        if let Some(moves) = moves.filter(|m| m.ask.is_none()) {
            self.record_moves(suggester, &moves.message, None);
        }
    }

    fn record_moves(&self, suggester: &Suggester, message: &str, ask: Option<&str>) {
        let seat = seat_of(&suggester.hero().0);
        self.table(|s| s.record_input_at(&seat, message, false, ask));
    }

    /// What the suggester reads now: the sheet, what the character sees and the last story lines,
    /// the human's own view, as an AI player in this seat would have it (Rule 3).
    async fn moment(
        &self,
        suggester: &Suggester,
    ) -> Result<(String, String, Vec<String>), WakeError> {
        let hero = suggester.hero();
        let sheet = self
            .request(&hero.0, json!({"cmd": "get_sheet", "actor": hero}))
            .await?;
        let state = self.request(&hero.0, json!({"cmd": "get_state"})).await?;
        let heard = self.table(|s| s.heard.clone());
        Ok((sheet_text(&sheet), sees(&state), heard))
    }
}

/// The state as an agent reads it.
fn sees(state: &Response) -> String {
    match &state.result {
        Some(CommandResult::GetState { state }) => format_state(state),
        _ => String::new(),
    }
}
