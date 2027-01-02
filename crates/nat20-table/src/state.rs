//! What the table knows between engine calls, and the only way text moves between seats (TS
//! `state.ts`; M6 spec §3.1, §3.5, §3.6). Agents never reach it directly: their bound tools call
//! it.
//!
//! The shape is design §7.4's (decision 0122): a game's state is one [`GameState`], shared by the
//! loop's tasks and its agents' tools through an `Arc`, its mutable part ([`TableState`]) behind a
//! `std` mutex. A lock is held only in synchronous code, never across an `await`, and none
//! nests: [`GameState::with`] runs a closure under it. What a change tells others (a transcript
//! line, an input record, a seat event) is pushed, never awaited, onto the game's one outbox
//! ([`Emit`]) in the same locked stretch, and one task writes the outbox out in that order
//! ([`write_out`]). The async methods ([`GameState::narrate`], [`GameState::speak`],
//! [`GameState::flush`], [`GameState::commit`], ...) lock, change, unlock and then await, as their
//! TS twins change the state between two `await`s.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use indexmap::IndexMap;
use nat20_api_contract::{
    Awaiting, Binding, Bond, Command, Event, EventKind, Handle, LedgerGoods, LedgerReason, LeftHow,
    Response,
};
use nat20_seat_contract::{Language, PlayerIntent, TableEvent};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::{mpsc, oneshot};
use tokio_util::sync::CancellationToken;

use crate::agents::Seat;
use crate::briefing::BriefingLine;
use crate::floor::Address;
use crate::hold_lines::{HoldSeat, HoldTold, Holds};
use crate::mentions::{RosterNames, named_in};
use crate::people::PeopleMet;
use crate::responses::whole_sentences;
use crate::save::{EngineMark, RECORD, Save, length};
use crate::seat_data::{event_names, text_only};
use crate::seat_lines::{
    CardOnSeat, PackPerson, SeatContext, SeatNames, SeatSite, event_line, narrated_words, roll_of,
    seat_line, your_line,
};
use crate::transcript::{DmWake, Entry, FallbackCause, RecordKind, Transcript, cited_rolls};
use crate::view::{Deaths, tellable};
use crate::words::Ui;

/// Kinds of private note an AI player keeps (spec §3.6, AGT-21).
pub const NOTE_KINDS: [&str; 5] = ["fact", "promise", "suspicion", "plan", "bond"];

/// How many engine lines `/log` shows.
const RECENT_LINES: usize = 20;
/// How many of the human's newest story lines the suggester reads (AGT-49).
const HEARD_LINES: usize = 16;

/// A check on text one seat writes for others (spec §3.5, AGT-20): why the text is refused, or
/// none to let it through.
pub type TextGuard = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// Picks the engine event a flush holds lines from.
pub type HoldFn = Arc<dyn Fn(&Event) -> bool + Send + Sync>;

/// A future the engine answers with.
pub type EngineFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The engine as the table reads it (TS `GameEngine`): each reader's new events, a request, and
/// the log's length after the last response.
pub trait TableEngine: Send + Sync {
    /// Events `viewer` may see that `reader` hasn't been given yet, projected for `viewer`.
    fn new_events<'a>(
        &'a self,
        viewer: &'a str,
        reader: &'a str,
    ) -> EngineFuture<'a, Result<Vec<Event>, String>>;
    /// One command, as `viewer`.
    fn request<'a>(
        &'a self,
        viewer: &'a str,
        command: Command,
    ) -> EngineFuture<'a, Result<Response, String>>;
    /// The session log's length after the last response.
    fn log_head(&self) -> u64;
    /// Never gives `reader` an event up to `seq`; one already past it stays where it is.
    fn pass_over(&self, reader: &str, seq: u64);
    /// Nobody reads what is logged so far.
    fn skip_all(&self) {}
    /// Waits for the request in hand and holds back the next until the guard goes, so a save sees
    /// the engine, its log and its readers at one moment; an engine of a test has nothing to hold.
    fn still(&self) -> EngineFuture<'_, Option<tokio::sync::MutexGuard<'_, ()>>> {
        Box::pin(async { None })
    }
    /// Where its readers stand, for a save; an engine of a test keeps none.
    fn mark(&self) -> EngineMark {
        EngineMark::default()
    }
}

/// What a tool call answers (TS `ToolOutcome`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolOutcome {
    /// Whether it was done.
    pub ok: bool,
    /// For a refusal: whether trying again (differently) can work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retryable: Option<bool>,
    /// What the agent reads.
    pub text: String,
    /// Data beside it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl ToolOutcome {
    /// Done.
    pub fn ok(text: &str) -> Self {
        ToolOutcome {
            ok: true,
            retryable: None,
            text: text.into(),
            data: None,
        }
    }

    /// Refused; `retryable` says whether trying again can work.
    pub fn refused(retryable: bool, text: &str) -> Self {
        ToolOutcome {
            ok: false,
            retryable: Some(retryable),
            text: text.into(),
            data: None,
        }
    }
}

/// Which stop ended a run early (M7 design §3.1; TS `StopKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopKind {
    /// The time limit.
    TimeLimit,
    /// A stall.
    Stalled,
    /// The plan's usage limit.
    UsageLimit,
    /// An expired login.
    Login,
    /// The network.
    Offline,
    /// The operator's Ctrl+C or `/quit`.
    Operator,
    /// A crash of the engine or the loop.
    Crash,
}

/// A road step the DM proposes (AGT-80; TS `RoadStep`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoadStep {
    /// Move on.
    MoveOn,
    /// Camp for the night.
    Camp,
    /// Stay at the inn.
    Inn,
}

/// A surrender the DM offered, or terms with the foes (AGT-222), that the human hasn't answered
/// (AGT-30).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Surrender {
    /// The creatures the DM named.
    pub handles: Vec<Handle>,
    /// Set while the DM maps the human's typed answer: only then may it accept in their name.
    pub words: bool,
    /// What was offered, and so what a yes does.
    #[serde(default)]
    pub terms: crate::tools::Terms,
    /// Whether others would fight on after a yes.
    #[serde(default)]
    pub rest: bool,
}

/// What the talk round so far holds (TS `talkSoFar`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TalkSoFar {
    /// The AI players who spoke, in seat order.
    pub spoke: Vec<Handle>,
    /// The AI players who declared, in seat order.
    pub declared: Vec<Handle>,
    /// How long the round's first AI line took to reach the human's screen.
    pub first_line_ms: Option<u64>,
}

/// A note's kind and words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    /// One of [`NOTE_KINDS`].
    pub kind: String,
    /// The note.
    pub text: String,
}

/// What a change tells others, in the order the changes took the lock.
#[derive(Debug, Clone, PartialEq)]
pub enum Emit {
    /// A transcript line, as JSON.
    Transcript(String),
    /// A model input a seat received, as JSON, for the leak scan.
    Input(String),
    /// Something the human's seat shows.
    Show(TableEvent),
    /// The DM's line as far as it is written; `None` when it came to nothing.
    Preview(Option<String>),
    /// The DM's narration of the lines the seat was shown failed: show them as they are.
    Unnarrated,
    /// The beat is over: the save the story opens from is written into this folder, once all sent
    /// before it is in the record.
    Save(PathBuf, Box<Save>),
    /// Everything sent before it was written out: the loop waits for it before it asks the seat,
    /// so the seat has seen what it is asked about.
    Barrier(Barrier),
}

/// The writer's word that it reached an [`Emit::Barrier`].
#[derive(Clone)]
pub struct Barrier(Arc<Mutex<Option<oneshot::Sender<()>>>>);

impl Barrier {
    fn new() -> (Barrier, oneshot::Receiver<()>) {
        let (sent, reached) = oneshot::channel();
        (Barrier(Arc::new(Mutex::new(Some(sent)))), reached)
    }

    /// Tells the waiting loop the writer got here.
    pub fn reached(&self) {
        let sent = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(sent) = sent {
            let _ = sent.send(());
        }
    }
}

impl std::fmt::Debug for Barrier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Barrier")
    }
}

impl PartialEq for Barrier {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// The game's outbox.
pub type Outbox = mpsc::UnboundedSender<Emit>;

/// Writes the outbox out in order: transcript lines and input records appended to their files, seat
/// events to the seat. Ends when every sender is gone, or at the first line it could not write:
/// that error is returned and nothing after it is taken, so whoever runs the game fails the run
/// rather than keep one whose audit trail has a hole.
pub async fn write_out(
    mut emits: mpsc::UnboundedReceiver<Emit>,
    transcript: Option<PathBuf>,
    inputs: Option<PathBuf>,
    seat: Option<Arc<dyn Seat>>,
) -> Result<(), String> {
    fn append(file: Option<&PathBuf>, line: &str) -> Result<(), String> {
        use std::io::Write;
        let Some(file) = file else { return Ok(()) };
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
            .and_then(|mut f| f.write_all(format!("{line}\n").as_bytes()))
            .map_err(|e| format!("could not write {}: {e}", file.display()))
    }
    while let Some(emit) = emits.recv().await {
        match emit {
            Emit::Transcript(line) => append(transcript.as_ref(), &line)?,
            Emit::Input(line) => append(inputs.as_ref(), &line)?,
            Emit::Show(event) => {
                if let Some(seat) = &seat {
                    seat.show(event).await;
                }
            }
            Emit::Preview(text) => {
                if let Some(seat) = &seat {
                    seat.preview(text).await;
                }
            }
            Emit::Unnarrated => {
                if let Some(seat) = &seat {
                    seat.unnarrated().await;
                }
            }
            Emit::Save(dir, mut save) => {
                if let Some(seat) = &seat {
                    save.unplayed = seat.settled().await;
                }
                for name in RECORD {
                    // The engine's log runs ahead of the writer, so the loop measured it.
                    let len = || length(&dir, name);
                    save.record.entry(name.into()).or_insert_with(len);
                }
                save.write(&dir)?;
            }
            Emit::Barrier(barrier) => barrier.reached(),
        }
    }
    Ok(())
}

/// Where an AI player's character went when it left the company, out of sight and hearing
/// (AGT-195). The engine keeps the creature where it last stood in the scene.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Away {
    /// Where it said it goes, in the DM's words.
    pub place: String,
    /// What it means to do there.
    pub doing: String,
}

/// What a table is made with (TS `TableOptions`).
pub struct TableOptions {
    /// The engine.
    pub engine: Arc<dyn TableEngine>,
    /// The human's character; none for a table with no human (M7 spec §4.2, AGT-40).
    pub human: Option<Handle>,
    /// The AI players' characters.
    pub players: Vec<Handle>,
    /// Whether the human's seat sits at the table.
    pub seated: bool,
    /// Whether every model input a player agent gets and everything the human seat gets is
    /// recorded (spec §3.5, AGT-19).
    pub record_inputs: bool,
    /// The check on the DM's text.
    pub narration_guard: Option<TextGuard>,
    /// The check on the AI players' text.
    pub speech_guard: Option<TextGuard>,
    /// Rejections a decision may take before the loop falls back (spec §6). Default 2.
    pub max_retries: Option<u32>,
    /// How the seat names things, in the run's language (AGT-98). Default English.
    pub names: Option<SeatNames>,
    /// The name of each seat whose character is not the handle's own: a made hero's, who sits in
    /// a companion's seat (AGT-227). The other players hear such a seat by this name.
    pub called: HashMap<Handle, String>,
    /// Stamps each transcript line; a fixture passes a fixed one.
    pub clock: Option<Box<dyn Fn() -> String + Send>>,
}

impl TableOptions {
    /// A table on `engine` with these characters, and nothing else set.
    pub fn new(engine: Arc<dyn TableEngine>, human: Option<Handle>, players: Vec<Handle>) -> Self {
        TableOptions {
            engine,
            human,
            players,
            seated: false,
            record_inputs: false,
            narration_guard: None,
            speech_guard: None,
            max_retries: None,
            names: None,
            called: HashMap::new(),
            clock: None,
        }
    }
}

/// What an AI player said while the table collects, delivered on `commit`.
enum Pending {
    Say(Say),
    Note(Entry),
}

/// One line said, to deliver.
struct Say {
    from: Handle,
    text: String,
    kind: SayKind,
    to: Option<Handle>,
    once: bool,
    addressee: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SayKind {
    Speech,
    Intent,
}

/// The table's mutable state (TS `TableState`'s fields), behind [`GameState`]'s lock. Its public
/// fields are the loop's to read and set inside [`GameState::with`].
pub struct TableState {
    /// The human's character.
    pub human: Option<Handle>,
    /// The AI players' characters.
    pub players: Vec<Handle>,
    seated: bool,
    /// The transcript.
    pub transcript: Transcript,
    /// How the seat names things, in the run's language (AGT-98).
    pub names: SeatNames,
    /// Each card the DM's view showed going on the table, by seq (design §4).
    cards_shown: Vec<(u64, String)>,
    /// The card the seat's latest `card_drawn` drew, as the seat reads it.
    seat_card: Option<CardOnSeat>,
    /// The engine's last `awaiting`.
    pub awaiting: Awaiting,
    /// The log head of the response `awaiting` came from: an answer the engine gave earlier,
    /// observed late, never moves it back.
    awaiting_head: u64,
    /// AI players the DM granted one explore action, not yet used (spec §3.3 step 4).
    pub grants: HashSet<Handle>,
    /// The AI players' characters away from the company, in the order they left (AGT-195).
    pub away: IndexMap<Handle, Away>,
    /// The companions the hero has not met, in a pack seated by role (rule S6 of
    /// `docs/design/prologue-party-and-handoff-design.md`), each with whether they stand in the
    /// scene yet. Until the Narrator introduces one, its player hears nothing and has no floor,
    /// as one who is away.
    pub unmet: IndexMap<Handle, bool>,
    inboxes: HashMap<Handle, Vec<String>>,
    dm_inbox: Vec<String>,
    /// What was said in this scene as each agent heard it, its own words among it; the Narrator's
    /// under `dm`. A session that opens in the middle of the scene is told it (CON-147).
    said_here: HashMap<String, Vec<String>>,
    human_lines: HashSet<String>,
    /// The name the other players hear for a seat whose character is not the handle's own
    /// (AGT-227): a made hero's, in the seat of the companion they stand in for.
    called: HashMap<Handle, String>,
    /// Each AI player's private notes, in order (spec §3.6).
    pub notes: HashMap<Handle, Vec<Note>>,
    /// What the DM established in fiction (spec §3.6).
    pub dm_memory: Vec<String>,
    /// The world's roster with every form of each name, once a campaign starts (API-58).
    pub roster: Vec<RosterNames>,
    /// Deaths and scene loads read so far.
    pub deaths: Deaths,
    retry_counts: HashMap<String, u32>,
    /// Rejections a decision may take before the loop falls back.
    pub max_retries: u32,
    /// Accepted state changes so far.
    pub acted: u64,
    /// A question the DM asked the human that the human hasn't answered yet.
    pub question: Option<String>,
    /// A surrender the DM offered that the human hasn't answered yet (AGT-30).
    pub surrender: Option<Surrender>,
    /// A road step the DM proposed that the driver hasn't answered yet (AGT-80).
    pub road: Option<RoadStep>,
    /// The human was offered *Walk ahead as the scout* (AGT-90).
    pub scout_offered: bool,
    /// DM narrations and questions the human was shown.
    pub dm_to_human: u64,
    /// Why the run ended, once it has.
    pub ended: Option<String>,
    /// When the run ended early, which stop ended it.
    pub stop: Option<StopKind>,
    /// The human's own rejected decisions (spec §6).
    pub human_rejections: u64,
    /// Fallbacks the loop took (spec §6).
    pub fallbacks: u64,
    /// While set, a flush shows only events up to this seq.
    pub flush_limit: Option<u64>,
    /// While set, a flush given no hold of its own holds lines from the first event this matches.
    pub hold: Option<HoldFn>,
    /// The seq of the last engine line the DM's narration came after.
    pub narrated_to: i64,
    /// The same, for the narrations that reached the human's seat only (MAP-40).
    pub narrated_to_human: i64,
    /// The DM wake running (AGT-100).
    pub dm_wake: Option<DmWake>,
    /// Whether the DM wake running has shown a narration yet (AGT-97).
    pub wake_narrated: bool,
    /// What the seat was shown of the line the DM is writing (CON-125).
    written: Option<String>,
    /// The last engine lines shown to the human, for `/log`.
    pub recent: Vec<String>,
    /// The newest lines of the story the human was shown (AGT-49).
    pub heard: Vec<String>,
    /// Rung when the DM's line has been shown to the human out of a fight: the suggester starts on
    /// the next question's rows (AGT-181).
    pub told: Arc<tokio::sync::Notify>,
    collecting: Option<HashMap<Handle, Vec<Pending>>>,
    narrations: Vec<String>,
    /// The Narrator's lines to the table in the fight now running (AGT-166).
    pub fight_narrations: Vec<String>,
    /// Whether a fight's narration is running (AGT-166).
    pub fight_open: bool,
    addresses: Vec<Address>,
    spoke_this_round: HashSet<Handle>,
    /// What each AI player declared this round, in its own words.
    declared_this_round: IndexMap<Handle, String>,
    /// What an AI player declared before a fight that nothing came of: put to it on its first
    /// turn (design `what-never-worked-design.md`, rule P3).
    undone: HashMap<Handle, String>,
    /// The AI player who called to a foe on the turn now running, and whom, until the Narrator is
    /// woken to answer (AGT-221).
    calling: Option<(Handle, String)>,
    /// Whether the creature whose turn it is has called to a foe: once a turn.
    called_to_a_foe: bool,
    /// Whom the human means to leave alive (rule K4).
    pub spares: crate::tools::Spares,
    talk_started: Instant,
    /// Whom the human took each thing from, by item id, as the seat names them (CON-58).
    pub taken: BTreeMap<String, String>,
    /// Whom the party left behind and how, scene by scene, from the engine's record (rule C6).
    pub left_behind: Vec<String>,
    /// Whom of the pack's people the human has met (AGT-217).
    pub met: PeopleMet,
    /// The scene being played, which those lines name.
    playing: Option<String>,
    /// The fallen the human has searched (CON-58): the search line goes once every fallen foe
    /// in the place is here.
    pub searched: HashSet<Handle>,
    /// The human tapped or typed the search line since the last fight began (CON-58).
    pub search_said: bool,
    first_shown: Option<Instant>,
    screen: Vec<Event>,
    dm_lines: Vec<Event>,
    dm_shown_to: i64,
    unnarrated: bool,
    /// The Narrator's wake ran out of time after it had told something.
    cut_short: bool,
    /// The words of what the engine did not resolve and no narration has told yet, for the seat
    /// when the Narrator fails to (CON-112).
    unspoken: Vec<(u64, String)>,
    /// Who walked to a mark of the scene, and from where (AGT-209).
    pub came: crate::marks::Came,
    screen_turn: Option<Handle>,
    /// The holds on the party, as the seat was told of them.
    holds: Holds,
    untold: Vec<String>,
    shown_rolls: HashSet<String>,
    last_list: Option<Vec<String>>,
    last_reaction: Option<Vec<String>>,
    record_inputs: bool,
    narration_guard: TextGuard,
    speech_guard: TextGuard,
    out: Outbox,
}

crate::save::keeps!(TableState {
    story: [
        // What the agents wrote down, and the run's counts.
        notes,
        dm_memory,
        dm_to_human,
        human_rejections,
        fallbacks,
        // Whom the party left behind, for the scenes after it.
        left_behind,
    ],
    // Whom of the pack's people the human met.
    story_since: [met],
    scene: [
        names,
        cards_shown,
        seat_card,
        awaiting,
        awaiting_head,
        grants,
        away,
        unmet,
        inboxes,
        dm_inbox,
        said_here,
        human_lines,
        roster,
        deaths,
        retry_counts,
        acted,
        question,
        surrender,
        road,
        scout_offered,
        ended,
        stop,
        narrated_to,
        narrated_to_human,
        recent,
        heard,
        narrations,
        fight_narrations,
        fight_open,
        addresses,
        spoke_this_round,
        declared_this_round,
        undone,
        calling,
        called_to_a_foe,
        spares,
        taken,
        playing,
        searched,
        search_said,
        screen,
        dm_lines,
        dm_shown_to,
        unnarrated,
        cut_short,
        unspoken,
        came,
        screen_turn,
        holds,
        untold,
        shown_rolls,
        last_list,
        last_reaction,
    ],
    not_saved: [
        // What the table is made with.
        human,
        players,
        called,
        seated,
        max_retries,
        record_inputs,
        narration_guard,
        speech_guard,
        out,
        // The record keeps it: `transcript.jsonl`.
        transcript,
        // Set and unset inside one beat.
        flush_limit,
        hold,
        dm_wake,
        wake_narrated,
        written,
        collecting,
        // Clocks and a bell of this process.
        told,
        talk_started,
        first_shown,
    ],
});

/// The transcript, each line sent to the writer as it is written.
fn transcript_to(
    out: &Outbox,
    engine: &Arc<dyn TableEngine>,
    clock: Option<Box<dyn Fn() -> String + Send>>,
) -> Transcript {
    let sink = out.clone();
    let head = engine.clone();
    Transcript::new(
        Some(Box::new(move |line: &str| {
            let _ = sink.send(Emit::Transcript(line.into()));
        })),
        move || head.log_head(),
        clock.unwrap_or_else(|| Box::new(nat20_runtime::now_iso)),
    )
}

/// One game's state, shared by its tasks (design §7.4).
pub struct GameState {
    /// The engine.
    pub engine: Arc<dyn TableEngine>,
    inner: Mutex<TableState>,
    /// One flush at a time: the next starts after the one running.
    flushing: tokio::sync::Mutex<()>,
    /// Each seat's state changes in flight, one after another.
    changing: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
}

impl TableState {
    /// Sends `save` to be written into `dir`, after all the table has told so far.
    pub(crate) fn keep(&self, dir: PathBuf, save: Save) {
        let _ = self.out.send(Emit::Save(dir, Box::new(save)));
    }
}

impl GameState {
    /// The state of a new table, and the outbox its changes go to.
    pub fn new(options: TableOptions) -> (Arc<GameState>, mpsc::UnboundedReceiver<Emit>) {
        let (out, emits) = mpsc::unbounded_channel();
        let engine = options.engine;
        let transcript = transcript_to(&out, &engine, options.clock);
        let players = options.players;
        let state = TableState {
            human: options.human,
            inboxes: players.iter().map(|p| (p.clone(), Vec::new())).collect(),
            notes: players.iter().map(|p| (p.clone(), Vec::new())).collect(),
            players,
            seated: options.seated,
            transcript,
            names: options
                .names
                .unwrap_or_else(|| SeatNames::new(Language::En, [], Default::default())),
            cards_shown: Vec::new(),
            seat_card: None,
            awaiting: Awaiting::Idle,
            awaiting_head: 0,
            grants: HashSet::new(),
            away: IndexMap::new(),
            unmet: IndexMap::new(),
            dm_inbox: Vec::new(),
            said_here: HashMap::new(),
            human_lines: HashSet::new(),
            called: options.called,
            dm_memory: Vec::new(),
            roster: Vec::new(),
            deaths: Deaths::default(),
            retry_counts: HashMap::new(),
            max_retries: options.max_retries.unwrap_or(2),
            acted: 0,
            question: None,
            surrender: None,
            road: None,
            scout_offered: false,
            dm_to_human: 0,
            ended: None,
            stop: None,
            human_rejections: 0,
            fallbacks: 0,
            flush_limit: None,
            hold: None,
            narrated_to: -1,
            narrated_to_human: -1,
            dm_wake: None,
            wake_narrated: false,
            written: None,
            recent: Vec::new(),
            heard: Vec::new(),
            told: Arc::default(),
            collecting: None,
            narrations: Vec::new(),
            fight_narrations: Vec::new(),
            fight_open: false,
            addresses: Vec::new(),
            spoke_this_round: HashSet::new(),
            declared_this_round: IndexMap::new(),
            undone: HashMap::new(),
            calling: None,
            called_to_a_foe: false,
            spares: Default::default(),
            talk_started: Instant::now(),
            taken: BTreeMap::new(),
            left_behind: Vec::new(),
            met: PeopleMet::default(),
            playing: None,
            searched: HashSet::new(),
            search_said: false,
            first_shown: None,
            screen: Vec::new(),
            dm_lines: Vec::new(),
            dm_shown_to: -1,
            unnarrated: false,
            cut_short: false,
            unspoken: Vec::new(),
            came: crate::marks::Came::default(),
            screen_turn: None,
            holds: Holds::default(),
            untold: Vec::new(),
            shown_rolls: HashSet::new(),
            last_list: None,
            last_reaction: None,
            record_inputs: options.record_inputs,
            narration_guard: options
                .narration_guard
                .unwrap_or_else(|| Box::new(|_| None)),
            speech_guard: options.speech_guard.unwrap_or_else(|| Box::new(|_| None)),
            out,
        };
        let game = GameState {
            engine,
            inner: Mutex::new(state),
            flushing: tokio::sync::Mutex::new(()),
            changing: Mutex::new(HashMap::new()),
        };
        (Arc::new(game), emits)
    }

    /// Waits until the writer has written out everything sent so far (seat events included).
    /// Fails when the writer has stopped, as [`write_out`] does at a line it cannot write: what
    /// was shown since then never reached the record or the seat. Whoever holds the outbox's
    /// receiver must run [`write_out`] on it: a receiver kept but never read makes this wait for
    /// good.
    pub async fn delivered(&self) -> Result<(), String> {
        let (barrier, reached) = Barrier::new();
        let sent = self.with(|s| s.out.send(Emit::Barrier(barrier)).is_ok());
        if sent && reached.await.is_ok() {
            Ok(())
        } else {
            Err("the table's writer has stopped: what it shows no longer reaches the record".into())
        }
    }

    /// Runs `f` on the state under the lock. `f` is synchronous: nothing can wait while it holds
    /// the lock.
    pub fn with<R>(&self, f: impl FnOnce(&mut TableState) -> R) -> R {
        let mut state = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        f(&mut state)
    }

    /// `handle` went their own way and is with the company again (AGT-195): their player hears so,
    /// and never reads what the engine logged up to `seq`. False for one who never left.
    pub fn bring_back(&self, handle: &Handle, seq: u64) -> bool {
        let back = self.with(|s| s.back(handle));
        if back {
            for reader in [handle.0.clone(), format!("bark:{}", handle.0)] {
                self.engine.pass_over(&reader, seq);
            }
        }
        back
    }

    /// The Narrator introduced `handle`, or the scene did without him (rule S6): they are with
    /// the company, their player hears so, and never reads what the engine logged up to `seq`.
    /// False for one who is met already or does not stand in the scene yet.
    pub fn meet(&self, handle: &Handle, seq: u64) -> bool {
        let met = self.with(|s| s.meet(handle));
        if met {
            for reader in [handle.0.clone(), format!("bark:{}", handle.0)] {
                self.engine.pass_over(&reader, seq);
            }
        }
        met
    }

    /// Everyone who stands in the scene and is not met comes in without the Narrator (rule S6:
    /// a fight, the scene's ending, the next load); who they were.
    pub fn meet_held(&self, seq: u64) -> Vec<Handle> {
        let held = self.with(|s| s.held());
        held.into_iter().filter(|h| self.meet(h, seq)).collect()
    }

    /// Runs `change` once every earlier change `seat` started has been answered, so each one sees
    /// the retries the ones before it spent: parallel tool calls can't slip past a spent decision.
    pub async fn one_at_a_time<T, F: Future<Output = T>>(
        &self,
        seat: &str,
        change: impl FnOnce() -> F,
    ) -> T {
        let turn = self
            .changing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(seat.into())
            .or_default()
            .clone();
        let _mine = turn.lock().await;
        change().await
    }

    /// Shows the human the engine lines they haven't seen, and writes them and the DM's view of
    /// the same stretch to the transcript. Lines from the first event the table's `hold` matches
    /// wait for a later flush. One flush runs at a time.
    pub async fn flush(&self) -> Result<(), String> {
        let hold = self.with(|s| s.hold.clone());
        self.flush_holding(hold).await
    }

    /// [`GameState::flush`], holding lines from the first event `hold_from` matches instead.
    pub async fn flush_holding(&self, hold_from: Option<HoldFn>) -> Result<(), String> {
        let _one = self.flushing.lock().await;
        if let Some(human) = self.with(|s| s.human.clone()) {
            let new = self.engine.new_events(&human.0, "screen").await?;
            self.with(|s| {
                s.screen
                    .extend(tellable(&new, &mut s.deaths).into_iter().cloned())
            });
        }
        let new = self.engine.new_events("dm", "transcript").await?;
        self.with(|s| s.flushed(&new, hold_from.as_ref()));
        Ok(())
    }

    /// DM text to the table, or to one seat (spec §3.5). The narration guard runs first; a refused
    /// line reaches nobody and the DM gets the reason.
    pub async fn narrate(&self, text: &str, to: Option<&str>) -> Result<ToolOutcome, String> {
        let to = to.filter(|t| !t.is_empty());
        if let Some(refused) = self.with(|s| s.narrate_check(text, to)) {
            return Ok(refused);
        }
        self.flush().await?;
        self.with(|s| s.narrated(text, to));
        self.mention(text).await?;
        Ok(ToolOutcome::ok("said"))
    }

    /// The DM's line to the table as far as it is written (CON-125): its whole sentences reach the
    /// seat once the narration guard passes them, after the engine lines they tell, as the line
    /// itself will. A sentence the guard refuses stops there, and nothing is logged or refused: the
    /// finished line is what [`GameState::narrate`] judges. A line whose `turn` was cancelled while
    /// the engine lines went out reaches nobody: another wake may be running by then.
    pub async fn writes(&self, text: &str, turn: &CancellationToken) -> Result<(), String> {
        let Some(whole) = self.with(|s| s.new_sentences(text)) else {
            return Ok(());
        };
        self.flush().await?;
        self.with(|s| {
            if s.dm_wake.is_some() && !turn.is_cancelled() {
                s.written = Some(whole.into());
                let _ = s.out.send(Emit::Preview(Some(whole.into())));
            }
        });
        Ok(())
    }

    /// Sends the roster people a said line names as a `mention` (rule N4); a refusal is logged
    /// and the line stands.
    async fn mention(&self, text: &str) -> Result<(), String> {
        let npcs = self.with(|s| named_in(text, &s.roster));
        if npcs.is_empty() {
            return Ok(());
        }
        let answer = self
            .engine
            .request("dm", Command::Mention { npcs: npcs.clone() })
            .await?;
        if !answer.ok {
            let why = answer.error.map_or_else(|| "?".into(), |e| e.message);
            self.with(|s| {
                s.log(
                    RecordKind::System,
                    &format!("mention of {} refused: {why}", npcs.join(", ")),
                    "table",
                    About::default(),
                );
            });
        }
        Ok(())
    }

    /// A DM question to the human, guarded like narration. The human's next input answers it.
    pub async fn ask_human(&self, text: &str) -> Result<ToolOutcome, String> {
        let checked = self.with(|s| {
            if s.human.is_none() {
                return Some(ToolOutcome::refused(
                    false,
                    "no human sits at this table; narrate instead",
                ));
            }
            if s.exhausted("dm") {
                return Some(spent());
            }
            let refused = (s.narration_guard)(text)?;
            Some(s.refuse("dm", "question", &refused, "Rewrite it."))
        });
        if let Some(refused) = checked {
            return Ok(refused);
        }
        self.flush().await?;
        self.with(|s| {
            let human = s.human.clone().unwrap_or_else(|| Handle(String::new()));
            s.transcript.add(Entry::new(
                "dm",
                &format!("to:{}", human.0),
                RecordKind::Question,
                text,
            ));
            s.keep_said("dm", format!("DM asks {}: {text}", human.0));
            s.question = Some(text.into());
            s.dm_to_human += 1;
            s.show(TableEvent::Question { text: text.into() }, false);
        });
        self.mention(text).await?;
        Ok(ToolOutcome::ok(
            "asked; the answer comes with the human's next action",
        ))
    }

    /// A character's spoken line, heard by every other seat. AI players' lines go through the
    /// speech guard (spec §3.5); the human's go as typed. `target` is the companion an AI player
    /// speaks to (party talk §4.4). A line said `once` (a reaction between turns, AGT-34) is
    /// dropped when it is refused, with no retry.
    pub async fn speak(
        &self,
        from: &str,
        text: &str,
        target: Option<&str>,
        once: bool,
    ) -> Result<ToolOutcome, String> {
        let to = target.map(str::trim).filter(|t| !t.is_empty());
        if to == Some(from) {
            return Ok(self.with(|s| {
                let why = "a character doesn't speak to itself";
                if once {
                    return s.dropped(from, why);
                }
                if s.exhausted(from) {
                    return spent();
                }
                let companions: Vec<String> = s
                    .party()
                    .into_iter()
                    .filter(|p| p.0 != from)
                    .map(|p| p.0)
                    .collect();
                let fix = format!(
                    "Give one of {} as to, or leave it out.",
                    companions.join(", ")
                );
                s.refuse(from, "speech", why, &fix)
            }));
        }
        let say = |to: Option<&str>, addressee: Option<&str>| Say {
            from: Handle(from.into()),
            text: text.into(),
            kind: SayKind::Speech,
            to: to.map(|t| Handle(t.into())),
            once,
            addressee: addressee.map(str::to_string),
        };
        // Anyone else present, an NPC or a foe (AGT-84): said aloud, nobody gets the floor.
        let in_party = to.is_some_and(|to| self.with(|s| s.party().iter().any(|p| p.0 == to)));
        match to {
            Some(to) if !in_party => self.say(say(None, Some(to))).await,
            to => self.say(say(to, None)).await,
        }
    }

    /// What a character sets out to do out of combat (spec §3.3 explore steps 2-3): heard like
    /// speech, so guarded like speech.
    pub async fn declare(&self, from: &str, text: &str) -> Result<ToolOutcome, String> {
        self.say(Say {
            from: Handle(from.into()),
            text: text.into(),
            kind: SayKind::Intent,
            to: None,
            once: false,
            addressee: None,
        })
        .await
    }

    async fn say(&self, say: Say) -> Result<ToolOutcome, String> {
        let checked = self.with(|s| {
            if s.human.as_ref() == Some(&say.from) {
                return None;
            }
            if !say.once && s.exhausted(&say.from.0) {
                return Some(spent());
            }
            // The guard passes a handle-shaped addressee unless only the DM knows it, and guards a
            // name in words like the line (review of table #289).
            let refused = (s.speech_guard)(&say.text)
                .or_else(|| say.addressee.as_deref().and_then(|a| (s.speech_guard)(a)))?;
            if say.once {
                return Some(s.dropped(&say.from.0, &refused));
            }
            let what = match say.kind {
                SayKind::Speech => "speech",
                SayKind::Intent => "declaration",
            };
            Some(s.refuse(&say.from.0, what, &refused, "Say it without that."))
        });
        if let Some(refused) = checked {
            return Ok(refused);
        }
        // A reaction shows the moment it is said (decision 0042), even while the table collects.
        let queued = self.with(|s| {
            let queue = if say.once {
                None
            } else {
                s.collecting.as_mut().and_then(|c| c.get_mut(&say.from))
            };
            match queue {
                Some(queue) => {
                    queue.push(Pending::Say(say));
                    None
                }
                None => Some(say),
            }
        });
        match queued {
            None => Ok(ToolOutcome::ok("said; the table hears it in turn")),
            Some(say) => {
                self.deliver(say).await?;
                Ok(ToolOutcome::ok("said"))
            }
        }
    }

    async fn deliver(&self, say: Say) -> Result<(), String> {
        self.flush().await?;
        self.with(|s| s.delivered(say));
        Ok(())
    }

    /// Delivers what the AI players said while collecting, player by player in seat order.
    pub async fn commit(&self) -> Result<(), String> {
        let (players, mut queued) =
            self.with(|s| (s.players.clone(), s.collecting.take().unwrap_or_default()));
        for player in players {
            for pending in queued.remove(&player).unwrap_or_default() {
                match pending {
                    Pending::Say(say) => self.deliver(say).await?,
                    Pending::Note(entry) => {
                        self.with(|s| s.transcript.add(entry));
                    }
                }
            }
        }
        Ok(())
    }
}

/// What a run-channel line carries beside its text (TS `log`'s `about`).
#[derive(Debug, Clone, Default)]
pub struct About {
    /// A fallback's cause.
    pub cause: Option<FallbackCause>,
    /// The decision a refusal belongs to.
    pub decision: Option<String>,
    /// The wake it came from.
    pub wake: Option<DmWake>,
    /// Whether a narration was shown in that wake.
    pub narrated: Option<bool>,
}

/// The answer once a decision's retries are spent (spec §6): nothing more is accepted.
pub fn spent() -> ToolOutcome {
    ToolOutcome::refused(
        false,
        "No retries left for this decision; the table moves on.",
    )
}

/// The record of one model input, its fields in TS's order.
#[derive(Serialize)]
struct InputLine<'a> {
    seat: &'a str,
    text: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    human: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ask: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    quoted: Option<Vec<&'a str>>,
}

impl TableState {
    /// Keeps whom the party left behind for the openings of later scenes: the engine logs them
    /// right before the next scene loads.
    fn note_left(&mut self, kind: &EventKind) {
        match kind {
            EventKind::SceneLoaded { scene_id, .. } => self.playing = Some(scene_id.clone()),
            EventKind::LeftBehind { handle, how, bound } => {
                let how = match (how, bound) {
                    (LeftHow::Released, _) => "let go".into(),
                    (_, None) => "not tied".into(),
                    (_, Some(Binding { by, with })) => {
                        let with = match with {
                            Bond::Rope => "with a rope",
                            Bond::Manacles => "in manacles",
                        };
                        let by = by.as_ref().map(|by| format!(" by {}", by.0));
                        format!("tied {with}{}", by.unwrap_or_default())
                    }
                };
                let scene = self.playing.as_deref().unwrap_or("the scene before");
                let line = format!("{} in {scene}, {how}", handle.0);
                self.left_behind.push(line);
            }
            _ => {}
        }
    }

    /// What the human's things went through (CON-58): a loot into their pack remembers whom each
    /// thing came from and counts that body as searched; a thing of that id that leaves them, is
    /// used, or comes to them any other way forgets it, so a mixed or new stack never claims a
    /// foe it did not come from. A new scene clears who was searched: handles are reused there.
    fn note_loot(&mut self, kind: &EventKind) {
        let Some(human) = self.human.as_ref().map(|h| h.0.clone()) else {
            return;
        };
        let bare = |item: &str| item.rsplit(['.', ':']).next().unwrap_or(item).to_owned();
        match kind {
            EventKind::SceneLoaded { .. } => {
                self.searched.clear();
                self.search_said = false;
            }
            // Whoever searched, the whole table heard what is there.
            EventKind::Searched { from, .. } => {
                self.searched.insert(from.clone());
            }
            EventKind::Ledger {
                from,
                to,
                what,
                reason,
                ..
            } => {
                if *to == human && *reason == LedgerReason::Loot {
                    self.searched.insert(Handle(from.clone()));
                }
                let LedgerGoods::Item { item, .. } = what else {
                    return;
                };
                if *to == human
                    && *reason == LedgerReason::Loot
                    && !self.taken.contains_key(&bare(item))
                {
                    let who = self.names.who(from);
                    self.taken.insert(bare(item), who);
                } else if *to == human || *from == human {
                    self.taken.remove(&bare(item));
                }
            }
            EventKind::ItemUsed { actor, item, .. } if actor.0 == human => {
                self.taken.remove(&bare(item));
            }
            _ => {}
        }
    }

    /// Every character at the table: the human's first, when there is one, then the AI players'.
    pub fn party(&self) -> Vec<Handle> {
        self.human.iter().chain(&self.players).cloned().collect()
    }

    /// Whether `handle` is out of sight and hearing: it went its own way (AGT-195), or the hero
    /// has not met it yet (rule S6).
    pub fn is_away(&self, handle: &Handle) -> bool {
        self.away.contains_key(handle) || self.unmet.contains_key(handle)
    }

    /// A scene of a pack seated by role has loaded (rule S6): `held` joined at this load and wait
    /// for the Narrator to introduce them, `ahead` have not come yet. Whoever was held before is
    /// met first ([`GameState::meet_held`]).
    pub fn seat_company(&mut self, held: &[Handle], ahead: &[Handle]) {
        let held = held.iter().map(|h| (h.clone(), true));
        let ahead = ahead.iter().map(|h| (h.clone(), false));
        self.unmet = held.chain(ahead).collect();
        for handle in self.unmet.keys() {
            self.grants.remove(handle);
        }
    }

    /// The companions who stand in the scene and are not met.
    pub fn held(&self) -> Vec<Handle> {
        let held = self.unmet.iter().filter(|(_, here)| **here);
        held.map(|(h, _)| h.clone()).collect()
    }

    /// A companion who stands in the scene and is not met is with the company from here on, and
    /// its player hears so; false for anyone else. [`GameState::meet`] is the way in: it passes
    /// over what the engine logged before they came.
    fn meet(&mut self, handle: &Handle) -> bool {
        if self.unmet.get(handle) != Some(&true) {
            return false;
        }
        self.unmet.shift_remove(handle);
        self.log(
            RecordKind::System,
            &format!("{} is met and with the company", handle.0),
            "table",
            About::default(),
        );
        let told = "You have just come into the story: the Narrator is bringing your character in now. You saw and heard nothing of it before this.";
        self.hears(&handle.0, told.into());
        true
    }

    /// Who is not met, for the DM's brief (rule S6); none when everybody is.
    pub fn unmet_line(&self) -> Option<String> {
        let names = |here: bool| -> Vec<&str> {
            let of = self.unmet.iter().filter(|(_, h)| **h == here);
            of.map(|(h, _)| h.0.as_str()).collect()
        };
        let (held, ahead) = (names(true), names(false));
        let mut line = Vec::new();
        if !held.is_empty() {
            line.push(format!(
                "In this scene and not met yet: {}. Nobody has seen or heard them, and their players do nothing. Call companion_returns for each one as the scene introduces them, before you narrate the meeting; a fight, the scene's ending or the next scene brings in whoever is left.",
                held.join(", ")
            ));
        }
        if !ahead.is_empty() {
            line.push(format!(
                "Not with the company yet: {}. The table brings each one in at the scene that has them; never place or play them yourself.",
                ahead.join(", ")
            ));
        }
        (!line.is_empty()).then(|| line.join(" "))
    }

    /// An AI player's character leaves the company: from here on its player hears nothing and
    /// has no floor until it is back. Said again of one already away, it corrects where it is.
    pub fn leave(&mut self, actor: &str, place: &str, doing: &str) -> ToolOutcome {
        let handle = Handle(actor.into());
        if !self.players.contains(&handle) {
            self.retry("dm", &format!("dm: {actor} can't leave, not an AI player"));
            let players: Vec<&str> = self.players.iter().map(|p| p.0.as_str()).collect();
            return ToolOutcome::refused(
                true,
                &format!(
                    "{actor} is not an AI player; AI players: {}",
                    players.join(", ")
                ),
            );
        }
        if self.unmet.contains_key(&handle) {
            return ToolOutcome::refused(
                false,
                &format!("not now: {actor} has not been met yet, so they can't leave the company"),
            );
        }
        if let Some(refused) = [place, doing]
            .iter()
            .find_map(|t| (self.narration_guard)(t))
        {
            return self.refuse("dm", "leaving", &refused, "Say it in the story's words.");
        }
        self.log(
            RecordKind::System,
            &format!("{actor} left the company: {place}; {doing}"),
            "table",
            About::default(),
        );
        self.grants.remove(&handle);
        let away = Away {
            place: place.into(),
            doing: doing.into(),
        };
        self.away.insert(handle, away);
        ToolOutcome::ok(&format!(
            "{actor} is away, out of sight and hearing, until companion_returns"
        ))
    }

    /// An away character is with the company again, and its player hears so; false for one who
    /// never left. [`GameState::bring_back`] is the way in: it passes over what they missed too.
    fn back(&mut self, handle: &Handle) -> bool {
        let Some(away) = self.away.shift_remove(handle) else {
            return false;
        };
        self.log(
            RecordKind::System,
            &format!("{} is back with the company", handle.0),
            "table",
            About::default(),
        );
        let told = format!(
            "You went your own way ({}; {}), and now you are back with the company. You heard nothing of what they said or did meanwhile.",
            away.place, away.doing
        );
        self.hears(&handle.0, told);
        true
    }

    /// Who is away and where, for the DM's brief; none when the company is whole.
    pub fn away_line(&self) -> Option<BriefingLine> {
        let who: Vec<String> = self
            .away
            .iter()
            .map(|(h, a)| format!("{} ({}; {})", h.0, a.place, a.doing))
            .collect();
        (!who.is_empty()).then_some(BriefingLine::Away { who })
    }

    /// Whether a fight is running: the engine waits on a combat decision.
    pub fn in_combat(&self) -> bool {
        matches!(
            self.awaiting,
            Awaiting::Action { .. } | Awaiting::Reaction { .. }
        )
    }

    /// The retries `seat` has used in its current decision.
    pub fn retries(&self, seat: &str) -> u32 {
        self.retry_counts.get(seat).copied().unwrap_or(0)
    }

    /// Counts one retry against `seat`'s current decision, and writes why to the run channel.
    pub fn retry(&mut self, seat: &str, why: &str) {
        let count = self.retries(seat) + 1;
        self.retry_counts.insert(seat.into(), count);
        self.log(RecordKind::Retry, why, seat, About::default());
    }

    /// Ends `seat`'s current decision at once: the loop falls back.
    pub fn spend(&mut self, seat: &str) {
        self.retry_counts.insert(seat.into(), self.max_retries + 1);
    }

    /// A new decision for `seat`: its retries start again.
    pub fn reset_retries(&mut self, seat: &str) {
        self.retry_counts.remove(seat);
    }

    /// Whether `seat`'s retries are spent.
    pub fn exhausted(&self, seat: &str) -> bool {
        self.retries(seat) > self.max_retries
    }

    /// Takes in a response: its `awaiting` is now the truth, unless a response from later in the
    /// engine's log was already taken in. A game's tasks call the engine side by side (a bark's
    /// read beside a player's `end_turn`), so the older answer can arrive last; its `awaiting`
    /// would bring back a turn that is over.
    pub fn observe(&mut self, response: &Response) {
        // The map is drawn from the engine's state at any moment, before a flush too, so who came
        // to a mark is taken in with the answer that moved them.
        for event in &response.events {
            self.came.note(&event.kind);
            // A wish to spare and a deed kept for a first turn are that fight's and that scene's.
            if matches!(
                event.kind,
                EventKind::CombatOver { .. } | EventKind::SceneLoaded { .. }
            ) {
                self.spares.clear();
                self.undone.clear();
            }
            if matches!(
                event.kind,
                EventKind::TurnEnd { .. }
                    | EventKind::CombatOver { .. }
                    | EventKind::SceneLoaded { .. }
            ) {
                self.calling = None;
                self.called_to_a_foe = false;
            }
        }
        if response.log_head < self.awaiting_head {
            return;
        }
        self.awaiting_head = response.log_head;
        self.awaiting = response.awaiting.clone();
    }

    /// Records a model input a seat received, for the leak scan (spec §3.5). The lines in it that
    /// carry the human's words go along as `quoted`.
    pub fn record_input(&mut self, seat: &str, text: &str, human: bool) {
        self.record_input_at(seat, text, human, None);
    }

    /// [`Self::record_input`] with the ask it was made for: the suggester's (AGT-181), so what
    /// it read can be found by the question, and asked again.
    pub fn record_input_at(&mut self, seat: &str, text: &str, human: bool, ask: Option<&str>) {
        if !self.record_inputs {
            return;
        }
        let mut quoted: Vec<&str> = Vec::new();
        if !human {
            for line in text.split('\n') {
                if self.human_lines.contains(line) && !quoted.contains(&line) {
                    quoted.push(line);
                }
            }
        }
        let line = InputLine {
            seat,
            text,
            human: human.then_some(true),
            ask,
            quoted: (!quoted.is_empty()).then_some(quoted),
        };
        let line = serde_json::to_string(&line).unwrap_or_default();
        let _ = self.out.send(Emit::Input(line));
    }

    /// The human's input as the seat echoed it: the list line a number names, the word for yes or
    /// no, else as typed.
    pub fn echo(&self, intent: &PlayerIntent, ui: Ui) -> String {
        match intent {
            PlayerIntent::Text { text, .. } => text.clone(),
            PlayerIntent::Reaction { take } => (if *take { ui.yes() } else { ui.no() }).into(),
            PlayerIntent::Command { name } => {
                let name = serde_json::to_value(name).unwrap_or_default();
                format!("/{}", name.as_str().unwrap_or_default())
            }
            PlayerIntent::Back {} => String::new(),
            PlayerIntent::Option { number } => {
                let prefix = format!("{number}. ");
                self.last_reaction
                    .as_ref()
                    .or(self.last_list.as_ref())
                    .and_then(|lines| lines.iter().find(|l| l.starts_with(&prefix)))
                    .cloned()
                    .unwrap_or_else(|| number.to_string())
            }
        }
    }

    /// Shows the human something, and records it as the human seat's input.
    pub fn show(&mut self, mut event: TableEvent, typed_by_human: bool) {
        // A table with no human has no screen (M7 spec §4.2): the transcript has the DM's view.
        let Some(human) = self.human.clone().filter(|_| self.seated) else {
            return;
        };
        if let TableEvent::Engine {
            roll: Some(roll),
            own,
            ..
        } = &event
        {
            self.shown_rolls.insert(roll.clone());
            if *own != Some(true) {
                self.untold.push(roll.clone());
            }
        }
        match &event {
            // The line the DM was writing stands whole now.
            TableEvent::Narration {
                speaker, to: None, ..
            } if speaker == "dm" => self.written = None,
            TableEvent::Narration { .. } | TableEvent::Question { .. } | TableEvent::End { .. } => {
                self.unwritten()
            }
            _ => {}
        }
        // These show the held lines as they are: no later narration tells them.
        if matches!(
            event,
            TableEvent::Options { .. }
                | TableEvent::Reaction { .. }
                | TableEvent::Question { .. }
                | TableEvent::End { .. }
                | TableEvent::Said { .. }
        ) {
            self.untold.clear();
        }
        match &mut event {
            TableEvent::Options { lines, .. } => {
                self.last_list = Some(lines.clone());
                self.last_reaction = None;
            }
            TableEvent::Reaction { options, .. } => {
                self.last_reaction = Some(
                    options
                        .iter()
                        .enumerate()
                        .map(|(i, o)| format!("{}. {o}", i + 1))
                        .collect(),
                );
            }
            TableEvent::Narration { text, rolls, .. } => {
                // The ids it cites count only for rolls the seat was shown.
                let mut told: Vec<String> = Vec::new();
                let cited = cited_rolls(text);
                let shown = cited.into_iter().filter(|id| self.shown_rolls.contains(id));
                for id in self.untold.drain(..).chain(shown) {
                    if !told.contains(&id) {
                        told.push(id);
                    }
                }
                if !told.is_empty() {
                    *rolls = Some(told);
                }
            }
            TableEvent::Said { text, .. } => {
                self.last_reaction = None;
                if crate::things::is_search(text) {
                    self.search_said = true;
                }
            }
            _ => {}
        }
        if !matches!(event, TableEvent::Said { .. }) {
            let text = serde_json::to_string(&text_only(&event)).unwrap_or_default();
            self.record_input(&human.0, &text, typed_by_human);
        }
        if let Some(line) = heard_line(&event, &human) {
            self.hear(line);
        }
        let _ = self.out.send(Emit::Show(event));
    }

    /// Keeps a story line for the suggester, the last [`HEARD_LINES`] of them.
    fn hear(&mut self, line: String) {
        self.heard.push(line);
        let over = self.heard.len().saturating_sub(HEARD_LINES);
        self.heard.drain(..over);
    }

    /// The new events of a flush taken in: the DM's view to the transcript, the human's screen to
    /// the transcript and the seat, up to the flush's limit.
    fn flushed(&mut self, dm_new: &[Event], hold_from: Option<&HoldFn>) {
        for e in tellable(dm_new, &mut self.deaths) {
            if let EventKind::CardShown { card, .. } = &e.kind {
                self.cards_shown.push((e.seq, card.clone()));
            }
            self.note_loot(&e.kind);
            self.note_left(&e.kind);
            self.met.happened(&self.names.people, &e.kind);
            self.dm_lines.push(e.clone());
        }
        let mut limit = self.flush_limit.map_or(i64::MAX, seq_of);
        if let Some(held) = hold_from.and_then(|h| self.dm_lines.iter().find(|e| h(e))) {
            limit = limit.min(seq_of(held.seq) - 1);
        }
        for event in take(&mut self.dm_lines, limit) {
            let line = Entry::new("engine", "dm", RecordKind::Engine, &event_line(&event));
            self.transcript.add(line);
            self.dm_shown_to = seq_of(event.seq);
        }
        let human = self.human.clone();
        let party = self.party();
        let channel = format!("to:{}", human.as_ref().map_or("", |h| h.0.as_str()));
        for event in take(&mut self.screen, limit) {
            let line = Entry::new("engine", &channel, RecordKind::Engine, &event_line(&event));
            self.transcript.add(line);
            self.read_card(&event);
            if let Some(words) = narrated_words(&event, &self.names) {
                self.unspoken.push((event.seq, words));
            }
            let (text, logged) = self.lines_of(&event, human.as_ref(), &party);
            let roll = roll_of(&event).map(str::to_string);
            if let Some(logged) = logged {
                let line = match &roll {
                    Some(roll) if self.names.language != Language::En => {
                        format!("[{roll}] {logged}")
                    }
                    _ => logged,
                };
                self.recent.push(line);
                if self.recent.len() > RECENT_LINES {
                    self.recent.remove(0);
                }
            }
            if let EventKind::TurnStart { actor } = &event.kind {
                self.screen_turn = Some(actor.clone());
            }
            let own = self.screen_turn == human;
            if matches!(
                event.kind,
                EventKind::TurnEnd { .. } | EventKind::CombatOver { .. }
            ) {
                self.screen_turn = None;
            }
            let Some(text) = text else { continue };
            let mine = human
                .as_ref()
                .is_some_and(|h| your_line(&event, &h.0, &self.names).is_some());
            let names = event_names(&event, &self.names);
            self.show(
                TableEvent::Engine {
                    text,
                    roll,
                    seq: event.seq,
                    own: (own || mine).then_some(true),
                    event: Some(Box::new(event)),
                    names: Some(names),
                },
                false,
            );
        }
        let unnarrated = std::mem::take(&mut self.unnarrated);
        if std::mem::take(&mut self.cut_short) || unnarrated {
            self.speak_unspoken();
        }
        if unnarrated {
            // The seat shows the held lines as they are: no later narration tells their rolls.
            self.untold.clear();
            if self.seated {
                let _ = self.out.send(Emit::Unnarrated);
            }
        }
    }

    /// Shows the seat the words of what nobody told (CON-112), once.
    fn speak_unspoken(&mut self) {
        for (seq, text) in std::mem::take(&mut self.unspoken) {
            self.show(
                TableEvent::Engine {
                    text,
                    seq,
                    roll: None,
                    own: None,
                    event: None,
                    names: None,
                },
                false,
            );
        }
    }

    /// The seat's line for `event` and the log's, in the run's language (AGT-98); the transcript
    /// keeps the engine's.
    fn lines_of(
        &mut self,
        event: &Event,
        human: Option<&Handle>,
        party: &[Handle],
    ) -> (Option<String>, Option<String>) {
        let told = self.holds.tell(
            event,
            &HoldSeat {
                names: &self.names,
                human,
                party,
                turn: self.screen_turn.as_ref(),
            },
        );
        let line = |site| {
            let ctx = SeatContext {
                names: &self.names,
                human: human.map(|h| h.0.as_str()),
                site,
                party: Some(party),
                card: self.seat_card.as_ref(),
            };
            seat_line(event, &ctx)
        };
        let text = match told {
            HoldTold::Line(line) => Some(line),
            HoldTold::Nothing => None,
            HoldTold::Other => line(SeatSite::Seat),
            HoldTold::Before(first) => Some(match line(SeatSite::Seat) {
                Some(after) => format!("{first} {after}"),
                None => first,
            }),
        };
        (text, line(SeatSite::Log))
    }

    // DEPRECATED(AGT-164): replace with `card_on_seat`: the decision on the seat, where the vote
    // stays (0062); the card format goes (F11; decision 0124).
    /// Keeps the card a screen event belongs to (design §4).
    fn read_card(&mut self, event: &Event) {
        match &event.kind {
            EventKind::CardDrawn {
                target,
                card_text,
                choices,
            } => {
                let id = self
                    .cards_shown
                    .iter()
                    .rfind(|(seq, _)| *seq <= event.seq)
                    .map(|(_, card)| card.clone());
                self.seat_card = Some(CardOnSeat {
                    id,
                    target: *target,
                    text: card_text.clone(),
                    choices: choices
                        .iter()
                        .map(|c| (c.id.clone(), c.text.clone()))
                        .collect(),
                    own_move: None,
                });
            }
            EventKind::CardOwnMove { words, .. } => {
                if let Some(card) = &mut self.seat_card {
                    card.own_move = Some(words.clone());
                }
            }
            _ => {}
        }
    }

    /// The card the seat read last, in the run's language (AGT-98).
    pub fn card_on_seat(&self) -> Option<&CardOnSeat> {
        self.seat_card.as_ref()
    }

    /// Takes the lines queued for an AI player's next wake.
    pub fn drain_inbox(&mut self, player: &str) -> Vec<String> {
        self.inboxes
            .get_mut(&Handle(player.into()))
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// Takes the lines queued for the DM's next wake.
    pub fn drain_dm_inbox(&mut self) -> Vec<String> {
        std::mem::take(&mut self.dm_inbox)
    }

    /// Queues a line for an AI player's next wake.
    fn hears(&mut self, player: &str, line: String) {
        if let Some(inbox) = self.inboxes.get_mut(&Handle(player.into())) {
            inbox.push(line.clone());
            self.keep_said(player, line);
        }
    }

    /// Keeps a line of this scene as `agent` heard or said it.
    fn keep_said(&mut self, agent: &str, line: String) {
        self.said_here.entry(agent.into()).or_default().push(line);
    }

    /// What `agent` heard and said in this scene, without what `briefing` tells it now and what
    /// its next one will.
    pub fn said_before(&self, agent: &str, briefing: &[BriefingLine]) -> Vec<String> {
        let mut said = self.said_here.get(agent).cloned().unwrap_or_default();
        let told = briefing.iter().filter_map(|line| match line {
            BriefingLine::Text { text } => Some(text),
            _ => None,
        });
        let queued = match agent {
            "dm" => Some(&self.dm_inbox),
            _ => self.inboxes.get(&Handle(agent.into())),
        };
        let told: Vec<&String> = told.chain(queued.into_iter().flatten()).collect();
        for line in told.into_iter().rev() {
            if let Some(at) = said.iter().rposition(|l| l == line) {
                said.remove(at);
            }
        }
        said
    }

    /// The scene is over and every agent has summed it up: what was said in it is theirs to keep.
    pub fn close_the_talk(&mut self) {
        self.said_here.clear();
    }

    /// Queues a line for the DM only.
    pub fn tell_dm(&mut self, line: &str) {
        self.dm_inbox.push(line.into());
    }

    /// A line said once that was refused: dropped with no retry, and logged (AGT-34).
    fn dropped(&mut self, from: &str, reason: &str) -> ToolOutcome {
        let line = format!("reaction dropped: {reason}");
        self.log(RecordKind::System, &line, from, About::default());
        ToolOutcome::refused(
            false,
            &format!("Refused, nobody heard it: {reason}. The moment has passed."),
        )
    }

    /// A refusal of free text: counts as a retry, or once retries are spent, drops the text.
    fn refuse(&mut self, speaker: &str, what: &str, reason: &str, fix: &str) -> ToolOutcome {
        self.retry(speaker, &format!("{what} refused: {reason}"));
        if self.exhausted(speaker) {
            return spent();
        }
        ToolOutcome::refused(true, &format!("Refused, nobody heard it: {reason}. {fix}"))
    }

    /// The whole sentences of `text`, the line the DM is writing in its wake, when the seat may see
    /// them: they say other than it was shown last, and nothing the guard refuses.
    pub fn new_sentences<'a>(&self, text: &'a str) -> Option<&'a str> {
        let whole = whole_sentences(text);
        let shows = self.human.is_some()
            && self.seated
            && self.dm_wake.is_some()
            && !whole.is_empty()
            && self.written.as_deref() != Some(whole)
            && !self.exhausted("dm")
            && (self.narration_guard)(whole).is_none();
        shows.then_some(whole)
    }

    /// The line the DM was writing came to nothing: the seat takes back what it was shown of it.
    /// What it was shown stays on record.
    pub fn unwritten(&mut self) {
        let Some(text) = self.written.take() else {
            return;
        };
        if let Some(human) = self.human.clone() {
            let shown = serde_json::json!({"kind": "preview", "text": text}).to_string();
            self.record_input(&human.0, &shown, false);
        }
        let _ = self.out.send(Emit::Preview(None));
    }

    fn narrate_check(&mut self, text: &str, to: Option<&str>) -> Option<ToolOutcome> {
        if self.exhausted("dm") {
            return Some(spent());
        }
        if let Some(refused) = (self.narration_guard)(text) {
            return Some(self.refuse("dm", "narration", &refused, "Rewrite it."));
        }
        let to = to?;
        let party = self.party();
        if party.iter().any(|p| p.0 == to) {
            return None;
        }
        self.retry("dm", &format!("narration refused: {to} is not a seat"));
        let seats: Vec<&str> = party.iter().map(|p| p.0.as_str()).collect();
        Some(ToolOutcome::refused(
            true,
            &format!(
                "{to} is not a seat at the table; address the table or one of {}.",
                seats.join(", ")
            ),
        ))
    }

    fn narrated(&mut self, text: &str, to: Option<&str>) {
        let channel = to.map_or_else(|| "table".into(), |to| format!("to:{to}"));
        let mut line = Entry::new("dm", &channel, RecordKind::Narration, text);
        line.wake = self.dm_wake;
        self.transcript.add(line);
        self.narrated_to = self.dm_shown_to;
        let to_human = to.is_none() || to == self.human.as_ref().map(|h| h.0.as_str());
        // A narration the human's seat shows counts for the wake's record (AGT-97).
        if to_human {
            self.wake_narrated = true;
            self.unspoken.clear();
            self.narrated_to_human = self.dm_shown_to;
            self.met.told(&self.names.people, text);
        }
        if self.in_combat() {
            self.narrations.clear();
        } else if to.is_none() {
            self.narrations.push(text.into());
        }
        // A fight's lines, from its first narrated turn to its end, the last blow included.
        if self.fight_open && to.is_none() {
            self.fight_narrations.push(text.into());
        }
        let heard = format!("DM{}: {text}", if to.is_some() { " (to you)" } else { "" });
        for player in self.players.clone() {
            if !self.is_away(&player) && (to.is_none() || to == Some(player.0.as_str())) {
                self.hears(&player.0, heard.clone());
            }
        }
        let told = to.map_or_else(String::new, |to| format!(" (to {to})"));
        self.keep_said("dm", format!("DM{told}: {text}"));
        if self.human.is_some() && to_human {
            self.dm_to_human += 1;
            let to = to.map(|t| Handle(t.into()));
            self.show(
                TableEvent::Narration {
                    speaker: "dm".into(),
                    text: text.into(),
                    to,
                    rolls: None,
                },
                false,
            );
            if !self.in_combat() {
                self.told.notify_one();
            }
        }
    }

    /// `who` as the other players hear them: a seat whose character is not the handle's own by
    /// the character's name, with the handle beside it for an answer's `to`; anyone else as given.
    fn called(&self, who: &str) -> String {
        match self.called.get(&Handle(who.into())) {
            Some(name) => format!("{name} ({who})"),
            None => who.into(),
        }
    }

    fn delivered(&mut self, say: Say) {
        let human = self.human.as_ref() == Some(&say.from);
        let from = say.from.0.as_str();
        let text = say.text.as_str();
        let to = say.to.as_ref().map(|t| t.0.as_str());
        let kind = match say.kind {
            SayKind::Speech => RecordKind::Speech,
            SayKind::Intent => RecordKind::Intent,
        };
        let written = match &say.addressee {
            Some(a) => format!("(to {a}) {text}"),
            None => text.into(),
        };
        let mut line = Entry::new(from, "table", kind, &written);
        line.human = human;
        line.to = to.map(str::to_string);
        self.transcript.add(line);
        let heard = to.or(say.addressee.as_deref());
        let line = said_line(say.kind, from, heard, text);
        // The other players hear a made hero by the hero's name (AGT-227).
        let speaker = self.called(from);
        let among_players = said_line(say.kind, &speaker, heard.map(|h| self.called(h)), text);
        let to_you = format!("{speaker} says to you: {text}");
        if human {
            let told = [&line, &among_players].into_iter();
            for part in told.chain(to.map(|_| &to_you)).flat_map(|l| l.split('\n')) {
                self.human_lines.insert(part.into());
            }
        }
        for player in self.players.clone() {
            if player.0 == from {
                self.keep_said(from, line.clone());
                continue;
            }
            if self.is_away(&player) {
                continue;
            }
            let said = if Some(player.0.as_str()) == to {
                to_you.clone()
            } else {
                among_players.clone()
            };
            self.hears(&player.0, said);
        }
        self.dm_inbox.push(line.clone());
        self.keep_said("dm", line.clone());
        if human {
            self.hear(line);
            return;
        }
        if say.kind == SayKind::Speech {
            self.spoke_this_round.insert(say.from.clone());
            // A reaction, even to a fight's end, never hands the floor on (party talk §4.4).
            if let Some(to) = &say.to
                && !self.in_combat()
                && !say.once
            {
                self.addresses.push(Address {
                    from: say.from.clone(),
                    to: to.clone(),
                });
            }
        } else {
            let words = self
                .declared_this_round
                .entry(say.from.clone())
                .or_default();
            if !words.is_empty() {
                words.push(' ');
            }
            words.push_str(&say.text);
            if self.spoke_this_round.contains(&say.from) {
                return;
            }
        }
        self.first_shown.get_or_insert_with(Instant::now);
        let event = match say.kind {
            SayKind::Speech => TableEvent::Speech {
                speaker: say.from,
                text: say.text,
                to: heard.map(|h| Handle(h.into())),
            },
            SayKind::Intent => TableEvent::Intent {
                speaker: say.from,
                text: say.text,
            },
        };
        self.show(event, false);
    }

    /// From now until `commit`, what the AI players say waits and is delivered in seat order.
    pub fn collect(&mut self) {
        self.collecting = Some(
            self.players
                .iter()
                .map(|p| (p.clone(), Vec::new()))
                .collect(),
        );
    }

    /// Takes the DM's narrations to the table since the last talk round, oldest first.
    pub fn take_narrations(&mut self) -> Vec<String> {
        std::mem::take(&mut self.narrations)
    }

    /// The DM's last narration to the table since the last talk round.
    pub fn last_narration(&mut self) -> Option<&mut String> {
        self.narrations.last_mut()
    }

    /// Takes the lines AI players spoke to a companion out of combat since the last take.
    pub fn take_addresses(&mut self) -> Vec<Address> {
        std::mem::take(&mut self.addresses)
    }

    /// A talk round out of combat begins (party talk §4.2).
    pub fn begin_talk(&mut self) {
        self.spoke_this_round.clear();
        self.declared_this_round.clear();
        self.talk_started = Instant::now();
        self.first_shown = None;
    }

    /// What each AI player declared this round.
    pub fn declared(&self) -> Vec<(Handle, String)> {
        let said = |(who, what): (&Handle, &String)| (who.clone(), what.clone());
        self.declared_this_round.iter().map(said).collect()
    }

    /// A fight begins: what the AI players declared `before` it was held and in this round waits
    /// for their first turns, the newest word of each, but for those in `done`, whose deed came
    /// of something. An action granted and not taken yet waits with it.
    pub fn keep_undone(&mut self, before: Vec<(Handle, String)>, done: &[Handle]) {
        self.grants.clear();
        self.undone = before
            .into_iter()
            .chain(std::mem::take(&mut self.declared_this_round))
            .filter(|(who, _)| !done.contains(who))
            .collect();
    }

    /// Takes what `who` declared before the fight and could not do, on its first turn in it.
    pub fn take_undone(&mut self, who: &Handle) -> Option<String> {
        self.undone.remove(who)
    }

    /// `who` calls to `foe` on its turn: kept for the Narrator.
    pub fn call_to(&mut self, who: &Handle, foe: &str) {
        self.called_to_a_foe = true;
        self.calling = Some((who.clone(), foe.to_owned()));
    }

    /// Whether the creature whose turn it is has called to a foe already.
    pub fn has_called(&self) -> bool {
        self.called_to_a_foe
    }

    /// Takes the call `who` made on its turn, once.
    pub fn take_call(&mut self, who: &Handle) -> Option<String> {
        self.calling
            .take_if(|(from, _)| from == who)
            .map(|(_, foe)| foe)
    }

    /// The talk round so far.
    pub fn talk_so_far(&self) -> TalkSoFar {
        let of = |in_it: &dyn Fn(&Handle) -> bool| {
            self.players.iter().filter(|p| in_it(p)).cloned().collect()
        };
        TalkSoFar {
            spoke: of(&|p| self.spoke_this_round.contains(p)),
            declared: of(&|p| self.declared_this_round.contains_key(p)),
            first_line_ms: self.first_shown.map(|f| {
                let ms = f.duration_since(self.talk_started).as_secs_f64() * 1000.0;
                f64::round(ms) as u64
            }),
        }
    }

    /// An AI player's private note (spec §3.6): its own channel, nobody else reads it.
    pub fn note(&mut self, player: &str, kind: &str, text: &str) -> ToolOutcome {
        if !NOTE_KINDS.contains(&kind) {
            return ToolOutcome::refused(
                true,
                &format!("kind must be one of {}", NOTE_KINDS.join(", ")),
            );
        }
        let handle = Handle(player.into());
        if let Some(notes) = self.notes.get_mut(&handle) {
            notes.push(Note {
                kind: kind.into(),
                text: text.into(),
            });
        }
        let line = Entry::new(
            player,
            &format!("notes:{player}"),
            RecordKind::Note,
            &format!("{kind}: {text}"),
        );
        match self.collecting.as_mut().and_then(|c| c.get_mut(&handle)) {
            Some(queue) => queue.push(Pending::Note(line)),
            None => {
                self.transcript.add(line);
            }
        }
        ToolOutcome::ok("noted")
    }

    /// A fact the DM established in fiction (spec §3.6). Fiction only: the narration guard runs.
    pub fn remember(&mut self, fact: &str) -> ToolOutcome {
        if let Some(refused) = (self.narration_guard)(fact) {
            self.retry("dm", &format!("memory refused: {refused}"));
            return ToolOutcome::refused(
                true,
                &format!("Not remembered: {refused}. Memory holds fiction only."),
            );
        }
        self.dm_memory.push(fact.into());
        let line = Entry::new("dm", "memory:dm", RecordKind::Memory, fact);
        self.transcript.add(line);
        ToolOutcome::ok("remembered")
    }

    /// Everybody the Narrator made up is among the pack's people the seat knows by name.
    pub fn know_made_up(&mut self) {
        for who in &self.met.made_up {
            if self.names.people.npcs.iter().any(|n| n.id == who.id) {
                continue;
            }
            if let Some(name) = who.names.first() {
                self.names.learn(&who.id, name);
            }
            self.names.people.npcs.push(PackPerson {
                id: who.id.clone(),
                names: who.names.clone(),
                look: who.look.clone(),
                stands: Vec::new(),
                made_up: true,
            });
        }
    }

    /// Why the speech guard refuses `text`, or none.
    pub fn guarded(&self, text: &str) -> Option<String> {
        (self.speech_guard)(text)
    }

    /// Why the narration guard refuses DM text that reaches the views, or none.
    pub fn narration_refused(&self, text: &str) -> Option<String> {
        (self.narration_guard)(text)
    }

    /// Ends the run: the adventure's last exit, a stop, or the human's `/quit`. The first reason
    /// stands.
    pub fn end(&mut self, reason: &str, stop: Option<StopKind>) {
        if self.ended.is_some() {
            return;
        }
        self.ended = Some(reason.into());
        self.stop = stop;
    }

    /// A raised hand on the run channel (party talk §4.3): its word, then what the player wrote
    /// after it, through the speech guard first.
    pub fn log_hand(&mut self, handle: &str, word: &str, said: &str) {
        let refused = if said.is_empty() {
            None
        } else {
            (self.speech_guard)(said)
        };
        let line = match refused {
            Some(refused) => format!("{word} (left out: {refused})"),
            None if !said.is_empty() => format!("{word}: {said}"),
            None => word.into(),
        };
        self.log(RecordKind::Hand, &line, handle, About::default());
    }

    /// The orchestrator's own bookkeeping line: a retry, a fallback, an error, a raised hand.
    pub fn log(&mut self, kind: RecordKind, text: &str, speaker: &str, about: About) {
        let cut = about.cause == Some(FallbackCause::CutAfterNarration);
        let mut line = Entry::new(speaker, "run", kind, text);
        line.cause = about.cause;
        line.decision = about.decision;
        line.wake = about.wake;
        line.narrated = about.narrated;
        self.transcript.add(line);
        // A wake cut after its narration was shown is not one the table told nothing for. What it
        // did after that narration is still untold (CON-112).
        if kind == RecordKind::Fallback && speaker == "dm" {
            if cut {
                self.cut_short = true;
            } else {
                self.unnarrated = true;
            }
        }
    }
}

/// A seq as a signed number, so "before the first" is -1.
fn seq_of(seq: u64) -> i64 {
    i64::try_from(seq).unwrap_or(i64::MAX)
}

/// Removes and returns the events up to `limit`, keeping the rest in order.
fn take(events: &mut Vec<Event>, limit: i64) -> Vec<Event> {
    let cut = events
        .iter()
        .position(|e| seq_of(e.seq) > limit)
        .unwrap_or(events.len());
    events.drain(..cut).collect()
}

/// A spoken line or a declared deed as the table hears it: who, to whom, the words.
fn said_line(kind: SayKind, from: &str, to: Option<impl std::fmt::Display>, text: &str) -> String {
    match kind {
        SayKind::Speech => {
            let to = to.map_or_else(String::new, |to| format!(" to {to}"));
            format!("{from} says{to}: {text}")
        }
        SayKind::Intent => format!("{from}: {text}"),
    }
}

/// A story line the human was shown, as one line of text; none for anything else.
fn heard_line(event: &TableEvent, human: &Handle) -> Option<String> {
    let to = |who: &Option<Handle>| match who {
        None => String::new(),
        Some(w) if w == human => " (to you)".into(),
        Some(w) => format!(" (to {})", w.0),
    };
    match event {
        TableEvent::Narration {
            speaker,
            text,
            to: who,
            ..
        } => Some(format!("{speaker}{}: {text}", to(who))),
        TableEvent::Speech {
            speaker,
            text,
            to: who,
        } => Some(format!("{}{}: {text}", speaker.0, to(who))),
        TableEvent::Intent { speaker, text } => Some(format!("{} sets out to: {text}", speaker.0)),
        TableEvent::Question { text } => Some(format!("The DM asks you: {text}")),
        TableEvent::Engine { text, .. } => Some(text.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An engine with an empty log that answers every request.
    struct Quiet;

    impl TableEngine for Quiet {
        fn new_events<'a>(
            &'a self,
            _viewer: &'a str,
            _reader: &'a str,
        ) -> EngineFuture<'a, Result<Vec<Event>, String>> {
            Box::pin(async { Ok(Vec::new()) })
        }

        fn request<'a>(
            &'a self,
            _viewer: &'a str,
            _command: Command,
        ) -> EngineFuture<'a, Result<Response, String>> {
            Box::pin(async { Err("no requests here".into()) })
        }

        fn log_head(&self) -> u64 {
            0
        }

        fn pass_over(&self, _reader: &str, _seq: u64) {}
    }

    #[test]
    fn an_older_answer_observed_late_does_not_bring_back_its_turn() {
        let (game, _emits) = table();
        let answer = |head: u64, actor: &str| -> Response {
            serde_json::from_value(serde_json::json!({
                "v": 1, "id": null, "ok": true, "events": [], "log_head": head,
                "awaiting": {"kind": "action", "prompt_id": "p1", "actor": actor},
            }))
            .expect("a response")
        };
        // A bark's read answered at head 4, then a player's end_turn at head 9; the read's
        // continuation runs last.
        game.with(|s| s.observe(&answer(9, "goblin")));
        game.with(|s| s.observe(&answer(4, "torva")));
        assert_eq!(
            game.with(|s| s.awaiting.clone()),
            answer(9, "goblin").awaiting
        );
        // A read at the same head as the change it follows is current.
        game.with(|s| s.observe(&answer(9, "ilsa")));
        assert_eq!(
            game.with(|s| s.awaiting.clone()),
            answer(9, "ilsa").awaiting
        );
    }

    #[tokio::test]
    async fn a_line_it_cannot_write_stops_the_writer_with_the_error() {
        let (out, emits) = mpsc::unbounded_channel();
        let nowhere = std::env::temp_dir()
            .join("nat20-no-such-folder")
            .join("transcript.jsonl");
        out.send(Emit::Transcript("one".into())).expect("open");
        let written = write_out(emits, Some(nowhere), None, None).await;
        assert!(written.is_err_and(|e| e.starts_with("could not write")));
        // The writer took nothing after the line it could not write: the outbox is closed.
        assert!(out.send(Emit::Transcript("two".into())).is_err());
    }

    /// Copilot on table #686: a table whose writer stopped must not wait on the seat as if
    /// everything was out; `delivered` says the writer is gone.
    #[tokio::test]
    async fn delivered_fails_once_the_writer_has_stopped() {
        let (game, emits) = table();
        let nowhere = std::env::temp_dir()
            .join("nat20-no-such-folder")
            .join("transcript.jsonl");
        game.narrate("one", None).await.expect("narrated");
        let writer = tokio::spawn(write_out(emits, Some(nowhere), None, None));
        assert!(game.delivered().await.is_err());
        assert!(writer.await.expect("the writer").is_err());
    }

    /// An engine event of `kind`, as JSON writes it.
    fn kind(v: serde_json::Value) -> EventKind {
        serde_json::from_value(v).expect("an event kind")
    }

    fn loot(item: &str, from: &str) -> EventKind {
        kind(
            serde_json::json!({"kind": "ledger", "from": from, "to": "bren",
            "what": {"kind": "item", "item": item, "quantity": 1}, "reason": "loot"}),
        )
    }

    #[test]
    fn a_new_scene_forgets_who_was_searched_since_handles_come_back() {
        let (game, _emits) = table();
        game.with(|s| s.note_loot(&loot("bowler_hat", "goblin_1")));
        assert!(game.with(|s| s.searched.contains(&Handle("goblin_1".into()))));
        game.with(|s| {
            s.note_loot(&kind(
                serde_json::json!({"kind": "scene_loaded", "scene_id": "s2", "mode": "explore"}),
            ))
        });
        assert!(game.with(|s| s.searched.is_empty()));
    }

    #[test]
    fn a_looted_thing_used_and_got_again_no_longer_names_the_foe() {
        let (game, _emits) = table();
        game.with(|s| s.note_loot(&loot("potion_of_healing", "goblin_1")));
        assert!(game.with(|s| s.taken.contains_key("potion_of_healing")));
        game.with(|s| {
            s.note_loot(&kind(
                serde_json::json!({"kind": "item_used", "actor": "bren",
                "item": "potion_of_healing", "target": "bren"}),
            ))
        });
        assert!(game.with(|s| !s.taken.contains_key("potion_of_healing")));
        game.with(|s| {
            s.note_loot(&kind(serde_json::json!({"kind": "ledger", "from": "maren", "to": "bren",
                "what": {"kind": "item", "item": "potion_of_healing", "quantity": 1}, "reason": "trade"})))
        });
        assert!(game.with(|s| !s.taken.contains_key("potion_of_healing")));
        // A second loot of the same thing from another foe makes a mixed stack: no foe is named.
        game.with(|s| s.note_loot(&loot("dagger", "goblin_1")));
        let first = game.with(|s| s.taken.get("dagger").cloned());
        assert!(first.is_some());
        game.with(|s| s.note_loot(&loot("dagger", "goblin_2")));
        assert_eq!(game.with(|s| s.taken.get("dagger").cloned()), None);
    }

    /// Whoever went their own way hears nothing of the company, and hears so on their return
    /// (AGT-195).
    #[tokio::test]
    async fn an_away_companion_hears_nothing_until_they_are_back() {
        let (game, _emits) = table();
        let ilsa = Handle("ilsa".into());
        assert!(!game.with(|s| s.leave("bren", "the alehouse", "supper")).ok);
        assert!(
            game.with(|s| s.leave("ilsa", "the ford", "to look at the water"))
                .ok
        );
        assert_eq!(
            game.with(|s| s.away_line()),
            Some(BriefingLine::Away {
                who: vec!["ilsa (the ford; to look at the water)".into()]
            })
        );
        game.narrate("The alehouse is warm.", None)
            .await
            .expect("narrated");
        assert!(game.with(|s| s.drain_inbox("ilsa")).is_empty());
        assert_eq!(game.with(|s| s.drain_inbox("torva")).len(), 1);
        assert!(game.bring_back(&ilsa, 0));
        assert!(!game.bring_back(&ilsa, 0));
        assert!(!game.with(|s| s.is_away(&ilsa)));
        let heard = game.with(|s| s.drain_inbox("ilsa"));
        assert!(
            heard.len() == 1 && heard[0].contains("the ford"),
            "{heard:?}"
        );
    }

    fn table() -> (Arc<GameState>, mpsc::UnboundedReceiver<Emit>) {
        let players = ["ilsa", "torva", "maren"]
            .map(|p| Handle(p.into()))
            .to_vec();
        let mut options = TableOptions::new(Arc::new(Quiet), Some(Handle("bren".into())), players);
        options.seated = true;
        GameState::new(options)
    }

    /// What the seat was sent of the line being written, in order; `None` where it was taken back.
    fn previews(emits: &mut mpsc::UnboundedReceiver<Emit>) -> Vec<Option<String>> {
        std::iter::from_fn(|| emits.try_recv().ok())
            .filter_map(|emit| match emit {
                Emit::Preview(text) => Some(text),
                _ => None,
            })
            .collect()
    }

    /// A line on its way (CON-125): whole sentences only, each once, and the line itself ends it.
    #[tokio::test]
    async fn a_line_reaches_the_seat_a_sentence_at_a_time() {
        let (game, mut emits) = table();
        let turn = CancellationToken::new();
        // No wake runs: nothing the DM writes is meant for the table.
        game.writes("The wheel turns. ", &turn)
            .await
            .expect("written");
        assert!(previews(&mut emits).is_empty());
        game.with(|s| s.dm_wake = Some(DmWake::Narrate));
        for text in [
            "The wheel",
            "The wheel turns.",
            "The wheel turns. A",
            "The wheel turns. A wolf",
            "The wheel turns. A wolf howls. ",
        ] {
            game.writes(text, &turn).await.expect("written");
        }
        let said = "The wheel turns. A wolf howls. It is close.";
        assert!(game.narrate(said, None).await.expect("narrated").ok);
        game.with(|s| s.unwritten());
        assert_eq!(
            previews(&mut emits),
            [
                Some("The wheel turns.".into()),
                Some("The wheel turns. A wolf howls.".into())
            ],
            "the line itself takes their place, so nothing is taken back"
        );
    }

    /// CON-112: what the engine leaves to the Narrator reaches the seat in the rule's own words
    /// when the Narrator's wake fails, once, and never after a narration told it.
    #[tokio::test]
    async fn an_untold_wonder_is_told_in_its_own_words() {
        let words = |emits: &mut mpsc::UnboundedReceiver<Emit>| -> Vec<String> {
            std::iter::from_fn(|| emits.try_recv().ok())
                .filter_map(|emit| match emit {
                    Emit::Show(TableEvent::Engine {
                        text, event: None, ..
                    }) => Some(text),
                    Emit::Unnarrated => Some("unnarrated".into()),
                    _ => None,
                })
                .collect()
        };
        let cast: Event = serde_json::from_value(serde_json::json!({
            "seq": 5, "scene": "yard", "visibility": {"scope": "public"},
            "text": "ilsa uses Disguise Self.", "kind": "action", "actor": "ilsa",
            "option_id": "cast/disguise_self/1", "name": "Disguise Self", "targets": ["ilsa"],
            "narrated": "For 1 hour you look different.",
        }))
        .expect("an event");
        let (game, mut emits) = table();
        let fails = || {
            game.with(|s| s.log(RecordKind::Fallback, "skipped", "dm", About::default()));
        };
        game.with(|s| s.screen.push(cast.clone()));
        game.flush().await.expect("flushed");
        assert!(words(&mut emits).is_empty());
        fails();
        game.flush().await.expect("flushed");
        let told = "The rule says: “For 1 hour you look different.”";
        assert_eq!(words(&mut emits), [told, "unnarrated"]);
        // Told by the Narrator, the next failure has nothing to say for it.
        game.with(|s| s.screen.push(cast));
        game.narrate("Ilsa's face is a stranger's.", None)
            .await
            .expect("narrated");
        fails();
        game.flush().await.expect("flushed");
        assert_eq!(words(&mut emits), ["unnarrated"]);
    }

    /// CON-112: a wake that tells something, does one more wonder and runs out of time still leaves
    /// that wonder's words with the player; the seat is not told that the wake said nothing.
    #[tokio::test]
    async fn a_wonder_after_the_last_narration_is_told_when_the_wake_is_cut() {
        let cast: Event = serde_json::from_value(serde_json::json!({
            "seq": 5, "scene": "yard", "visibility": {"scope": "public"},
            "text": "ilsa uses Disguise Self.", "kind": "action", "actor": "ilsa",
            "option_id": "cast/disguise_self/1", "name": "Disguise Self", "targets": ["ilsa"],
            "narrated": "For 1 hour you look different.",
        }))
        .expect("an event");
        let (game, mut emits) = table();
        let mut told = || -> Vec<String> {
            std::iter::from_fn(|| emits.try_recv().ok())
                .filter_map(|emit| match emit {
                    Emit::Show(TableEvent::Engine {
                        text, event: None, ..
                    }) => Some(text),
                    Emit::Unnarrated => Some("unnarrated".into()),
                    _ => None,
                })
                .collect()
        };
        let cut = || {
            let about = About {
                cause: Some(FallbackCause::CutAfterNarration),
                ..About::default()
            };
            game.with(|s| s.log(RecordKind::Fallback, "out of time", "dm", about));
        };
        game.narrate("The yard is still.", None)
            .await
            .expect("narrated");
        game.with(|s| s.screen.push(cast.clone()));
        cut();
        game.flush().await.expect("flushed");
        assert_eq!(
            told(),
            ["The rule says: “For 1 hour you look different.”"],
            "the words, once"
        );
        // A wonder told before the cut has nothing left to say.
        game.with(|s| s.screen.push(cast));
        game.narrate("Ilsa's face is a stranger's.", None)
            .await
            .expect("narrated");
        cut();
        game.flush().await.expect("flushed");
        assert!(told().is_empty());
    }

    /// A turn that timed out while the engine lines went out: its line never shows in the next wake.
    #[tokio::test]
    async fn a_cut_turn_writes_nothing_into_the_next_wake() {
        let (game, mut emits) = table();
        let (cut, next) = (CancellationToken::new(), CancellationToken::new());
        game.with(|s| s.dm_wake = Some(DmWake::Narrate));
        let flushing = game.flushing.lock().await;
        let late = game.writes("The wheel turns. ", &cut);
        tokio::pin!(late);
        tokio::select! {
            biased;
            _ = &mut late => panic!("the engine lines are still going out"),
            () = tokio::task::yield_now() => {}
        }
        cut.cancel();
        game.with(|s| {
            s.dm_wake = None;
            s.unwritten();
            s.dm_wake = Some(DmWake::Narrate);
        });
        drop(flushing);
        late.await.expect("written");
        assert!(previews(&mut emits).is_empty());
        game.writes("A wolf howls. ", &next).await.expect("written");
        assert_eq!(previews(&mut emits), [Some("A wolf howls.".into())]);
    }

    /// A refused sentence never reaches the seat, nor does what follows it; what the seat had of
    /// the line is taken back only when no other takes its place, and stays on record.
    #[tokio::test]
    async fn a_refused_line_shows_only_what_was_passed() {
        let mut options =
            TableOptions::new(Arc::new(Quiet), Some(Handle("bren".into())), Vec::new());
        options.seated = true;
        options.record_inputs = true;
        options.narration_guard = Some(Box::new(|text: &str| {
            text.contains("DC").then(|| "it gives a DC".into())
        }));
        let (game, mut emits) = GameState::new(options);
        game.with(|s| s.dm_wake = Some(DmWake::Narrate));
        let turn = CancellationToken::new();
        let line = "The lock is old. It is DC 12. You kneel. ";
        for end in 1..=line.len() {
            game.writes(&line[..end], &turn).await.expect("written");
        }
        assert!(!game.narrate(line, None).await.expect("answered").ok);
        assert_eq!(previews(&mut emits), [Some("The lock is old.".into())]);
        game.writes("The lock is stiff. You", &turn)
            .await
            .expect("written");
        assert_eq!(previews(&mut emits), [Some("The lock is stiff.".into())]);
        // The DM asks instead: the question must not stand under half a line.
        assert!(game.ask_human("Do you force it?").await.expect("asked").ok);
        let sent: Vec<Emit> = std::iter::from_fn(|| emits.try_recv().ok()).collect();
        let at = |found: &dyn Fn(&Emit) -> bool| sent.iter().position(found);
        let back = at(&|e| matches!(e, Emit::Preview(None))).expect("taken back");
        let asked = at(&|e| matches!(e, Emit::Show(TableEvent::Question { .. }))).expect("asked");
        assert!(back < asked);
        assert!(
            sent.iter()
                .any(|e| matches!(e, Emit::Input(line) if line.contains("The lock is stiff.")))
        );
    }

    /// A session opened in mid-scene is told what its own viewer heard and no more (Rule 3): a
    /// word in one ear, a private question and a talk one was away from stay where they were.
    #[tokio::test]
    async fn each_agent_is_told_the_scene_as_it_heard_it() {
        let (game, _emits) = table();
        let ok = |o: Result<ToolOutcome, String>| assert!(o.expect("answered").ok);
        ok(game.narrate("The mill is quiet.", None).await);
        ok(game.narrate("You smell smoke.", Some("ilsa")).await);
        ok(game.speak("torva", "Listen.", Some("ilsa"), false).await);
        ok(Ok(game.with(|s| {
            s.leave("maren", "the ford", "watering the mule")
        })));
        ok(game.speak("ilsa", "Smoke.", None, false).await);
        let told = |who: &str| {
            game.with(|s| {
                s.drain_inbox(who);
                s.drain_dm_inbox();
                s.said_before(who, &[])
            })
        };
        assert_eq!(
            told("ilsa"),
            [
                "DM: The mill is quiet.",
                "DM (to you): You smell smoke.",
                "torva says to you: Listen.",
                "ilsa says: Smoke.",
            ]
        );
        assert_eq!(
            told("torva"),
            [
                "DM: The mill is quiet.",
                "torva says to ilsa: Listen.",
                "ilsa says: Smoke.",
            ]
        );
        assert_eq!(
            told("maren"),
            ["DM: The mill is quiet.", "torva says to ilsa: Listen."]
        );
        assert_eq!(told("dm")[1], "DM (to ilsa): You smell smoke.");
        game.with(TableState::close_the_talk);
        assert!(told("ilsa").is_empty());
    }

    /// A made hero sits in the seat of the companion they stand in for, so the handle is
    /// somebody else's name (AGT-227): the other players hear the hero by the hero's name, with
    /// the handle beside it, and the Narrator and the hero's own player by the handle as before.
    #[tokio::test]
    async fn the_players_hear_a_made_hero_by_name() {
        let players = ["bren", "ilsa", "torva"].map(|p| Handle(p.into()));
        let mut options = TableOptions::new(Arc::new(Quiet), None, players.to_vec());
        options.called = HashMap::from([(Handle("bren".into()), "Wren".to_string())]);
        let (game, _emits) = GameState::new(options);
        let ok = |o: Result<ToolOutcome, String>| assert!(o.expect("answered").ok);
        ok(game.speak("bren", "Who left the cord?", None, false).await);
        ok(game
            .speak("bren", "You saw him.", Some("ilsa"), false)
            .await);
        ok(game
            .speak("torva", "Ask the cook.", Some("bren"), false)
            .await);
        ok(game.speak("ilsa", "Smoke.", None, false).await);
        ok(game.declare("bren", "I look under the bar.").await);
        let told = |who: &str| {
            game.with(|s| {
                s.drain_inbox(who);
                s.drain_dm_inbox();
                s.said_before(who, &[])
            })
        };
        assert_eq!(
            told("ilsa"),
            [
                "Wren (bren) says: Who left the cord?",
                "Wren (bren) says to you: You saw him.",
                "torva says to Wren (bren): Ask the cook.",
                "ilsa says: Smoke.",
                "Wren (bren): I look under the bar.",
            ]
        );
        assert_eq!(
            told("torva"),
            [
                "Wren (bren) says: Who left the cord?",
                "Wren (bren) says to ilsa: You saw him.",
                "torva says to bren: Ask the cook.",
                "ilsa says: Smoke.",
                "Wren (bren): I look under the bar.",
            ]
        );
        assert_eq!(
            told("bren"),
            [
                "bren says: Who left the cord?",
                "bren says to ilsa: You saw him.",
                "torva says to you: Ask the cook.",
                "ilsa says: Smoke.",
                "bren: I look under the bar.",
            ]
        );
        assert_eq!(
            told("dm"),
            [
                "bren says: Who left the cord?",
                "bren says to ilsa: You saw him.",
                "torva says to bren: Ask the cook.",
                "ilsa says: Smoke.",
                "bren: I look under the bar.",
            ]
        );
    }

    /// The same at a person's table, where the made hero is theirs: what an AI player reads of
    /// the person's words is still marked as quoted for the leak scan, under the hero's name.
    #[tokio::test]
    async fn a_persons_words_under_the_heros_name_are_still_quoted() {
        let players = ["ilsa", "torva"].map(|p| Handle(p.into()));
        let mut options = TableOptions::new(
            Arc::new(Quiet),
            Some(Handle("bren".into())),
            players.to_vec(),
        );
        options.seated = true;
        options.record_inputs = true;
        options.called = HashMap::from([(Handle("bren".into()), "Wren".to_string())]);
        let (game, mut emits) = GameState::new(options);
        let ok = |o: Result<ToolOutcome, String>| assert!(o.expect("answered").ok);
        ok(game.speak("bren", "Who left the cord?", None, false).await);
        ok(game
            .speak("bren", "You saw him.", Some("ilsa"), false)
            .await);
        let heard = game.with(|s| s.drain_inbox("ilsa"));
        assert_eq!(
            heard,
            [
                "Wren (bren) says: Who left the cord?",
                "Wren (bren) says to you: You saw him.",
            ]
        );
        while emits.try_recv().is_ok() {}
        game.with(|s| s.record_input("ilsa", &heard.join("\n"), false));
        let input = std::iter::from_fn(|| emits.try_recv().ok())
            .find_map(|emit| match emit {
                Emit::Input(line) => Some(line),
                _ => None,
            })
            .expect("recorded");
        let input: serde_json::Value = serde_json::from_str(&input).expect("json");
        assert_eq!(input["quoted"], serde_json::json!(heard));
    }

    /// Design §7.4's outbox rule: many lines said at once, on many threads, reach the
    /// transcript, the seat and every inbox in one order, the order they took the lock.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn lines_said_at_once_reach_every_reader_in_one_order() {
        let (game, mut emits) = table();
        let mut tasks = Vec::new();
        for k in 0..60 {
            let game = game.clone();
            tasks.push(tokio::spawn(async move {
                let said = format!("line {k}");
                match k % 4 {
                    0 => game.narrate(&said, None).await,
                    n => {
                        let from = ["ilsa", "torva", "maren"][n - 1];
                        game.speak(from, &said, None, true).await
                    }
                }
            }));
        }
        for task in tasks {
            assert!(task.await.unwrap().unwrap().ok);
        }
        let of = |text: &str| text.rsplit(": ").next().unwrap_or(text).to_string();
        let (transcript, dm, ilsa) = game.with(|s| {
            let transcript: Vec<String> = s
                .transcript
                .records
                .iter()
                .map(|r| r.text.clone())
                .collect();
            let dm: Vec<String> = s.drain_dm_inbox().iter().map(|l| of(l)).collect();
            let ilsa: Vec<String> = s.drain_inbox("ilsa").iter().map(|l| of(l)).collect();
            (transcript, dm, ilsa)
        });
        drop(game);
        let mut seat = Vec::new();
        let mut written = Vec::new();
        while let Some(emit) = emits.recv().await {
            match emit {
                Emit::Show(
                    TableEvent::Narration { text, .. } | TableEvent::Speech { text, .. },
                ) => {
                    seat.push(text);
                }
                Emit::Transcript(line) => {
                    let r: crate::transcript::TranscriptRecord =
                        serde_json::from_str(&line).unwrap();
                    written.push(r.text);
                }
                _ => {}
            }
        }
        assert_eq!(transcript.len(), 60);
        assert_eq!(seat, transcript, "the seat");
        assert_eq!(written, transcript, "the transcript file");
        // The DM hears the players' lines, Ilsa the others' and the narrations, each in that order.
        // Line k is a narration when k % 4 == 0, else said by player k % 4.
        let heard_by = |keep: fn(usize) -> bool| -> Vec<String> {
            transcript
                .iter()
                .filter(|t| keep(t["line ".len()..].parse().unwrap()))
                .cloned()
                .collect()
        };
        assert_eq!(dm, heard_by(|k| k % 4 != 0), "the DM's inbox");
        assert_eq!(ilsa, heard_by(|k| k % 4 != 1), "Ilsa's inbox");
    }

    /// A seat's changes run one after another: none starts before the one before it ended.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_seats_changes_run_one_at_a_time() {
        let (game, _emits) = table();
        let order = Arc::new(Mutex::new(Vec::new()));
        let mut tasks = Vec::new();
        for k in 0..20 {
            let (game, order) = (game.clone(), order.clone());
            tasks.push(tokio::spawn(async move {
                game.one_at_a_time("ilsa", || async {
                    order.lock().unwrap().push((k, "start"));
                    tokio::task::yield_now().await;
                    order.lock().unwrap().push((k, "end"));
                })
                .await;
            }));
        }
        for task in tasks {
            task.await.unwrap();
        }
        let order = order.lock().unwrap();
        for pair in order.chunks(2) {
            assert_eq!(
                pair[0].0, pair[1].0,
                "no change starts before the last ended: {order:?}"
            );
        }
    }
}
