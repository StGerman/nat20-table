//! The turn loop (TS `table/loop.ts`; M6 spec §3.3, AGT-3) and its retry and fallback model (§6,
//! AGT-11), on design §7.4: plain deterministic code, not an agent. After every engine response it
//! reads `awaiting` and decides who is woken next. Agents act only through their bound tools and
//! the human only through the seat; every number the human picks becomes a complete command with
//! no model call (D5).
//!
//! One game is one [`TableLoop`] on the shared runtime: its own state sits behind a lock never
//! held across an await, the table's behind [`GameState`]'s, and the AI players' reactions in a
//! fight run as tasks of their own.
//!
//! Not ported yet (CON-54 PR 3): the living world's road, cards, nights and level-ups; a run that
//! reaches one stops with a crash that names it.

mod fight;
mod human;
mod talk;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use nat20_api_contract::{
    Awaiting, Command, CommandResult, Event, EventKind, Handle, Response, State,
};
use nat20_seat_contract::{Choice, Language, SeatUnavailable, SeatUse, TableEvent};
use serde::Serialize;
use serde_json::{Value, json};

use crate::agents::{DmAgent, PlayerAgent, PlayerWake, Seat, WakeError};
use crate::fallen::LiftChance;
use crate::floor::Hand;
use crate::reactions::TriggerKind;
use crate::seat_lines::event_line;
use crate::state::{About, GameState, StopKind};
use crate::tools::{DmTools, PlayerTools, ScenePasses, TextSceneTerms};
use crate::transcript::{DmWake, Entry, FallbackCause, RecordKind};
use crate::view::tellable;
use crate::words;

/// How long another wake of a player waits for its reaction in flight (R1 spec §6).
pub const REACTION_GRACE: Duration = Duration::from_millis(5_000);
/// A reaction slower than this has missed its moment (R1 spec §5).
pub const BARK_TIMEOUT: Duration = Duration::from_millis(8_000);
/// Model wakes in a row that lost the connection before the run stops as `offline`.
const OFFLINE_WAKES: u32 = 3;
/// What the nudge says when an AI player's turn is still open after its wake (spec §6).
const NUDGE: &str = "It is still your turn. Act with submit_decision or move, and end the turn (end_turn, or end_turn: true on submit_decision) when you are done.";
/// The wakes before a held scene's opening (AGT-100).
const HELD_OPENING: &str = "The new scene is loaded but not opened yet: the caravan has not arrived. Tell only this, on the way; the place's opening comes next.";
/// Two creatures whose centres are this close stand within reach of a blow (M10 P3).
const REACH_CENTRES_FT: f64 = 7.5;

/// What the run does with a scene the DM loads (TS `SceneChoice`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneChoice {
    /// End the run before it.
    Stop,
    /// Pass over it: this scene loads in its place.
    SkipTo(String),
}

/// What a loop is made with (TS `LoopOptions`).
pub struct LoopOptions {
    /// The table.
    pub game: Arc<GameState>,
    /// The DM.
    pub dm: Arc<dyn DmAgent>,
    /// The AI players, in seat order.
    pub players: Vec<Arc<dyn PlayerAgent>>,
    /// The human's seat, when one sits at the table.
    pub seat: Option<Arc<dyn Seat>>,
    /// Scenes the run doesn't play: it stops before them, or passes over them. Default: play
    /// every scene.
    pub scenes: HashMap<String, SceneChoice>,
    /// The run's last scene.
    pub finale: Option<String>,
    /// Scenes that offer a Short Rest.
    pub rests: HashSet<String>,
    /// The pack's `stat_blocks` list (AGT-24).
    pub stat_blocks: Vec<crate::pack::adventure::StatBlock>,
    /// The pack's text scenes (MAP-45), by id.
    pub text_scenes: HashMap<String, TextSceneTerms>,
    /// Loop steps before the run is stopped. Default 5000.
    pub max_steps: u64,
    /// Sends the human's seat a `situation` before each decision (AGT-36).
    pub situation: bool,
    /// What the table calls each AI player.
    pub names: HashMap<Handle, Vec<String>>,
    /// How long another wake of a player waits for its reaction in flight.
    pub reaction_grace: Duration,
    /// How long a reaction may take before it is cancelled.
    pub bark_timeout: Duration,
    /// Explore rounds in a row with no engine event before the run stops as `stalled`; 0: never.
    pub stall_rounds: u32,
    /// The run's folder: `session-log.jsonl` is written there at the end.
    pub run_dir: Option<PathBuf>,
}

impl LoopOptions {
    /// A loop on `game` with these agents and everything else at its default.
    pub fn new(
        game: Arc<GameState>,
        dm: Arc<dyn DmAgent>,
        players: Vec<Arc<dyn PlayerAgent>>,
        seat: Option<Arc<dyn Seat>>,
    ) -> Self {
        LoopOptions {
            game,
            dm,
            players,
            seat,
            scenes: HashMap::new(),
            finale: None,
            rests: HashSet::new(),
            stat_blocks: Vec::new(),
            text_scenes: HashMap::new(),
            max_steps: 5000,
            situation: false,
            names: HashMap::new(),
            reaction_grace: REACTION_GRACE,
            bark_timeout: BARK_TIMEOUT,
            stall_rounds: 0,
            run_dir: None,
        }
    }
}

/// One scene as the run played it (TS `SceneTime`).
#[derive(Debug, Clone, Serialize)]
pub struct SceneTime {
    /// The scene.
    pub id: String,
    /// When it started.
    pub started_at: String,
    /// When it ended; none for the scene a stop cut short.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<String>,
    /// Combat rounds fought in it.
    pub rounds: usize,
    /// The AI players still waiting for the floor when the party left it (decision 0050).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_waiting: Option<Vec<Handle>>,
}

/// One trigger in a fight and the reactions it woke (TS `FightReaction`).
#[derive(Debug, Clone, Serialize)]
pub struct FightReaction {
    /// What happened.
    pub trigger: TriggerKind,
    /// The combat round.
    pub round: u32,
    /// The AI players woken to react.
    pub woke: Vec<Handle>,
    /// The one whose line was heard.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spoke: Option<Handle>,
    /// How long after the wakes began.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_ms: Option<u64>,
    /// Who passed or said nothing.
    pub passed: Vec<Handle>,
    /// Who spoke too late, or was cancelled once a line was heard.
    pub beaten: Vec<Handle>,
    /// Who was cancelled by its own next wake or a timeout.
    pub cut: Vec<Handle>,
}

/// One talk round out of combat (TS `TalkRound`).
#[derive(Debug, Clone, Serialize)]
pub struct TalkRound {
    /// The AI players named, who had the floor first.
    pub named: Vec<Handle>,
    /// What each other AI player answered its hand wake with.
    pub hands: HashMap<Handle, String>,
    /// Floor wakes in the round.
    pub floor_wakes: u32,
    /// Named players and raised hands that never got the floor.
    pub lapsed: Vec<Handle>,
    /// The round's one hand-off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handed_to: Option<Handle>,
    /// AI players spoken to and not answered in the round.
    pub carried: Vec<Handle>,
    /// Who spoke a line.
    pub spoke: Vec<Handle>,
    /// Who declared something.
    pub declared: Vec<Handle>,
    /// Who did neither.
    pub silent: Vec<Handle>,
    /// From the round's start to its first AI line on the human's screen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_line_ms: Option<u64>,
    /// From the round's start to the last AI player's answer.
    pub wall_ms: u64,
}

/// An AI player's combat turn as the table waited for it.
#[derive(Debug, Clone, Serialize)]
pub struct PlayerTurn {
    /// The player.
    pub handle: Handle,
    /// From its first wake to the end of its last.
    pub wall_ms: u64,
    /// Its wakes, the nudge included.
    pub wakes: u32,
}

/// Combat rounds played, and the AI players' lines in them.
#[derive(Debug, Clone, Serialize)]
pub struct FightCount {
    /// Rounds.
    pub rounds: usize,
    /// Lines.
    pub lines: u64,
}

/// How a run went (TS `RunReport`), for the run report.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunReport {
    /// Why it ended.
    pub ended: String,
    /// Loop steps taken.
    pub steps: u64,
    /// The scenes played, in order.
    pub scenes: Vec<String>,
    /// The scenes passed over, in order.
    pub passed_over: Vec<String>,
    /// Fallbacks taken.
    pub fallbacks: u64,
    /// The human's rejected decisions.
    pub human_rejections: u64,
    /// Each AI player's combat turn.
    pub player_turns: Vec<PlayerTurn>,
    /// Each talk round out of combat.
    pub talk_rounds: Vec<TalkRound>,
    /// Each fight trigger the AI players were woken to react to.
    pub reactions: Vec<FightReaction>,
    /// Each AI combat turn that began with a fallen ally to lift.
    pub lift_chances: Vec<LiftChance>,
    /// Combat rounds and lines.
    pub fight: FightCount,
    /// Which stop ended the run early.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<StopKind>,
    /// Each scene played.
    pub scene_times: Vec<SceneTime>,
}

/// What a wake of an AI player came back with.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Woke {
    /// Its final text, if any.
    Said(Option<String>),
    /// The wake timed out or failed: the decision falls back.
    Failed,
}

impl Woke {
    fn text(&self) -> Option<&str> {
        match self {
            Woke::Said(Some(text)) => Some(text),
            _ => None,
        }
    }
}

/// The loop's own state, behind its lock.
#[derive(Default)]
struct LoopState {
    top: Vec<Choice>,
    shown: Vec<Choice>,
    /// Whether `shown` is `top` (TS compares the arrays by identity).
    on_top: bool,
    last_options: Option<human::Listed>,
    suggest_off: bool,
    list_data: ListData,
    dm_backlog: Vec<Event>,
    player_turns: Vec<PlayerTurn>,
    lift_chances: Vec<LiftChance>,
    talk_rounds: Vec<TalkRound>,
    carried: Vec<(Handle, Vec<Handle>)>,
    busy: HashSet<Handle>,
    reactions: Vec<Arc<Mutex<FightReaction>>>,
    reacted_in: Option<String>,
    fight_rounds: Vec<String>,
    fights_over: i64,
    doer: Option<Handle>,
    quiet_rounds: u32,
    explore_rounds: u64,
    offline_wakes: u32,
    failed_wake: HashMap<String, FallbackCause>,
    dm_wake_failed: bool,
    scene_times: Vec<SceneTime>,
    fight_names_seen: Vec<String>,
    waiting_on: Vec<String>,
}

/// The unavailable options and uses left of the human's last listing (AGT-140).
#[derive(Default, Clone)]
struct ListData {
    unavailable: Option<Vec<SeatUnavailable>>,
    uses: Option<Vec<SeatUse>>,
}

/// One AI player's reaction in flight.
struct Bark {
    cut: Arc<dyn Fn() + Send + Sync>,
    done: tokio::sync::watch::Receiver<bool>,
}

/// The table's turn loop (TS `TableLoop`).
pub struct TableLoop {
    game: Arc<GameState>,
    dm: Arc<dyn DmAgent>,
    agents: Vec<Arc<dyn PlayerAgent>>,
    tools: HashMap<Handle, Arc<PlayerTools>>,
    hand_tools: HashMap<Handle, Arc<PlayerTools>>,
    dm_tools: Arc<DmTools>,
    seat: Option<Arc<dyn Seat>>,
    names: HashMap<Handle, Vec<String>>,
    scene_choices: HashMap<String, SceneChoice>,
    max_steps: u64,
    situation: bool,
    reaction_grace: Duration,
    bark_timeout: Duration,
    stall_rounds: u32,
    run_dir: Option<PathBuf>,
    book: Arc<Mutex<Book>>,
    st: Mutex<LoopState>,
    barks: Mutex<HashMap<Handle, Bark>>,
}

/// What the DM's tools read of the loop: the scenes so far, shared with their callbacks.
#[derive(Default)]
struct Book {
    scenes: Vec<String>,
    passed: Vec<String>,
    passed_since: Vec<String>,
}

/// A command from its JSON.
fn command(value: Value) -> Result<Command, WakeError> {
    serde_json::from_value(value).map_err(|e| WakeError::Failed(e.to_string()))
}

/// The time now as JavaScript's `toISOString` writes it.
fn now() -> String {
    crate::transcript::now_iso()
}

/// The milliseconds since `started`, rounded.
fn ms_since(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// Whether an error stops the run (TS `stopsTheRun`): a plan limit, an expired login, a lost
/// network, a dead engine.
fn stops_the_run(error: &WakeError) -> bool {
    matches!(
        error,
        WakeError::UsageLimit(_)
            | WakeError::Login(_)
            | WakeError::Engine(_)
            | WakeError::Offline(_)
    )
}

/// Which stop an error that stops the run is (TS `stopOf`).
fn stop_of(error: &WakeError) -> StopKind {
    match error {
        WakeError::UsageLimit(_) => StopKind::UsageLimit,
        WakeError::Login(_) => StopKind::Login,
        WakeError::Offline(_) => StopKind::Offline,
        _ => StopKind::Crash,
    }
}

/// An event's seq as a signed number, against the table's "told up to" marks.
fn seq(event: &Event) -> i64 {
    i64::try_from(event.seq).unwrap_or(i64::MAX)
}

/// Whether an event is only bookkeeping: a part made of nothing else isn't narrated.
fn quiet(event: &Event) -> bool {
    matches!(
        event.kind,
        EventKind::TurnStart { .. } | EventKind::TurnEnd { .. } | EventKind::Round { .. }
    )
}

/// Who changed place in the lines a narrate wake tells, said as a fact next to them (TS
/// `movedLine`).
pub fn moved_line(events: &[Event]) -> String {
    let mut movers: Vec<String> = Vec::new();
    for e in events {
        let handles: Vec<&Handle> = match &e.kind {
            EventKind::Moved { actor, .. } => vec![actor],
            EventKind::Fled { handles, .. } => handles.iter().collect(),
            _ => Vec::new(),
        };
        for h in handles {
            if !movers.contains(&h.0) {
                movers.push(h.0.clone());
            }
        }
    }
    if movers.is_empty() {
        "Nobody moved in these lines: no one backs away, flees, ducks behind something or closes in.".into()
    } else {
        format!(
            "Moved in these lines: {}. Nobody else changed place: no one else backs away, flees, ducks behind something or closes in.",
            movers.join(", ")
        )
    }
}

/// Who stands within reach of whom, from the DM's state (TS `adjacencyLine`).
pub fn adjacency_line(state: &Value) -> Option<String> {
    if state["view"] != "dm" {
        return None;
    }
    let standing: Vec<&Value> = state["creatures"]
        .as_array()?
        .iter()
        .filter(|c| c["life_state"] != "dead")
        .collect();
    let mut pairs = Vec::new();
    for (i, a) in standing.iter().enumerate() {
        for b in &standing[i + 1..] {
            let x = |c: &Value| c["position_ft"]["x_ft"].as_f64().unwrap_or(0.0);
            let y = |c: &Value| c["position_ft"]["y_ft"].as_f64().unwrap_or(0.0);
            let d = (x(a) - x(b)).hypot(y(a) - y(b));
            if d <= REACH_CENTRES_FT {
                pairs.push(format!(
                    "{} and {}",
                    a["handle"].as_str().unwrap_or(""),
                    b["handle"].as_str().unwrap_or("")
                ));
            }
        }
    }
    Some(if pairs.is_empty() {
        "Nobody stands within reach of anyone else.".into()
    } else {
        format!(
            "Within reach of each other: {}. Everyone else is apart.",
            pairs.join("; ")
        )
    })
}

/// What a `table_turn` wake adds while someone still waits for the floor (decision 0050).
fn waiting_line(carried: &[(Handle, Vec<Handle>)]) -> Vec<String> {
    if carried.is_empty() {
        return Vec::new();
    }
    let who: Vec<String> = carried
        .iter()
        .map(|(handle, from)| {
            let from: Vec<&str> = from.iter().map(|h| h.0.as_str()).collect();
            format!("{} (spoken to by {})", handle.0, from.join(", "))
        })
        .collect();
    vec![format!(
        "Still waiting for the floor: {}. They speak first in the next round.",
        who.join("; ")
    )]
}

impl TableLoop {
    /// A loop on `options`' table.
    pub fn new(options: LoopOptions) -> Arc<Self> {
        let game = options.game;
        let mut tools = HashMap::new();
        let mut hand_tools = HashMap::new();
        for agent in &options.players {
            let h = agent.handle().clone();
            tools.insert(h.clone(), Arc::new(PlayerTools::new(&h.0, game.clone())));
            hand_tools.insert(h.clone(), Arc::new(PlayerTools::hand(&h.0, game.clone())));
        }
        let book = Arc::new(Mutex::new(Book::default()));
        let instead = options
            .scenes
            .iter()
            .filter_map(|(scene, choice)| match choice {
                SceneChoice::SkipTo(next) => Some((scene.clone(), next.clone())),
                SceneChoice::Stop => None,
            })
            .collect();
        let (passed_book, passed_game) = (book.clone(), game.clone());
        let current_book = book.clone();
        let passes = ScenePasses {
            instead,
            passed_over: Some(Box::new(move |scene: &str, next: &str| {
                {
                    let mut b = passed_book.lock().unwrap_or_else(PoisonError::into_inner);
                    b.passed.push(scene.into());
                    b.passed_since.push(scene.into());
                }
                passed_game.with(|s| {
                    s.log(
                        RecordKind::System,
                        &format!("scene {scene} passed over; on to {next}"),
                        "table",
                        About::default(),
                    );
                    let w = words::Seat(s.names.language);
                    let event = TableEvent::Info {
                        title: w.passed_over_title().into(),
                        text: w.passed_over(scene, next),
                        sheet: None,
                        card: None,
                    };
                    s.show(event, false);
                });
            })),
            finale: options.finale,
            current: Some(Box::new(move || {
                current_book
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .scenes
                    .last()
                    .cloned()
            })),
            rests: options.rests,
            stat_blocks: options.stat_blocks,
            text_scenes: options.text_scenes,
        };
        let dm_tools = Arc::new(DmTools::new(game.clone(), Some(passes)));
        Arc::new(TableLoop {
            game,
            dm: options.dm,
            agents: options.players,
            tools,
            hand_tools,
            dm_tools,
            seat: options.seat,
            names: options.names,
            scene_choices: options.scenes,
            max_steps: options.max_steps,
            situation: options.situation,
            reaction_grace: options.reaction_grace,
            bark_timeout: options.bark_timeout,
            stall_rounds: options.stall_rounds,
            run_dir: options.run_dir,
            book,
            st: Mutex::new(LoopState {
                on_top: true,
                fights_over: 0,
                ..LoopState::default()
            }),
            barks: Mutex::new(HashMap::new()),
        })
    }

    fn st<R>(&self, f: impl FnOnce(&mut LoopState) -> R) -> R {
        f(&mut self.st.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn book<R>(&self, f: impl FnOnce(&mut Book) -> R) -> R {
        f(&mut self.book.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn table<R>(&self, f: impl FnOnce(&mut crate::state::TableState) -> R) -> R {
        self.game.with(f)
    }

    fn words(&self) -> words::Seat {
        words::Seat(self.language())
    }

    fn language(&self) -> Language {
        self.table(|s| s.names.language)
    }

    fn ended(&self) -> bool {
        self.table(|s| s.ended.is_some())
    }

    fn in_combat(&self) -> bool {
        self.table(|s| s.in_combat())
    }

    fn awaiting(&self) -> Awaiting {
        self.table(|s| s.awaiting.clone())
    }

    fn log(&self, kind: RecordKind, text: &str, speaker: &str, about: About) {
        self.table(|s| s.log(kind, text, speaker, about));
    }

    fn system(&self, text: &str) {
        self.log(RecordKind::System, text, "table", About::default());
    }

    fn show(&self, event: TableEvent) {
        self.table(|s| s.show(event, false));
    }

    fn info(&self, title: &str, text: &str) {
        self.show(TableEvent::Info {
            title: title.into(),
            text: text.into(),
            sheet: None,
            card: None,
        });
    }

    fn end(&self, reason: &str, stop: Option<StopKind>) {
        self.table(|s| s.end(reason, stop));
    }

    fn agent(&self, handle: &Handle) -> Option<Arc<dyn PlayerAgent>> {
        self.agents.iter().find(|a| a.handle() == handle).cloned()
    }

    fn handles(&self) -> Vec<Handle> {
        self.agents.iter().map(|a| a.handle().clone()).collect()
    }

    /// The human's character. Only the human's own paths read it.
    fn human(&self) -> Result<Handle, WakeError> {
        self.table(|s| s.human.clone())
            .ok_or_else(|| WakeError::Failed("this table has no human".into()))
    }

    fn log_head(&self) -> u64 {
        self.game.engine.log_head()
    }

    async fn request(&self, viewer: &str, value: Value) -> Result<Response, WakeError> {
        Ok(self.game.engine.request(viewer, command(value)?).await?)
    }

    /// A request whose response's `awaiting` the table takes in.
    async fn observed(&self, viewer: &str, value: Value) -> Result<Response, WakeError> {
        let r = self.request(viewer, value).await?;
        self.table(|s| s.observe(&r));
        Ok(r)
    }

    async fn new_events(&self, viewer: &str, reader: &str) -> Result<Vec<Event>, WakeError> {
        Ok(self.game.engine.new_events(viewer, reader).await?)
    }

    /// Events since `since`, in the DM's view.
    async fn events_since(&self, since: u64) -> Result<Vec<Event>, WakeError> {
        let r = self
            .request("dm", json!({"cmd": "events", "since": since}))
            .await?;
        Ok(match r.result {
            Some(CommandResult::Events { events, .. }) => events,
            _ => Vec::new(),
        })
    }

    /// The DM's view of the state now.
    async fn dm_state(&self) -> Result<Option<State>, WakeError> {
        let r = self.request("dm", json!({"cmd": "get_state"})).await?;
        Ok(match r.result {
            Some(CommandResult::GetState { state }) if matches!(state, State::Dm { .. }) => {
                Some(state)
            }
            _ => None,
        })
    }

    /// The tellable events of `events`, as the table's deaths stand.
    fn tellable(&self, events: &[Event]) -> Vec<Event> {
        self.table(|s| {
            tellable(events, &mut s.deaths)
                .into_iter()
                .cloned()
                .collect()
        })
    }

    /// Plays from `first_scene` until the adventure ends, the human quits, or the run is stopped.
    pub async fn run(
        self: &Arc<Self>,
        first_scene: &str,
        party: Option<&[String]>,
    ) -> Result<RunReport, String> {
        let mut steps = 0;
        let mut failure: Option<String> = None;
        let played = async {
            let loaded = self.dm_tools.load_scene(first_scene, party).await?;
            if !loaded.ok {
                return Err(WakeError::Failed(format!(
                    "the first scene didn't load: {}",
                    loaded.text
                )));
            }
            while !self.ended() {
                steps += 1;
                if steps > self.max_steps {
                    let why = format!("stopped after {} steps", self.max_steps);
                    self.end(&why, Some(StopKind::Stalled));
                    break;
                }
                self.step().await?;
            }
            Ok(())
        };
        if let Err(error) = played.await {
            if stops_the_run(&error) {
                self.end(error.message(), Some(stop_of(&error)));
            } else {
                let why = format!("the loop failed: {}", error.message());
                self.end(&why, Some(StopKind::Crash));
                failure = Some(error.message().to_string());
            }
        }
        // A run that ended in play left its last scene; one a stop cut short didn't.
        if self.table(|s| s.stop.is_none()) {
            self.end_scene();
        }
        // A reaction still in flight has nothing left to react to.
        self.cut_barks().await;
        let ended = self
            .table(|s| s.ended.clone())
            .unwrap_or_else(|| "ended".into());
        // A stopped engine leaves the run's record short; the run says why it stopped.
        let _ = self.game.flush().await;
        self.system(&format!("run ended: {ended}"));
        let stop = self.table(|s| s.stop);
        let text = self.words().ended(&ended, stop.map(words_stop));
        self.show(TableEvent::End { text });
        let logged = self.write_log().await;
        self.dm.close().await;
        for agent in &self.agents {
            agent.close().await;
        }
        // Everything the table showed and wrote is out before the report comes back.
        let delivered = self.game.delivered().await;
        if let Some(failure) = failure {
            return Err(failure);
        }
        logged?;
        delivered?;
        let (fallbacks, human_rejections, fight_lines) =
            self.table(|s| (s.fallbacks, s.human_rejections, s.fight_lines));
        let book = self.book(|b| (b.scenes.clone(), b.passed.clone()));
        Ok(self.st(|st| {
            let scene_times = st
                .scene_times
                .iter()
                .map(|t| {
                    let mut t = t.clone();
                    if t.ended_at.is_none() {
                        t.rounds = rounds_in(&st.fight_rounds, &t.id);
                    }
                    t
                })
                .collect();
            RunReport {
                ended,
                steps,
                scenes: book.0,
                passed_over: book.1,
                fallbacks,
                human_rejections,
                player_turns: st.player_turns.clone(),
                talk_rounds: st.talk_rounds.clone(),
                reactions: st
                    .reactions
                    .iter()
                    .map(|r| r.lock().unwrap_or_else(PoisonError::into_inner).clone())
                    .collect(),
                lift_chances: st.lift_chances.clone(),
                fight: FightCount {
                    rounds: st.fight_rounds.len(),
                    lines: fight_lines,
                },
                stop,
                scene_times,
            }
        }))
    }

    /// The whole session log as the DM sees it, one event per line: what the audit checks. A
    /// log it could not write fails the run, since the audit would have nothing to read.
    async fn write_log(&self) -> Result<(), String> {
        let Some(dir) = &self.run_dir else {
            return Ok(());
        };
        let Ok(events) = self.events_since(0).await else {
            return Ok(());
        };
        let text: String = events
            .iter()
            .map(|e| crate::js::stringify(e) + "\n")
            .collect();
        std::fs::write(dir.join("session-log.jsonl"), text)
            .map_err(|e| format!("could not write the session log: {e}"))
    }

    /// Waits until the seat and the record have everything shown so far; a writer that stopped
    /// stops the run.
    async fn delivered(&self) -> Result<(), WakeError> {
        self.game.delivered().await.map_err(WakeError::Failed)
    }

    /// One decision: whatever the engine waits on next.
    async fn step(self: &Arc<Self>) -> Result<(), WakeError> {
        // A fight that ended or a scene that loaded changes the phase, whoever caused it. Handling
        // one can cause the next, so read until it's quiet.
        loop {
            let events = self.new_events("dm", "watch").await?;
            if events.is_empty() {
                break;
            }
            let last_scene = events
                .iter()
                .rposition(|e| matches!(e.kind, EventKind::SceneLoaded { .. }));
            for (i, event) in events.iter().enumerate() {
                if self.ended() {
                    return Ok(());
                }
                if matches!(event.kind, EventKind::CombatOver { .. }) {
                    self.combat_over(event).await?;
                }
                if let EventKind::SceneLoaded { scene_id, .. } = &event.kind {
                    if Some(i) < last_scene {
                        self.system(&format!("scene {scene_id} left before it opened"));
                    } else {
                        self.scene_loaded(scene_id).await?;
                    }
                }
            }
        }
        if self.ended() {
            return Ok(());
        }
        self.show_situation(None, None).await?;
        let awaiting = self.awaiting();
        // A fight drops the requests the talk before it carried or left pending (party talk §4.4).
        if self.in_combat() {
            self.st(|st| st.carried.clear());
            self.table(|s| s.take_addresses());
        }
        let human = self.table(|s| s.human.clone());
        match awaiting {
            Awaiting::Action { actor, .. } => {
                if Some(&actor) == human.as_ref() {
                    self.human_turn().await
                } else if self.agent(&actor).is_some() {
                    self.player_turn(&actor).await
                } else {
                    Err(WakeError::Failed(format!(
                        "the engine waits on {}, who has no seat at the table",
                        actor.0
                    )))
                }
            }
            Awaiting::Reaction { actor, .. } => {
                if Some(&actor) == human.as_ref() {
                    self.human_reaction().await
                } else if self.agent(&actor).is_some() {
                    self.player_reaction(&actor).await
                } else {
                    Err(WakeError::Failed(format!(
                        "the engine waits on a reaction from {}, who has no seat at the table",
                        actor.0
                    )))
                }
            }
            Awaiting::NoSession => Err(WakeError::Failed("the engine has no session".into())),
            Awaiting::Idle | Awaiting::CombatOver { .. } => self.explore_round().await,
            Awaiting::LevelUp { .. } => Err(WakeError::Failed(
                "a level-up is open: the Rust table plays it from CON-54 PR 3".into(),
            )),
        }
    }

    // --- Scenes ---------------------------------------------------------------------------------

    async fn scene_loaded(self: &Arc<Self>, scene_id: &str) -> Result<(), WakeError> {
        // A scene the run passes over never loads (`DmTools::load_scene` loads the next instead).
        if self.scene_choices.contains_key(scene_id) {
            self.end(&format!("the run stops before {scene_id}"), None);
            return Ok(());
        }
        // The DM's tools follow the scene the table is in, whoever loaded it.
        self.dm_tools.scene_heard(scene_id);
        let first = self.book(|b| b.scenes.is_empty());
        // The scene is left with someone still waiting for the floor (decision 0050).
        let left_waiting = self.st(|st| {
            let carried: Vec<Handle> = st.carried.iter().map(|(h, _)| h.clone()).collect();
            let left = st.scene_times.last_mut()?;
            if left.ended_at.is_some() || carried.is_empty() {
                return None;
            }
            left.left_waiting = Some(carried.clone());
            Some((left.id.clone(), carried))
        });
        if let Some((id, handles)) = left_waiting {
            for handle in handles {
                self.log(
                    RecordKind::Hand,
                    &format!("left {id} still waiting for the floor"),
                    &handle.0,
                    About::default(),
                );
            }
        }
        self.end_scene();
        self.book(|b| b.scenes.push(scene_id.into()));
        self.st(|st| {
            st.scene_times.push(SceneTime {
                id: scene_id.into(),
                started_at: now(),
                ended_at: None,
                rounds: 0,
                left_waiting: None,
            });
        });
        self.system(&format!("scene {scene_id}"));
        if !first {
            self.close_scene().await?;
        }
        if self.ended() {
            return Ok(());
        }
        let passed = self.book(|b| std::mem::take(&mut b.passed_since));
        self.open_scene(scene_id, &passed, first).await
    }

    /// The DM opens a loaded scene; `passed`: the scenes the run passed over on the way.
    async fn open_scene(
        self: &Arc<Self>,
        scene_id: &str,
        passed: &[String],
        first: bool,
    ) -> Result<(), WakeError> {
        // The opening continues from the DM's last words on the way here (M10 P1).
        let last = if first {
            None
        } else {
            self.dm_tools.last_line()
        };
        self.dm_tools.clear_last_line();
        let mut lines = Vec::new();
        if let Some(last) = last {
            lines.push(format!("Your last words to the table, on the way here: \"{last}\" Continue from them; don't tell the way here again."));
        }
        if !passed.is_empty() {
            lines.push(format!("This run passes over {}: the party went through on the way here, and nothing in it happened at the table. Bridge it in a sentence at most, without its checks or what they would find.", passed.join(", ")));
        }
        lines.push(format!("Scene {scene_id} is loaded. Open it for the table: what the characters see and hear as they arrive."));
        self.wake_dm(DmWake::SceneOpen, None, &lines).await?;
        self.settle().await
    }

    /// The scene being played is over: its end time and its fight rounds.
    fn end_scene(&self) {
        self.st(|st| {
            let rounds = st
                .scene_times
                .last()
                .map(|s| rounds_in(&st.fight_rounds, &s.id));
            if let Some(scene) = st.scene_times.last_mut().filter(|s| s.ended_at.is_none()) {
                scene.ended_at = Some(now());
                scene.rounds = rounds.unwrap_or(0);
            }
        });
    }

    /// A scene ended: each agent sums it up and starts its next session from that (AGT-6).
    async fn close_scene(self: &Arc<Self>) -> Result<(), WakeError> {
        if self.ended() {
            return Ok(());
        }
        let ask = "The scene is over. Sum it up for yourself in a few sentences of fiction: what happened, who you met, what you promised or suspect.";
        let mut briefings = Vec::new();
        for agent in &self.agents {
            briefings.push(self.player_briefing(agent.handle(), &[ask]).await?);
        }
        self.table(|s| s.collect());
        let wakes = self.agents.iter().zip(&briefings).map(|(agent, briefing)| {
            self.wake_player(agent.clone(), PlayerWake::Summary, briefing, None)
        });
        let summaries = futures_util::future::join_all(wakes).await;
        self.game.commit().await?;
        for (agent, summary) in self.agents.iter().zip(summaries) {
            let summary = summary?.text().unwrap_or("").to_string();
            if !summary.is_empty() {
                let h = &agent.handle().0;
                self.table(|s| {
                    s.transcript.add(Entry::new(
                        h,
                        &format!("notes:{h}"),
                        RecordKind::Note,
                        &format!("summary: {summary}"),
                    ))
                });
            }
            agent.new_scene(&summary).await;
        }
        let dm_summary = self.wake_dm(DmWake::Summary, None, &[ask.into()]).await?;
        let dm_summary = dm_summary.unwrap_or_default();
        if !dm_summary.is_empty() {
            self.table(|s| {
                s.transcript.add(Entry::new(
                    "dm",
                    "memory:dm",
                    RecordKind::Memory,
                    &format!("summary: {dm_summary}"),
                ))
            });
        }
        self.dm.new_scene(&dm_summary).await;
        Ok(())
    }

    // --- Waking agents --------------------------------------------------------------------------

    /// What an AI player hears before a wake: lines said to it, then events projected for it.
    async fn player_briefing(&self, handle: &Handle, lines: &[&str]) -> Result<String, WakeError> {
        let heard = self.table(|s| s.drain_inbox(&handle.0));
        let events = self.new_events(&handle.0, &handle.0).await?;
        let events = self.tellable(&events);
        let mut out: Vec<String> = Vec::new();
        if !heard.is_empty() {
            out.push("What you heard:".into());
            out.extend(heard);
        }
        if !events.is_empty() {
            out.push("What happened:".into());
            out.extend(events.iter().map(event_line));
        }
        out.extend(lines.iter().map(|l| l.to_string()));
        Ok(out.join("\n"))
    }

    /// Wakes an AI player, with its own tools unless `tools` says otherwise. A model error or
    /// timeout makes the decision fall back; a plan limit stops the run.
    async fn wake_player(
        &self,
        agent: Arc<dyn PlayerAgent>,
        wake: PlayerWake,
        briefing: &str,
        tools: Option<Arc<PlayerTools>>,
    ) -> Result<Woke, WakeError> {
        let handle = agent.handle().clone();
        self.st(|st| st.busy.insert(handle.clone()));
        self.quiet(&handle).await;
        self.table(|s| s.record_input(&handle.0, briefing, false));
        let on = match self.language() {
            Language::En => format!("{} is thinking", handle.0),
            _ => words::Ui(Language::Ru).thinking(&self.table(|s| s.names.person(&handle.0))),
        };
        self.wait_for(&on).await;
        self.st(|st| st.failed_wake.remove(&handle.0));
        let tools = tools.unwrap_or_else(|| self.tools[&handle].clone());
        let answer = agent.wake(wake, briefing, &tools).await;
        self.waited(&on).await;
        self.st(|st| st.busy.remove(&handle));
        match answer {
            Ok(said) => {
                self.online();
                Ok(Woke::Said(said))
            }
            Err(error) if stops_the_run(&error) => Err(error),
            Err(error) => {
                self.offline(&error);
                let timeout = matches!(error, WakeError::Timeout(_));
                self.st(|st| {
                    let cause = if timeout {
                        FallbackCause::Timeout
                    } else {
                        FallbackCause::Error
                    };
                    st.failed_wake.insert(handle.0.clone(), cause)
                });
                let why = if timeout {
                    "timed out".to_string()
                } else {
                    format!("failed: {}", error.message())
                };
                self.log(
                    RecordKind::Error,
                    &format!("{} ({}) {why}", handle.0, wake.name()),
                    &handle.0,
                    About::default(),
                );
                Ok(Woke::Failed)
            }
        }
    }

    /// Wakes the DM, then answers a surrender it offered.
    async fn wake_dm(
        self: &Arc<Self>,
        wake: DmWake,
        events: Option<Vec<Event>>,
        lines: &[String],
    ) -> Result<Option<String>, WakeError> {
        let said = self.wake_dm_once(wake, events, lines).await?;
        // A surrender the DM offered is answered at once (AGT-30).
        let offered =
            self.table(|s| s.surrender.as_ref().is_some_and(|o| !o.words) && s.ended.is_none());
        if offered {
            self.answer_surrender().await?;
        }
        if self.table(|s| s.road.is_some() && s.ended.is_none()) {
            return Err(WakeError::Failed(
                "the DM proposed a road step: the Rust table plays it from CON-54 PR 3".into(),
            ));
        }
        Ok(said)
    }

    /// Wakes the DM with what it heard, the events it hasn't been told (or `events`), and the ask.
    async fn wake_dm_once(
        &self,
        wake: DmWake,
        events: Option<Vec<Event>>,
        lines: &[String],
    ) -> Result<Option<String>, WakeError> {
        self.table(|s| {
            s.reset_retries("dm");
            s.dm_wake = Some(wake);
            s.wake_narrated = false;
        });
        self.dm_tools.start_wake();
        self.st(|st| st.dm_wake_failed = false);
        let heard = self.table(|s| s.drain_dm_inbox());
        let told = match events {
            Some(told) => told,
            None => {
                let new = self.new_events("dm", "brief").await?;
                let new = self.tellable(&new);
                let mut told = self.st(|st| std::mem::take(&mut st.dm_backlog));
                told.extend(new);
                told
            }
        };
        let facts = if matches!(wake, DmWake::Narrate | DmWake::CombatOver) {
            let mut facts = self.reach_line().await;
            facts.push(moved_line(&told));
            facts
        } else {
            Vec::new()
        };
        let mut briefing: Vec<String> = Vec::new();
        if !heard.is_empty() {
            briefing.push("What the table said:".into());
            briefing.extend(heard);
        }
        if !told.is_empty() {
            briefing.push("What happened:".into());
            briefing.extend(told.iter().map(event_line));
        }
        briefing.extend(lines.iter().cloned());
        let _ = HELD_OPENING;
        briefing.extend(facts);
        let briefing = briefing.join("\n");
        let on = words::Ui(self.language()).dm_thinking().to_string();
        self.wait_for(&on).await;
        let said = self.dm.wake(wake, &briefing, &self.dm_tools).await;
        self.waited(&on).await;
        let result = match said {
            Ok(said) => {
                self.online();
                if self.table(|s| s.exhausted("dm")) {
                    self.table(|s| {
                        s.fallbacks += 1;
                        let about = About {
                            cause: Some(FallbackCause::Retries),
                            wake: Some(wake),
                            narrated: Some(s.wake_narrated),
                            ..About::default()
                        };
                        let text = format!(
                            "the DM's retries ran out ({}); the engine lines stand alone",
                            crate::agents::dm_wake_name(wake)
                        );
                        s.log(RecordKind::Fallback, &text, "dm", about);
                    });
                }
                Ok(said)
            }
            Err(error) if stops_the_run(&error) => Err(error),
            Err(error) => {
                self.offline(&error);
                let name = crate::agents::dm_wake_name(wake);
                let timeout = matches!(error, WakeError::Timeout(_));
                let narrated = self.table(|s| s.wake_narrated);
                let why = if timeout {
                    "timed out".to_string()
                } else {
                    format!("failed: {}", error.message())
                };
                let about = |cause| About {
                    cause,
                    wake: Some(wake),
                    narrated: Some(narrated),
                    ..About::default()
                };
                self.log(
                    RecordKind::Error,
                    &format!("dm ({name}) {why}"),
                    "dm",
                    about(None),
                );
                self.st(|st| st.dm_wake_failed = true);
                // A wake cut after its narration was shown was not skipped (AGT-97).
                let cut = timeout && narrated;
                let exhausted = self.table(|s| {
                    if !cut {
                        s.fallbacks += 1;
                    }
                    s.exhausted("dm")
                });
                let cause = if cut {
                    FallbackCause::CutAfterNarration
                } else if exhausted {
                    FallbackCause::Retries
                } else if timeout {
                    FallbackCause::Timeout
                } else {
                    FallbackCause::Error
                };
                let what = if cut {
                    format!("the DM's {name} ran out of time after its narration")
                } else if wake == DmWake::Pick && self.dm_tools.picked() {
                    "the DM picked a road card but ran out of time before opening it; the card shows alone".into()
                } else {
                    format!("the DM's {name} is skipped; the engine lines stand alone")
                };
                self.log(RecordKind::Fallback, &what, "dm", about(Some(cause)));
                Ok(None)
            }
        };
        self.table(|s| s.dm_wake = None);
        result
    }

    /// The adjacency line from the DM's state now; none when the state can't be read.
    async fn reach_line(&self) -> Vec<String> {
        let Ok(r) = self.request("dm", json!({"cmd": "get_state"})).await else {
            return Vec::new();
        };
        let state = match &r.result {
            Some(CommandResult::GetState { state }) => crate::tools::value(state),
            _ => Value::Null,
        };
        adjacency_line(&state).into_iter().collect()
    }

    /// A model wake came back: the connection is there.
    fn online(&self) {
        self.st(|st| st.offline_wakes = 0);
    }

    /// A model wake failed: one that lost the connection counts toward the `offline` stop.
    fn offline(&self, error: &WakeError) {
        if !matches!(error, WakeError::Lost(_)) {
            return;
        }
        let n = self.st(|st| {
            st.offline_wakes += 1;
            st.offline_wakes
        });
        if n >= OFFLINE_WAKES {
            let why = format!("{n} model wakes in a row lost the connection to the API");
            self.end(&why, Some(StopKind::Offline));
        }
    }

    /// Tells the seat a model wake started.
    async fn wait_for(&self, on: &str) {
        self.st(|st| st.waiting_on.push(on.into()));
        if let Some(seat) = &self.seat {
            seat.busy(Some(on.into())).await;
        }
    }

    /// Tells the seat a model wake ended: the newest one still in flight is shown.
    async fn waited(&self, on: &str) {
        let newest = self.st(|st| {
            if let Some(at) = st.waiting_on.iter().rposition(|w| w == on) {
                st.waiting_on.remove(at);
            }
            st.waiting_on.last().cloned()
        });
        if let Some(seat) = &self.seat {
            seat.busy(newest).await;
        }
    }

    /// The causes of a seat's fallback (TS `causeOf`).
    fn cause_of(&self, seat: &str) -> FallbackCause {
        if self.table(|s| s.exhausted(seat)) {
            return FallbackCause::Retries;
        }
        self.st(|st| st.failed_wake.get(seat).copied())
            .unwrap_or(FallbackCause::Unanswered)
    }

    /// Shows the human what is left to see, unless a fight is running.
    async fn settle(&self) -> Result<(), WakeError> {
        if !self.in_combat() {
            self.game.flush().await?;
        }
        Ok(())
    }
}

/// The combat rounds fought in a scene, from the round keys (`fight:scene:round`).
fn rounds_in(rounds: &[String], scene: &str) -> usize {
    rounds
        .iter()
        .filter(|key| key.split(':').nth(1) == Some(scene))
        .count()
}

/// A stop as the seat's words name it.
fn words_stop(stop: StopKind) -> words::StopKind {
    serde_json::to_value(stop)
        .ok()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or(words::StopKind::Crash)
}

/// A hand's kind as the report writes it.
fn hand_kind(hand: &Hand) -> String {
    crate::tools::value(hand)["kind"]
        .as_str()
        .unwrap_or("")
        .to_string()
}
