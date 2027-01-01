//! The tools each seat acts through (TS `tools.ts`; M6 spec §3.1, §3.2; AGT-18). The table binds
//! every call: `viewer` is the seat's own handle (a player) or `dm`; a player's `actor` is always its
//! own character; the DM's decision tools act only for the human's character; the prompt id comes
//! from the engine's current `awaiting`. No tool input has a viewer, actor or prompt id field, and
//! the commands are built from named fields only, so extra input fields go nowhere (Rule 3).
//!
//! A tool's input comes in already shaped (the tool definitions check it against their schema,
//! CON-53 PR 8b); the contract's own input types (a move's goal, a check, goods) arrive as JSON
//! values and go to the engine field by field, as TS builds them.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use nat20_api_contract::{
    Awaiting, Command, CommandResult, EventKind, Handle, Response, Sheet, State,
};
use nat20_seat_contract::BriefingLine;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use tokio_util::sync::CancellationToken;

use crate::choices::takes_move;
use crate::pack::adventure::StatBlock;
use crate::pack::company::Seating;
use crate::save::Kept;
use crate::seat_lines::{SeatNames, told_line};
use crate::sheet_text::sheet_lines;
use crate::state::{About, GameState, RoadStep, Surrender, ToolOutcome, spent};
use crate::things::{goes_in_hand, things_of};
use crate::transcript::{DmWake, RecordKind};
use crate::view::{format_dm_state, format_options, format_state};

mod reminders;
#[cfg(test)]
mod reminders_tests;
mod sparing;

pub use reminders::ONE_QUICK_DEED;
pub use sparing::Spares;

type Outcome = Result<ToolOutcome, String>;
/// A check run in the seat's turn just before its command: an outcome it gives is answered instead.
pub type SendGuard<'a> =
    Pin<Box<dyn Future<Output = Result<Option<ToolOutcome>, String>> + Send + 'a>>;

/// How many own moves may fall on a card before an AI seat is asked for a written choice only
/// (decision 0081, rule 5).
pub const AI_FALLS_MAX: u32 = 2;

// DEPRECATED(AGT-164): drop: own move on a card goes (Stas's card 2026-12-11 15:14Z; decision
// 0124).

/// Commands that change the session. The rest only read it.
const CHANGES: [&str; 34] = [
    "submit",
    "move",
    "end_turn",
    "react",
    "request_check",
    "help",
    "short_rest",
    "start_combat",
    "end_combat",
    "spawn",
    "load_scene",
    "end_scene",
    "place_creature",
    "start_fight",
    "give",
    "steal",
    "loot",
    "drop",
    "equip",
    "unequip",
    "attune",
    "place_item",
    "lay_mark",
    "notice_mark",
    "pick_up",
    "travel",
    "rest_night",
    "pass_time",
    "choose_card",
    "own_move",
    "level_up",
    "prepare_spells",
    "answer_level_up",
    "scout",
];

/// A value as JSON text writes it, read back: an `f32` keeps its short form.
pub fn value<T: Serialize>(t: &T) -> Value {
    serde_json::to_string(t)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(Value::Null)
}

fn command(v: Value) -> Result<Command, String> {
    serde_json::from_value(v).map_err(|e| format!("a command the contract doesn't take: {e}"))
}

fn str_of(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

/// The strings of a JSON array, each as [`str_of`] reads it; none when it is no array.
fn strs(v: &Value) -> Vec<&str> {
    v.as_array()
        .map(|a| a.iter().map(str_of).collect())
        .unwrap_or_default()
}

/// The items of a JSON array; none when it is no array.
fn items(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

/// The creatures of a state as JSON.
fn creatures(state: &Value) -> impl Iterator<Item = &Value> {
    items(&state["creatures"])
}

/// A sheet as its player and the suggester read it.
pub(crate) fn sheet_text(r: &Response) -> String {
    match &r.result {
        Some(CommandResult::GetSheet { sheet }) => sheet_lines(sheet),
        _ => String::new(),
    }
}

/// A sheet as the DM reads it: its JSON, and with each thing what the seat's row calls it and the
/// line under it, so the Narrator and the player read the same words (things design, rule T5).
fn dm_sheet_text(sheet: &Sheet, names: &SeatNames, taken: &BTreeMap<String, String>) -> String {
    let mut json = value(sheet);
    if let Some(rows) = json["equipment"].as_array_mut() {
        for (row, thing) in rows.iter_mut().zip(things_of(sheet, names, taken)) {
            if row["name"] != thing.name.as_str() {
                row["called"] = thing.name.into();
            }
            if let Some(line) = thing.line {
                row["line"] = line.into();
            }
        }
    }
    json.to_string()
}

/// The engine's refusal as one line for the caller, with the DM's hint when it has one.
fn refusal(response: &Response) -> String {
    let Some(error) = &response.error else {
        return "refused".into();
    };
    let code = value(&error.code);
    let reason = error
        .reason
        .as_ref()
        .map(|r| format!(" ({})", str_of(&value(r))))
        .unwrap_or_default();
    let known = error
        .hint
        .as_ref()
        .filter(|h| !h.known_ids.is_empty())
        .map(|h| format!(" Known ids: {}.", h.known_ids.join(", ")))
        .unwrap_or_default();
    format!("{}{reason}: {}{known}", str_of(&code), error.message)
}

/// The response's result as JSON, `null` when it has none.
fn result(r: &Response) -> Value {
    value(&r.result)
}

/// A move ends on the last free spot it can reach (API-35, ENG-21); the answer says when it
/// stopped short.
pub fn moved_text(r: &Response) -> String {
    let res = result(r);
    if res["cmd"] != "move" {
        return "moved".into();
    }
    let short = if res["reached"].as_bool() == Some(true) {
        ""
    } else if res["taken"].as_bool() == Some(true) {
        "; stopped short: someone already stands there"
    } else {
        "; stopped short, as far as movement goes: not there yet"
    };
    let provoked = strs(&res["provoked"]);
    let provoked = if provoked.is_empty() {
        String::new()
    } else {
        format!("; provoked {}", provoked.join(", "))
    };
    let moved = f64::round(res["moved_ft"].as_f64().unwrap_or(0.0));
    format!("moved {moved} ft{short}{provoked}")
}

/// What `equip` did: what is on or in hand now, and what it put away.
fn in_hand_text(who_has: &str, item: &str, r: &Response) -> String {
    let away: Vec<&str> = r
        .events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::ItemUnequipped { item, .. } => Some(item.as_str()),
            _ => None,
        })
        .collect();
    let away = if away.is_empty() {
        String::new()
    } else {
        format!("; {} went to the pack", away.join(" and "))
    };
    format!("{who_has} {item} on or in hand now{away}")
}

fn not_now(what: &str) -> ToolOutcome {
    ToolOutcome::refused(false, &format!("not now: {what}"))
}

/// What the DM's tools for the human's character answer at a table with no human (AGT-40).
fn no_human() -> ToolOutcome {
    not_now("no human sits at this table; every character takes its own options")
}

/// Takes in a response: its `awaiting` is now the truth.
fn observe(game: &GameState, r: Response) -> Response {
    game.with(|s| s.observe(&r));
    r
}

/// Sends one bound command and turns the response into a tool outcome (TS `send`). A
/// `stale_prompt` is the table's problem (spec §6): it refreshes the prompt and resends once,
/// which is not a retry. A retryable refusal counts as one of the decision's retries; a refusal
/// that isn't retryable ends the decision. Once a decision is spent, no further change reaches
/// the engine. A seat's changes go one at a time, so each sees what the ones before it spent.
/// `asked` is a refusal the tool itself asks the engine for: it costs the seat no retry.
pub async fn send(
    game: &GameState,
    viewer: &str,
    command: Value,
    ok_text: impl FnOnce(&Response) -> String + Send,
    guard: Option<SendGuard<'_>>,
    asked: Option<&str>,
) -> Outcome {
    let cmd = str_of(&command["cmd"]).to_string();
    if !CHANGES.contains(&cmd.as_str()) {
        return send_now(game, viewer, command, ok_text, asked).await;
    }
    // An open surrender offer holds every change until the human answers it (AGT-30). The DM's
    // `end_combat` is the one way through, and `DmTools::end_combat` says when it may take it.
    let waiting = game.with(|s| {
        s.surrender.is_some().then(|| {
            s.human
                .as_ref()
                .map_or_else(|| "undefined".to_string(), |h| h.0.clone())
        })
    });
    if let Some(human) = waiting
        && !(viewer == "dm" && cmd == "end_combat")
    {
        // An AI player isn't told whose answer it is (decision 0156).
        let whose = if viewer == "dm" {
            format!("{human}'s answer")
        } else {
            "its answer".into()
        };
        return Ok(not_now(&format!(
            "the surrender offer waits on {whose}; nothing happens before it"
        )));
    }
    game.one_at_a_time(viewer, || async move {
        if game.with(|s| s.exhausted(viewer)) {
            return Ok(spent());
        }
        if let Some(guard) = guard
            && let Some(outcome) = guard.await?
        {
            return Ok(outcome);
        }
        let command = game.with(|s| s.spares.on(command, s.human.as_ref()));
        send_now(game, viewer, command, ok_text, asked).await
    })
    .await
}

/// What the DM reads once an option it took for the human is done, with the words of an effect the
/// engine leaves it to tell.
fn accepted(response: &Response) -> String {
    let mut lines = vec!["accepted".to_string()];
    lines.extend(
        response
            .events
            .iter()
            .filter(|e| {
                matches!(
                    e.kind,
                    EventKind::Action {
                        narrated: Some(_),
                        ..
                    }
                )
            })
            .map(told_line),
    );
    lines.join("\n")
}

async fn send_now(
    game: &GameState,
    viewer: &str,
    command: Value,
    ok_text: impl FnOnce(&Response) -> String,
    asked: Option<&str>,
) -> Outcome {
    let cmd = str_of(&command["cmd"]).to_string();
    let changes = CHANGES.contains(&cmd.as_str());
    // Arguments the schema let through that the wire can't carry (a negative choice, a count past
    // u32) are refused as the engine refuses a line it can't read: a `bad_request`, which spends
    // the decision as TS's engine answer does, and never stops the game.
    let request = match self::command(command.clone()) {
        Ok(request) => request,
        Err(why) => {
            let refused = format!("bad_request: {why}");
            count_refusal(game, viewer, &cmd, &refused, false);
            return Ok(ToolOutcome::refused(false, &refused));
        }
    };
    let mut response = observe(game, game.engine.request(viewer, request).await?);
    let stale = response
        .error
        .as_ref()
        .is_some_and(|e| str_of(&value(&e.code)) == "stale_prompt");
    if !response.ok && stale && command["prompt_id"].is_string() {
        let fresh = observe(
            game,
            game.engine.request(viewer, Command::GetState {}).await?,
        );
        let (prompt, actor) = match &fresh.awaiting {
            Awaiting::Action { prompt_id, actor } => (value(prompt_id), actor.0.clone()),
            Awaiting::Reaction {
                prompt_id, actor, ..
            } => (value(prompt_id), actor.0.clone()),
            _ => (Value::Null, String::new()),
        };
        if !prompt.is_null() && command["actor"] == actor.as_str() {
            let mut again = command.clone();
            again["prompt_id"] = prompt;
            response = observe(
                game,
                game.engine.request(viewer, self::command(again)?).await?,
            );
        }
    }
    if response.ok {
        if changes {
            game.with(|s| s.acted += 1);
        }
        let data = response.result.as_ref().map(value);
        let mut outcome = ToolOutcome::ok(&ok_text(&response));
        outcome.data = data;
        return Ok(outcome);
    }
    let error = response.error.as_ref();
    let code = error.map(|e| value(&e.code)).unwrap_or_default();
    let refused = refusal(&response);
    if code == "not_your_turn" || code == "stale_prompt" {
        return Ok(ToolOutcome::refused(false, &refused));
    }
    let retryable = error.is_some_and(|e| e.retryable);
    let data = error.map(value);
    let answer = |data| ToolOutcome {
        ok: false,
        retryable: Some(retryable),
        text: refused.clone(),
        data,
    };
    let reason = error.and_then(|e| e.reason.as_ref()).map(value);
    // A blow that can't be held back is refused once for each foe; asked again, it goes (K5).
    let humans = game.with(|s| {
        s.human
            .as_ref()
            .is_some_and(|h| command["actor"] == h.0.as_str())
    });
    if humans && reason.as_ref().is_some_and(|r| r == "cannot_spare") {
        if game.with(|s| s.spares.cannot(&command)) {
            return Ok(answer(data));
        }
        let anyway = sparing::without(command);
        return Box::pin(send_now(game, viewer, anyway, ok_text, asked)).await;
    }
    // The answer the tool asked for is no slip of the seat's: no retry is counted.
    if asked.is_some() && reason.as_ref().and_then(Value::as_str) == asked {
        return Ok(answer(data));
    }
    count_refusal(game, viewer, &cmd, &refused, retryable);
    Ok(answer(data))
}

/// Counts a refusal against the seat's decision. Not retryable: logged as a loop bug, and the
/// decision falls back (spec §6). The human's own decisions have no budget: the loop counts their
/// rejections (spec §6).
fn count_refusal(game: &GameState, viewer: &str, cmd: &str, refused: &str, retryable: bool) {
    game.with(|s| {
        if !retryable {
            let line = format!("{viewer}: {cmd} answered {refused}");
            s.log(RecordKind::Error, &line, "table", About::default());
        }
        if s.human.as_ref().map(|h| h.0.as_str()) != Some(viewer) {
            if retryable {
                s.retry(viewer, &format!("{viewer}: {cmd} refused: {refused}"));
            } else {
                s.spend(viewer);
            }
        }
    });
}

/// How each walk to a mark ended, as the end of `notice_mark`'s answer: who is at it, who was
/// stopped short of it by somebody in the way, and who could not set out.
fn walks_told(walks: &[(&str, ToolOutcome)]) -> String {
    let short =
        |walk: &ToolOutcome| walk.ok && walk.data.as_ref().is_some_and(|d| d["reached"] == false);
    let there: Vec<&str> = walks
        .iter()
        .filter(|(_, walk)| walk.ok && !short(walk))
        .map(|(who, _)| *who)
        .collect();
    let mut told = String::new();
    if !there.is_empty() {
        told = format!("; at it now: {}", there.join(", "));
    }
    for (who, walk) in walks {
        if short(walk) {
            told.push_str(&format!("; {who} went toward it and was stopped short"));
        } else if !walk.ok {
            told.push_str(&format!("; {who} did not go: {}", walk.text));
        }
    }
    told
}

/// What an agent may give `submit`: an option, and its targets, variant or aim, and whether the
/// blow is to leave its target alive, field by field.
fn decision(input: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert("option_id".into(), input["option_id"].clone());
    for key in ["targets", "variant", "aim", "spare"] {
        let v = &input[key];
        let given = match v {
            Value::Null => false,
            Value::String(s) => !s.is_empty(),
            Value::Bool(yes) => *yes,
            _ => true,
        };
        if given {
            out.insert(key.into(), v.clone());
        }
    }
    out
}

fn with_decision(mut base: Value, input: &Value) -> Value {
    if let Value::Object(map) = &mut base {
        map.extend(decision(input));
    }
    base
}

/// Only the three shapes of a move goal, field by field.
fn move_target(to: &Value) -> Value {
    match str_of(&to["kind"]) {
        "anchor" => json!({"kind": "anchor", "anchor": to["anchor"]}),
        "creature" => json!({"kind": "creature", "handle": to["handle"]}),
        "mark" => json!({"kind": "mark", "mark": to["mark"]}),
        _ => {
            let p = &to["point"];
            json!({"kind": "point", "point": {"x_ft": p["x_ft"], "y_ft": p["y_ft"], "z_ft": p["z_ft"]}})
        }
    }
}

/// A stretch of time in words: "40 minutes", "1 hour", "3 hours 20 minutes".
pub fn duration(minutes: f64) -> String {
    // Rounded as a whole first, so 119.6 minutes is 2 hours, not 1 hour 60 minutes.
    let total = minutes.round();
    let h = (total / 60.0).floor();
    let m = total % 60.0;
    let hours = if h > 0.0 {
        format!("{h} hour{}", if h == 1.0 { "" } else { "s" })
    } else {
        String::new()
    };
    let mins = if m > 0.0 || h == 0.0 {
        format!("{m} minute{}", if m == 1.0 { "" } else { "s" })
    } else {
        String::new()
    };
    [hours, mins]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A level-up choice in plain lines: what to pick, how many, each option with its summary, the
/// recommended ones marked.
pub fn format_level_up_choice(choice: &Value) -> String {
    let recommended = strs(&choice["recommended"]);
    let when = if choice["after_a_rest"] == true {
        "This morning".into()
    } else {
        format!("Level {}", choice["level"])
    };
    let mut lines = vec![format!(
        "{when}: {} (pick {}).",
        str_of(&choice["label"]),
        choice["picks"]
    )];
    for o in items(&choice["options"]) {
        let id = str_of(&o["id"]);
        let summary = str_of(&o["summary"]);
        let summary = if summary.is_empty() {
            String::new()
        } else {
            format!(". {summary}")
        };
        let marked = if recommended.contains(&id) {
            " (recommended)"
        } else {
            ""
        };
        lines.push(format!("- {id}: {}{summary}{marked}", str_of(&o["name"])));
    }
    lines.join("\n")
}

/// A road card as the DM drew it, for a tool's result: its words and its choices (AGT-100).
pub fn card_drawn_line(card: &Value) -> String {
    let choices: Vec<String> = items(&card["choices"])
        .map(|c| {
            let keeps = strs(&c["keeps"]);
            let breaks = strs(&c["breaks"]);
            let keeps = if keeps.is_empty() {
                String::new()
            } else {
                format!(" (keeps {})", keeps.join(", "))
            };
            let breaks = if breaks.is_empty() {
                String::new()
            } else {
                format!(" (breaks {})", breaks.join(", "))
            };
            format!(
                "{}: {}{keeps}{breaks}",
                str_of(&c["id"]),
                str_of(&c["text"])
            )
        })
        .collect();
    format!(
        "The card: \"{}\"\nIts choices: {}",
        str_of(&card["text"]),
        choices.join(" | ")
    )
}

/// One trigger's reactions in a fight (party talk R1, AGT-34): every AI player who may react is
/// woken at once, the first line is heard, and nobody's after it.
pub struct ReactionFloor {
    inner: Mutex<FloorState>,
    on_heard: Box<dyn Fn(&Handle) + Send + Sync>,
    /// The lines being tried, one at a time, so a refused line never beats one said just after it.
    trying: tokio::sync::Mutex<()>,
}

#[derive(Default)]
struct FloorState {
    speaker: Option<Handle>,
    late: Vec<Handle>,
    closed: bool,
}

impl ReactionFloor {
    /// A floor that calls `on_heard` once, when the first line is heard.
    pub fn new(on_heard: impl Fn(&Handle) + Send + Sync + 'static) -> Self {
        ReactionFloor {
            inner: Mutex::new(FloorState::default()),
            on_heard: Box::new(on_heard),
            trying: tokio::sync::Mutex::new(()),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, FloorState> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Who was heard, once someone was.
    pub fn speaker(&self) -> Option<Handle> {
        self.lock().speaker.clone()
    }

    /// Who spoke after the floor was taken or closed: their line reached nobody.
    pub fn late(&self) -> Vec<Handle> {
        self.lock().late.clone()
    }

    /// No line is heard any more: one was, or the wakes are over.
    pub fn closed(&self) -> bool {
        self.lock().closed
    }

    /// Closes the floor with nobody heard: the wakes are over.
    pub fn close(&self) {
        self.lock().closed = true;
    }

    /// Takes the floor for `speaker`, unless it is taken or closed.
    pub fn take(&self, speaker: &Handle) -> bool {
        let mut f = self.lock();
        if f.speaker.is_some() || f.closed {
            if !f.late.contains(speaker) {
                f.late.push(speaker.clone());
            }
            return false;
        }
        f.speaker = Some(speaker.clone());
        true
    }

    /// The line of the one who took the floor was refused: the floor is free again.
    pub fn release(&self) {
        self.lock().speaker = None;
    }

    /// The line was heard: the floor closes.
    pub fn heard(&self) {
        let speaker = {
            let mut f = self.lock();
            f.closed = true;
            f.speaker.clone()
        };
        if let Some(speaker) = speaker {
            (self.on_heard)(&speaker);
        }
    }
}

/// Which wake a player's tools are for.
enum Mode {
    /// Its own wake: every tool.
    Play,
    /// A hand wake (party talk §4.3): it may look and keep notes, and answers in text only.
    Hand,
    /// A bark wake (party talk R1, AGT-34): one line, heard only if it is the first.
    Bark {
        floor: Arc<ReactionFloor>,
        over: AtomicBool,
    },
}

/// An AI player's tools, bound to its own character (TS `PlayerTools`, `HandTools`, `BarkTools`).
pub struct PlayerTools {
    /// Its character.
    pub me: Handle,
    game: Arc<GameState>,
    mode: Mode,
    chose: AtomicBool,
    own_words: Mutex<Option<String>>,
    /// How many own moves fell on the card on the table; the loop sets it before a card wake
    /// (decision 0081).
    pub own_moves_fell: AtomicU32,
}

/// What `take_own_move` gives back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnWords {
    /// The words.
    pub words: String,
    /// Whether the seat also called `choose_card`.
    pub chose: bool,
}

/// Where a player's fight turn stands (M10 S3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnState {
    /// Still its own to end.
    Open,
    /// Held by a reaction window.
    Reaction,
    /// Over: the engine moved on, or no fight.
    Over,
}

impl PlayerTools {
    /// Its tools for its own wake.
    pub fn new(me: &str, game: Arc<GameState>) -> Self {
        Self::with_mode(me, game, Mode::Play)
    }

    /// Its tools for a hand wake.
    pub fn hand(me: &str, game: Arc<GameState>) -> Self {
        Self::with_mode(me, game, Mode::Hand)
    }

    /// Its tools for a bark wake on `floor`.
    pub fn bark(me: &str, game: Arc<GameState>, floor: Arc<ReactionFloor>) -> Self {
        let over = AtomicBool::new(false);
        Self::with_mode(me, game, Mode::Bark { floor, over })
    }

    fn with_mode(me: &str, game: Arc<GameState>, mode: Mode) -> Self {
        PlayerTools {
            me: Handle(me.into()),
            game,
            mode,
            chose: AtomicBool::new(false),
            own_words: Mutex::new(None),
            own_moves_fell: AtomicU32::new(0),
        }
    }

    fn me(&self) -> &str {
        &self.me.0
    }

    /// The bark wake is over (answered, cancelled or timed out): a line now reaches nobody.
    pub fn end(&self) {
        if let Mode::Bark { over, .. } = &self.mode {
            over.store(true, Ordering::SeqCst);
        }
    }

    fn answer(&self, outcome: ToolOutcome) -> ToolOutcome {
        self.record(&outcome.text);
        outcome
    }

    /// Sends one of its own commands, and records the answer.
    async fn send(&self, cmd: Value, ok_text: impl FnOnce(&Response) -> String + Send) -> Outcome {
        let out = send(&self.game, self.me(), cmd, ok_text, None, None).await?;
        Ok(self.answer(out))
    }

    /// Answered instead of the tool in a hand or bark wake, when it is one the wake holds back.
    fn held(&self, in_hand: bool, in_bark: bool) -> Option<ToolOutcome> {
        match &self.mode {
            Mode::Hand if in_hand => Some(self.answer(not_now(
                "your line goes in your answer: PASS, ACT: <what you do>, SPEAK: <the line>, or BOTH: <the line> and on the next line what you do",
            ))),
            Mode::Bark { .. } if in_bark => Some(self.answer(not_now(
                "it isn't your turn: react in one line with say, or answer PASS",
            ))),
            _ => None,
        }
    }

    /// Records a model input this seat got that no tool call made, such as its system prompt
    /// (spec §3.5).
    pub fn record(&self, text: &str) {
        self.game.with(|s| s.record_input(&self.me.0, text, false));
    }

    /// The prompt id while the engine waits on this character's action.
    fn my_action(&self) -> Option<Value> {
        self.game.with(|s| match &s.awaiting {
            Awaiting::Action { prompt_id, actor } if *actor == self.me => Some(value(prompt_id)),
            _ => None,
        })
    }

    /// The `my_sheet` tool.
    pub async fn my_sheet(&self) -> Outcome {
        if let Some(held) = self.held(false, true) {
            return Ok(held);
        }
        self.sheet().await
    }

    /// Its own sheet, whatever the wake allows the model: a new session is seeded from it.
    pub async fn sheet(&self) -> Outcome {
        self.send(json!({"cmd": "get_sheet", "actor": self.me}), sheet_text)
            .await
    }

    /// What it heard and said in this scene before `briefing`.
    pub fn said_before(&self, briefing: &[BriefingLine]) -> Vec<String> {
        self.game.with(|s| s.said_before(&self.me.0, briefing))
    }

    /// What it sees now.
    pub async fn look(&self) -> Outcome {
        if let Some(held) = self.held(false, true) {
            return Ok(held);
        }
        let mut out = send(
            &self.game,
            self.me(),
            json!({"cmd": "get_state"}),
            |r| match &r.result {
                Some(CommandResult::GetState { state }) => format_state(state),
                _ => String::new(),
            },
            None,
            None,
        )
        .await?;
        out.data = out
            .data
            .take()
            .map(|d| d["state"].clone())
            .filter(|d| !d.is_null());
        Ok(self.answer(out))
    }

    /// In a fight on its own turn, or out of combat once the DM granted it an action.
    pub async fn legal_actions(&self, described: Option<&Mutex<HashSet<String>>>) -> Outcome {
        if let Some(held) = self.held(true, true) {
            return Ok(held);
        }
        let granted = self
            .game
            .with(|s| s.grants.contains(&self.me) && !s.in_combat());
        let fighting = self.my_action().is_some();
        if !fighting && !granted {
            return Ok(self.answer(not_now("it is not your turn")));
        }
        let mut out = self.options(described).await?;
        if out.ok
            && fighting
            && let Some(line) = self.arms_in_pack().await?
        {
            out.text = format!("{}\n{line}", out.text);
        }
        Ok(self.answer(out))
    }

    async fn options(&self, described: Option<&Mutex<HashSet<String>>>) -> Outcome {
        let cmd = json!({"cmd": "legal_actions", "actor": self.me});
        let text = |r: &Response| options_text(&self.me, r, described);
        send(&self.game, self.me(), cmd, text, None, None).await
    }

    /// The weapons and shields in its pack, as a line under a fight turn's options: an option
    /// exists only for what is in hand, so without it a player never learns of its javelins.
    async fn arms_in_pack(&self) -> Result<Option<String>, String> {
        let cmd = json!({"cmd": "get_sheet", "actor": self.me});
        let sheet = send(&self.game, self.me(), cmd, sheet_text, None, None).await?;
        let sheet = sheet.data.unwrap_or_default();
        let arms: Vec<String> = items(&sheet["sheet"]["equipment"])
            .filter(|i| i["equipped"] == false && goes_in_hand(str_of(&i["id"])))
            .map(|i| match i["quantity"].as_u64() {
                Some(n) if n > 1 => format!("{} ({} x{n})", str_of(&i["id"]), str_of(&i["name"])),
                _ => format!("{} ({})", str_of(&i["id"]), str_of(&i["name"])),
            })
            .collect();
        Ok((!arms.is_empty())
            .then(|| format!("- take_in_hand, from your pack: {}", arms.join(", "))))
    }

    /// Takes a weapon or a shield from its pack in hand on its own fight turn (protocol §4.20).
    /// The answer lists the options again, since they changed with what it holds.
    pub async fn take_in_hand(
        &self,
        item: &str,
        described: Option<&Mutex<HashSet<String>>>,
    ) -> Outcome {
        if let Some(held) = self.held(true, true) {
            return Ok(held);
        }
        if self.my_action().is_none() {
            return Ok(self.answer(not_now(
                "you draw a weapon on your own turn in a fight; out of combat, say that you do",
            )));
        }
        let cmd = json!({"cmd": "equip", "actor": self.me, "item": item});
        let text = |r: &Response| in_hand_text("you have", item, r);
        let mut out = send(&self.game, self.me(), cmd, text, None, None).await?;
        if out.ok && self.my_action().is_some() {
            let options = self.options(described).await?;
            out.text = format!("{}. Your options now:\n{}", out.text, options.text);
        }
        Ok(self.answer(out))
    }

    /// Where its fight turn stands (M10 S3).
    pub fn turn_state(&self) -> TurnState {
        if self.my_action().is_some() {
            return TurnState::Open;
        }
        self.game.with(|s| match s.awaiting {
            Awaiting::Reaction { .. } => TurnState::Reaction,
            _ => TurnState::Over,
        })
    }

    /// Its decision: in a fight on its own turn, or out of combat on a grant.
    pub async fn submit_decision(&self, input: &Value) -> Outcome {
        if let Some(held) = self.held(true, true) {
            return Ok(held);
        }
        if let Some(prompt) = self.my_action() {
            let cmd = with_decision(
                json!({"cmd": "submit", "actor": self.me, "prompt_id": prompt}),
                input,
            );
            return self.send(cmd, |_| "accepted".into()).await;
        }
        // One explore action per grant (spec §3.3 step 4). The grant is taken before the engine is
        // asked, so a second call made meanwhile finds none; a refusal gives it back for a retry.
        let taken = self.game.with(|s| {
            if s.in_combat() || !s.grants.contains(&self.me) {
                return false;
            }
            s.grants.remove(&self.me);
            true
        });
        if !taken {
            return Ok(self.answer(not_now("it is not your turn")));
        }
        let cmd = with_decision(json!({"cmd": "submit", "actor": self.me}), input);
        let out = send(
            &self.game,
            self.me(),
            cmd,
            |_| "accepted".into(),
            None,
            None,
        )
        .await?;
        if !out.ok {
            self.game.with(|s| s.grants.insert(self.me.clone()));
        }
        Ok(self.answer(out))
    }

    /// A move on its own fight turn.
    pub async fn move_to(&self, to: &Value) -> Outcome {
        if let Some(held) = self.held(true, true) {
            return Ok(held);
        }
        let Some(prompt) = self.my_action() else {
            return Ok(self.answer(not_now(
                "you move on your own turn in a fight; out of combat, say where you go",
            )));
        };
        let cmd = json!({"cmd": "move", "actor": self.me, "prompt_id": prompt, "to": move_target(to), "partial": true});
        self.send(cmd, moved_text).await
    }

    /// Ends its fight turn.
    pub async fn end_turn(&self) -> Outcome {
        if let Some(held) = self.held(true, true) {
            return Ok(held);
        }
        let Some(prompt) = self.my_action() else {
            return Ok(self.answer(not_now("it is not your turn")));
        };
        let cmd = json!({"cmd": "end_turn", "actor": self.me, "prompt_id": prompt});
        self.send(cmd, |_| "turn ended".into()).await
    }

    /// Takes the numbered reaction, or declines with none.
    pub async fn react(&self, choice: Option<i64>) -> Outcome {
        if let Some(held) = self.held(true, true) {
            return Ok(held);
        }
        let prompt = self.game.with(|s| match &s.awaiting {
            Awaiting::Reaction {
                prompt_id, actor, ..
            } if *actor == self.me => Some(value(prompt_id)),
            _ => None,
        });
        let Some(prompt) = prompt else {
            return Ok(self.answer(not_now("you have no reaction to make")));
        };
        let cmd = json!({"cmd": "react", "actor": self.me, "prompt_id": prompt, "choice": choice});
        let text = if choice.is_none() {
            "declined"
        } else {
            "taken"
        };
        self.send(cmd, |_| text.into()).await
    }

    /// A line aloud; `to` is the companion it is spoken to (party talk §4.4). In a bark wake, the
    /// line is heard only if nobody spoke first and its speaker can still speak.
    pub async fn say(&self, text: &str, to: Option<&str>) -> Outcome {
        if let Some(held) = self.held(true, false) {
            return Ok(held);
        }
        if let Mode::Bark { floor, over } = &self.mode {
            let _turn = floor.trying.lock().await;
            let passed = || self.answer(not_now("the moment has passed"));
            if over.load(Ordering::SeqCst) {
                return Ok(passed());
            }
            // The fight went on while it thought. Unconscious includes Incapacitated, and an
            // Incapacitated creature can't speak (SRD 5.2.1, Rules Glossary).
            if !self.conscious().await? {
                self.end();
                return Ok(self.answer(not_now("you can't speak: you are not conscious")));
            }
            // Cancelled while its sheet came: a line not yet said reaches nobody.
            if over.load(Ordering::SeqCst) {
                return Ok(passed());
            }
            if !floor.take(&self.me) {
                return Ok(self.answer(not_now(&match floor.speaker() {
                    Some(first) => format!("{} spoke first; the fight has moved on", first.0),
                    None => "the moment has passed".into(),
                })));
            }
            let out = self.game.speak(self.me(), text, to, true).await?;
            if out.ok {
                floor.heard();
            } else {
                floor.release();
            }
            return Ok(self.answer(out));
        }
        let out = self.game.speak(self.me(), text, to, false).await?;
        Ok(self.answer(out))
    }

    /// Whether its own character is conscious now, from its own sheet.
    async fn conscious(&self) -> Result<bool, String> {
        let cmd = command(json!({"cmd": "get_sheet", "actor": self.me}))?;
        let r = observe(&self.game, self.game.engine.request(self.me(), cmd).await?);
        Ok(match &r.result {
            Some(CommandResult::GetSheet { sheet }) => value(sheet)["life_state"] == "conscious",
            _ => false,
        })
    }

    /// A private note.
    pub fn note(&self, kind: &str, text: &str) -> ToolOutcome {
        let out = self.game.with(|s| s.note(self.me(), kind, text));
        self.answer(out)
    }

    /// The level-up open, if any, in words: the road waits for it.
    fn levelling(&self) -> Option<String> {
        self.game.with(|s| match &s.awaiting {
            Awaiting::LevelUp { actor, .. } if *actor == self.me => Some("your level-up".into()),
            Awaiting::LevelUp { actor, .. } => Some(format!("{}'s level-up", actor.0)),
            _ => None,
        })
    }

    fn in_combat(&self) -> bool {
        self.game.with(|s| s.in_combat())
    }

    /// Moves the caravan on one leg (M9, AGT-80). The engine decides who may.
    pub async fn travel(&self, pace: &Value, to: Option<&str>) -> Outcome {
        if let Some(held) = self.held(true, true) {
            return Ok(held);
        }
        if self.in_combat() {
            return Ok(self.answer(not_now("the caravan moves on once the fight is over")));
        }
        if let Some(levelling) = self.levelling() {
            return Ok(self.answer(not_now(&format!(
                "the caravan moves on once {levelling} is done"
            ))));
        }
        let mut cmd = json!({"cmd": "travel", "actor": self.me, "pace": pace});
        if let Some(to) = to.filter(|t| !t.is_empty()) {
            cmd["to"] = json!(to);
        }
        self.send(cmd, |r| {
            let res = result(r);
            if res["cmd"] != "travel" {
                return String::new();
            }
            let leg = &res["leg"];
            let how = if leg["arrived"].as_bool() == Some(true) {
                "arrived"
            } else {
                "stopped on the road for the day"
            };
            format!(
                "{how}: {} miles in {}",
                number(&leg["miles"]),
                duration(leg["minutes"].as_f64().unwrap_or(0.0))
            )
        })
        .await
    }

    /// Ends the day at the inn or in camp (M9, AGT-80).
    pub async fn rest_night(&self, place: &Value) -> Outcome {
        if let Some(held) = self.held(true, true) {
            return Ok(held);
        }
        if self.in_combat() {
            return Ok(self.answer(not_now("the night waits until the fight is over")));
        }
        if let Some(levelling) = self.levelling() {
            return Ok(self.answer(not_now(&format!(
                "the night waits until {levelling} is done"
            ))));
        }
        let cmd = json!({"cmd": "rest_night", "actor": self.me, "where": place});
        self.send(cmd, |r| {
            let res = result(r);
            if res["cmd"] != "rest_night" {
                return String::new();
            }
            let rested = strs(&res["night"]["rested"]);
            let hungry = strs(&res["night"]["hungry"]);
            let rested = if rested.is_empty() {
                "nobody".into()
            } else {
                rested.join(", ")
            };
            let hungry = if hungry.is_empty() {
                String::new()
            } else {
                format!("; hungry: {}", hungry.join(", "))
            };
            format!("the night passes; rested: {rested}{hungry}")
        })
        .await
    }

    /// Walks ahead of the caravan as the scout (AGT-90, API-54). Waits until the human was
    /// offered it first.
    pub async fn scout(&self) -> Outcome {
        if let Some(held) = self.held(true, false) {
            return Ok(held);
        }
        if self.in_combat() {
            return Ok(self.answer(not_now("the scout walks ahead once the fight is over")));
        }
        let first = self
            .game
            .with(|s| s.human.clone().filter(|_| !s.scout_offered));
        if let Some(human) = first {
            return Ok(self.answer(not_now(&format!(
                "{} is asked first who walks ahead; ask again on the road",
                human.0
            ))));
        }
        let cmd = json!({"cmd": "scout", "actor": self.me});
        self.send(cmd, |_| {
            "you walk ahead of the caravan as the scout; when a card comes on the road, you look first".into()
        })
        .await
    }

    // DEPRECATED(AGT-164): replace `choose_card` with the word on a drawn scene's decision, where
    // the vote stays (0062); drop `own_move` and `take_own_move`: own move on a card goes (Stas's
    // card 2026-12-11 15:14Z; decision 0124).
    /// Gives this character's word on the road card waiting: advice, a vote or the owner's call.
    pub async fn choose_card(&self, choice: &str) -> Outcome {
        if let Some(held) = self.held(true, true) {
            return Ok(held);
        }
        let cmd = json!({"cmd": "choose_card", "actor": self.me, "choice": choice});
        let said = format!("you said: {choice}");
        let given = send(&self.game, self.me(), cmd, |_| said, None, None).await?;
        // Only a word the engine took is a word given.
        if given.ok {
            self.chose.store(true, Ordering::SeqCst);
        }
        Ok(self.answer(given))
    }

    /// Says what this character does on the road card instead of a listed choice (AGT-99): the
    /// words are only kept here, for the loop to take to the DM once the wake returns.
    pub async fn own_move(&self, words: &str) -> Outcome {
        if let Some(held) = self.held(true, false) {
            return Ok(held);
        }
        let r = observe(
            &self.game,
            self.game
                .engine
                .request(self.me(), Command::GetState {})
                .await?,
        );
        let card = match &r.result {
            Some(CommandResult::GetState { state }) => {
                let state = value(state);
                if state["view"] == "player" {
                    state["world"]["card"].clone()
                } else {
                    Value::Null
                }
            }
            _ => Value::Null,
        };
        if card.is_null() {
            return Ok(self.answer(not_now("no road card waits for your word")));
        }
        let ids = card["choices"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|c| str_of(&c["id"]));
        if !takes_move(ids) {
            return Ok(self.answer(not_now(
                "the card already has an own move: give your word on it with choose_card",
            )));
        }
        let fell = self.own_moves_fell.load(Ordering::SeqCst);
        if fell >= AI_FALLS_MAX {
            return Ok(self.answer(not_now(&format!("{fell} own moves came to nothing on this card: give your word on a written choice with choose_card"))));
        }
        let said = card["said"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|s| s["actor"] == self.me());
        if said {
            return Ok(self.answer(not_now("you have already given your word on this card")));
        }
        let words = str::trim(words);
        if words.is_empty() {
            return Ok(self.answer(not_now("say in one sentence what your character does")));
        }
        *self
            .own_words
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(words.into());
        Ok(self.answer(ToolOutcome::ok(
            "your words are said; the table answers them next",
        )))
    }

    /// The words this seat gave with `own_move` since the loop last asked, and whether it also
    /// called `choose_card`, and forgets both.
    pub fn take_own_move(&self) -> Option<OwnWords> {
        let words = self
            .own_words
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let chose = self.chose.swap(false, Ordering::SeqCst);
        words.map(|words| OwnWords { words, chose })
    }

    /// Opens a level-up when the sheet says it can (M9, AGT-80).
    pub async fn level_up(&self) -> Outcome {
        if let Some(held) = self.held(true, true) {
            return Ok(held);
        }
        if self.in_combat() {
            return Ok(self.answer(not_now("you level up once the fight is over")));
        }
        let cmd = json!({"cmd": "level_up", "actor": self.me});
        self.send(cmd, |r| level_up_text(r, "level_up")).await
    }

    /// Opens the morning's change of ready spells when the sheet says there is one (API-111).
    pub async fn prepare_spells(&self) -> Outcome {
        if let Some(held) = self.held(true, true) {
            return Ok(held);
        }
        if self.in_combat() {
            return Ok(self.answer(not_now("spells are changed in the morning, not in a fight")));
        }
        let cmd = json!({"cmd": "prepare_spells", "actor": self.me});
        self.send(cmd, |r| level_up_text(r, "prepare_spells")).await
    }

    /// Answers the open level-up choice, or that of the ready spells, with the ids picked.
    pub async fn answer_level_up(&self, picks: &[String]) -> Outcome {
        if let Some(held) = self.held(true, true) {
            return Ok(held);
        }
        let prompt = self.game.with(|s| match &s.awaiting {
            Awaiting::LevelUp {
                prompt_id, actor, ..
            } if *actor == self.me => Some(value(prompt_id)),
            _ => None,
        });
        let Some(prompt) = prompt else {
            return Ok(self.answer(not_now(
                "you have no choice open; call level_up or prepare_spells",
            )));
        };
        let cmd = json!({"cmd": "answer_level_up", "actor": self.me, "prompt_id": prompt, "picks": picks});
        self.send(cmd, |r| level_up_text(r, "answer_level_up"))
            .await
    }
}

/// A JSON number in an agent's words: a whole number without its point, a missing one as `?`.
fn number(v: &Value) -> String {
    match v.as_f64() {
        Some(f) if f.fract() == 0.0 && f.abs() < 1e15 => format!("{}", f as i64),
        Some(_) => v.to_string(),
        None => "?".into(),
    }
}

fn level_up_text(r: &Response, cmd: &str) -> String {
    let res = result(r);
    if res["cmd"] != cmd {
        return String::new();
    }
    if res["choice"].is_object() {
        format_level_up_choice(&res["choice"])
    } else {
        "done: my_sheet has it".into()
    }
}

fn options_text(
    actor: &Handle,
    r: &Response,
    described: Option<&Mutex<HashSet<String>>>,
) -> String {
    match &r.result {
        Some(CommandResult::LegalActions {
            options,
            budget,
            can_end_turn,
            ..
        }) => match described {
            Some(seen) => {
                let mut seen = seen.lock().unwrap_or_else(PoisonError::into_inner);
                format_options(
                    actor,
                    options,
                    budget.as_ref(),
                    *can_end_turn,
                    Some(&mut seen),
                )
            }
            None => format_options(actor, options, budget.as_ref(), *can_end_turn, None),
        },
        _ => String::new(),
    }
}

/// What the table reads of a text scene's header (MAP-45, decision 0115).
#[derive(Debug, Clone, Default)]
pub struct TextSceneTerms {
    /// People who stand at the opening.
    pub here: Vec<String>,
    /// People who may come, or whom a creature may come to be (`becomes`).
    pub later: Vec<String>,
    /// The scene's `on_end`, sent with every fight the DM starts in it.
    pub on_end: Vec<Value>,
    /// What the table calls each of those people, by id, in the run's language.
    pub names: HashMap<String, String>,
    /// The `stat_blocks` entry each of those people has, by id: what they carry and fight as.
    pub blocks: HashMap<String, String>,
    /// Who is here in each of its variants, by the id the engine names (API-98).
    pub stands: HashMap<String, String>,
    /// Its endings after which a party all down still goes on to the adventure that follows
    /// (`closes`, prologue party design H3).
    pub closes: Vec<String>,
}

impl TextSceneTerms {
    /// Each text scene's terms by its id, its people called by their English names.
    pub(crate) fn of_pack(
        scenes: &indexmap::IndexMap<String, crate::pack::text_scene::TextScene>,
        npcs: &[crate::pack::adventure::Npc],
    ) -> HashMap<String, Self> {
        let terms = crate::pack::text_scene::terms(scenes, npcs, false);
        let closes = |id: &str| scenes.get(id).map(|s| s.header.closes.clone());
        let of = |id: &str, t: crate::pack::text_scene::SceneTerms| Self {
            here: t.here,
            later: t.later,
            on_end: t
                .on_end
                .iter()
                .map(|r| serde_json::to_value(r).unwrap_or(Value::Null))
                .collect(),
            names: t.names.into_iter().collect(),
            blocks: t.blocks.into_iter().collect(),
            stands: t.stands.into_iter().collect(),
            closes: closes(id).unwrap_or_default(),
        };
        let terms = terms.into_iter();
        terms.map(|(id, t)| (id.clone(), of(&id, t))).collect()
    }
}

/// Checks the DM's terms of an improvised fight and gives the surrender's triggers. `Err` says why
/// there is no fight. `remembered`: the world keeps how this scene's fight ends.
fn fight_terms(
    participants: &[String],
    terms: &FightTerms,
    remembered: bool,
) -> Result<Vec<Value>, String> {
    if terms.flee && remembered {
        return Err(
            "the world remembers how this scene's fight ends, so nobody flees from it; start it without flee".into(),
        );
    }
    let mut triggers = Vec::new();
    let Some(s) = &terms.surrender else {
        return Ok(triggers);
    };
    if let Some(count) = &s.standing_at_most {
        triggers.push(json!({"kind": "standing_at_most", "count": count}));
    }
    if let Some(fraction) = s.hp_fraction_at_most {
        triggers.push(json!({"kind": "hp_fraction_at_most", "fraction": fraction}));
    }
    if let Some(leader) = &s.leader_down {
        triggers.push(json!({"kind": "leader_down", "handle": leader}));
    }
    if triggers.is_empty() {
        return Err(
            "a surrender needs its condition: standing_at_most, hp_fraction_at_most or leader_down"
                .into(),
        );
    }
    if s.creatures.is_empty() {
        return Err("a surrender names who may give up".into());
    }
    let outside: Vec<&str> = s
        .creatures
        .iter()
        .filter(|c| !participants.contains(c))
        .map(String::as_str)
        .collect();
    if !outside.is_empty() {
        let verb = if outside.len() == 1 { "is" } else { "are" };
        return Err(format!(
            "{} may give up but {verb} not in the fight",
            outside.join(", ")
        ));
    }
    if let Some(leader) = &s.leader_down
        && !s.creatures.contains(leader)
    {
        return Err(format!(
            "the leader {leader} is not one of those who may give up"
        ));
    }
    if let Some(share) = s.hp_fraction_at_most
        && !(share > 0.0 && share < 1.0)
    {
        return Err(format!(
            "hp_fraction_at_most is a share above 0 and below 1, not {}",
            number(&json!(share))
        ));
    }
    Ok(triggers)
}

/// Why the engine would refuse this fight's sides: someone listed twice, or nobody to fight. One
/// it doesn't know it answers itself.
fn sides_refused(state: &Value, participants: &[String]) -> Option<String> {
    let sides: HashMap<String, String> = creatures(state)
        .map(|c| {
            (
                str_of(&c["handle"]).to_string(),
                str_of(&c["side"]).to_string(),
            )
        })
        .collect();
    let twice = participants
        .iter()
        .enumerate()
        .find(|(i, h)| participants.iter().position(|p| p == *h) != Some(*i))
        .map(|(_, h)| h.clone());
    if let Some(twice) = twice {
        return Some(format!("{twice} is listed twice"));
    }
    if participants.iter().any(|h| !sides.contains_key(h)) {
        return None;
    }
    let anyone = |side: &str| participants.iter().any(|h| sides[h] == side);
    if anyone("party") && (anyone("hostile") || anyone("neutral")) {
        return None;
    }
    Some("a fight needs someone of the party and someone against them".into())
}

/// A name reaches every view, so it passes the narration guard: no game statistic in it.
fn name_guard(game: Arc<GameState>, tool: &'static str, name: Option<&str>) -> SendGuard<'static> {
    let name = name.map(str::to_owned);
    Box::pin(async move {
        let Some(given) = name else {
            return Ok(None);
        };
        Ok(game.with(|s| {
            let refused = s.narration_refused(&given)?;
            s.retry("dm", &format!("dm: {tool} name refused: {refused}"));
            Some(ToolOutcome::refused(
                true,
                &format!("Not placed: the name {refused}. A name is what the table calls it, nothing more."),
            ))
        }))
    })
}

/// Told the scene passed over and the scene loaded instead.
pub type PassedOver = Box<dyn Fn(&str, &str) + Send + Sync>;

/// Why a run ended when the adventure's last exit fired and nobody turned it down.
pub(crate) const OVER: &str = "the adventure is over";

/// Scenes the run passes over, and what the DM's tools read of the pack (TS `ScenePasses`).
#[derive(Default)]
pub struct ScenePasses {
    /// The scene to load instead of a scene the run passes over.
    pub instead: HashMap<String, String>,
    /// Called once the scene loaded instead of another is in.
    pub passed_over: Option<PassedOver>,
    /// The run's last scene.
    pub finale: Option<String>,
    /// The scene loaded last, as the loop knows it.
    pub current: Option<Box<dyn Fn() -> Option<String> + Send + Sync>>,
    /// Scenes that offer a Short Rest.
    pub rests: HashSet<String>,
    /// The pack's `stat_blocks` list (API-33, AGT-24): the only creatures the DM may place.
    pub stat_blocks: Vec<StatBlock>,
    /// The pack's text scenes (MAP-45), by id.
    pub text_scenes: HashMap<String, TextSceneTerms>,
}

// DEPRECATED(AGT-164): drop with `OwnMoveSpec`: the `card_words` wake's own-move words; own move on
// a card goes (Stas's card 2026-12-11 15:14Z; decision 0124).
/// A player's words on the road card a `card_words` wake answers (AGT-99).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardWords {
    /// Who said them.
    pub actor: Handle,
    /// The words.
    pub words: String,
    /// Why the words are only answered, when they are.
    pub answer_only: Option<String>,
}

/// An own move the DM makes of a player's words.
#[derive(Debug, Clone)]
pub struct OwnMoveSpec {
    /// The ability.
    pub ability: Value,
    /// The skill.
    pub skill: Value,
    /// The DC.
    pub dc: Value,
    /// The choice a success brings.
    pub success: String,
    /// The choice a failure brings, if any.
    pub failure: Option<String>,
}

/// A fight's terms as the DM names them (MAP-45).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FightTerms {
    /// `party` or `foes`.
    pub surprised: Option<String>,
    /// Who may give up, and when.
    pub surrender: Option<SurrenderTerms>,
    /// Whether the foes may flee.
    pub flee: bool,
}

/// A fight's surrender terms.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SurrenderTerms {
    /// Who may give up.
    pub creatures: Vec<String>,
    /// When this many or fewer stand.
    pub standing_at_most: Option<Value>,
    /// When their Hit Points fall to this share or below.
    pub hp_fraction_at_most: Option<f64>,
    /// When this leader is down.
    pub leader_down: Option<String>,
}

#[derive(Default)]
struct DmInner {
    loaded: Option<String>,
    rested_in: HashSet<String>,
    reminded: HashSet<String>,
    loaded_this_wake: bool,
    picked: bool,
    last_line: Option<String>,
    card_words: Option<CardWords>,
    dropped_for: Option<CardWords>,
    own_move_made: bool,
    card_answer: Option<String>,
    person_of: Vec<(String, String)>,
    dead: HashSet<String>,
    opened: bool,
    own_load: bool,
    /// Every scene loaded this run (MAP-64): a scene loads once, so a played one is never
    /// loaded again with its fight and people as they were before the party came.
    played: HashSet<String>,
    /// The body the running `drive` wake plays (AGT-199).
    driving: Option<Driving>,
    /// Who is here in the variant the engine rolled, and the scene it is of (API-98).
    who_here: Option<(String, String)>,
    /// The engine's log head as the running wake began.
    woke_at: u64,
    /// The fight held for the party's last quick deeds, if one is (rule P1).
    before_fight: Option<reminders::BeforeFight>,
    /// The deed of the human's the engine refused in the running wake (rule F7).
    refused_deed: Option<String>,
    /// The human's turn whose end was held back over such a deed.
    told_lost: Option<Value>,
    /// The scenes left over a captive nobody had been asked about, once told (rule C5).
    captives_asked: HashSet<String>,
    /// The written ending the scene was closed on, if it was (API-79).
    ended_on: Option<String>,
}

crate::save::keeps!(DmInner {
    story: [played, person_of, dead],
    scene: [
        loaded,
        rested_in,
        reminded,
        loaded_this_wake,
        picked,
        last_line,
        card_words,
        dropped_for,
        own_move_made,
        card_answer,
        opened,
        own_load,
        driving,
        who_here,
        woke_at,
        before_fight,
        refused_deed,
        told_lost,
        captives_asked,
        ended_on,
    ],
    not_saved: [],
});

/// A body the Narrator plays on a turn that is not its owner's (protocol §4.22, decision 0157).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Driving {
    /// Whose body it is.
    actor: Handle,
    /// The decisions refused this wake.
    refused: u32,
    /// What it did.
    drove: Drove,
}

/// What a `drive` wake came to.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Drove {
    /// The body did something.
    pub acted: bool,
    /// The Narrator said the turn ends: a reaction that came first may have held that back.
    pub ends: bool,
}

/// One step of a driven body, as the Narrator gave it: an option, a walk or an end of the hold,
/// and whether the turn ends after it.
#[derive(Debug, Clone, Default)]
pub struct DriveStep {
    /// An option of the body's, as `submit` takes it.
    pub decision: Option<Value>,
    /// A walk, as `move` takes it.
    pub walk: Option<Value>,
    /// Why the hold is over: `completed` or `released`.
    pub let_go: Option<String>,
    /// The turn ends after this step.
    pub end_turn: bool,
}

/// The refused decisions after which a driven body stands still until its turn ends
/// (tier-one-in-the-world design §9).
const DRIVE_REFUSALS: u32 = 2;

/// The DM's tools (spec §3.2; TS `DmTools`). Viewer `dm` for everything. Subjects it names must be
/// creatures in the scene. Its decision tools act only for the human's character; it has no tool
/// that acts for an AI player or a monster, or sets a result.
pub struct DmTools {
    game: Arc<GameState>,
    passes: Option<ScenePasses>,
    inner: Mutex<DmInner>,
    /// Seats a made hero takes (CON-92): each scene load builds them from the hero's pregen.
    cast: Vec<nat20_api_contract::CastSeat>,
    /// How a pack seated by role seats its company (rule S3 of
    /// `docs/design/prologue-party-and-handoff-design.md`): the table then makes every load's
    /// `party` and `join` itself.
    seating: Option<Seating>,
}

/// One load of a pack seated by role, as the table makes it (rules S3 and S6).
struct CompanyLoad {
    /// Who of the company is in the engine already: the load's `party`.
    present: Vec<String>,
    /// Who the scene's header adds: the load's `join`.
    join: Vec<nat20_api_contract::CastSeat>,
    /// The joiners the Narrator has yet to introduce.
    held: Vec<Handle>,
    /// The companions who come at a later scene.
    ahead: Vec<Handle>,
    /// The engine's log head before the load: whoever comes in with it reads from there.
    before: u64,
}

impl DmTools {
    /// Writes a line of the table's own into the run.
    pub fn log(&self, line: &str) {
        self.game
            .with(|s| s.log(RecordKind::System, line, "table", About::default()));
    }

    /// What a save keeps of them.
    pub(crate) fn kept(&self) -> Result<Kept, String> {
        self.with(|d| d.kept())
    }

    /// Puts back what a save kept of them.
    pub(crate) fn take_back(&self, kept: Kept) -> Result<(), String> {
        self.with(|d| d.take_back(kept))
    }

    /// Puts back what outlives a scene.
    pub(crate) fn take_back_story(
        &self,
        story: serde_json::Map<String, Value>,
    ) -> Result<(), String> {
        self.with(|d| d.take_back_story(story))
    }

    /// No scene counts as played.
    pub(crate) fn forget_played(&self) {
        self.with(|d| d.played.clear());
    }

    /// The DM's tools on `game`, with the run's scene passes.
    pub fn new(game: Arc<GameState>, passes: Option<ScenePasses>) -> Self {
        DmTools {
            game,
            passes,
            inner: Mutex::new(DmInner::default()),
            cast: Vec::new(),
            seating: None,
        }
    }

    /// These tools on a pack seated by role (rule S3): every scene load carries whoever of the
    /// company is in the engine and joins whoever the scene's header adds, whatever the Narrator
    /// listed.
    pub fn with_seating(mut self, seating: Option<Seating>) -> Self {
        self.seating = seating;
        self
    }

    /// Who of the company is in the engine, the hero first.
    async fn company_here(&self, seating: &Seating) -> Result<Vec<String>, String> {
        let here = self.scene_handles().await?;
        let company = std::iter::once(seating.route.left).chain(seating.companions());
        Ok(company
            .filter(|who| here.iter().any(|h| h == who))
            .map(str::to_string)
            .collect())
    }

    /// The load of `scene` as a pack seated by role makes it; none for any other pack.
    async fn company_load(&self, scene: &str) -> Result<Option<CompanyLoad>, String> {
        let Some(seating) = &self.seating else {
            return Ok(None);
        };
        let present = self.company_here(seating).await?;
        let join = seating.join(scene, &present);
        // A story that starts again in a later scene joins whoever stood before it too: those
        // were met in the scenes it does not play again, so only this scene's own wait.
        let held: Vec<Handle> = join
            .iter()
            .map(|seat| seat.handle.clone())
            .filter(|h| h.0 != seating.route.left && seating.first_scene(&h.0) == Some(scene))
            .collect();
        let ahead = seating
            .companions()
            .into_iter()
            .filter(|who| !present.iter().any(|p| p == who))
            .map(|who| Handle(who.to_string()))
            .filter(|h| !join.iter().any(|seat| seat.handle == *h))
            .collect();
        Ok(Some(CompanyLoad {
            present,
            join,
            held,
            ahead,
            before: self.game.engine.log_head(),
        }))
    }

    /// A load of a pack seated by role went through: whoever was not introduced in the scene
    /// before comes in with it, and this scene's joiners wait for the Narrator (rule S6). The
    /// words the Narrator reads of it.
    fn company_loaded(&self, load: &CompanyLoad) -> String {
        let came = self.game.meet_held(load.before);
        self.game.with(|s| s.seat_company(&load.held, &load.ahead));
        let names = |handles: &[Handle]| -> String {
            let names: Vec<&str> = handles.iter().map(|h| h.0.as_str()).collect();
            names.join(", ")
        };
        let mut told = String::new();
        if !came.is_empty() {
            told.push_str(&format!(
                "\nNobody introduced {} in the scene before, so they are with the company from here: say how.",
                names(&came)
            ));
        }
        if !load.held.is_empty() {
            told.push_str(&format!(
                "\nThe table brought {} into this scene. Nobody has met them: call companion_returns for each one as the scene introduces them, before you narrate the meeting.",
                names(&load.held)
            ));
        }
        told
    }

    /// The refusal of a load whose company changed while it waited for the Narrator's turn.
    async fn company_moved(
        &self,
        load: Option<&CompanyLoad>,
    ) -> Result<Option<ToolOutcome>, String> {
        let (Some(load), Some(seating)) = (load, &self.seating) else {
            return Ok(None);
        };
        let now = self.company_here(seating).await?;
        Ok((now != load.present)
            .then(|| not_now("the company changed while this load waited; call load_scene again")))
    }

    /// These tools with `cast` (CON-92): a made hero sits in a companion's seat, so every scene
    /// load that does not carry that seat in builds it from the hero's pregen.
    pub fn with_cast(mut self, cast: Vec<nat20_api_contract::CastSeat>) -> Self {
        self.cast = cast;
        self
    }

    fn with<R>(&self, f: impl FnOnce(&mut DmInner) -> R) -> R {
        f(&mut self.inner.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Sends one command as the DM, with no guard.
    async fn send(&self, cmd: Value, ok_text: impl FnOnce(&Response) -> String + Send) -> Outcome {
        send(&self.game, "dm", cmd, ok_text, None, None).await
    }

    /// The human's character, or none at a table with no human (AGT-40).
    pub fn human(&self) -> Option<Handle> {
        self.game.with(|s| s.human.clone())
    }

    /// The seat a made hero sits in (CON-92), whoever plays them: in a pack seated by role the
    /// seat of the one who left, anywhere else the seat every load recasts. None at a table
    /// with no made hero.
    pub(crate) fn hero_seat(&self) -> Option<Handle> {
        let by_role = self.seating.as_ref().map(|s| s.route.left.to_owned());
        let recast = self.cast.first().map(|seat| seat.handle.0.clone());
        by_role.or(recast).map(Handle)
    }

    fn human_name(&self) -> String {
        self.human().map_or_else(|| "undefined".into(), |h| h.0)
    }

    /// Whether this wake's `pick_card` was taken (AGT-100).
    pub fn picked(&self) -> bool {
        self.with(|d| d.picked)
    }

    /// The DM's last line to the whole table (M10 P1).
    pub fn last_line(&self) -> Option<String> {
        self.with(|d| d.last_line.clone())
    }

    /// Forgets the DM's last line: a scene loaded with no line on the way must not carry an older
    /// scene's words.
    pub fn clear_last_line(&self) {
        self.with(|d| d.last_line = None);
    }

    /// The player's words on a road card the `card_words` wake answers, if any.
    pub fn card_words(&self) -> Option<CardWords> {
        self.with(|d| d.card_words.clone())
    }

    /// Sets the player's words a `card_words` wake answers (AGT-99). Each wake sets its own, so a
    /// dropped move is logged once per wake (TS compares the words object itself).
    pub fn set_card_words(&self, words: Option<CardWords>) {
        self.with(|d| {
            d.card_words = words;
            d.dropped_for = None;
        });
    }

    /// Whether the wake put an own move on the card.
    pub fn own_move_made(&self) -> bool {
        self.with(|d| d.own_move_made)
    }

    /// Sets whether the wake put an own move on the card.
    pub fn set_own_move_made(&self, made: bool) {
        self.with(|d| d.own_move_made = made);
    }

    /// The narration that answered the words, once one showed.
    pub fn card_answer(&self) -> Option<String> {
        self.with(|d| d.card_answer.clone())
    }

    /// Sets the narration that answered the words.
    pub fn set_card_answer(&self, answer: Option<String>) {
        self.with(|d| d.card_answer = answer);
    }

    /// The loop heard a scene load, whoever loaded it: the scene being played is that one.
    pub fn scene_heard(&self, scene_id: &str) {
        self.with(|d| {
            // The DM's own load already began the scene: what it placed since stands.
            if !d.own_load {
                scene_begins(d, &[]);
            }
            d.own_load = false;
            d.loaded = Some(scene_id.into());
        });
    }

    /// A DM wake begins: what the wake before it loaded no longer holds its narration back.
    pub fn start_wake(&self) {
        let head = self.game.engine.log_head();
        self.with(|d| {
            d.loaded_this_wake = false;
            d.picked = false;
            d.woke_at = head;
            d.refused_deed = None;
            if let Some(held) = &mut d.before_fight {
                held.called = false;
            }
        });
    }

    /// Whether this wake loaded another scene, which opens in the wake after it.
    pub(crate) fn walked_on(&self) -> bool {
        self.with(|d| d.loaded_this_wake)
    }

    /// The scene being played, as `load_scene` or the loop last loaded it.
    fn current(&self) -> Option<String> {
        self.with(|d| d.loaded.clone()).or_else(|| {
            self.passes
                .as_ref()
                .and_then(|p| p.current.as_ref())
                .and_then(|c| c())
        })
    }

    /// Who is here in the scene's `variant`, as its text says it (API-98).
    pub(crate) fn who_stands(&self, scene: &str, variant: &str) -> Option<String> {
        let scenes = &self.passes.as_ref()?.text_scenes;
        scenes.get(scene)?.stands.get(variant).cloned()
    }

    /// Who is to be placed as the text scene being played opens: the people of its `here` who
    /// don't stand in it yet, then the part of its `variant`, if it has one. The narration of an
    /// opening is refused until those people stand, so the Narrator hears of them first (MAP-71).
    pub(crate) async fn who_opens(
        &self,
        variant: Option<String>,
    ) -> Result<Option<String>, String> {
        let people = self.unstood().await?;
        let people = (!people.is_empty()).then(|| format!("- Persons: {}", people.join(", ")));
        let lines: Vec<String> = people.into_iter().chain(variant).collect();
        Ok((!lines.is_empty()).then(|| lines.join("\n")))
    }

    /// `scene` opens, and `who` is here this time, if anyone is to be placed (API-98).
    pub(crate) fn opens_with(&self, scene: &str, who: Option<&str>) {
        self.with(|d| d.who_here = who.map(|w| (scene.into(), w.into())));
    }

    /// What the Narrator heard and told in this scene before `briefing`.
    pub(crate) fn said_before(&self, briefing: &[BriefingLine]) -> Vec<String> {
        self.game.with(|s| s.said_before("dm", briefing))
    }

    /// Who is here in the scene being played, once it has opened: a new session's to know, since
    /// the prompt leaves the variants out (API-98).
    pub(crate) fn who_here(&self) -> Option<String> {
        let scene = self.current()?;
        self.with(|d| d.who_here.clone())
            .and_then(|(of, who)| (of == scene).then_some(who))
    }

    /// The text scene being played (MAP-45), if the scene loaded last is one.
    fn text_scene(&self) -> Option<TextSceneTerms> {
        let scene = self.current()?;
        self.passes.as_ref()?.text_scenes.get(&scene).cloned()
    }

    fn stat_blocks(&self) -> &[StatBlock] {
        self.passes
            .as_ref()
            .map_or(&[][..], |p| p.stat_blocks.as_slice())
    }

    /// The people of a text scene's `here` who neither stand in it nor are dead.
    async fn unstood(&self) -> Result<Vec<String>, String> {
        let Some(text) = self.text_scene() else {
            return Ok(Vec::new());
        };
        if self.with(|d| d.opened) || text.here.is_empty() {
            return Ok(Vec::new());
        }
        let handles = self.scene_handles().await?;
        let (became, dead) = self.with(|d| {
            let became: HashSet<String> = d
                .person_of
                .iter()
                .filter(|(h, _)| handles.contains(h))
                .map(|(_, p)| p.clone())
                .collect();
            (became, d.dead.clone())
        });
        Ok(text
            .here
            .into_iter()
            .filter(|p| !handles.contains(p) && !became.contains(p) && !dead.contains(p))
            .collect())
    }

    async fn dm_state_value(&self) -> Result<Option<Value>, String> {
        let r = observe(
            &self.game,
            self.game.engine.request("dm", Command::GetState {}).await?,
        );
        Ok(match &r.result {
            Some(CommandResult::GetState { state }) if r.ok => {
                let state = value(state);
                (state["view"] == "dm").then_some(state)
            }
            _ => None,
        })
    }

    async fn scene_handles(&self) -> Result<Vec<String>, String> {
        Ok(self
            .dm_state_value()
            .await?
            .map(|s| {
                creatures(&s)
                    .map(|c| str_of(&c["handle"]).to_string())
                    .collect()
            })
            .unwrap_or_default())
    }

    async fn in_scene(&self, actor: &str) -> Result<Option<ToolOutcome>, String> {
        if self.game.with(|s| s.exhausted("dm")) {
            return Ok(Some(spent()));
        }
        let handles = self.scene_handles().await?;
        if handles.iter().any(|h| h == actor) {
            return Ok(None);
        }
        self.game
            .with(|s| s.retry("dm", &format!("dm: {actor} is not in the scene")));
        Ok(Some(ToolOutcome::refused(
            true,
            &format!(
                "unknown_creature: {actor} is not in the scene. Creatures: {}.",
                handles.join(", ")
            ),
        )))
    }

    /// The scene as the DM sees it.
    pub async fn get_state(&self) -> Outcome {
        self.send(json!({"cmd": "get_state"}), dm_state_text).await
    }

    /// A creature's sheet or stat block.
    pub async fn get_sheet(&self, actor: &str) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        // Only the human's row says a thing came off a foe.
        let (names, taken) = self.game.with(|s| {
            let taken = if s.human.as_ref().is_some_and(|h| h.0 == actor) {
                s.taken.clone()
            } else {
                BTreeMap::new()
            };
            (s.names.clone(), taken)
        });
        let read = move |r: &Response| match &r.result {
            Some(CommandResult::GetSheet { sheet }) => dm_sheet_text(sheet, &names, &taken),
            _ => String::new(),
        };
        self.send(json!({"cmd": "get_sheet", "actor": actor}), read)
            .await
    }

    /// Loads a scene, the party carried along, with nobody let go.
    pub async fn load_scene(&self, scene_id: &str, party: Option<&[String]>) -> Outcome {
        self.leave_for(scene_id, party, &[]).await
    }

    /// Loads a scene, the party carried along. A scene the run passes over never loads: the next
    /// one the run plays loads in its place with the same party, and the DM is told so. A scene
    /// loads once a run (MAP-64): the engine would set a played one up afresh, its foes alive and
    /// its people where they started, so loading it again is refused.
    /// `released` are the captives the party lets go (rule C6).
    pub async fn leave_for(
        &self,
        scene_id: &str,
        party: Option<&[String]>,
        released: &[String],
    ) -> Outcome {
        let instead = self
            .passes
            .as_ref()
            .and_then(|p| p.instead.get(scene_id).cloned());
        let target = instead.clone().unwrap_or_else(|| scene_id.into());
        let mut cmd = json!({"cmd": "load_scene", "scene_id": target});
        // Whoever went their own way is met on the way (AGT-195): the engine drops a creature left
        // out of the party for good, and nobody loses their character for walking off.
        let party: Option<Vec<String>> = party.map(|p| {
            let away = self
                .game
                .with(|s| s.away.keys().cloned().collect::<Vec<_>>());
            let missed = away.into_iter().map(|h| h.0).filter(|h| !p.contains(h));
            p.iter().cloned().chain(missed).collect()
        });
        // In a pack seated by role the table carries the company and joins whoever the scene
        // adds, whatever the Narrator listed (rule S3); a captive he names still goes along.
        let seated = self.company_load(&target).await?;
        let party = match (&seated, &self.seating) {
            (Some(load), Some(seating)) => {
                let listed = party.as_deref().unwrap_or_default();
                Some(carried(seating, &load.present, listed))
            }
            _ => party,
        };
        let party = party.as_deref();
        if let Some(party) = party {
            cmd["party"] = json!(party);
        }
        if !released.is_empty() {
            cmd["released"] = json!(released);
        }
        if let Some(load) = seated.as_ref().filter(|l| !l.join.is_empty()) {
            cmd["join"] = json!(load.join);
        }
        // A seat carried in is the hero already; one not carried is built from the hero's pregen.
        let cast: Vec<_> = self
            .cast
            .iter()
            .filter(|c| !party.unwrap_or_default().contains(&c.handle.0))
            .collect();
        if !cast.is_empty() {
            cmd["cast"] = json!(cast);
        }
        // The reminder is read in the DM's turn, so a start_combat sent in parallel still follows the load.
        // The load is written down inside that turn too (`ok_text` runs before the DM's permit is
        // given back), so a narrate queued behind it sees the new scene.
        let loaded = send(
            &self.game,
            "dm",
            cmd,
            |r| {
                self.with(|d| {
                    d.loaded = Some(target.clone());
                    d.played.insert(target.clone());
                    d.loaded_this_wake = true;
                    scene_begins(d, party.unwrap_or_default());
                    d.own_load = true;
                });
                let company = seated.as_ref().map(|load| self.company_loaded(load));
                let state = match &r.result {
                    Some(CommandResult::LoadScene { state }) => format_dm_state(state),
                    _ => "loaded".into(),
                };
                state + company.as_deref().unwrap_or_default()
            },
            // Checked inside the DM's permit: two loads queued in one wake see each other.
            Some(Box::pin(async {
                if let Some(refused) = self.played_refusal(&target) {
                    return Ok(Some(refused));
                }
                if let Some(moved) = self.company_moved(seated.as_ref()).await? {
                    return Ok(Some(moved));
                }
                let along = party.unwrap_or_default();
                if let Some(asked) = self.unasked_captives(along, released).await? {
                    return Ok(Some(asked));
                }
                self.rest_reminder().await
            })),
            None,
        )
        .await?;
        let Some(instead) = instead.filter(|_| loaded.ok) else {
            return Ok(loaded);
        };
        if let Some(passed) = self.passes.as_ref().and_then(|p| p.passed_over.as_ref()) {
            passed(scene_id, &instead);
        }
        Ok(ToolOutcome {
            text: format!(
                "This run passes over {scene_id}, so {instead} is loaded instead, with the same party. Nothing in {scene_id} happens at the table.\n{}",
                loaded.text
            ),
            ..loaded
        })
    }

    /// The refusal of a scene this run played already (MAP-64), counted as a retry; `None` for
    /// one not played yet.
    fn played_refusal(&self, target: &str) -> Option<ToolOutcome> {
        if !self.with(|d| d.played.contains(target)) {
            return None;
        }
        let why = format!("dm: load_scene {target}, a scene this run played already");
        self.game.with(|s| s.retry("dm", &why));
        Some(ToolOutcome::refused(
            true,
            &format!(
                "played_scene: {target} was played already this run, and a scene loads once. Take an exit of {} to a scene not played yet, or narrate the way within this scene.",
                self.current().unwrap_or_else(|| "this scene".into())
            ),
        ))
    }

    /// The party is leaving a scene that offers a Short Rest, nobody rested in it, and someone is
    /// hurt: the DM hears so once and decides. A reminder costs no retry.
    async fn rest_reminder(&self) -> Result<Option<ToolOutcome>, String> {
        let Some(scene) = self.current() else {
            return Ok(None);
        };
        let offers = self
            .passes
            .as_ref()
            .is_some_and(|p| p.rests.contains(&scene));
        let skip = self.with(|d| d.rested_in.contains(&scene) || d.reminded.contains(&scene));
        if !offers || skip || self.game.with(|s| s.in_combat()) {
            return Ok(None);
        }
        let state = self.dm_state_value().await?;
        // Only a creature with Hit Points left benefits from a Short Rest (SRD 5.2.1).
        let hurt: Vec<String> = state
            .iter()
            .flat_map(creatures)
            .filter(|c| {
                let (hp, max) = (
                    c["hp"].as_f64().unwrap_or(0.0),
                    c["hp_max"].as_f64().unwrap_or(0.0),
                );
                c["side"] == "party" && hp > 0.0 && hp < max
            })
            .map(|c| {
                format!(
                    "{} {}/{}",
                    str_of(&c["handle"]),
                    number(&c["hp"]),
                    number(&c["hp_max"])
                )
            })
            .collect();
        if hurt.is_empty() {
            return Ok(None);
        }
        self.with(|d| d.reminded.insert(scene.clone()));
        Ok(Some(not_now(&format!(
            "{scene} offers a Short Rest, and nobody has rested here; hurt: {}. Offer it (short_rest, if the party takes it), or call load_scene again to go on without it",
            hurt.join(", ")
        ))))
    }

    /// Starts one of the scene's encounters.
    pub async fn start_combat(&self, encounter_id: &str) -> Outcome {
        let cmd = json!({"cmd": "start_combat", "encounter_id": encounter_id});
        self.starts(reminders::Start::Encounter(encounter_id.into()), cmd, None)
            .await
    }

    /// Ends the scene on one of the endings it lists (API-79): the engine writes the
    /// ending's deed and gives its story XP, once. The scene stays loaded.
    pub async fn end_scene(&self, ending: &str) -> Outcome {
        let cmd = json!({"cmd": "end_scene", "ending": ending});
        let ended = self.send(cmd, |_| {
            // Whoever nobody introduced is with the company at the scene's ending (rule S6).
            let came = self.game.meet_held(self.game.engine.log_head());
            let came: Vec<&str> = came.iter().map(|h| h.0.as_str()).collect();
            let met = if came.is_empty() {
                String::new()
            } else {
                format!(
                    " Nobody introduced {}, so they are with the company from here: say how as you close.",
                    came.join(", ")
                )
            };
            format!(
                "the scene ended ({ending}); the engine has written what the world remembers of it. Nothing in it is left to settle, unless its text gives another list of ways out: narrate its close, then load the scene its text goes on to as soon as nobody waits for an answer.{met}"
            )
        });
        let ended = ended.await?;
        if ended.ok {
            self.with(|d| d.ended_on = Some(ending.to_owned()));
        }
        Ok(ended)
    }

    /// Ends the fight. A surrender is the human's to accept (AGT-30): the DM takes it only while
    /// it maps the human's words answering its offer, or when the human's character is down (D3).
    pub async fn end_combat(&self, reason: &str) -> Outcome {
        let offer = self.game.with(|s| s.surrender.clone());
        if let Some(offer) = &offer
            && !(offer.words && reason == "surrender")
        {
            return Ok(not_now(&format!(
                "the surrender offer waits on {}'s answer",
                self.human_name()
            )));
        }
        if reason == "surrender" && offer.is_none() {
            if self.game.with(|s| s.exhausted("dm")) {
                return Ok(spent());
            }
            // With no human at the table, a surrender is the DM's call (M7 spec §4.2, AGT-40).
            if let Some(human) = self.human() {
                let state = self.dm_state_value().await?;
                if !state.is_some_and(|s| human_down(&s, &human.0)) {
                    self.game.with(|s| {
                        s.retry(
                            "dm",
                            "dm: end_combat with surrender before the human accepted it",
                        )
                    });
                    return Ok(ToolOutcome::refused(
                        true,
                        &format!(
                            "{} decides on a surrender: offer it with offer_surrender",
                            human.0
                        ),
                    ));
                }
            }
        }
        let said = format!("the fight ended ({reason})");
        let cmd = json!({"cmd": "end_combat", "reason": reason});
        let ended = self.send(cmd, |_| said).await?;
        if ended.ok {
            self.game.with(|s| s.surrender = None);
        }
        Ok(ended)
    }

    /// Offers the human the surrender of `handles` (AGT-30); the table holds every other change
    /// until they answer.
    pub async fn offer_surrender(&self, handles: &[String]) -> Outcome {
        let checked = self.game.with(|s| {
            if s.exhausted("dm") {
                return Err(spent());
            }
            if s.human.is_none() {
                return Err(not_now("no human sits at this table, so you decide: end_combat with surrender to accept it, or fight on"));
            }
            if s.surrender.is_some() {
                return Err(not_now("a surrender offer is already open"));
            }
            if !s.in_combat() {
                return Err(not_now("there is no fight"));
            }
            s.surrender = Some(Surrender {
                handles: Vec::new(),
                words: false,
            });
            Ok(())
        });
        if let Err(refused) = checked {
            return Ok(refused);
        }
        let outcome = self.open_offer(handles).await?;
        if !outcome.ok {
            self.game.with(|s| {
                if s.surrender
                    .as_ref()
                    .is_some_and(|o| o.handles.is_empty() && !o.words)
                {
                    s.surrender = None;
                }
            });
        }
        Ok(outcome)
    }

    async fn open_offer(&self, handles: &[String]) -> Outcome {
        let Some(state) = self.dm_state_value().await? else {
            return Ok(not_now("the scene can't be read"));
        };
        let refuse = |why: &str, text: &str| {
            self.game
                .with(|s| s.retry("dm", &format!("dm: offer_surrender refused: {why}")));
            ToolOutcome::refused(true, text)
        };
        let surrendering: Vec<String> = items(&state["encounters"])
            .find(|e| e["running"] == true && e["surrender_available"] == true)
            .and_then(|e| e["surrendering"].as_array())
            .map(|a| a.iter().map(|h| str_of(h).to_string()).collect())
            .unwrap_or_default();
        if surrendering.is_empty() {
            return Ok(refuse(
                "no surrender is available",
                "surrender_not_available: no surrender is available now",
            ));
        }
        let human = self.human_name();
        if human_down(&state, &human) {
            return Ok(not_now(&format!(
                "{human} is down, so you decide: end_combat with surrender to accept it, or fight on"
            )));
        }
        let mut named: Vec<&String> = Vec::new();
        for h in handles {
            if !named.contains(&h) {
                named.push(h);
            }
        }
        if named.len() != surrendering.len() || named.iter().any(|h| !surrendering.contains(h)) {
            let list: Vec<&str> = named.iter().map(|h| h.as_str()).collect();
            let list = if list.is_empty() {
                "none".into()
            } else {
                list.join(", ")
            };
            return Ok(refuse(
                &format!("handles {list} are not the surrendering creatures"),
                &format!(
                    "name exactly the creatures that would surrender: {}",
                    surrendering.join(", ")
                ),
            ));
        }
        self.game.with(|s| {
            if let Some(offer) = &mut s.surrender {
                offer.handles = surrendering.iter().map(|h| Handle(h.clone())).collect();
            }
            let line = format!(
                "the DM offers {human} the surrender of {}",
                surrendering.join(", ")
            );
            s.log(RecordKind::System, &line, "dm", About::default());
        });
        Ok(ToolOutcome::ok(&format!(
            "offered; {human} answers before anything else happens"
        )))
    }

    /// Brings in one creature from the pack's `stat_blocks` list (AGT-24): the DM names only the
    /// entry, a new handle and where it stands (a place, or beside a creature).
    pub async fn place_creature(
        &self,
        entry: &str,
        given_handle: &str,
        place: Option<&str>,
        near: Option<&str>,
        name: Option<&str>,
        person: Option<&str>,
    ) -> Outcome {
        let person = person.filter(|p| !p.is_empty());
        // A person stands under their own id, whatever handle the DM gave.
        let handle = person.unwrap_or(given_handle).to_string();
        let text = self.text_scene();
        if let Some(person) = person
            && let Some(refused) = self.not_of_scene(person, text.as_ref())
        {
            return Ok(refused);
        }
        // One who stands there already is not placed twice.
        if let Some(person) = person
            && self.scene_handles().await?.iter().any(|h| h == person)
        {
            return Ok(ToolOutcome::ok(&format!(
                "{person} stands in the scene already, under that handle: nothing to place."
            )));
        }
        // A person has their own stat block and coin, whatever entry the DM named: in the first
        // live Yellow Flag every person stood as a weretiger with an empty purse (MAP-71).
        let own = person.and_then(|p| text.as_ref()?.blocks.get(p));
        let entry = own.map_or(entry, String::as_str);
        let list = self.stat_blocks();
        let Some(found) = list.iter().find(|s| s.id == entry) else {
            if list.is_empty() {
                return Ok(not_now(
                    "this adventure lists no creatures to bring in; only the scene's own spawns",
                ));
            }
            let ids: Vec<&str> = list.iter().map(|s| s.id.as_str()).collect();
            return Ok(plain_refusal(&format!(
                "no creature {entry} in the adventure's list: {}",
                ids.join(", ")
            )));
        };
        let at = match self.stands_at(place, near).await? {
            Ok(at) => at,
            Err(refused) => return Ok(refused),
        };
        let given = name.map(str::trim).filter(|g| !g.is_empty());
        // A person is called by their own name unless the DM gives another.
        let block = value(found);
        let called = given
            .map(str::to_string)
            .or_else(|| {
                person
                    .and_then(|p| text.as_ref().and_then(|t| t.names.get(p).cloned()))
                    .filter(|n| !n.is_empty())
            })
            .or_else(|| {
                block["name"]
                    .as_str()
                    .map(str::to_string)
                    .filter(|n| !n.is_empty())
            });
        let cmd = self.place_command(&handle, &block, value(&at), called.as_deref(), person);
        let in_combat = self.game.with(|s| s.in_combat());
        let moved = match person {
            Some(person) if given_handle != person => format!(
                ". A person stands under their own id: the handle is {person}, not {given_handle}"
            ),
            _ => String::new(),
        };
        let ok = if in_combat {
            format!("{handle} is here and joins the fight; initiative rolled{moved}")
        } else {
            format!("{handle} is here{moved}")
        };
        let guard = name_guard(self.game.clone(), "place_creature", given);
        // Placing a person is how the DM learns the world remembers them dead: that answer is no slip.
        let asked = person.map(|_| "person_dead");
        let placed = send(&self.game, "dm", cmd, |_| ok, Some(guard), asked).await?;
        // The seat calls the creature by the DM's name, never by its handle.
        if placed.ok
            && let Some(given) = given
        {
            self.game.with(|s| s.names.learn(&handle, given));
        }
        let Some(person) = person else {
            return Ok(placed);
        };
        if placed.ok {
            if given.is_none()
                && let Some(called) = &called
            {
                self.game.with(|s| s.names.learn(&handle, called));
            }
            return Ok(placed);
        }
        Ok(self.dead_or_refused(person, placed))
    }

    /// The refusal of a person the scene's header does not list, or whom a creature here already
    /// came to be. One it lists under later may walk in as themselves (AGT-208).
    fn not_of_scene(&self, person: &str, text: Option<&TextSceneTerms>) -> Option<ToolOutcome> {
        if text.is_some_and(|t| t.here.iter().chain(&t.later).any(|p| p == person)) {
            return self.is_another(person, person);
        }
        self.game.with(|s| {
            s.retry(
                "dm",
                &format!("dm: place_creature person refused: {person}"),
            )
        });
        let listed: Vec<&str> = text
            .map(|t| t.here.iter().chain(&t.later).map(String::as_str).collect())
            .unwrap_or_default();
        let listed = if listed.is_empty() {
            "nobody".into()
        } else {
            format!("only {}", listed.join(", "))
        };
        Some(ToolOutcome::refused(
            true,
            &format!(
                "Not placed: {person} is not a person of this scene; its header lists {listed}. Place the creature without a person."
            ),
        ))
    }

    /// The refusal when the scene has this person already, as a creature other than `handle`.
    fn is_another(&self, person: &str, handle: &str) -> Option<ToolOutcome> {
        let taken = self.with(|d| {
            let mut of = d.person_of.iter();
            of.find(|(_, who)| who == person).map(|(h, _)| h.clone())
        });
        let taken = taken.filter(|t| t != handle)?;
        self.game
            .with(|s| s.retry("dm", &format!("dm: person refused: {person} is {taken}")));
        Some(ToolOutcome::refused(
            true,
            &format!("{person} is {taken} already: a person is one creature."),
        ))
    }

    /// Where a new creature stands: at a place, or beside a creature. `Err` is the refusal.
    async fn stands_at(
        &self,
        place: Option<&str>,
        near: Option<&str>,
    ) -> Result<Result<Value, ToolOutcome>, String> {
        if let Some(place) = place.filter(|p| !p.is_empty()) {
            return Ok(Ok(json!({"kind": "anchor", "anchor": place})));
        }
        let Some(near) = near.filter(|n| !n.is_empty()) else {
            let ask = "give a place or a creature to stand beside";
            return Ok(Err(plain_refusal(ask)));
        };
        let state = self.dm_state_value().await?;
        let beside = state
            .as_ref()
            .and_then(|s| creatures(s).find(|c| c["handle"] == near));
        Ok(match beside {
            Some(c) => Ok(json!({"kind": "point", "point": c["position_ft"]})),
            None => Err(plain_refusal(&format!("no creature {near} in this scene"))),
        })
    }

    /// The world may remember a refused person dead (API-65): the scene opens without them.
    fn dead_or_refused(&self, person: &str, placed: ToolOutcome) -> ToolOutcome {
        let dead = placed
            .data
            .as_ref()
            .is_some_and(|d| d["reason"] == "person_dead");
        if !dead {
            return placed;
        }
        self.with(|d| d.dead.insert(person.into()));
        self.game.with(|s| {
            let line = format!("{person} is dead in this world and is not placed");
            s.log(RecordKind::System, &line, "table", About::default());
        });
        ToolOutcome {
            text: format!(
                "{person} is dead in this world and is not placed: the scene opens without them. Tell it so."
            ),
            ..placed
        }
    }

    /// Out of combat in the living world: time passes where the party is (API-50).
    pub async fn pass_time(&self, span: &Value) -> Outcome {
        let cmd = json!({"cmd": "pass_time", "span": span});
        self.send(cmd, |r| {
            let res = result(r);
            let clock = &res["state"]["world"]["clock"];
            if res["cmd"] == "pass_time" && res["state"]["view"] == "dm" && clock.is_object() {
                format!(
                    "time passed; it is now day {}, {}",
                    number(&clock["day"]),
                    str_of(&clock["watch"]).replace('_', " ")
                )
            } else {
                "time passed".into()
            }
        })
        .await
    }

    /// Puts one of the offered road cards on the table (AGT-88, API-53), with one line of why.
    pub async fn pick_card(&self, card: &str, reason: &str) -> Outcome {
        if self.game.with(|s| s.exhausted("dm")) {
            return Ok(spent());
        }
        let world = self
            .dm_state_value()
            .await?
            .map(|s| s["world"].clone())
            .unwrap_or_default();
        let offered: Vec<String> = items(&world["offered"])
            .map(|c| str_of(&c["id"]).to_string())
            .collect();
        if offered.is_empty() {
            return Ok(not_now("no road cards wait for your pick"));
        }
        if !offered.iter().any(|c| c == card) {
            return Ok(not_now(&format!(
                "{card} is not one of the offered cards: {}",
                offered.join(", ")
            )));
        }
        let reason = str::trim(reason);
        if reason.is_empty() {
            return Ok(not_now("say why in one line"));
        }
        let cmd = json!({"cmd": "pick_card", "card": card, "reason": reason});
        let picked = self
            .send(cmd, |r| {
                let look = r
                    .events
                    .iter()
                    .map(value)
                    .find(|e| e["kind"] == "scout_looked");
                let scout = match look {
                    Some(l) if l["saw"] == true => {
                        format!(" {} scouted ahead and saw it first.", str_of(&l["actor"]))
                    }
                    Some(l) => format!(" {} scouted ahead and missed it.", str_of(&l["actor"])),
                    None => String::new(),
                };
                let res = result(r);
                let drawn = &res["state"]["world"]["card"];
                if res["cmd"] == "pick_card" && res["state"]["view"] == "dm" && drawn.is_object() {
                    format!(
                        "{card} is on the table. {}{scout} Now open it with narrate.",
                        card_drawn_line(drawn)
                    )
                } else {
                    format!("{card} is on the table")
                }
            })
            .await?;
        if picked.ok {
            self.with(|d| d.picked = true);
        }
        Ok(picked)
    }

    /// Out of combat: one creature hands another, within 5 feet, coin or one carried item (ITM-6).
    pub async fn give(&self, actor: &str, to: &str, what: &Value) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let cmd = json!({"cmd": "give", "actor": actor, "to": to, "what": what});
        self.send(cmd, |_| {
            "handed over; the ledger entry is in the events".into()
        })
        .await
    }

    /// Out of combat: the engine rolls the thief's Sleight of Hand against the target's passive
    /// Perception (ITM-6).
    pub async fn steal(&self, actor: &str, target: &str, what: &Value) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let cmd = json!({"cmd": "steal", "actor": actor, "target": target, "what": what});
        self.send(cmd, |r| {
            let res = result(r);
            if res["cmd"] != "steal" {
                return "rolled".into();
            }
            let id = str_of(&res["roll_id"]);
            if res["success"] == true {
                format!("[{id}] unseen: tell {actor} alone (narrate to {actor}); {target} and the others never hear of it")
            } else {
                format!("[{id}] noticed: {target} catches {actor} at it, and the whole table sees")
            }
        })
        .await
    }

    /// Puts one item a creature carries, wields or wears down at its feet (protocol §4.19), in a
    /// fight or out of one.
    pub async fn drop_item(&self, actor: &str, item: &str) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let cmd = json!({"cmd": "drop", "actor": actor, "item": item});
        self.send(cmd, |r| {
            let res = result(r);
            match res["handle"].as_str() {
                Some(handle) => format!("it lies on the ground as {handle}"),
                None => "dropped".into(),
            }
        })
        .await
    }

    /// Puts on a carried item or takes it in hand (protocol §4.20), in a fight on the creature's own
    /// turn. What it displaced is named, so the Narrator tells the whole change.
    pub async fn equip(&self, actor: &str, item: &str) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let cmd = json!({"cmd": "equip", "actor": actor, "item": item});
        self.send(cmd, |r| in_hand_text(&format!("{actor} has"), item, r))
            .await
    }

    /// Takes off or stows a worn or wielded item (protocol §4.20).
    pub async fn unequip(&self, actor: &str, item: &str) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let cmd = json!({"cmd": "unequip", "actor": actor, "item": item});
        self.send(cmd, |_| format!("{item} is in {actor}'s pack now"))
            .await
    }

    /// Records that a creature means to attune to an item, or to end its attunement, at the end of
    /// its next Short Rest (protocol §4.21).
    pub async fn attune(&self, actor: &str, item: &str, end: bool) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let cmd = json!({"cmd": "attune", "actor": actor, "item": item, "end": end});
        self.send(cmd, |_| {
            if end {
                format!("{actor} lets {item} go at the end of their next Short Rest; it stays with them until then and after")
            } else {
                format!("{item} will serve {actor} from the end of their next Short Rest")
            }
        })
        .await
    }

    /// Lays one item at one of the scene's anchors, as the scene has it there (protocol §4.19).
    pub async fn place_item(&self, item: &str, handle: &str, at: &str) -> Outcome {
        let cmd = json!({"cmd": "place_item", "item": item, "handle": handle, "at": at});
        self.send(cmd, |_| format!("{handle} lies at {at}")).await
    }

    /// Gives the illusion `by` holds up its place, at an anchor or a creature or some feet from it
    /// toward another (protocol §4.24).
    pub async fn lay_mark(&self, input: &Value) -> Outcome {
        let by = str_of(&input["by"]);
        if let Some(missing) = self.in_scene(by).await? {
            return Ok(missing);
        }
        let state = self.game.engine.request("dm", Command::GetState {}).await?;
        let unplaced = match &state.result {
            Some(CommandResult::GetState {
                state: State::Dm {
                    unplaced_illusions, ..
                },
            }) => unplaced_illusions.as_slice(),
            _ => &[],
        };
        let effect = match crate::marks::to_lay(unplaced, by, str_of(&input["spell"]).trim()) {
            Ok(illusion) => illusion.effect.clone(),
            Err(why) => return Ok(plain_refusal(&why)),
        };
        let mark = str_of(&input["mark"]);
        let name = str_of(&input["name"]).trim();
        let mut cmd = json!({
            "cmd": "lay_mark",
            "by": by,
            "effect": effect,
            "handle": mark,
            "name": name,
            "kind": input["kind"],
            "near": input["near"],
        });
        for key in ["toward", "ft"] {
            if !input[key].is_null() && input[key] != "" {
                cmd[key] = input[key].clone();
            }
        }
        let guard = name_guard(self.game.clone(), "lay_mark", Some(name));
        let ok = |r: &Response| {
            let beside = match &r.result {
                Some(CommandResult::LayMark { state }) => crate::marks::beside(state, mark),
                _ => String::new(),
            };
            format!("{mark} is there now{beside}; everyone reads it as: {name}")
        };
        send(&self.game, "dm", cmd, ok, Some(guard), None).await
    }

    /// Out of combat: who notices a mark now, the whole list each time, and who of them goes to it,
    /// in one call (protocol §4.24). It answers with each who could not go, and who stands by.
    pub async fn heed_mark(&self, mark: &str, noticed: &[String], go: &[String]) -> Outcome {
        let strangers: Vec<&str> = go
            .iter()
            .filter(|who| !noticed.contains(who))
            .map(String::as_str)
            .collect();
        if !strangers.is_empty() {
            return Ok(plain_refusal(&format!(
                "only who notices {mark} goes to it: put {} in noticed too",
                strangers.join(", ")
            )));
        }
        let mut told = self.notice_mark(mark, noticed).await?;
        if !told.ok || go.is_empty() {
            return Ok(told);
        }
        let mut walks = Vec::new();
        for who in go {
            let to = json!({"kind": "mark", "mark": mark});
            walks.push((who.as_str(), self.move_to(who, &to).await?));
        }
        told.text.push_str(&walks_told(&walks));
        let state = self.game.engine.request("dm", Command::GetState {}).await?;
        if let Some(CommandResult::GetState { state }) = &state.result {
            told.text.push_str(&crate::marks::beside(state, mark));
        }
        Ok(told)
    }

    /// Out of combat: who notices a mark now, the whole list each time (protocol §4.24).
    pub async fn notice_mark(&self, mark: &str, noticed: &[String]) -> Outcome {
        let cmd = json!({"cmd": "notice_mark", "mark": mark, "noticed": noticed});
        let ok = if noticed.is_empty() {
            format!("nobody notices {mark} now")
        } else {
            format!("noticing {mark} now: {}", noticed.join(", "))
        };
        self.send(cmd, |_| ok).await
    }

    /// Out of combat: a creature picks up an item lying within 5 feet (protocol §4.19).
    pub async fn pick_up(&self, actor: &str, item: &str) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let cmd = json!({"cmd": "pick_up", "actor": actor, "item": item});
        self.send(cmd, |_| {
            format!("{actor} holds it now; it is on their sheet")
        })
        .await
    }

    /// Out of combat: what a fallen or surrendered creature within 5 feet carries, named to the
    /// whole table (rule T2).
    pub async fn search(&self, actor: &str, from: &str) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let cmd = json!({"cmd": "search", "actor": actor, "from": from});
        self.send(cmd, |r| {
            let found: Vec<String> = r.events.iter().map(told_line).collect();
            format!(
                "{}. There is nothing else on them",
                found.join("\n").trim_end_matches('.')
            )
        })
        .await
    }

    /// Out of combat: takes what is named, or everything, from a fallen or surrendered creature
    /// within 5 feet.
    pub async fn loot(&self, actor: &str, from: &str, what: Option<&Value>) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let mut cmd = json!({"cmd": "loot", "actor": actor, "from": from});
        if let Some(what) = what {
            cmd["what"] = what.clone();
        }
        self.send(cmd, |_| "taken; what moved is in the events".into())
            .await
    }

    /// Out of combat: a captive tries to get out of what ties it, and the engine rolls (rule C3);
    /// or, `untied`, somebody who is not of the party's side sets them loose (`by`, API-126).
    pub async fn break_free(&self, actor: &str, how: &str, by: Option<&str>) -> Outcome {
        for handle in std::iter::once(actor).chain(by) {
            if let Some(missing) = self.in_scene(handle).await? {
                return Ok(missing);
            }
        }
        let state = self.dm_state_value().await?.unwrap_or_default();
        let with = creatures(&state)
            .filter(|c| c["handle"] == actor)
            .flat_map(|c| items(&c["in_plain_sight"]))
            .find(|s| s["kind"] == "bound")
            .map(|s| str_of(&s["with"]).to_string());
        let Some(with) = with else {
            return Ok(not_now(&format!("nothing ties {actor} up")));
        };
        let cmd = if how == "untied" {
            let Some(by) = by.filter(|by| *by != actor) else {
                return Ok(not_now("untied needs by: who sets them loose"));
            };
            if creatures(&state).any(|c| c["handle"] == by && c["side"] == "party") {
                return Ok(not_now(&format!("{by} unties them by their own option")));
            }
            json!({"cmd": "submit", "actor": by, "option_id": "untie", "targets": [actor]})
        } else {
            let option = format!("{}_{with}", if how == "burst" { "burst" } else { "slip" });
            json!({"cmd": "submit", "actor": actor, "option_id": option})
        };
        self.send(cmd, |r| {
            let told: Vec<String> = r.events.iter().map(told_line).collect();
            told.join("\n")
        })
        .await
    }

    /// The human means to leave `foe` alive, or no longer does (rule K4).
    pub async fn spare(&self, foe: &str, alive: bool) -> Outcome {
        let Some(human) = self.human() else {
            return Ok(no_human());
        };
        if let Some(missing) = self.in_scene(foe).await? {
            return Ok(missing);
        }
        self.game
            .with(|s| s.spares.wish(&Handle(foe.into()), alive));
        Ok(ToolOutcome::ok(&if alive {
            format!(
                "kept until the fight is over: a melee blow of {0}'s that would kill {foe} knocks it out instead",
                human.0
            )
        } else {
            format!("{} no longer holds back against {foe}", human.0)
        }))
    }

    /// A fight among creatures present that no scene encounter fits (API-34).
    pub async fn start_fight(&self, participants: &[String], terms: &FightTerms) -> Outcome {
        if self.stat_blocks().is_empty() {
            return Ok(not_now(
                "this adventure holds no fights beyond its scenes' encounters",
            ));
        }
        if let Some(refused) = self.fights_the_one_who_left(participants) {
            return Ok(refused);
        }
        let on_end = self.text_scene().map(|t| t.on_end).unwrap_or_default();
        let triggers = match fight_terms(participants, terms, !on_end.is_empty()) {
            Ok(triggers) => triggers,
            Err(why) => {
                self.game
                    .with(|s| s.retry("dm", &format!("dm: start_fight refused: {why}")));
                return Ok(ToolOutcome::refused(true, &format!("No fight: {why}.")));
            }
        };
        let mut cmd = json!({"cmd": "start_fight", "participants": participants});
        if let Some(surprised) = terms.surprised.as_deref().filter(|s| !s.is_empty()) {
            cmd["surprised"] = json!(if surprised == "party" {
                "party"
            } else {
                "hostile"
            });
        }
        if let Some(s) = &terms.surrender {
            cmd["surrender"] = json!({"creatures": s.creatures, "any_of": triggers});
        }
        if terms.flee {
            cmd["end_reasons"] = json!(["fled"]);
        }
        if !on_end.is_empty() {
            cmd["on_end"] = json!(on_end);
        }
        // A neutral named in the fight turns hostile (API-60). The engine's other refusals of a
        // fight's sides are answered here, as a retry, before the engine sees them.
        let start = reminders::Start::Fight(participants.to_vec(), terms.clone());
        self.starts(start, cmd, Some(participants)).await
    }

    /// The engine's `place_creature` for `block` under `handle`. The one who left the company
    /// stands only as neutral, whatever their entry says (rule O3).
    fn place_command(
        &self,
        handle: &str,
        block: &Value,
        at: Value,
        called: Option<&str>,
        person: Option<&str>,
    ) -> Value {
        let side = if self.the_one_who_left() == Some(handle) {
            json!("neutral")
        } else {
            block["side"].clone()
        };
        let mut cmd = json!({
            "cmd": "place_creature",
            "handle": handle,
            "monster": block["monster"],
            "side": side,
            "at": at,
        });
        if let Some(called) = called {
            cmd["name"] = json!(called);
        }
        if !block["carries"].is_null() {
            cmd["carries"] = block["carries"].clone();
        }
        if !block["hurt"].is_null() {
            cmd["hurt"] = block["hurt"].clone();
        }
        if let Some(person) = person {
            cmd["npc"] = json!(person);
        }
        cmd
    }

    /// The pack's person with `role: left`, in a pack seated by role.
    fn the_one_who_left(&self) -> Option<&str> {
        self.seating.as_ref()?.owner.as_deref()
    }

    /// The refusal of a fight that names the one who left the company (rule O3), counted as a
    /// retry: the engine would turn a neutral named in a fight hostile (API-60), which is right
    /// for everyone else, and only the table knows who this one is.
    fn fights_the_one_who_left(&self, participants: &[String]) -> Option<ToolOutcome> {
        let left = self.the_one_who_left()?;
        if !participants.iter().any(|p| p == left) {
            return None;
        }
        let why = format!("dm: start_fight refused: {left} is the one who left the company");
        self.game.with(|s| s.retry("dm", &why));
        Some(ToolOutcome::refused(
            true,
            &format!(
                "No fight: {left} left the company and is nobody's foe, so no fight names them. Name the others without {left}, or answer in the story without a fight, then narrate."
            ),
        ))
    }

    /// Why a `start_fight` among `participants` names no two sides, counted as a retry.
    async fn no_sides(&self, participants: &[String]) -> Result<Option<ToolOutcome>, String> {
        let Some(state) = self.dm_state_value().await? else {
            return Ok(None);
        };
        let Some(why) = sides_refused(&state, participants) else {
            return Ok(None);
        };
        self.game
            .with(|s| s.retry("dm", &format!("dm: start_fight refused: {why}")));
        Ok(Some(ToolOutcome::refused(
            true,
            &format!(
                "No fight: {why}. Name everyone in it again, or answer in the story without a fight, then narrate."
            ),
        )))
    }

    /// A creature comes to be one of the scene's `later` people (MAP-45): from then on the seat
    /// calls it by that person's name. The engine learns nothing.
    pub async fn becomes(&self, handle: &str, person: &str) -> Outcome {
        let text = self.text_scene();
        let Some(text) = text.filter(|t| t.later.iter().any(|l| l == person)) else {
            self.game
                .with(|s| s.retry("dm", &format!("dm: becomes refused: {person}")));
            let later = self
                .text_scene()
                .map(|t| t.later.join(", "))
                .unwrap_or_default();
            let listed = if later.is_empty() {
                "nobody under later".into()
            } else {
                format!("under later only {later}")
            };
            return Ok(ToolOutcome::refused(
                true,
                &format!("Nobody becomes {person} here: this scene's header lists {listed}."),
            ));
        };
        if let Some(taken) = self.is_another(person, handle) {
            return Ok(taken);
        }
        // One who was placed as themselves stands under their own id.
        if handle != person && self.scene_handles().await?.iter().any(|h| h == person) {
            return Ok(ToolOutcome::refused(
                true,
                &format!("{person} stands here already: a person is one creature."),
            ));
        }
        if let Some(missing) = self.in_scene(handle).await? {
            return Ok(missing);
        }
        self.with(
            |d| match d.person_of.iter_mut().find(|(h, _)| h == handle) {
                Some(entry) => entry.1 = person.into(),
                None => d.person_of.push((handle.into(), person.into())),
            },
        );
        let name = text.names.get(person).filter(|n| !n.is_empty()).cloned();
        self.game.with(|s| {
            if let Some(name) = &name {
                s.names.learn(handle, name);
            }
            let line = format!("{handle} is {person} from now on");
            s.log(RecordKind::System, &line, "table", About::default());
        });
        Ok(ToolOutcome::ok(&format!(
            "{handle} is {} from now on",
            name.as_deref().unwrap_or(person)
        )))
    }

    /// Brings in one of the scene's spawns.
    pub async fn spawn(&self, spawn_id: &str) -> Outcome {
        let cmd = json!({"cmd": "spawn", "spawn_id": spawn_id});
        self.send(cmd, |r| {
            let res = result(r);
            if res["cmd"] != "spawn" {
                return "placed".into();
            }
            format!("placed {}", strs(&res["handles"]).join(", "))
        })
        .await
    }

    /// A check from the scene or the SRD ladder; the engine rolls and decides (Rule 4).
    pub async fn request_check(&self, actor: &str, check: &Value) -> Outcome {
        let mut spec = if check["kind"] == "scenario" {
            json!({"kind": "scenario", "check_id": check["check_id"]})
        } else {
            let mut spec =
                json!({"kind": "ladder", "ability": check["ability"], "dc": check["dc"]});
            let skill = &check["skill"];
            if !(skill.is_null() || skill == "") {
                spec["skill"] = skill.clone();
            }
            spec
        };
        if let Some(tool) = check["tool"].as_str().filter(|t| !t.is_empty()) {
            spec["tool"] = json!(tool);
        }
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let cmd = json!({"cmd": "request_check", "actor": actor, "check": spec});
        self.send(cmd, |r| {
            let res = result(r);
            if res["cmd"] != "request_check" {
                return "rolled".into();
            }
            let how = if res["success"] == true {
                "success"
            } else {
                "failure"
            };
            format!(
                "[{}] {how} (total {})",
                str_of(&res["roll_id"]),
                number(&res["total"])
            )
        })
        .await
    }

    /// Help: one creature helps another's check or attack.
    pub async fn help(&self, actor: &str, help: &Value) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let cmd = json!({"cmd": "help", "actor": actor, "help": help});
        self.send(cmd, |_| "helped".into()).await
    }

    /// A Short Rest for those who take it.
    pub async fn short_rest(&self, participants: &[String], hit_dice: Option<&Value>) -> Outcome {
        let scene = self.current();
        let mut cmd = json!({"cmd": "short_rest", "participants": participants});
        if let Some(dice) = hit_dice.filter(|d| !d.is_null()) {
            cmd["hit_dice"] = dice.clone();
        }
        // The rest is written down inside the DM's turn (`ok_text` runs before the permit is given
        // back), so a load_scene queued behind it sees that the party rested.
        self.send(cmd, |r| {
            if let Some(scene) = scene {
                self.with(|d| d.rested_in.insert(scene));
            }
            let res = result(r);
            if res["cmd"] != "short_rest" {
                return "rested".into();
            }
            let mut told: Vec<String> = items(&res["healed"])
                .map(|h| format!("{} +{}", str_of(&h["handle"]), number(&h["amount"])))
                .collect();
            told.extend(r.events.iter().filter_map(|e| match &e.kind {
                EventKind::Attuned { actor, item } => {
                    Some(format!("{item} serves {} now", actor.0))
                }
                EventKind::AttunementEnded { actor, item, .. } => {
                    Some(format!("{item} no longer serves {}", actor.0))
                }
                EventKind::TimePassed { clock, .. } => {
                    let clock = value(clock);
                    Some(format!(
                        "an hour passed; it is now day {}, {}",
                        number(&clock["day"]),
                        str_of(&clock["watch"]).replace('_', " ")
                    ))
                }
                _ => None,
            }));
            told.join(", ")
        })
        .await
    }

    /// Out of combat: moves any creature in the scene. In a fight: the human's character only.
    pub async fn move_to(&self, actor: &str, to: &Value) -> Outcome {
        let (in_combat, human, awaiting) = self
            .game
            .with(|s| (s.in_combat(), s.human.clone(), s.awaiting.clone()));
        if in_combat {
            let Some(human) = human else {
                return Ok(not_now("in a fight each character moves on its own turn"));
            };
            let prompt = match &awaiting {
                Awaiting::Action {
                    prompt_id,
                    actor: a,
                } if *a == human => Some(value(prompt_id)),
                _ => None,
            };
            let Some(prompt) = prompt.filter(|_| actor == human.0) else {
                return Ok(not_now(&format!(
                    "in a fight you move only {0}, on {0}'s turn",
                    human.0
                )));
            };
            let cmd = json!({"cmd": "move", "actor": actor, "prompt_id": prompt, "to": move_target(to), "partial": true});
            return self.send(cmd, moved_text).await;
        }
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let cmd = json!({"cmd": "move", "actor": actor, "to": move_target(to)});
        let guard: SendGuard<'_> = Box::pin(self.one_quick_deed(actor, Some(to)));
        send(&self.game, "dm", cmd, |_| "moved".into(), Some(guard), None).await
    }

    /// The human's character's options (any time out of combat; on its turn in a fight).
    pub async fn legal_actions(&self, described: Option<&Mutex<HashSet<String>>>) -> Outcome {
        let Some(human) = self.human() else {
            return Ok(no_human());
        };
        if let Some(refused) = self.not_humans_turn(&human, true) {
            return Ok(refused);
        }
        let cmd = json!({"cmd": "legal_actions", "actor": human});
        self.send(cmd, |r| options_text(&human, r, described)).await
    }

    /// The prompt while the engine waits on the human's action.
    fn humans_prompt(&self, human: &Handle) -> Option<Value> {
        self.game.with(|s| match &s.awaiting {
            Awaiting::Action { prompt_id, actor } if actor == human => Some(value(prompt_id)),
            _ => None,
        })
    }

    fn not_humans_turn(&self, human: &Handle, in_combat_only: bool) -> Option<ToolOutcome> {
        let in_combat = self.game.with(|s| s.in_combat());
        let mine = self.humans_prompt(human).is_some();
        ((!in_combat_only || in_combat) && !mine)
            .then(|| not_now(&format!("it is not {}'s turn", human.0)))
    }

    /// A decision for the human's character, mapped from the human's words (D5).
    pub async fn submit(&self, input: &Value) -> Outcome {
        let Some(human) = self.human() else {
            return Ok(no_human());
        };
        if self.game.with(|s| s.in_combat()) {
            let Some(prompt) = self.humans_prompt(&human) else {
                return Ok(not_now(&format!("it is not {}'s turn", human.0)));
            };
            let cmd = with_decision(
                json!({"cmd": "submit", "actor": human, "prompt_id": prompt}),
                input,
            );
            let done = self.send(cmd, accepted).await?;
            let refused = (!done.ok).then(|| done.text.clone());
            self.with(|d| d.refused_deed = refused);
            return Ok(done);
        }
        let cmd = with_decision(json!({"cmd": "submit", "actor": human}), input);
        let guard: SendGuard<'_> = Box::pin(self.one_quick_deed(&human.0, None));
        let done = send(&self.game, "dm", cmd, accepted, Some(guard), None).await?;
        self.reminded_to_lay(&human, done).await
    }

    /// `done`, an option the DM took for `actor`, with the reminder to give an illusion it cast
    /// its place (AGT-209).
    async fn reminded_to_lay(&self, actor: &Handle, mut done: ToolOutcome) -> Outcome {
        if !done.ok {
            return Ok(done);
        }
        let state = self.game.engine.request("dm", Command::GetState {}).await?;
        let Some(CommandResult::GetState { state }) = &state.result else {
            return Ok(done);
        };
        let lines: Vec<BriefingLine> = crate::marks::unplaced(state)
            .iter()
            .filter(|u| u.by == *actor)
            .map(crate::marks::lay_line)
            .collect();
        if !lines.is_empty() {
            done.text.push('\n');
            done.text
                .push_str(&crate::briefing::templates().render(&lines)?);
        }
        Ok(done)
    }

    /// Ends the human's character's fight turn.
    pub async fn end_turn(&self) -> Outcome {
        let Some(human) = self.human() else {
            return Ok(no_human());
        };
        let Some(prompt) = self.humans_prompt(&human) else {
            return Ok(not_now(&format!("it is not {}'s turn", human.0)));
        };
        if let Some(held) = self.lost_deed(&prompt) {
            return Ok(held);
        }
        let cmd = json!({"cmd": "end_turn", "actor": human, "prompt_id": prompt});
        self.send(cmd, |_| "turn ended".into()).await
    }

    /// A `drive` wake begins for `actor`'s body, or the one running is over (none). What the
    /// wake that ends came to.
    pub fn set_driving(&self, actor: Option<&Handle>) -> Drove {
        self.with(|d| {
            let before = d.driving.take();
            d.driving = actor.map(|actor| Driving {
                actor: actor.clone(),
                refused: 0,
                drove: Drove::default(),
            });
            before.map(|d| d.drove).unwrap_or_default()
        })
    }

    /// Whether a `drive` wake is running: its turn is told once it is over.
    fn drives(&self) -> bool {
        self.with(|d| d.driving.is_some())
    }

    /// One step of the body the running `drive` wake plays, and whether the wake has nothing left
    /// to decide: the turn is over, the hold is, or somebody else's reaction comes first.
    pub async fn drive(&self, step: &DriveStep) -> Result<(ToolOutcome, bool), String> {
        let Some(actor) = self.with(|d| d.driving.as_ref().map(|d| d.actor.clone())) else {
            return Ok((not_now("every body on the field is its owner's"), false));
        };
        let Some(prompt) = self.humans_prompt(&actor) else {
            return Ok((ToolOutcome::ok("this turn is over"), true));
        };
        let given = [
            step.decision.is_some(),
            step.walk.is_some(),
            step.let_go.is_some(),
        ];
        if given.into_iter().filter(|given| *given).count() > 1 {
            let one = "one thing a call: an option, a walk, or let_go";
            return Ok((ToolOutcome::refused(true, one), false));
        }
        let taken = self.body_acts(&actor, &prompt, step).await?;
        if !taken.ok {
            let refused = self.with(|d| {
                d.driving.as_mut().map_or(0, |d| {
                    d.refused += 1;
                    d.refused
                })
            });
            if refused < DRIVE_REFUSALS {
                return Ok((taken, false));
            }
            // It asked twice for what the body can't do: the body stands still, the turn ends.
            self.game.with(|s| s.reset_retries("dm"));
            self.end_driven(&actor).await?;
            let still = "that can't be done either: the body stands still, and the turn is over";
            return Ok((ToolOutcome::ok(still), true));
        }
        if step.let_go.is_some() {
            return Ok((
                ToolOutcome::ok("the hold is over; the rest of the turn is theirs"),
                true,
            ));
        }
        if step.end_turn {
            self.with(|d| {
                if let Some(driving) = &mut d.driving {
                    driving.drove.ends = true;
                }
            });
        }
        // A blow the step provoked may have freed them: then the rest of the turn is theirs,
        // whatever the step says of its end (protocol §4.22).
        let (left, over) = self.after_drive(&actor, &taken.text).await?;
        if step.end_turn && !over {
            self.end_driven(&actor).await?;
            return Ok((ToolOutcome::ok(&taken.text), true));
        }
        Ok((left, over))
    }

    /// Sends the step's decision, if it holds one.
    async fn body_acts(&self, actor: &Handle, prompt: &Value, step: &DriveStep) -> Outcome {
        let sent = if let Some(decision) = &step.decision {
            let cmd = json!({"cmd": "submit", "actor": actor, "prompt_id": prompt});
            self.send(with_decision(cmd, decision), |_| "done".into())
                .await?
        } else if let Some(to) = &step.walk {
            let cmd = json!({"cmd": "move", "actor": actor, "prompt_id": prompt, "to": move_target(to), "partial": true});
            self.send(cmd, moved_text).await?
        } else if let Some(why) = &step.let_go {
            let cmd = json!({"cmd": "release", "actor": actor, "why": why});
            self.send(cmd, |_| "let go".into()).await?
        } else {
            return Ok(ToolOutcome::ok("the body stands still"));
        };
        if sent.ok {
            self.with(|d| {
                if let Some(driving) = &mut d.driving {
                    driving.drove.acted = true;
                }
            });
        }
        Ok(sent)
    }

    /// Ends the turn of the driven `actor`, while it still runs.
    async fn end_driven(&self, actor: &Handle) -> Result<(), String> {
        if let Some(prompt) = self.humans_prompt(actor) {
            let cmd = json!({"cmd": "end_turn", "actor": actor, "prompt_id": prompt});
            self.send(cmd, |_| "turn ended".into()).await?;
        }
        Ok(())
    }

    /// What a step did, and what the body has left; whether nothing is.
    async fn after_drive(&self, actor: &Handle, did: &str) -> Result<(ToolOutcome, bool), String> {
        if self.humans_prompt(actor).is_none() {
            return Ok((ToolOutcome::ok(did), true));
        }
        let cmd = json!({"cmd": "legal_actions", "actor": actor});
        let mut held = false;
        let left = self
            .send(cmd, |r| {
                held = matches!(
                    &r.result,
                    Some(CommandResult::LegalActions {
                        driven: Some(_),
                        ..
                    })
                );
                options_text(actor, r, None)
            })
            .await?;
        if !held {
            let theirs = format!("{did}; the hold is over, and the rest of the turn is theirs");
            return Ok((ToolOutcome::ok(&theirs), true));
        }
        let more = format!(
            "{did}. The body has left:\n{}\nGo on with drive, or end the turn with end_turn: true.",
            left.text
        );
        Ok((ToolOutcome::ok(&more), false))
    }

    /// The party said in the story that they move on, or settled down for the night (AGT-80):
    /// the table asks whoever drives the caravan once this wake is over.
    pub async fn propose_road(&self, step: RoadStep) -> Outcome {
        let checked = self.game.with(|s| {
            if s.exhausted("dm") {
                return Some(spent());
            }
            if s.in_combat() {
                return Some(not_now("the road waits until the fight is over"));
            }
            if s.road.is_some() {
                return Some(not_now(
                    "the table is already asking whoever drives the caravan",
                ));
            }
            if let Awaiting::LevelUp { actor, .. } = &s.awaiting {
                return Some(not_now(&format!(
                    "the road waits until {}'s level-up is done",
                    actor.0
                )));
            }
            None
        });
        if let Some(refused) = checked {
            return Ok(refused);
        }
        let world = self
            .dm_state_value()
            .await?
            .map(|s| s["world"].clone())
            .filter(|w| w.is_object());
        let Some(world) = world else {
            return Ok(not_now("there is no road in this adventure"));
        };
        if !world["card"].is_null() {
            return Ok(not_now("a road card waits for its word first"));
        }
        if step == RoadStep::MoveOn && world["today"]["normal"].as_f64() == Some(0.0) {
            return Ok(not_now(
                "the day's travel is spent: propose camp, and the caravan moves on in the morning",
            ));
        }
        if step == RoadStep::Inn {
            let here = (world["at"]["kind"] == "at")
                .then(|| items(&world["places"]).find(|p| p["id"] == world["at"]["place"]))
                .flatten();
            if !here.is_some_and(|p| p["inn_cp"].is_number()) {
                return Ok(not_now("there is no inn here: propose camp instead"));
            }
        }
        self.game.with(|s| s.road = Some(step));
        let what = if step == RoadStep::MoveOn {
            "move on"
        } else {
            "end the day"
        };
        Ok(ToolOutcome::ok(&format!(
            "the table asks whoever drives the caravan whether to {what}; narrate the party getting ready, never the journey or the night itself"
        )))
    }

    /// Lets an AI player take one of its own options out of combat (spec §3.3 step 4).
    pub async fn grant_action(&self, actor: &str) -> Outcome {
        if let Some(refused) = self.no_grant(actor) {
            return Ok(refused);
        }
        if let Some(late) = self.one_quick_deed(actor, None).await? {
            return Ok(late);
        }
        let others: Vec<String> = self
            .scene_handles()
            .await?
            .into_iter()
            .filter(|h| h != actor)
            .collect();
        self.game.with(|s| s.grants.insert(Handle(actor.into())));
        let place = if self.stat_blocks().is_empty() {
            String::new()
        } else {
            format!(
                " If {actor} means it for someone else the story has here, place them now with place_creature."
            )
        };
        Ok(ToolOutcome::ok(&format!(
            "{actor} may take one action once you are done. It reaches only who stands in the scene: {}.{place}",
            others.join(", ")
        )))
    }

    /// Why `actor` gets no action from the DM now, if they don't.
    fn no_grant(&self, actor: &str) -> Option<ToolOutcome> {
        self.game.with(|s| {
            if s.exhausted("dm") {
                return Some(spent());
            }
            if s.in_combat() {
                return Some(not_now("in a fight each player acts on its own turn"));
            }
            let handle = Handle(actor.into());
            if !s.players.contains(&handle) {
                s.retry(
                    "dm",
                    &format!("dm: grant refused: {actor} is not an AI player"),
                );
                let players: Vec<&str> = s.players.iter().map(|p| p.0.as_str()).collect();
                return Some(ToolOutcome::refused(
                    true,
                    &format!(
                        "{actor} is not an AI player; AI players: {}",
                        players.join(", ")
                    ),
                ));
            }
            s.is_away(&handle).then(|| {
                not_now(&format!(
                    "{actor} is away from the company; companion_returns brings them back"
                ))
            })
        })
    }

    // DEPRECATED(AGT-164): drop: own move on a card goes (Stas's card 2026-12-11 15:14Z; decision
    // 0124).
    /// The `card_words` wake's one answer (AGT-99, design §1.8): with `move`, the words of the
    /// seat that woke it become an own move on the card; without, only the narration.
    pub async fn own_move_or_answer(
        &self,
        narration: &str,
        mut spec: Option<OwnMoveSpec>,
    ) -> Outcome {
        let Some(words) = self.with(|d| d.card_words.clone()) else {
            return Ok(not_now(
                "no player's words on a road card wait for your answer",
            ));
        };
        let dropped = spec.is_some() && words.answer_only.is_some();
        if dropped {
            // Logged once per wake: a retry drops the same move again.
            let logged = self.with(|d| {
                let first = d.dropped_for.as_ref() != Some(&words);
                d.dropped_for = Some(words.clone());
                first
            });
            if logged {
                let line = format!(
                    "{}: {}'s words are only answered",
                    words.answer_only.as_deref().unwrap_or_default(),
                    words.actor.0
                );
                self.game
                    .with(|s| s.log(RecordKind::System, &line, "table", About::default()));
            }
            spec = None;
        }
        // One move per wake: once it is on the card, a retry only rewrites the narration.
        let made = self.with(|d| d.own_move_made);
        let already = spec.is_some() && made;
        if let Some(m) = spec.filter(|_| !made) {
            let mut cmd = json!({"cmd": "own_move", "actor": words.actor, "text": words.words, "ability": m.ability, "skill": m.skill, "dc": m.dc, "success": m.success});
            if let Some(failure) = m.failure.filter(|f| !f.is_empty()) {
                cmd["failure"] = json!(failure);
            }
            let said = format!("{}'s own move is on the card", words.actor.0);
            let out = send(&self.game, "dm", cmd, |_| said, None, None).await?;
            if !out.ok {
                return Ok(out);
            }
            self.with(|d| d.own_move_made = true);
        }
        let said = self.narrate(narration, None).await?;
        if !said.ok {
            return Ok(said);
        }
        self.with(|d| d.card_answer = Some(narration.into()));
        if dropped {
            let text = format!(
                "{}; {}, so this move is not sent: the words are only answered",
                said.text,
                words.answer_only.as_deref().unwrap_or_default()
            );
            return Ok(ToolOutcome { text, ..said });
        }
        if already {
            let text = format!(
                "{}; the own move you made first stays on the card, this move is not sent",
                said.text
            );
            return Ok(ToolOutcome { text, ..said });
        }
        Ok(said)
    }

    /// The DM's line to the table while it is being written (CON-125): what of it may be shown goes
    /// to the seat while `turn` runs, unless [`DmTools::narrate`] would refuse the line whatever it
    /// says.
    pub async fn writes(&self, text: &str, turn: &CancellationToken) -> Result<(), String> {
        // Asked at every word: the engine is asked only once a sentence is whole.
        if self.game.with(|s| s.new_sentences(text).is_none()) {
            return Ok(());
        }
        self.game
            .one_at_a_time("dm", || async move {
                let pick = self.game.with(|s| s.dm_wake == Some(DmWake::Pick));
                if self.drives() || self.with(|d| d.loaded_this_wake || (pick && !d.picked)) {
                    return Ok(());
                }
                if !self.unstood().await?.is_empty() {
                    return Ok(());
                }
                self.game.writes(text, turn).await
            })
            .await
    }

    /// DM text to the table or one seat, in the DM's turn after every change it started.
    pub async fn narrate(&self, text: &str, to: Option<&str>) -> Outcome {
        self.game
            .one_at_a_time("dm", || async move {
                if self.with(|d| d.loaded_this_wake) {
                    return Ok(not_now(
                        "the next scene is loaded; its opening comes with your next wake",
                    ));
                }
                // A driven turn is told whole, in the wake after it (AGT-199).
                if self.drives() {
                    return Ok(not_now(
                        "this wake only moves the body, with drive; you tell the turn once it is over",
                    ));
                }
                // A pick wake opens the card it picked (AGT-100).
                let pick = self.game.with(|s| s.dm_wake == Some(DmWake::Pick));
                if pick && !self.with(|d| d.picked) {
                    return Ok(not_now(
                        "pick the card first with pick_card, then narrate its opening",
                    ));
                }
                // A text scene opens only once the people its header says are here stand in it.
                let to = to.filter(|t| !t.is_empty());
                let unstood = if to.is_some() {
                    Vec::new()
                } else {
                    self.unstood().await?
                };
                if !unstood.is_empty() {
                    let list = unstood.join(", ");
                    self.game
                        .with(|s| s.retry("dm", &format!("dm: opening refused: {list} not placed")));
                    let (stands, is) = if unstood.len() == 1 {
                        ("stands", "is")
                    } else {
                        ("stand", "are")
                    };
                    return Ok(ToolOutcome::refused(true, &format!("Not told yet: this scene's header says {list} {stands} here, and {is} not placed. Place each with place_creature and its person, and everyone else the text says is here, then narrate the opening.")));
                }
                let said = self.game.narrate(text, to).await?;
                if said.ok && to.is_none() {
                    self.with(|d| {
                        d.last_line = Some(text.into());
                        d.opened = true;
                    });
                }
                Ok(said)
            })
            .await
    }

    /// A DM question to the human.
    pub async fn ask_human(&self, question: &str) -> Outcome {
        self.game.ask_human(question).await
    }

    /// A fact the DM established in fiction.
    pub fn remember(&self, fact: &str) -> ToolOutcome {
        self.game.with(|s| s.remember(fact))
    }

    /// An AI player's character goes its own way, by its player's own word (AGT-195): it hears
    /// nothing and has no floor until it is back.
    pub fn companion_leaves(&self, actor: &str, place: &str, doing: &str) -> ToolOutcome {
        self.game.with(|s| {
            if s.exhausted("dm") {
                return spent();
            }
            if s.in_combat() {
                return not_now("nobody goes their own way in a fight");
            }
            s.leave(actor, place, doing)
        })
    }

    /// A character that went its own way is with the company again (AGT-195), or one the table
    /// brought into the scene is introduced (rule S6).
    pub fn companion_returns(&self, actor: &str) -> ToolOutcome {
        let head = self.game.engine.log_head();
        let handle = Handle(actor.into());
        if self.game.bring_back(&handle, head) {
            ToolOutcome::ok(&format!("{actor} is with the company again"))
        } else if self.game.meet(&handle, head) {
            ToolOutcome::ok(&format!(
                "{actor} is met and with the company from here on: narrate the meeting"
            ))
        } else if self.game.with(|s| s.unmet.contains_key(&handle)) {
            not_now(&format!(
                "{actor} is not in this scene; the table brings them in at the scene that has them"
            ))
        } else {
            not_now(&format!("{actor} never left the company"))
        }
    }

    /// Whether every party member is at 0 Hit Points: the adventure may end early then.
    async fn party_down(&self) -> Result<bool, String> {
        let r = self.game.engine.request("dm", Command::GetState {}).await?;
        let state = match &r.result {
            Some(CommandResult::GetState { state }) => value(state),
            _ => return Ok(false),
        };
        if state["view"] != "dm" {
            return Ok(false);
        }
        let party = self.game.with(|s| s.party());
        let ours: Vec<&Value> = creatures(&state)
            .filter(|c| c["side"] == "party" && party.iter().any(|p| c["handle"] == p.0.as_str()))
            .collect();
        Ok(!ours.is_empty() && ours.iter().all(|c| c["hp"].as_f64() == Some(0.0)))
    }

    /// Whether the adventure ended as the one that follows it asks (rule H3 of
    /// `docs/design/prologue-party-and-handoff-design.md`): in play, by its last exit and not
    /// turned down, with the hero alive, after its last scene or with the whole party down
    /// after an ending its scene's header lists under `closes`. The hero is the human's
    /// character, or at a table nobody sits at the made hero an AI player plays (CON-92).
    pub(crate) async fn goes_on(&self) -> Result<bool, String> {
        let over = self
            .game
            .with(|s| s.stop.is_none() && s.ended.as_deref() == Some(OVER));
        let hero = self.human().or_else(|| self.hero_seat());
        let Some(human) = hero.filter(|_| over) else {
            return Ok(false);
        };
        let r = self.game.engine.request("dm", Command::GetState {}).await?;
        let Some(CommandResult::GetState { state }) = &r.result else {
            return Ok(false);
        };
        let state = value(state);
        let hero = creatures(&state).find(|c| c["handle"] == human.0.as_str());
        if hero.is_none_or(|c| c["life_state"] == "dead") {
            return Ok(false);
        }
        let finale = self.passes.as_ref().and_then(|p| p.finale.clone());
        if finale.is_some() && self.current() == finale {
            return Ok(true);
        }
        let closes = self.text_scene().map(|t| t.closes).unwrap_or_default();
        let closed = self.with(|d| d.ended_on.clone());
        let closed = closed.is_some_and(|ending| closes.contains(&ending));
        Ok(closed && self.party_down().await?)
    }

    /// The adventure's last exit has fired, or the human turned the adventure down for good
    /// (`refused`, AGT-195): the closing narration, then the run ends. A table with no human plays
    /// to the last scene.
    pub async fn end_adventure(&self, text: &str, refused: bool) -> Outcome {
        if self.game.with(|s| s.in_combat()) {
            return Ok(not_now("finish the fight first"));
        }
        let refused = refused && self.game.with(|s| s.human.is_some());
        let finale = self.passes.as_ref().and_then(|p| p.finale.clone());
        if let Some(finale) = finale
            && !refused
            && self.current().as_deref() != Some(finale.as_str())
            && !self.party_down().await?
        {
            return Ok(not_now(&format!(
                "the adventure ends only after its last scene, {finale}: follow the scene's exit with load_scene first, or say refused when the human has turned the adventure down for good"
            )));
        }
        let said = self.game.narrate(text, None).await?;
        if said.ok {
            let why = if refused {
                "the adventure is over: the company turned it down"
            } else {
                OVER
            };
            self.game.with(|s| s.end(why, None));
            return Ok(ToolOutcome::ok("the adventure is over"));
        }
        Ok(said)
    }
}

/// A load's `party` in a pack seated by role: the company in the engine, then whoever else the
/// Narrator carries (a captive). One of the company he lists and the engine does not have is
/// the table's to join, never his to carry.
fn carried(seating: &Seating, present: &[String], listed: &[String]) -> Vec<String> {
    let company = |h: &str| h == seating.route.left || seating.companions().contains(&h);
    let others = listed.iter().filter(|h| !company(h));
    present.iter().chain(others).cloned().collect()
}

/// A scene has just loaded: its opening is not told, nobody is anyone but those carried in, and a
/// fight held in the scene before it is not for this one.
fn scene_begins(d: &mut DmInner, carried: &[String]) {
    d.person_of.retain(|(h, _)| carried.contains(h));
    d.dead.clear();
    d.opened = false;
    d.before_fight = None;
    d.ended_on = None;
}

/// A refusal with no word on retrying, as TS writes `{ ok: false, text }`.
fn plain_refusal(text: &str) -> ToolOutcome {
    ToolOutcome {
        ok: false,
        retryable: None,
        text: text.into(),
        data: None,
    }
}

fn dm_state_text(r: &Response) -> String {
    match &r.result {
        Some(CommandResult::GetState { state }) => format_dm_state(state),
        _ => String::new(),
    }
}

/// Whether the human's character is at 0 Hit Points or dead: then the DM decides on a surrender.
fn human_down(state: &Value, human: &str) -> bool {
    let me = creatures(state).find(|c| c["handle"] == human);
    me.is_none_or(|c| c["life_state"] != "conscious")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use nat20_api_contract::Event;
    use tokio::sync::Notify;

    use super::*;

    #[test]
    fn a_walk_stopped_short_is_not_told_as_there() {
        let walked = |reached: bool| {
            let mut walk = ToolOutcome::ok("moved");
            walk.data = Some(json!({"cmd": "move", "reached": reached}));
            walk
        };
        let walks = [
            ("wolf_1", walked(true)),
            ("wolf_2", walked(false)),
            (
                "wolf_3",
                ToolOutcome::refused(false, "wolf_3 is down and cannot move."),
            ),
        ];
        assert_eq!(
            walks_told(&walks),
            "; at it now: wolf_1; wolf_2 went toward it and was stopped short; wolf_3 did not go: wolf_3 is down and cannot move."
        );
        assert_eq!(walks_told(&[]), "");
    }

    #[test]
    fn a_duration_rounds_its_whole_before_splitting_it() {
        assert_eq!(duration(119.6), "2 hours");
        assert_eq!(duration(61.2), "1 hour 1 minute");
        assert_eq!(duration(0.2), "0 minutes");
    }
    use nat20_seat_contract::Language;

    use crate::engine::GameEngine;
    use crate::seat_lines::PeopleBook;
    use crate::state::{EngineFuture, TableEngine, TableOptions};

    /// The real engine, with each `load_scene` held until the test lets it through.
    struct Gated {
        engine: GameEngine,
        arrived: Notify,
        open: Notify,
    }

    impl TableEngine for Gated {
        fn new_events<'a>(
            &'a self,
            viewer: &'a str,
            reader: &'a str,
        ) -> EngineFuture<'a, Result<Vec<Event>, String>> {
            self.engine.new_events(viewer, reader)
        }

        fn request<'a>(
            &'a self,
            viewer: &'a str,
            command: Command,
        ) -> EngineFuture<'a, Result<Response, String>> {
            Box::pin(async move {
                if matches!(command, Command::LoadScene { .. }) {
                    self.arrived.notify_one();
                    self.open.notified().await;
                }
                self.engine.request(viewer, command).await
            })
        }

        fn log_head(&self) -> u64 {
            self.engine.log_head()
        }

        fn pass_over(&self, reader: &str, seq: u64) {
            self.engine.pass_over(reader, seq);
        }
    }

    /// The Narrator closes a scene on its written ending once; one the scene doesn't list, or one
    /// already reached, comes back as a refusal it can read (API-79, MAP-71).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_dm_ends_a_scene_on_a_written_ending_once() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("endings", &data, Some(1))
            .await
            .expect("the engine");
        let (game, _emits) = GameState::new(TableOptions::new(Arc::new(engine), None, vec![]));
        let dm = DmTools::new(game, None);
        dm.start_wake();
        assert!(dm.load_scene("story_quay", None).await.expect("sent").ok);
        assert!(!dm.end_scene("nowhere").await.expect("sent").ok);
        assert!(dm.end_scene("off_the_island").await.expect("sent").ok);
        assert!(!dm.end_scene("off_the_island").await.expect("sent").ok);
    }

    /// A narrate queued behind a load in the same DM wake waits for the next wake: the load is
    /// written down before the DM's permit is given back, so no worker thread can narrate in
    /// between (Copilot on table #685). The test holds the load in the engine until the narrate
    /// is queued; it guards that answer, not the moment itself, which no test can force.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_narrate_queued_behind_a_load_sees_the_load() {
        let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("gated", &pack, Some(1))
            .await
            .expect("the engine");
        let gated = Arc::new(Gated {
            engine,
            arrived: Notify::new(),
            open: Notify::new(),
        });
        let options = TableOptions::new(gated.clone(), Some(Handle("bren".into())), Vec::new());
        let (game, _emits) = GameState::new(options);
        for _ in 0..5 {
            // A scene loads once a run (MAP-64): each round is a fresh DM on the same table.
            let dm = Arc::new(DmTools::new(game.clone(), None));
            dm.start_wake();
            let loading = tokio::spawn({
                let dm = dm.clone();
                async move { dm.load_scene("m3_s1_green", None).await }
            });
            gated.arrived.notified().await;
            let narrating = tokio::spawn({
                let dm = dm.clone();
                async move { dm.narrate("The green opens.", None).await }
            });
            tokio::task::yield_now().await;
            gated.open.notify_one();
            assert!(loading.await.expect("joined").expect("loaded").ok);
            let said = narrating.await.expect("joined").expect("answered");
            assert!(!said.ok, "narrated over a fresh load: {}", said.text);
            assert!(said.text.contains("next wake"), "{}", said.text);
        }
    }

    /// A scene loads once a run (MAP-64). On the Mill's back-door route (road, cellar, yard,
    /// storeroom) the storeroom's stair would load the cellar afresh, Gritch alive and Wenna tied
    /// again: the load is refused, costs a retry, and the way home still loads.
    #[tokio::test]
    async fn a_played_scene_never_loads_again() {
        let pack = crate::pack::studio().join("scenarios/the_silent_mill");
        let engine = GameEngine::start("back-door", &pack, Some(1))
            .await
            .expect("the engine");
        let options = TableOptions::new(Arc::new(engine), None, Vec::new());
        let (game, _emits) = GameState::new(options);
        let dm = DmTools::new(game.clone(), None);
        let party: Vec<String> = ["bren", "torva", "kit", "ilsa"].map(String::from).to_vec();
        assert!(
            dm.load_scene("s1_village_green", None)
                .await
                .expect("loaded")
                .ok
        );
        for scene in [
            "s2_mill_road",
            "s5_mill_cellar",
            "s3_mill_yard",
            "s4_captured_goblin",
        ] {
            dm.start_wake();
            let loaded = dm.load_scene(scene, Some(&party)).await.expect("answered");
            assert!(loaded.ok, "{scene}: {}", loaded.text);
        }
        dm.start_wake();
        let again = dm
            .load_scene("s5_mill_cellar", Some(&party))
            .await
            .expect("answered");
        assert!(!again.ok);
        assert_eq!(again.retryable, Some(true));
        assert!(
            again.text.starts_with("played_scene: s5_mill_cellar"),
            "{}",
            again.text
        );
        assert!(again.text.contains("s4_captured_goblin"), "{}", again.text);
        assert_eq!(game.with(|s| s.retries("dm")), 1);
        let home = dm
            .load_scene("s6_wrap_up", Some(&party))
            .await
            .expect("answered");
        assert!(home.ok, "{}", home.text);
    }

    /// The Mill's green, with Bren at the human's seat if `human`.
    async fn green(human: bool) -> (Arc<GameState>, DmTools) {
        let pack = crate::pack::studio().join("scenarios/the_silent_mill");
        let engine = GameEngine::start("refused", &pack, Some(1))
            .await
            .expect("the engine");
        let bren = Handle("bren".into());
        let mut players = ["torva", "kit", "ilsa"].map(|h| Handle(h.into())).to_vec();
        if !human {
            players.push(bren.clone());
        }
        let options = TableOptions::new(Arc::new(engine), human.then_some(bren), players);
        let (game, _emits) = GameState::new(options);
        let townsman = serde_json::from_value(json!({"id": "townsman", "monster": "commoner",
            "side": "neutral", "name": "Townsman", "hurt": {"hp": 2, "injury": "sick"}}))
        .expect("an entry");
        let passes = ScenePasses {
            finale: Some("s6_wrap_up".into()),
            stat_blocks: vec![townsman],
            ..Default::default()
        };
        let dm = DmTools::new(game.clone(), Some(passes));
        let loaded = dm.load_scene("s1_village_green", None).await;
        assert!(loaded.expect("answered").ok);
        dm.start_wake();
        (game, dm)
    }

    /// The human may turn the adventure down in its first scene; a table with no human plays to
    /// the last one (AGT-195).
    #[tokio::test]
    async fn a_refused_adventure_ends_only_for_a_human() {
        for human in [true, false] {
            let (game, dm) = green(human).await;
            let early = dm.end_adventure("The road goes on.", false).await;
            assert!(!early.expect("answered").ok);
            let refused = dm.end_adventure("The road goes on.", true).await;
            let refused = refused.expect("answered");
            assert_eq!(refused.ok, human, "{}", refused.text);
            assert_eq!(game.with(|s| s.ended.is_some()), human);
        }
    }

    /// A companion who went their own way takes no turn, and a next scene that leaves them out
    /// still holds them: the engine would drop them for good (AGT-195).
    #[tokio::test]
    async fn a_scene_never_loses_a_companion_who_went_their_own_way() {
        let (_game, dm) = green(true).await;
        assert!(
            dm.companion_leaves("kit", "the mill lane", "to find Wenna")
                .ok
        );
        let granted = dm.grant_action("kit").await.expect("answered");
        assert!(!granted.ok, "{}", granted.text);
        let left: Vec<String> = ["bren", "torva", "ilsa"].map(String::from).to_vec();
        let loaded = dm.load_scene("s2_mill_road", Some(&left)).await;
        assert!(loaded.expect("answered").ok);
        dm.start_wake();
        assert!(dm.companion_returns("kit").ok);
        assert!(!dm.companion_returns("kit").ok);
        let state = dm.get_state().await.expect("answered");
        assert!(state.text.contains("kit"), "{}", state.text);
    }

    /// In the Yellow Flag Kit laid hands on a sick man who was only in the scene's text: no option
    /// could reach him, and Kit passed (AGT-204). The grant now tells the DM who can be reached,
    /// and someone placed after it can be.
    #[tokio::test]
    async fn a_granted_power_reaches_someone_the_dm_places_from_the_story() {
        let (game, dm) = green(true).await;
        let granted = dm.grant_action("kit").await.expect("answered");
        assert!(granted.ok, "{}", granted.text);
        assert!(granted.text.contains("bren"), "{}", granted.text);
        assert!(granted.text.contains("place_creature"), "{}", granted.text);
        assert!(!granted.text.contains("sick_man"), "{}", granted.text);

        let kit = PlayerTools::new("kit", game.clone());
        let hands = |targets: Value| json!({"option_id": "paladin/lay_on_hands", "variant": "lay_on_hands/one", "targets": targets});
        let nobody = kit.submit_decision(&hands(json!([]))).await;
        let nobody = nobody.expect("answered");
        assert!(!nobody.ok);
        assert!(nobody.text.contains("in targets"), "{}", nobody.text);

        let placed = dm
            .place_creature(
                "townsman",
                "sick_man",
                None,
                Some("kit"),
                Some("Sick man"),
                None,
            )
            .await
            .expect("answered");
        assert!(placed.ok, "{}", placed.text);
        // He is as ill in the engine as in the text (API-125), and the cure is a cure.
        let sick = || async { dm.get_state().await.expect("answered").text };
        let before = sick().await;
        assert!(before.contains("poisoned"), "{before}");
        let cure = json!({"option_id": "paladin/lay_on_hands",
            "variant": "lay_on_hands/poisoned", "targets": ["sick_man"]});
        let cured = kit.submit_decision(&cure).await.expect("answered");
        assert!(cured.ok, "{}", cured.text);
        let after = sick().await;
        assert!(!after.contains("poisoned"), "{after}");
    }

    /// Two loads of one scene queued in the same wake: the second waits for the DM's permit and
    /// sees the first, so the scene loads once (Copilot on table #869).
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn two_queued_loads_of_one_scene_load_it_once() {
        let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("twice", &pack, Some(1))
            .await
            .expect("the engine");
        let options = TableOptions::new(Arc::new(engine), None, Vec::new());
        let (game, _emits) = GameState::new(options);
        let dm = Arc::new(DmTools::new(game, None));
        dm.start_wake();
        let load = |dm: Arc<DmTools>| async move { dm.load_scene("m3_s1_green", None).await };
        let (a, b) = tokio::join!(
            tokio::spawn(load(dm.clone())),
            tokio::spawn(load(dm.clone()))
        );
        let oks = [a, b]
            .into_iter()
            .map(|r| r.expect("joined").expect("answered"))
            .filter(|o| o.ok)
            .count();
        assert_eq!(oks, 1);
    }

    /// Rule T5 of the things design: whatever the seat's row says of the hero's thing, the
    /// Narrator's sheet of that hero says too.
    #[test]
    fn the_narrator_reads_the_line_the_seat_shows() {
        let sheet = include_str!("../../../contract/fixtures/pregens.jsonl")
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .find_map(|v| {
                serde_json::from_value::<Sheet>(v.pointer("/response/result/sheet")?.clone()).ok()
            })
            .expect("a sheet in pregens.jsonl");
        let taken = BTreeMap::from([(sheet.equipment[0].id.clone(), "goblin 2".to_owned())]);
        for language in [Language::Ru, Language::En] {
            let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
            let read: Value =
                serde_json::from_str(&dm_sheet_text(&sheet, &names, &taken)).expect("JSON");
            let shown = things_of(&sheet, &names, &taken);
            assert!(shown.iter().any(|t| t.line.is_some()));
            for (row, thing) in items(&read["equipment"]).zip(shown) {
                assert_eq!(row["line"].as_str(), thing.line.as_deref(), "{}", thing.id);
                let called = row["called"].as_str().or(row["name"].as_str());
                assert_eq!(called, Some(thing.name.as_str()));
            }
        }
    }

    /// The Narrator's ground tools: a goblin drops its scimitar, a Hired Blade picks it up, a
    /// torch is laid at the post; each answer names what the table needs next (API-81).
    #[tokio::test]
    async fn the_narrator_drops_places_and_picks_up_items() {
        let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("ground", &pack, Some(1))
            .await
            .expect("the engine");
        let options = TableOptions::new(Arc::new(engine), None, Vec::new());
        let (game, _emits) = GameState::new(options);
        let dm = DmTools::new(game, None);
        dm.start_wake();
        assert!(dm.load_scene("ground_yard", None).await.expect("loaded").ok);
        let dropped = dm.drop_item("goblin", "scimitar").await.expect("answered");
        assert!(dropped.ok, "{}", dropped.text);
        assert!(dropped.text.contains("scimitar_1"), "{}", dropped.text);
        // The Narrator finds it again in its state, by the handle pick_up takes (Copilot on
        // table #856).
        let state = dm.get_state().await.expect("answered");
        assert!(
            state
                .text
                .contains("On the ground: scimitar_1 (Scimitar) (10, 0)."),
            "{}",
            state.text
        );
        let taken = dm.pick_up("bren", "scimitar_1").await.expect("answered");
        assert!(taken.ok, "{}", taken.text);
        assert!(taken.text.contains("bren holds it now"), "{}", taken.text);
        let placed = dm
            .place_item("torch", "torch_1", "post")
            .await
            .expect("answered");
        assert!(placed.ok, "{}", placed.text);
        let far = dm.pick_up("maren", "torch_1").await.expect("answered");
        assert!(!far.ok, "{}", far.text);
        let nobody = dm.drop_item("rufus", "torch").await.expect("answered");
        assert!(!nobody.ok, "{}", nobody.text);
        // The found blade goes into a hand and back (API-90): Bren wields a Longsword and a Shield,
        // so it takes the Longsword's place, and the answer says so.
        let drawn = dm.equip("bren", "scimitar").await.expect("answered");
        assert!(drawn.ok, "{}", drawn.text);
        assert!(
            drawn.text.contains("longsword went to the pack"),
            "{}",
            drawn.text
        );
        let stowed = dm.unequip("bren", "scimitar").await.expect("answered");
        assert!(stowed.ok, "{}", stowed.text);
        let worn = dm.equip("bren", "torch").await.expect("answered");
        assert!(!worn.ok, "{}", worn.text);
    }

    /// Kit's javelins are in his pack, where no option shows them: his turn's list says so, and he
    /// draws one himself and is shown the throw (AGT-203).
    #[tokio::test]
    async fn a_player_draws_a_weapon_on_its_own_turn() {
        let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        // Seed 4: Kit is first in the initiative order (`weapon_in_hand.jsonl`).
        let engine = GameEngine::start("javelins", &pack, Some(4))
            .await
            .expect("the engine");
        let options = TableOptions::new(Arc::new(engine), None, Vec::new());
        let (game, _emits) = GameState::new(options);
        let dm = DmTools::new(game.clone(), None);
        dm.start_wake();
        assert!(
            dm.load_scene("paladin_camp", None)
                .await
                .expect("loaded")
                .ok
        );
        let kit = PlayerTools::new("kit", game);
        let early = kit.take_in_hand("javelin", None).await.expect("answered");
        assert!(!early.ok, "{}", early.text);
        let fight = dm.start_combat("camp_fight").await.expect("answered");
        assert!(fight.ok, "{}", fight.text);
        let listed = kit.legal_actions(None).await.expect("answered");
        assert!(
            listed
                .text
                .ends_with("- take_in_hand, from your pack: javelin (Javelin x6)"),
            "{}",
            listed.text
        );
        assert!(!listed.text.contains("thrown_attack"), "{}", listed.text);
        let drawn = kit.take_in_hand("javelin", None).await.expect("answered");
        assert!(drawn.ok, "{}", drawn.text);
        for words in ["longsword went to the pack", "- thrown_attack/javelin"] {
            assert!(drawn.text.contains(words), "{}", drawn.text);
        }
        let again = kit.take_in_hand("rope", None).await.expect("answered");
        assert!(!again.ok, "{}", again.text);
    }

    /// The Narrator promises a found cloak at the next Short Rest, and the rest's answer says it
    /// serves its owner now (API-94).
    #[tokio::test]
    async fn a_found_cloak_serves_after_a_rest() {
        let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("bonds", &pack, Some(1))
            .await
            .expect("the engine");
        let options = TableOptions::new(Arc::new(engine), None, Vec::new());
        let (game, _emits) = GameState::new(options);
        let dm = DmTools::new(game, None);
        dm.start_wake();
        assert!(dm.load_scene("tool_yard", None).await.expect("loaded").ok);
        let cloak = "cloak_of_protection";
        let laid = dm
            .place_item(cloak, "cloak", "chest")
            .await
            .expect("answered");
        assert!(laid.ok, "{}", laid.text);
        let taken = dm.pick_up("kit", "cloak").await.expect("answered");
        assert!(taken.ok, "{}", taken.text);
        let early = dm.attune("kit", cloak, true).await.expect("answered");
        assert!(!early.ok, "{}", early.text);
        let meant = dm.attune("kit", cloak, false).await.expect("answered");
        assert!(meant.ok, "{}", meant.text);
        let rested = dm
            .short_rest(&["kit".into()], None)
            .await
            .expect("answered");
        assert!(rested.ok, "{}", rested.text);
        assert!(
            rested.text.contains("cloak_of_protection serves kit now"),
            "{}",
            rested.text
        );
    }

    /// The Narrator's check with a tool: refused while nobody carries it, rolled once Kit picks it
    /// up, and without `tool` as before (API-93).
    #[tokio::test]
    async fn the_narrator_asks_for_a_check_with_a_tool() {
        let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("tools", &pack, Some(1))
            .await
            .expect("the engine");
        let options = TableOptions::new(Arc::new(engine), None, Vec::new());
        let (game, _emits) = GameState::new(options);
        let dm = DmTools::new(game, None);
        dm.start_wake();
        assert!(dm.load_scene("tool_yard", None).await.expect("loaded").ok);
        let lock = json!({"kind": "scenario", "check_id": "chest_lock", "tool": "thieves_tools"});
        let bare = dm.request_check("kit", &lock).await.expect("answered");
        assert!(!bare.ok, "{}", bare.text);
        assert!(bare.text.contains("does not carry"), "{}", bare.text);
        let laid = dm
            .place_item("thieves_tools", "tools", "chest")
            .await
            .expect("answered");
        assert!(laid.ok, "{}", laid.text);
        let taken = dm.pick_up("kit", "tools").await.expect("answered");
        assert!(taken.ok, "{}", taken.text);
        let picked = dm.request_check("kit", &lock).await.expect("answered");
        assert!(picked.ok, "{}", picked.text);
        let plain = json!({"kind": "ladder", "ability": "dexterity", "skill": "sleight_of_hand", "dc": 10, "tool": null});
        let by_hand = dm.request_check("kit", &plain).await.expect("answered");
        assert!(by_hand.ok, "{}", by_hand.text);
    }
}
