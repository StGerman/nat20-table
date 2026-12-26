//! A turn that is not its character's own (protocol §4.22, decision 0157, design
//! `tier-one-in-the-world-design.md` §5): the seat resists first, and when that fails the Narrator
//! plays the body, or the table itself when the hold leaves nothing to choose.

use std::sync::Arc;

use nat20_api_contract::{
    ActionOption, Awaiting, CommandResult, CompelledKind, Driven, Event, EventKind, Handle,
};
use nat20_seat_contract::{HumanPrompt, PlayerIntent, TableEvent};
use serde_json::{Value, json};

use super::{LoopState, TableLoop};
use crate::agents::WakeError;
use crate::hold_lines::{RESIST, not_yours_yet};
use crate::transcript::DmWake;
use crate::view::format_options;

/// The Narrator's wakes one driven turn may take: the first, and one after each of two reactions
/// that broke in.
const DRIVE_WAKES: u32 = 3;
/// The steps of a word the table follows by itself: a walk, and what is left of it after the
/// reactions it provokes.
const WORD_STEPS: u32 = 4;

/// Whose decision a creature's turn waits for.
enum Turn {
    /// The creature's own.
    Own,
    /// The creature's, and it has to resist first.
    Owes,
    /// Whoever drives the body: its options now, as the Narrator reads them.
    Driven(Box<Body>),
}

/// A driven body, and what it can do now.
struct Body {
    driven: Driven,
    options: Vec<ActionOption>,
    listed: String,
}

/// A held creature's turn that is under way: a reaction may break in and give it back.
#[derive(Debug, Clone)]
pub(super) struct OpenTurn {
    actor: Handle,
    /// Where the log stood when the turn opened.
    since: u64,
    /// The save is failed: the body is driven.
    driven: bool,
    /// Steps taken: the Narrator's wakes, or a word's own.
    steps: u32,
    /// The body did something.
    acted: bool,
    /// Its driver said the turn ends.
    ends: bool,
}

impl TableLoop {
    /// A combat turn of `actor`'s, the human's or an AI player's: resisted first when something
    /// holds them, then driven or their own.
    pub(super) async fn combat_turn(self: &Arc<Self>, actor: &Handle) -> Result<(), WakeError> {
        if !self.goes_on(actor).await? {
            self.st(|st| st.open_turn = None);
            self.narrate_new(None).await?;
            if !self.is_turn_of(actor) {
                return Ok(());
            }
        }
        let mut turn = self.whose_turn(actor).await?;
        if matches!(turn, Turn::Owes) {
            self.open_turn(actor);
            self.resist(actor).await?;
            if self.ended() || !self.is_turn_of(actor) {
                return Ok(());
            }
            turn = self.whose_turn(actor).await?;
        }
        if let Turn::Driven(body) = turn {
            self.open_turn(actor);
            self.driven_turn(actor, *body).await?;
            // A reaction broke in, or the turn is over; else the hold is, and the rest is theirs.
            if self.ended() || !self.is_turn_of(actor) || self.st(|st| st.open_turn.is_some()) {
                return Ok(());
            }
        } else if matches!(turn, Turn::Owes) {
            return Ok(());
        }
        self.st(|st| st.open_turn = None);
        if self.table(|s| s.human.as_ref() == Some(actor)) {
            self.human_turn().await
        } else {
            self.player_turn(actor).await
        }
    }

    /// Whether `actor`'s held turn is still the one a reaction broke into.
    async fn goes_on(&self, actor: &Handle) -> Result<bool, WakeError> {
        match self.st(|st| st.open_turn.clone()) {
            Some(open) if open.actor == *actor => self.same_turn(actor, open.since).await,
            _ => Ok(false),
        }
    }

    /// Keeps `actor`'s held turn as the one under way, unless it is already.
    fn open_turn(&self, actor: &Handle) {
        let since = self.log_head();
        self.st(|st| {
            st.open_turn.get_or_insert_with(|| OpenTurn {
                actor: actor.clone(),
                since,
                driven: false,
                steps: 0,
                acted: false,
                ends: false,
            });
        });
    }

    fn held_turn<R: Default>(&self, f: impl FnOnce(&mut OpenTurn) -> R) -> R {
        self.st(|st| st.open_turn.as_mut().map(f).unwrap_or_default())
    }

    /// Asks the engine whose the turn is, as the Narrator, who sees a driven body's options.
    async fn whose_turn(&self, actor: &Handle) -> Result<Turn, WakeError> {
        let ask = json!({"cmd": "legal_actions", "actor": actor});
        let Some(CommandResult::LegalActions {
            options,
            can_end_turn,
            budget,
            driven,
            ..
        }) = self.observed("dm", ask).await?.result
        else {
            return Ok(Turn::Own);
        };
        if let Some(driven) = driven {
            let listed = format_options(&options, budget.as_ref(), can_end_turn, None);
            return Ok(Turn::Driven(Box::new(Body {
                driven,
                options,
                listed,
            })));
        }
        let owes = !can_end_turn && options.iter().any(|o| o.option_id.0 == RESIST);
        Ok(if owes { Turn::Owes } else { Turn::Own })
    }

    /// The save that opens a held creature's turn: the human presses it, the table presses it for
    /// an AI player with no model call (rule C3).
    async fn resist(self: &Arc<Self>, actor: &Handle) -> Result<(), WakeError> {
        if self.table(|s| s.human.as_ref() == Some(actor)) {
            return self.human_resists(actor).await;
        }
        self.decide(
            &actor.0,
            actor,
            json!({"cmd": "submit", "option_id": RESIST}),
        )
        .await?;
        self.game.flush().await?;
        Ok(())
    }

    /// The human's one move. Whatever they say or press is the try: nothing else is open to them.
    async fn human_resists(self: &Arc<Self>, human: &Handle) -> Result<(), WakeError> {
        self.show(TableEvent::Status {
            text: not_yours_yet(self.language()).into(),
        });
        self.offer_choices(true).await?;
        while !self.ended() && self.is_turn_of(human) {
            if !matches!(self.whose_turn(human).await?, Turn::Owes) {
                break;
            }
            let Some(intent) = self.ask(HumanPrompt::CombatTurn {}).await? else {
                break;
            };
            let number = match intent {
                PlayerIntent::Option { number } => number,
                PlayerIntent::Text { text, .. } => {
                    self.game.declare(&human.0, &text).await?;
                    1
                }
                PlayerIntent::Back {} => continue,
                _ => {
                    let w = self.words();
                    self.info(w.nothing_to_react(), w.pick_or_say());
                    continue;
                }
            };
            let Some((act, _)) = self.pick_choice(number) else {
                continue;
            };
            let outcome = self.human_act(&act).await?;
            if !outcome.ok {
                self.human_rejected(&outcome, Some(&act));
            }
        }
        Ok(())
    }

    /// The rest of a turn whose body is driven. It leaves the turn open when a reaction breaks in,
    /// tells it once it is over, and gives it back when the hold ends in it.
    async fn driven_turn(self: &Arc<Self>, actor: &Handle, body: Body) -> Result<(), WakeError> {
        self.held_turn(|open| open.driven = true);
        if self.table(|s| s.human.as_ref() == Some(actor)) {
            self.st(LoopState::clear_lists);
        }
        if body.driven.one_turn {
            self.follow_word(actor, body).await?;
        } else if self.held_turn(|open| !open.ends && open.steps < DRIVE_WAKES) {
            self.narrator_drives(actor, &body).await?;
        }
        if self.ended() || self.broken_into(actor).await? {
            return Ok(());
        }
        let open = self.st(|st| st.open_turn.take());
        if self.is_turn_of(actor) {
            if matches!(self.whose_turn(actor).await?, Turn::Own) {
                return self.narrate_new(None).await;
            }
            self.decide("dm", actor, json!({"cmd": "end_turn"})).await?;
        }
        if open.is_some_and(|open| !open.acted && !open.ends) {
            let line = format!("nobody chose for {}'s body: it stood still", actor.0);
            self.fell_back(self.cause_of("dm"), &line, "dm");
        }
        self.narrate_new(Some(actor)).await
    }

    /// Whether somebody's reaction holds up `actor`'s turn, which is not over yet.
    async fn broken_into(&self, actor: &Handle) -> Result<bool, WakeError> {
        if !matches!(self.awaiting(), Awaiting::Reaction { .. }) {
            return Ok(false);
        }
        let since = self.held_turn(|open| open.since);
        Ok(!self.turn_over(actor, since).await?)
    }

    /// The body does what the one word told it, and nothing is left to choose: the walk, or the
    /// one option there is (protocol §4.22, Command).
    async fn follow_word(self: &Arc<Self>, actor: &Handle, body: Body) -> Result<(), WakeError> {
        let mut body = body;
        while self.held_turn(|open| open.steps < WORD_STEPS) {
            self.held_turn(|open| open.steps += 1);
            let step = if let Some(point) = &body.driven.walk_to {
                json!({"cmd": "move", "to": {"kind": "point", "point": point}, "partial": true})
            } else if let Some(option) = body.options.first() {
                json!({"cmd": "submit", "option_id": option.option_id})
            } else {
                break;
            };
            // A walk that gets nowhere is refused: the word is obeyed as far as it can be.
            let Some(prompt_id) = self.prompt_of(actor) else {
                return Ok(());
            };
            let took = self.observed("dm", sent(actor, &prompt_id, step)).await?.ok;
            if !took || !self.is_turn_of(actor) {
                break;
            }
            match self.whose_turn(actor).await? {
                Turn::Driven(left) => body = *left,
                Turn::Own | Turn::Owes => return Ok(()),
            }
        }
        self.held_turn(|open| open.acted = true);
        Ok(())
    }

    /// Wakes the Narrator to play the body on this turn (rule C5).
    async fn narrator_drives(
        self: &Arc<Self>,
        actor: &Handle,
        body: &Body,
    ) -> Result<(), WakeError> {
        let first = self.held_turn(|open| {
            open.steps += 1;
            open.steps == 1
        });
        let lines = drive_lines(actor, body, first);
        self.dm_tools.set_driving(Some(actor));
        let woke = self.wake_dm(DmWake::Drive, Some(Vec::new()), &lines).await;
        let drove = self.dm_tools.set_driving(None);
        self.held_turn(|open| {
            open.acted |= drove.acted;
            open.ends |= drove.ends;
        });
        woke.map(|_| ())
    }

    /// Lets a reaction of the body's own pass while it is driven: whoever drives it chooses among
    /// its options, and its owner's choices wait for a turn of their own. True if it did.
    pub(super) async fn driven_reaction(&self, actor: &Handle) -> Result<bool, WakeError> {
        let driven = self.held_turn(|open| open.driven && open.actor == *actor);
        let Awaiting::Reaction {
            actor: reactor,
            prompt_id,
            ..
        } = self.awaiting()
        else {
            return Ok(false);
        };
        let since = self.held_turn(|open| open.since);
        if !driven || reactor != *actor {
            return Ok(false);
        }
        // Freed in the middle of the turn, by a blow, they answer for themselves again.
        let since = self.events_since(since).await?;
        if since.iter().any(|e| gives_back(&e.kind, actor)) {
            return Ok(false);
        }
        let pass = json!({"cmd": "react", "actor": actor, "prompt_id": prompt_id, "choice": null});
        let what = format!("letting the reaction of {}'s driven body pass", actor.0);
        self.insist("dm", pass, &what).await?;
        Ok(true)
    }

    /// The prompt of the turn the engine waits on, if it is `actor`'s.
    fn prompt_of(&self, actor: &Handle) -> Option<Value> {
        match self.awaiting() {
            Awaiting::Action {
                actor: a,
                prompt_id,
            } if a == *actor => Some(json!(prompt_id)),
            _ => None,
        }
    }

    /// Sends the table's own decision on `actor`'s turn as `viewer`; a refusal fails the wake.
    async fn decide(&self, viewer: &str, actor: &Handle, command: Value) -> Result<(), WakeError> {
        let Some(prompt_id) = self.prompt_of(actor) else {
            return Ok(());
        };
        let what = format!("{} for {}", command["cmd"], actor.0);
        self.insist(viewer, sent(actor, &prompt_id, command), &what)
            .await
    }
}

/// Whether `kind` ends `actor`'s driven turn, or the hold it is driven by.
fn gives_back(kind: &EventKind, actor: &Handle) -> bool {
    match kind {
        EventKind::TurnEnd { actor: who }
        | EventKind::EffectEnded {
            target: who,
            reason: Some(_),
            ..
        } => who == actor,
        _ => false,
    }
}

/// `command` as `actor`'s answer to `prompt_id`.
fn sent(actor: &Handle, prompt_id: &Value, mut command: Value) -> Value {
    command["actor"] = json!(actor);
    command["prompt_id"] = prompt_id.clone();
    command
}

/// What the Narrator is told when it is woken to play a body.
fn drive_lines(actor: &Handle, body: &Body, first: bool) -> Vec<String> {
    let (a, by) = (&actor.0, &body.driven.by.0);
    let mut lines = vec![if first {
        format!(
            "It is {a}'s turn, but it is not {a}'s own: {a} tried to break free and failed. This once you decide what {a}'s body does, with drive."
        )
    } else {
        format!("{a}'s turn goes on, and it is still not {a}'s own. Go on with drive.")
    }];
    lines.push(match (&body.driven.kind, &body.driven.words) {
        (CompelledKind::Word, Some(words)) => format!(
            "{a} follows what {by} said: \u{201c}{words}\u{201d} Do that and nothing else. When the body has done all of it, call drive with let_go: completed."
        ),
        (CompelledKind::Word, None) => format!(
            "{by}'s word holds {a}. The body does what {by} wants of it now, as {by} would have it: strike {a}'s friends in reach, or whatever serves {by} better."
        ),
        (CompelledKind::Possession, _) => format!(
            "{by} is in the body and moves it as {by} would: strike {a}'s friends in reach, or whatever {by} wants more."
        ),
        (CompelledKind::Curse, _) => format!(
            "The curse {by} left moves the body: strike whoever is nearest, friends first, or whatever the beast in it wants more."
        ),
    });
    lines.push(
        "Usually one call: an option or a walk, with end_turn: true. Only what is listed can be done. Don't narrate now: you tell the turn once it is over.".into(),
    );
    lines.push(format!("What {a}'s body can do:"));
    lines.push(body.listed.clone());
    lines
}

/// How the Narrator tells the driven turns in `part` (rule C10).
pub(super) fn telling_lines(part: &[Event]) -> Vec<String> {
    let mut lines = Vec::new();
    for event in part {
        let EventKind::TurnDriven {
            actor,
            by,
            hold,
            one_turn,
        } = &event.kind
        else {
            continue;
        };
        let (a, by) = (&actor.0, &by.0);
        if *one_turn {
            lines.push(format!(
                "{a}'s turn was not {a}'s own: the body did what {by}'s one word told it and no more. Tell the body obeying, in one vivid detail."
            ));
        } else {
            let (doing, how) = match hold {
                CompelledKind::Possession => (
                    format!("{by} was in the body and moved it"),
                    "a stranger trying the body on: a gait that isn't theirs, hands that study themselves, a smile put on wrong",
                ),
                CompelledKind::Curse => (
                    format!("the curse {by} left moved the body"),
                    "scratching, sniffing, a howl out of a human throat",
                ),
                CompelledKind::Word => (
                    format!("the body did as {by} told it"),
                    "the odd, calm care with which the body goes about it while everyone looks on",
                ),
            };
            lines.push(format!(
                "{a}'s turn was not {a}'s own: {doing}. Tell it with relish and in close detail, on {a}'s own body as it is: {how}. One or two things, each of them seen, and say {by} where the doing is {by}'s. The body does not change: no whiskers, tail or snout."
            ));
        }
        lines.push(format!(
            "Never say what {a} thinks, feels or wants there, and never speak as {a}: any words out of that mouth are {by}'s."
        ));
    }
    lines
}

/// Where the lines of a turn that has only opened as driven begin in `events`: nothing is told of
/// it until the body has done something.
pub(super) fn only_opened(events: &[Event]) -> Option<usize> {
    let EventKind::TurnDriven { actor, .. } = &events.last()?.kind else {
        return None;
    };
    Some(
        events
            .iter()
            .rposition(|e| matches!(&e.kind, EventKind::TurnStart { actor: a } if a == actor))
            .unwrap_or(events.len() - 1),
    )
}
