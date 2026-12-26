//! The human asked with three suggested moves (AGT-181; nat20-app `docs/picture-book-design.md`
//! §7.1): when the suggester is asked, what the seat is sent, and the line `suggestions.jsonl`
//! gets once the question closes. The question never waits for the rows, and rows that come
//! after the answer are dropped.

use std::time::Instant;

use nat20_api_contract::{CommandResult, Response};
use nat20_seat_contract::{HumanPrompt, PlayerIntent, SuggestState};
use serde_json::json;

use super::{TableLoop, ms_since};
use crate::agents::{Seat, WakeError};
use crate::suggest::{NoRows, Suggester, seat_of, sent_of};
use crate::tools::sheet_text;
use crate::view::format_state;

/// The last rows suggested: what they were written from, and the ask they were written for.
pub(super) struct Offered {
    message: String,
    rows: Vec<String>,
    ask: String,
}

impl TableLoop {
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
        let answer = tokio::select! {
            biased;
            answer = &mut answer => {
                question.none = Some(NoRows::Late);
                answer
            }
            offered = self.offer_moves(seat, suggester, &open.id) => {
                match offered {
                    Ok(offered) => {
                        question.rows_ms = Some(ms_since(asked));
                        question.rows_from = (offered.ask != open.id).then(|| offered.ask.clone());
                        question.rows = Some(offered.rows.clone());
                        self.st(|st| st.suggested = Some(offered));
                    }
                    Err(why) => question.none = Some(why),
                }
                answer.await
            }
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

    /// Sends the seat the rows for the open ask `ask`: those it was sent last when nothing has
    /// happened since, else new ones, or none.
    async fn offer_moves(
        &self,
        seat: &dyn Seat,
        suggester: &Suggester,
        ask: &str,
    ) -> Result<Offered, NoRows> {
        let message = self.moves_message(suggester).await;
        let again = self.st(|st| {
            st.suggested
                .take()
                .filter(|o| message.as_ref().is_ok_and(|m| *m == o.message))
        });
        let offered = match (again, message) {
            (Some(offered), _) => Ok(offered),
            (None, Err(_)) => Err(NoRows::Error),
            (None, Ok(message)) => {
                seat.suggest(SuggestState::Waiting, None).await;
                self.table(|s| {
                    s.record_input_at(&seat_of(&suggester.hero().0), &message, false, Some(ask));
                });
                let rows = suggester.rows(&message).await.and_then(|rows| {
                    // They are the table's words to the player, guarded as a companion's are.
                    let refused = self.table(|s| rows.iter().any(|r| s.guarded(r).is_some()));
                    if refused {
                        Err(NoRows::Unusable)
                    } else {
                        Ok(rows)
                    }
                });
                rows.map(|rows| Offered {
                    message,
                    rows,
                    ask: ask.into(),
                })
            }
        };
        match &offered {
            Ok(offered) => {
                seat.suggest(SuggestState::Rows, Some(offered.rows.clone()))
                    .await;
            }
            Err(_) => seat.suggest(SuggestState::None, None).await,
        }
        offered
    }

    /// What the suggester reads now: the human's own view, as an AI player in this seat would
    /// have it (Rule 3).
    async fn moves_message(&self, suggester: &Suggester) -> Result<String, WakeError> {
        let hero = suggester.hero();
        let sheet = self
            .request(&hero.0, json!({"cmd": "get_sheet", "actor": hero}))
            .await?;
        let state = self.request(&hero.0, json!({"cmd": "get_state"})).await?;
        let heard = self.table(|s| s.heard.clone());
        Ok(suggester.message(&sheet_text(&sheet), &sees(&state), &heard))
    }
}

/// The state as an agent reads it.
fn sees(state: &Response) -> String {
    match &state.result {
        Some(CommandResult::GetState { state }) => format_state(state),
        _ => String::new(),
    }
}
