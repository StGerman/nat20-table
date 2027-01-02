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
//! The living world's road, cards, nights, pay and level-ups are in `road`.

#[cfg(test)]
mod bring_tests;
#[cfg(test)]
mod called_tests;
#[cfg(test)]
mod company_tests;
mod driven;
#[cfg(test)]
mod driven_tests;
mod fight;
#[cfg(test)]
mod hand_off_tests;
mod human;
mod keep;
#[cfg(test)]
mod keep_tests;
mod lost_turns;
#[cfg(test)]
mod mark_tests;
#[cfg(test)]
mod morning_tests;
mod place;
#[cfg(test)]
mod revealed_tests;
mod road;
mod suggested;
#[cfg(test)]
mod suggested_tests;
mod talk;
#[cfg(test)]
mod terms_tests;

pub use lost_turns::{DrivenSeat, DrivenTurns};
pub use road::{SuggestedCards, cut_at_word, read_suggested, road_card_ahead};

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use nat20_api_contract::{
    Awaiting, Command, CommandResult, Event, EventKind, Handle, Response, RollKind, RollView, State,
};
use nat20_seat_contract::{Choice, Language, SeatUnavailable, SeatUse, StoryLeft, TableEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::agents::{DmAgent, PlayerAgent, PlayerWake, Seat, WakeError, dm_wake_lands};
use crate::briefing::{BriefingLine, data, render};
use crate::floor::Hand;
use crate::reactions::TriggerKind;
use crate::save::SceneSave;
use crate::seat::Waits;
use crate::seat_lines::{event_line, told_line};
use crate::state::{About, GameState, StopKind};
use crate::suggest::Suggester;
use crate::tools::{BEEN_HERE, DmTools, PlayerTools, ScenePasses, TextSceneTerms};
use crate::transcript::{DmWake, Entry, FallbackCause, RecordKind, scene_line};
use crate::view::tellable;
use crate::words;

/// How long another wake of a player waits for its reaction in flight (R1 spec §6).
pub const REACTION_GRACE: Duration = Duration::from_millis(5_000);
/// A reaction slower than this has missed its moment (R1 spec §5).
pub const BARK_TIMEOUT: Duration = Duration::from_millis(8_000);
/// Model wakes in a row that lost the connection before the run stops as `offline`.
const OFFLINE_WAKES: u32 = 3;
/// One seat's model wakes failing in a row stop the run (AGT-192): a request the model refuses
/// every time is refused again on the next turn, and each fallback is one more turn of nothing.
const FAILED_WAKES: u32 = 5;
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
    /// What the pack's road asks of the Narrator.
    pub road: crate::tools::Road,
    /// Scenes that offer a Short Rest.
    pub rests: HashSet<String>,
    /// The pack's `stat_blocks` list (AGT-24).
    pub stat_blocks: Vec<crate::pack::adventure::StatBlock>,
    /// The engine's own creatures, which the DM may bring in too (AGT-223).
    pub bestiary: Vec<nat20_api_contract::BestiaryEntry>,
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
    /// Explore rounds in a row with no engine event, or combat rounds in a row in which nothing
    /// moved the fight on (AGT-192), before an all-AI run stops as `stalled`; 0: never. A human's
    /// table is never stopped for them (AGT-207).
    pub stall_rounds: u32,
    /// The run's folder: `session-log.jsonl` is written there at the end.
    pub run_dir: Option<PathBuf>,
    /// The living world's campaign (AGT-80), when the run plays one.
    pub campaign: Option<CampaignLoop>,
    /// Each scene's place record and its pictures, by scene id (CON-26, AGT-159): told with the
    /// human's `situation` once the scene opens, its picture picked then. None by default.
    pub pictures: indexmap::IndexMap<String, crate::pack::pick::ScenePictures>,
    /// The world's baked party map (MAP-40): sent to the human's seat with its situation.
    pub map: Option<crate::seat_map::MapSource>,
    /// The world's chapter drawings (MAP-52): the drawing a new place's chapter page opens with.
    pub chapter: Option<crate::pack::chapter::ChapterBook>,
    /// Seats a made hero takes (CON-92), sent with every scene load that does not carry them.
    pub cast: Vec<nat20_api_contract::CastSeat>,
    /// How a pack seated by role seats its company (rule S3 of
    /// `docs/design/prologue-party-and-handoff-design.md`); none for any other pack.
    pub seating: Option<crate::pack::company::Seating>,
    /// The Narrator's line of the route in such a pack (rule S9), told with every scene's
    /// opening.
    pub route_line: Option<String>,
    /// The Narrator's line of the saved party's dead, whose seats are empty (API-122), told
    /// with every scene's opening.
    pub fallen_line: Option<String>,
    /// The adventure that follows this one at the same table, when one does (rule H3).
    pub then: Option<Then>,
    /// Whether a level the human's character has the experience for is offered before the first
    /// scene opens (rule H5): a made hero's own party comes to an adventure with what it earned.
    pub level_up_first: bool,
    /// Who suggests three moves to the human at an open question (AGT-181); nobody by default.
    pub suggester: Option<Suggester>,
    /// Whether the table is saved into the run's folder after every beat (CON-146).
    pub saves: bool,
    /// The run goes on from the start of this scene of a story (CON-149); a new story, or one
    /// [`TableLoop::take_back`] puts back, when absent.
    pub again: Option<Box<SceneSave>>,
}

/// Why the adventure that follows does not open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoNext {
    /// The party could not be saved: its file stays as it was.
    NotSaved(String),
    /// The next adventure does not take the party: its file stays as it was.
    NotTaken(String),
}

/// What must hold before the seat is told that another adventure follows: the party saved, and
/// the next adventure's first scene standing it.
pub type Ready =
    Arc<dyn Fn() -> futures_util::future::BoxFuture<'static, Result<(), NoNext>> + Send + Sync>;

/// The adventure that follows this one at the same table (rule H3 of
/// `docs/design/prologue-party-and-handoff-design.md`).
#[derive(Clone)]
pub struct Then {
    /// Its title, in the run's language.
    pub title: String,
    /// Asked once, when this adventure ended as rule H3 says.
    pub ready: Ready,
}

/// What runs after each night (TS `onNight`): a save, a progress line.
pub type OnNight = Arc<dyn Fn() -> futures_util::future::BoxFuture<'static, ()> + Send + Sync>;

/// A living world's campaign (TS `CampaignLoop`, AGT-80).
#[derive(Clone)]
pub struct CampaignLoop {
    /// The party that joins the caravan.
    pub party: Vec<Handle>,
    /// The pack's last day on its own clock: the run ends once it is over.
    pub day_limit: Option<i64>,
    /// What runs after each night.
    pub on_night: Option<OnNight>,
    /// The party is kept for the next contract: the end card says so.
    pub keeps_party: bool,
    /// The pack's first day on its own clock, when the world's clock can't be read.
    pub start_day: Option<i64>,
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
            road: crate::tools::Road::default(),
            rests: HashSet::new(),
            stat_blocks: Vec::new(),
            bestiary: Vec::new(),
            text_scenes: HashMap::new(),
            max_steps: 5000,
            situation: false,
            names: HashMap::new(),
            reaction_grace: REACTION_GRACE,
            bark_timeout: BARK_TIMEOUT,
            stall_rounds: 0,
            run_dir: None,
            campaign: None,
            pictures: indexmap::IndexMap::new(),
            map: None,
            chapter: None,
            cast: Vec::new(),
            seating: None,
            route_line: None,
            fallen_line: None,
            then: None,
            level_up_first: false,
            suggester: None,
            saves: false,
            again: None,
        }
    }
}

/// One scene as the run played it (TS `SceneTime`).
#[derive(Debug, Clone, Serialize, Deserialize)]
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
#[derive(Debug, Clone, Serialize, Deserialize)]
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
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TalkRound {
    /// The AI players named, who had the floor first.
    pub named: Vec<Handle>,
    /// What each other AI player answered its hand wake with.
    pub hands: HashMap<Handle, String>,
    /// Floor wakes in the round.
    pub floor_wakes: u32,
    /// Raised hands whose line the table heard as it came, with no floor wake (decision 0167).
    pub hand_lines: u32,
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
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerTurn {
    /// The player.
    pub handle: Handle,
    /// From its first wake to the end of its last.
    pub wall_ms: u64,
    /// Its wakes, the nudge included.
    pub wakes: u32,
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
    /// The turns whose body was not its owner's, when there were any (AGT-199).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driven_turns: Option<DrivenTurns>,
    // DEPRECATED(AGT-178): goes with the talk floor (N14 narrowed by Stas, 2026-12-11).
    /// Each talk round out of combat.
    pub talk_rounds: Vec<TalkRound>,
    // DEPRECATED(AGT-179): goes with the reactions in the loop (N14 narrowed by Stas, 2026-12-11).
    /// Each fight trigger the AI players were woken to react to.
    pub reactions: Vec<FightReaction>,
    /// Which stop ended the run early.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<StopKind>,
    /// The title of the adventure that follows at the same table, when one does (rule H3 of the
    /// prologue party design).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub then: Option<String>,
    /// The DM's suggested cards at a living world's end (AGT-91).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_cards: Option<SuggestedCards>,
    /// The contract's days on the world clock.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_days: Option<CampaignDays>,
    /// Each scene played.
    pub scene_times: Vec<SceneTime>,
}

/// The contract's first and last day on the world clock.
#[derive(Debug, Clone, Serialize)]
pub struct CampaignDays {
    /// The first.
    pub start: i64,
    /// The last, when the run has a day limit.
    pub last: Option<i64>,
}

/// How far the journey's end has come (B7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum JourneyEnd {
    /// The human has one last turn at the destination.
    LastTurn,
    /// That turn is over: the journey closes once nothing holds the table.
    Closing,
}

/// A loaded scene held until the road card met on the way is settled (AGT-100).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenLater {
    scene_id: String,
    pay_next: bool,
    passed: Vec<String>,
    first: bool,
}

/// The own move proposed on the card on the table (decision 0079).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct OwnMove {
    card: Option<String>,
    actor: Handle,
    words: Option<String>,
    skill: Option<String>,
    success: Option<String>,
}

/// The own moves that fell on one card.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Falls {
    card: String,
    moves: Vec<Fall>,
}

/// One own move that fell.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Fall {
    actor: String,
    words: Option<String>,
    skill: Option<String>,
    success: Option<String>,
    rolled: bool,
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
    /// The turn's own list.
    top: Vec<Choice>,
    /// The follow-up picks open over `top`, the one on screen last: `back` leaves one at a time.
    picks: Vec<human::OpenPick>,
    last_options: Option<human::Listed>,
    /// Who laid the human hero's Grappled, Frightened and Charmed conditions, from its sheet
    /// as the list last read it: a refusal names them (CON-72).
    hero_sources: Vec<nat20_api_contract::ConditionSource>,
    /// What the seat has said the hero learned of others in this scene, by a feature of their
    /// own (CON-113).
    revealed_told: Vec<nat20_api_contract::Revealed>,
    /// Whether the hero's Divine Sense was on when the seat last said what they learned (ENG-76).
    senses_told: bool,
    suggest_off: bool,
    list_data: ListData,
    dm_backlog: Vec<Event>,
    player_turns: Vec<PlayerTurn>,
    talk_rounds: Vec<TalkRound>,
    carried: Vec<(Handle, Vec<Handle>)>,
    /// The AI players who have had no floor since the night (API-111).
    slept: HashSet<Handle>,
    busy: HashSet<Handle>,
    reactions: Vec<Arc<Mutex<FightReaction>>>,
    reacted_in: Option<String>,
    fight_rounds: Vec<String>,
    fights_over: i64,
    doer: Option<Handle>,
    /// A held creature's turn that is under way (AGT-199).
    open_turn: Option<driven::OpenTurn>,
    /// The driven turns so far, for the report.
    lost_turns: lost_turns::LostTurns,
    quiet_rounds: u32,
    still_rounds: u32,
    /// The count of still rounds at which the DM was last asked whether the fight is at a truce
    /// (AGT-193); 0: not in this stretch.
    truce_asked: u32,
    failed_in_a_row: HashMap<String, u32>,
    explore_rounds: u64,
    offline_wakes: u32,
    failed_wake: HashMap<String, FallbackCause>,
    dm_wake_failed: bool,
    scene_times: Vec<SceneTime>,
    /// The scene now loading starts again: it opens as a story's first does.
    starts_again: bool,
    fight_names_seen: Vec<String>,
    waiting_on: Vec<Wait>,
    card_list: Option<TableEvent>,
    journey_end: Option<JourneyEnd>,
    settled_later: Option<Event>,
    arrival_opened: bool,
    open_later: Option<OpenLater>,
    /// Who is here in the variant the engine rolled for the scene loaded last (API-98).
    who_stands: Option<String>,
    /// The same, from the scene's opening until a DM wake that was told it has ended well.
    who_untold: Option<String>,
    framed: Option<String>,
    first_day: Option<i64>,
    last_day: Option<i64>,
    start_xp: Option<i64>,
    own_move: Option<OwnMove>,
    falls: Option<Falls>,
    fell_settled: Option<BriefingLine>,
    fell_line: Option<(String, bool)>,
    card_asked: HashMap<String, u64>,
    level_choice: Option<nat20_api_contract::LevelUpChoice>,
    places: place::PlaceBook,
}

impl LoopState {
    /// Each scene played, the one still running with its rounds so far.
    fn played_scenes(&self) -> Vec<SceneTime> {
        let timed = |t: &SceneTime| {
            let mut t = t.clone();
            if t.ended_at.is_none() {
                t.rounds = rounds_in(&self.fight_rounds, &t.id);
            }
            t
        };
        self.scene_times.iter().map(timed).collect()
    }
}

/// The unavailable options and uses left of the human's last listing (AGT-140).
#[derive(Default, Clone, Serialize, Deserialize)]
struct ListData {
    unavailable: Option<Vec<SeatUnavailable>>,
    uses: Option<Vec<SeatUse>>,
}

/// One model wake in flight, as the seat is told of it.
struct Wait {
    /// The companion's handle, or `dm` for the Narrator.
    who: String,
    /// Whether the story is waiting for what comes of it.
    lands: bool,
    /// The line that says so.
    on: String,
}

/// Everyone in `waiting`, and the newest whose words or deed the story is waiting for: its line is
/// the one shown, or the newest wait's when nobody's lands.
fn waits_of(waiting: &[Wait]) -> Waits {
    let lands = waiting.iter().rfind(|w| w.lands);
    let mut who: Vec<String> = Vec::new();
    for wait in waiting {
        if !who.contains(&wait.who) {
            who.push(wait.who.clone());
        }
    }
    Waits {
        on: lands.or(waiting.last()).map(|w| w.on.clone()),
        who,
        lands: lands.map(|w| w.who.clone()),
    }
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
    campaign: Option<CampaignLoop>,
    pictures: indexmap::IndexMap<String, crate::pack::pick::ScenePictures>,
    map: Option<crate::seat_map::MapSource>,
    chapter: Option<crate::pack::chapter::ChapterBook>,
    /// The Narrator's line of the route in a pack seated by role (rule S9).
    route_line: Option<String>,
    /// The Narrator's line of the saved party's dead (API-122).
    fallen_line: Option<String>,
    then: Option<Then>,
    level_up_first: bool,
    /// The seat a made hero sits in, when the table has one (CON-92).
    hero_seat: Option<Handle>,
    suggester: Option<Suggester>,
    saves: bool,
    /// Taken when the run begins.
    again: Mutex<Option<Box<SceneSave>>>,
    /// The loop's steps so far.
    steps: AtomicU64,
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

/// How a failed wake is told in the record: `timed out` or `failed: <why>`.
fn failed_why(error: &WakeError) -> String {
    match error {
        WakeError::Timeout(_) => "timed out".into(),
        _ => format!("failed: {}", error.message()),
    }
}

/// The fallback cause of a failed wake: its timeout, or its error.
fn wake_cause(error: &WakeError) -> FallbackCause {
    match error {
        WakeError::Timeout(_) => FallbackCause::Timeout,
        _ => FallbackCause::Error,
    }
}

/// An event's seq as a signed number, against the table's "told up to" marks.
fn seq(event: &Event) -> i64 {
    i64::try_from(event.seq).unwrap_or(i64::MAX)
}

/// What an event does to a fight's count of still rounds (AGT-192).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stillness {
    /// A new round started.
    Round,
    /// The fight moved on: an attack, a save, a check, damage or healing, or a fight began or
    /// ended. Death saves, initiative and recharge dice roll whatever the others do.
    Moved,
    /// Neither: a turn's bookkeeping, a move, an option that rolls nothing.
    Neither,
}

fn stillness(kind: &EventKind) -> Stillness {
    let rolled = |roll: &RollView| match roll {
        RollView::Full { kind, .. } | RollView::Player { kind, .. } => !matches!(
            kind,
            RollKind::DeathSave
                | RollKind::Initiative
                | RollKind::Table
                | RollKind::Recharge
                | RollKind::ItemRecharge
                | RollKind::LastCharge
        ),
    };
    match kind {
        EventKind::Round { .. } => Stillness::Round,
        EventKind::Roll { roll } if rolled(roll) => Stillness::Moved,
        EventKind::DamageTaken { .. }
        | EventKind::Healed { .. }
        | EventKind::CombatStarted { .. }
        | EventKind::CombatOver { .. } => Stillness::Moved,
        _ => Stillness::Neither,
    }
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
pub fn moved_line(events: &[Event]) -> BriefingLine {
    let mut movers: Vec<String> = Vec::new();
    let mut shoved: Vec<String> = Vec::new();
    for e in events {
        if let EventKind::Moved {
            actor,
            forced: Some(true),
            ..
        } = &e.kind
        {
            shoved.push(actor.0.clone());
            continue;
        }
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
    shoved.dedup();
    match (shoved.is_empty(), movers.is_empty()) {
        (true, true) => BriefingLine::NobodyMoved,
        (true, false) => BriefingLine::Moved { movers },
        (false, true) => BriefingLine::Shoved { shoved },
        (false, false) => BriefingLine::ShovedAndMoved { shoved, movers },
    }
}

/// Who stands within reach of whom, from the DM's state (TS `adjacencyLine`).
pub fn adjacency_line(state: &Value) -> Option<BriefingLine> {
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
        BriefingLine::NobodyInReach
    } else {
        BriefingLine::InReach {
            pairs: pairs.join("; "),
        }
    })
}

/// What a `table_turn` wake adds while someone still waits for the floor (decision 0050).
fn waiting_line(carried: &[(Handle, Vec<Handle>)]) -> Option<BriefingLine> {
    let who: Vec<String> = carried
        .iter()
        .map(|(handle, from)| {
            let from: Vec<&str> = from.iter().map(|h| h.0.as_str()).collect();
            format!("{} (spoken to by {})", handle.0, from.join(", "))
        })
        .collect();
    (!who.is_empty()).then(|| BriefingLine::WaitingForFloor {
        who: who.join("; "),
    })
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
            road: options.road,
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
            bestiary: options.bestiary,
            text_scenes: options.text_scenes,
        };
        let dm_tools = Arc::new(
            DmTools::new(game.clone(), Some(passes))
                .with_cast(options.cast)
                .with_seating(options.seating),
        );
        let hero_seat = dm_tools.hero_seat();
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
            campaign: options.campaign,
            pictures: options.pictures,
            map: options.map,
            chapter: options.chapter,
            route_line: options.route_line,
            fallen_line: options.fallen_line,
            then: options.then,
            level_up_first: options.level_up_first,
            hero_seat,
            suggester: options.suggester,
            saves: options.saves,
            again: Mutex::new(options.again),
            steps: AtomicU64::new(0),
            book,
            st: Mutex::new(LoopState::default()),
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

    /// Counts a fallback of `who`'s and logs it with its cause.
    fn fell_back(&self, cause: FallbackCause, line: &str, who: &str) {
        self.table(|s| {
            s.fallbacks += 1;
            let about = About {
                cause: Some(cause),
                ..About::default()
            };
            s.log(RecordKind::Fallback, line, who, about);
        });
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

    /// Ends the run at its next decision; the first reason stands.
    pub fn end(&self, reason: &str, stop: Option<StopKind>) {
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

    /// Whether the run got going: its first scene loaded and, on a campaign, the campaign started.
    /// A run that never did has nothing of its own to save over a saved party.
    pub fn started(&self) -> bool {
        let campaign = self.campaign.is_some();
        self.st(|st| !st.scene_times.is_empty() && (!campaign || st.first_day.is_some()))
    }

    /// Loads the first scene and starts the campaign, when there is one; a story that goes on
    /// from a scene's start then stands in that scene. A table taken back from a
    /// save is past this.
    pub(crate) async fn begin(
        &self,
        first_scene: &str,
        party: Option<&[String]>,
    ) -> Result<(), WakeError> {
        if self.steps.load(Ordering::SeqCst) > 0 {
            return Ok(());
        }
        let loaded = self.dm_tools.load_scene(first_scene, party).await?;
        if !loaded.ok {
            return Err(WakeError::Failed(format!(
                "the first scene didn't load: {}",
                loaded.text
            )));
        }
        self.start_campaign().await?;
        let again = self
            .again
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        match again {
            Some(again) => self.stand_again(*again).await,
            None => Ok(()),
        }
    }

    /// The title of the adventure that follows, once this one ended as rule H3 asks and the party
    /// is saved for it; or the seat's line that says why it does not open. Neither when none
    /// follows.
    async fn follows(&self, played: bool) -> (Option<String>, Option<String>) {
        let Some(then) = self.then.as_ref().filter(|_| played) else {
            return (None, None);
        };
        match self.dm_tools.goes_on().await {
            Ok(true) => {}
            Ok(false) => return (None, None),
            Err(why) => {
                self.system(&format!("{} does not follow: {why}", then.title));
                return (None, None);
            }
        }
        let (why, sorry) = match (then.ready)().await {
            Ok(()) => {
                self.system(&format!("{} follows at this table", then.title));
                return (Some(then.title.clone()), None);
            }
            Err(NoNext::NotSaved(why) | NoNext::NotTaken(why)) => {
                (why, self.words().next_not_saved(&then.title))
            }
        };
        let line = format!("{} does not follow: {why}", then.title);
        self.log(RecordKind::Error, &line, "table", About::default());
        (None, Some(sorry))
    }

    /// Plays from `first_scene`, or from where [`TableLoop::take_back`] put the table, until the
    /// adventure ends, the human quits, or the run is stopped.
    pub async fn run(
        self: &Arc<Self>,
        first_scene: &str,
        party: Option<&[String]>,
    ) -> Result<RunReport, String> {
        let mut failure: Option<String> = None;
        let played = async {
            self.begin(first_scene, party).await?;
            while !self.ended() {
                let steps = self.steps.fetch_add(1, Ordering::SeqCst) + 1;
                if steps > self.max_steps {
                    let why = format!("stopped after {} steps", self.max_steps);
                    self.end(&why, Some(StopKind::Stalled));
                    break;
                }
                self.step().await?;
                self.keep().await?;
            }
            Ok(())
        };
        if let Err(error) = self.with_moves_ahead(played).await {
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
        // A living world that ended in play: the DM suggests up to two cards for later (AGT-91).
        let suggested_cards =
            if self.campaign.is_some() && self.table(|s| s.stop.is_none()) && failure.is_none() {
                self.suggest_cards().await
            } else {
                None
            };
        // A stopped engine leaves the run's record short; the run says why it stopped.
        let _ = self.game.flush().await;
        self.system(&format!("run ended: {ended}"));
        let stop = self.table(|s| s.stop);
        let text = self.words().ended(&ended, stop.map(words_stop));
        let story = (stop.is_some() && self.saved_in().is_some()).then_some(StoryLeft::Waits);
        // The seat is told that an adventure follows only by a run whose log is written and
        // whose every line so far is out: a run that fails here says nothing of a next one.
        let logged = self.write_log().await;
        let out = self.game.delivered().await;
        let whole = failure.is_none() && logged.is_ok() && out.is_ok();
        let (then, sorry) = self.follows(whole).await;
        let text = sorry.unwrap_or(text);
        let told = then.clone();
        self.show(TableEvent::End {
            text,
            story,
            then: told,
        });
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
        out?;
        delivered?;
        let (fallbacks, human_rejections) = self.table(|s| (s.fallbacks, s.human_rejections));
        let driven_turns = self.driven_turns();
        let book = self.book(|b| (b.scenes.clone(), b.passed.clone()));
        Ok(self.st(|st| RunReport {
            ended,
            steps: self.steps.load(Ordering::SeqCst),
            scenes: book.0,
            passed_over: book.1,
            fallbacks,
            human_rejections,
            player_turns: st.player_turns.clone(),
            driven_turns,
            talk_rounds: st.talk_rounds.clone(),
            reactions: st
                .reactions
                .iter()
                .map(|r| r.lock().unwrap_or_else(PoisonError::into_inner).clone())
                .collect(),
            stop,
            then,
            suggested_cards,
            campaign_days: st.first_day.map(|start| CampaignDays {
                start,
                last: st.last_day,
            }),
            scene_times: st.played_scenes(),
        }))
    }

    /// The seats' driven turns, for the report.
    fn driven_turns(&self) -> Option<DrivenTurns> {
        let (human, mut seats) = self.table(|s| (s.human.clone(), s.players.clone()));
        seats.extend(human.clone());
        self.st(|st| st.lost_turns.report(&seats, human.as_ref()))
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
            .map(|e| serde_json::to_string(e).unwrap_or_default() + "\n")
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
        let mut followed = false;
        loop {
            let events = self.new_events("dm", "watch").await?;
            if events.is_empty() {
                break;
            }
            followed = true;
            if !self.follow_events(&events).await? {
                return Ok(());
            }
        }
        // A player who leaves at the first question of a scene has read its opening.
        if followed {
            self.keep().await?;
        }
        if self.ended() || self.road_step().await? {
            return Ok(());
        }
        self.show_situation(None, None).await?;
        let awaiting = self.awaiting();
        // A fight drops the requests the talk before it carried or left pending (party talk §4.4).
        if self.in_combat() {
            self.st(|st| st.carried.clear());
            self.table(|s| s.take_addresses());
        }
        self.answer_engine(awaiting).await
    }

    /// Plays out what one batch of events changed at the table. Returns whether the step goes on.
    async fn follow_events(self: &Arc<Self>, events: &[Event]) -> Result<bool, WakeError> {
        // A scene another one replaced before the table saw it is never opened (API-45).
        let last_scene = events
            .iter()
            .rposition(|e| matches!(e.kind, EventKind::SceneLoaded { .. }));
        // The escort settles in the batch that loads the destination's scene (AGT-86): the
        // opening leaves the pay to the pay's own wake.
        let settles = last_scene.is_some_and(|at| {
            events[at + 1..]
                .iter()
                .any(|e| matches!(e.kind, EventKind::EscortSettled { .. }))
        });
        for (i, event) in events.iter().enumerate() {
            if self.ended() {
                return Ok(false);
            }
            if matches!(event.kind, EventKind::CombatOver { .. }) {
                self.combat_over(event).await?;
            }
            if self.fight_still(&event.kind) {
                return Ok(false);
            }
            // A new scene meets whoever went their own way, and a fight finds them where they
            // stand (AGT-195).
            match &event.kind {
                EventKind::SceneLoaded { .. } => {
                    self.forget_quarries();
                    self.bring_back(&self.handles(), event.seq);
                }
                EventKind::CombatStarted { participants } => {
                    self.bring_back(participants, event.seq);
                    self.meet_in_fight(event.seq);
                }
                _ => {}
            }
            let met = self.met_by(&event.kind);
            if !met.is_empty() {
                self.meet(&met).await?;
            }
            if let EventKind::SceneLoaded { scene_id, .. } = &event.kind {
                if Some(i) < last_scene {
                    self.system(&format!("scene {scene_id} left before it opened"));
                } else {
                    self.follow_scene(scene_id, settles, &events[i + 1..])
                        .await?;
                }
            }
            if self.campaign.is_some() {
                self.road_event(event).await?;
            }
        }
        Ok(true)
    }

    /// The scene the table stays in has loaded; `rest` is what followed it in the same batch.
    async fn follow_scene(
        self: &Arc<Self>,
        scene_id: &str,
        settles: bool,
        rest: &[Event],
    ) -> Result<(), WakeError> {
        // A road card settled later in this batch was still being played when the scene loaded
        // (AGT-100).
        let card_in_batch = rest
            .iter()
            .any(|e| matches!(e.kind, EventKind::CardResolved { .. }));
        let who = rest.iter().find_map(|e| match &e.kind {
            EventKind::SceneStands { variant, .. } => self.dm_tools.who_stands(scene_id, variant),
            _ => None,
        });
        self.st(|st| {
            st.who_stands = who;
            st.who_untold = None;
        });
        let pay_next = settles || (self.campaign.is_some() && self.pay_waits().await?);
        self.scene_loaded(scene_id, pay_next, card_in_batch).await
    }

    /// What the road owes the table before the engine is asked for its next decision: a card, a
    /// held scene, the pay or the journey's end. Returns whether one took this step.
    async fn road_step(self: &Arc<Self>) -> Result<bool, WakeError> {
        // A held scene (AGT-100): its road card is played first; once none waits for the party's
        // word, the scene opens, before the place's own arrival card (ENG-35).
        if self.st(|st| st.open_later.is_some()) && !self.in_combat() {
            if road_card_ahead(self.dm_world().await?.as_ref()) && self.card_round().await? {
                return Ok(true);
            }
            self.open_held().await?;
            return Ok(true);
        }
        // A road card waits for the party's word out of a fight (AGT-80): it is asked first.
        if self.campaign.is_some() && !self.in_combat() && self.card_round().await? {
            return Ok(true);
        }
        // The destination's arrival card is settled and its fight is over: the pay comes now
        // (ENG-35). An arrival draw still offered holds the pay too.
        if self.st(|st| st.settled_later.is_some())
            && !self.in_combat()
            && !road::card_waits(self.dm_world().await?.as_ref())
        {
            if let Some(settled) = self.st(|st| st.settled_later.take()) {
                self.road_event(&settled).await?;
            }
            return Ok(true);
        }
        // The human's last turn at the journey's end is over, and no fight or level-up holds the
        // table (B7): a level-up picked on the last turn is answered first, then the journey closes.
        if self.st(|st| st.journey_end == Some(JourneyEnd::Closing))
            && !self.in_combat()
            && !matches!(self.awaiting(), Awaiting::LevelUp { .. })
        {
            let destination = self
                .dm_world()
                .await?
                .and_then(|w| w.escort)
                .map(|e| e.contract.destination)
                .unwrap_or_default();
            self.close_journey(&destination).await?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Hands the engine's open decision to whoever makes it.
    async fn answer_engine(self: &Arc<Self>, awaiting: Awaiting) -> Result<(), WakeError> {
        let human = self.table(|s| s.human.clone());
        let is_human = |actor: &Handle| Some(actor) == human.as_ref();
        let has_seat = |actor: &Handle| self.agent(actor).is_some();
        let no_seat = |what: &str, actor: &Handle| {
            Err(WakeError::Failed(format!(
                "the engine waits on {what}{}, who has no seat at the table",
                actor.0
            )))
        };
        match awaiting {
            Awaiting::Action { actor, .. } if is_human(&actor) || has_seat(&actor) => {
                self.combat_turn(&actor).await
            }
            Awaiting::Action { actor, .. } => no_seat("", &actor),
            Awaiting::Reaction { actor, .. } if self.driven_reaction(&actor).await? => Ok(()),
            Awaiting::Reaction { actor, .. } if is_human(&actor) => self.human_reaction().await,
            Awaiting::Reaction { actor, .. } if has_seat(&actor) => {
                self.player_reaction(&actor).await
            }
            Awaiting::Reaction { actor, .. } => no_seat("a reaction from ", &actor),
            Awaiting::NoSession => Err(WakeError::Failed("the engine has no session".into())),
            Awaiting::Idle | Awaiting::CombatOver { .. } => self.explore_round().await,
            // A level-up is open (AGT-80): the human picks; an AI player that left it open takes
            // the recommended.
            Awaiting::LevelUp { actor, prompt_id } if is_human(&actor) => {
                self.human_level_up(&prompt_id.0).await
            }
            Awaiting::LevelUp { actor, prompt_id } => {
                self.recommended_level_up(&actor, &prompt_id.0).await
            }
        }
    }

    // --- Scenes ---------------------------------------------------------------------------------

    /// `pay_next`: the escort is paid after this opening, in its own wake (AGT-86).
    /// `card_in_batch`: a road card settles in the batch after this load, so the opening waits
    /// for its outcome (AGT-100).
    async fn scene_loaded(
        self: &Arc<Self>,
        scene_id: &str,
        pay_next: bool,
        card_in_batch: bool,
    ) -> Result<(), WakeError> {
        // A scene the run passes over never loads (`DmTools::load_scene` loads the next instead).
        if self.scene_choices.contains_key(scene_id) {
            self.end(&format!("the run stops before {scene_id}"), None);
            return Ok(());
        }
        // The DM's tools follow the scene the table is in, whoever loaded it.
        self.dm_tools.scene_heard(scene_id);
        let first = self.st(|st| std::mem::take(&mut st.starts_again))
            || self.book(|b| b.scenes.is_empty());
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
                started_at: nat20_runtime::now_iso(),
                ended_at: None,
                rounds: 0,
                left_waiting: None,
            });
        });
        self.system(&scene_line(scene_id));
        if !first {
            self.close_scene().await?;
        }
        if self.ended() {
            return Ok(());
        }
        self.keep_scene().await?;
        // A scene still waiting to open is left: another loaded before its road card was
        // settled, and what the way to it passed over is told at the next opening.
        let held = self.st(|st| st.open_later.take());
        if let Some(held) = &held {
            self.system(&format!("scene {} left before it opened", held.scene_id));
        }
        let mut passed = held.map(|h| h.passed).unwrap_or_default();
        passed.extend(self.book(|b| std::mem::take(&mut b.passed_since)));
        // A road card's fight still running holds it too: the arrival is told once it is over.
        if self.campaign.is_some()
            && (card_in_batch
                || self.in_combat()
                || road_card_ahead(self.dm_world().await?.as_ref()))
        {
            self.st(|st| {
                st.open_later = Some(OpenLater {
                    scene_id: scene_id.into(),
                    pay_next,
                    passed,
                    first,
                });
            });
            self.system(&format!(
                "scene {scene_id} opens after the road card met on the way"
            ));
            return Ok(());
        }
        if first && self.level_up_first {
            self.level_up_owed().await?;
            // A level nobody could close stopped the run: the scene does not open over it.
            if self.ended() {
                return Ok(());
            }
        }
        self.open_scene(scene_id, pay_next, &passed, first).await
    }

    /// The DM opens a loaded scene; `passed`: the scenes the run passed over on the way.
    async fn open_scene(
        self: &Arc<Self>,
        scene_id: &str,
        pay_next: bool,
        passed: &[String],
        first: bool,
    ) -> Result<(), WakeError> {
        // A pay that came in while the scene was held is told on its own too (ENG-35, AGT-86).
        let pay_later = pay_next || self.st(|st| st.settled_later.is_some());
        // The opening continues from the DM's last words on the way here (M10 P1).
        let last = if first {
            None
        } else {
            self.dm_tools.last_line()
        };
        self.dm_tools.clear_last_line();
        let shows = self.pick_place(scene_id).await?;
        let mut lines = Vec::new();
        if let Some(last) = last {
            lines.push(BriefingLine::LastWords { words: last });
        }
        if !passed.is_empty() {
            lines.push(BriefingLine::PassedOver {
                scenes: passed.to_vec(),
            });
        }
        let left = self.table(|s| s.left_behind.clone());
        if !left.is_empty() {
            lines.push(BriefingLine::LeftEarlier { who: left });
        }
        lines.push(BriefingLine::OpenScene {
            scene: scene_id.into(),
        });
        let variant = self.st(|st| st.who_stands.take());
        if self.dm_tools.returned() {
            lines.push(data(BEEN_HERE));
        } else {
            let who = self.dm_tools.who_opens(variant).await?;
            self.dm_tools.opens_with(scene_id, who.as_deref());
            self.st(|st| st.who_untold = who);
        }
        if let Some(shows) = shows {
            lines.push(BriefingLine::PlacePicture { shows });
        }
        // At a run's first scene, what the world of a site session remembers from the runs
        // before, as data: the Narrator was told nothing of it (API-121, prologue party
        // design H6). A later scene's deeds came to him as events.
        if first && let Some(State::Dm { site_deeds, .. }) = self.dm_state().await? {
            lines.extend(crate::view::deeds_line(&site_deeds).map(data));
        }
        // Who left, who the hero is and who the headers' roles are, in a pack seated by role
        // (rule S9): each scene's Narrator starts from his notes, so each opening says it.
        lines.extend(self.route_line.clone().map(data));
        // Who of the saved party is dead (API-122): nobody sits there, and the lore still names
        // them among the company.
        lines.extend(self.fallen_line.clone().map(data));
        if pay_later {
            lines.push(BriefingLine::PayComesNext);
        }
        // The seat hears of the place before its opening, so its page turns there and not above the
        // last words told on the way here; the page holds the place until the opening is told.
        self.show_situation(None, None).await?;
        self.wake_dm(DmWake::SceneOpen, None, lines).await?;
        self.st(|st| st.arrival_opened = pay_later);
        self.settle().await
    }

    /// Whoever of `handles` went their own way is with the company again at the event `seq`, which
    /// is the first they see, and the DM hears so.
    fn bring_back(&self, handles: &[Handle], seq: u64) {
        for handle in handles {
            if self.game.bring_back(handle, seq.saturating_sub(1)) {
                self.table(|s| s.tell_dm(&format!("{} is back with the company", handle.0)));
            }
        }
    }

    /// A fight has started at the event `seq`: whoever the table brought into the scene and
    /// nobody introduced is in it, met from here on, and the DM hears so (rule S6).
    fn meet_in_fight(&self, seq: u64) {
        for handle in self.game.meet_held(seq.saturating_sub(1)) {
            let told = format!(
                "Nobody introduced {}, and the fight has them in it: they are with the company from here",
                handle.0
            );
            self.table(|s| s.tell_dm(&told));
        }
    }

    /// The scene being played is over: its end time and its fight rounds.
    fn end_scene(&self) {
        self.st(|st| {
            let rounds = st
                .scene_times
                .last()
                .map(|s| rounds_in(&st.fight_rounds, &s.id));
            if let Some(scene) = st.scene_times.last_mut().filter(|s| s.ended_at.is_none()) {
                scene.ended_at = Some(nat20_runtime::now_iso());
                scene.rounds = rounds.unwrap_or(0);
            }
        });
    }

    /// A scene ended: each agent sums it up and starts its next session from that (AGT-6).
    async fn close_scene(self: &Arc<Self>) -> Result<(), WakeError> {
        if self.ended() {
            return Ok(());
        }
        // One the hero has not met saw nothing of the scene: no model call for them (rule S6).
        let unmet = self.table(|s| s.unmet.clone());
        let agents: Vec<_> = self.agents.iter().collect();
        let (unseen, agents): (Vec<_>, Vec<_>) = agents
            .into_iter()
            .partition(|a| unmet.contains_key(a.handle()));
        for agent in unseen {
            agent.new_scene("").await;
        }
        let mut briefings = Vec::new();
        for agent in &agents {
            briefings.push(
                self.player_briefing(agent.handle(), [BriefingLine::SceneOver])
                    .await?,
            );
        }
        self.table(|s| s.collect());
        let wakes = agents.iter().zip(&briefings).map(|(agent, briefing)| {
            self.wake_player((*agent).clone(), PlayerWake::Summary, briefing, None)
        });
        let summaries = futures_util::future::join_all(wakes).await;
        self.game.commit().await?;
        for (agent, summary) in agents.iter().zip(summaries) {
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
        let dm_summary = self
            .wake_dm(DmWake::Summary, None, vec![BriefingLine::SceneOver])
            .await?;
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
        self.table(|s| s.close_the_talk());
        Ok(())
    }

    // --- Waking agents --------------------------------------------------------------------------

    /// What an AI player hears before a wake: lines said to it, then events projected for it.
    async fn player_briefing(
        &self,
        handle: &Handle,
        lines: impl IntoIterator<Item = BriefingLine>,
    ) -> Result<Vec<BriefingLine>, WakeError> {
        let heard = self.table(|s| s.drain_inbox(&handle.0));
        let events = self.new_events(&handle.0, &handle.0).await?;
        let events = self.tellable(&events);
        let mut out: Vec<BriefingLine> = Vec::new();
        if !heard.is_empty() {
            out.push(BriefingLine::Heard);
            out.extend(heard.into_iter().map(data));
        }
        if !events.is_empty() {
            out.push(BriefingLine::Happened);
            out.extend(events.iter().map(|e| data(event_line(e))));
        }
        out.extend(lines);
        Ok(out)
    }

    /// Wakes an AI player, with its own tools unless `tools` says otherwise. A model error or
    /// timeout makes the decision fall back; a plan limit stops the run.
    async fn wake_player(
        &self,
        agent: Arc<dyn PlayerAgent>,
        wake: PlayerWake,
        briefing: &[BriefingLine],
        tools: Option<Arc<PlayerTools>>,
    ) -> Result<Woke, WakeError> {
        let handle = agent.handle().clone();
        self.st(|st| st.busy.insert(handle.clone()));
        self.quiet(&handle).await;
        self.table(|s| s.record_input(&handle.0, &render(briefing), false));
        let on = words::Ui(self.language()).thinking(&self.table(|s| s.names.person(&handle.0)));
        self.wait_for(Wait {
            who: handle.0.clone(),
            lands: wake.lands(),
            on,
        })
        .await;
        self.st(|st| st.failed_wake.remove(&handle.0));
        let tools = tools.unwrap_or_else(|| self.tools[&handle].clone());
        let answer = agent.wake(wake, briefing, &tools).await;
        self.waited(&handle.0).await;
        self.st(|st| st.busy.remove(&handle));
        match answer {
            Ok(said) => {
                self.online();
                self.answered(&handle.0);
                Ok(Woke::Said(said))
            }
            Err(error) if stops_the_run(&error) => Err(error),
            Err(error) => {
                self.offline(&error);
                self.failed(&handle.0, &error);
                self.st(|st| st.failed_wake.insert(handle.0.clone(), wake_cause(&error)));
                self.log(
                    RecordKind::Error,
                    &format!("{} ({}) {}", handle.0, wake.name(), failed_why(&error)),
                    &handle.0,
                    About::default(),
                );
                Ok(Woke::Failed)
            }
        }
    }

    /// Whether the Narrator answered a scene's opening and the player was told nothing: they
    /// would stand in a place nobody described (AGT-212). A wake that went on to another scene has
    /// left this one, and the next is opened as any other.
    fn opened_on_nothing(&self) -> bool {
        !self.st(|st| st.dm_wake_failed)
            && !self.dm_tools.walked_on()
            && self.table(|s| !s.wake_narrated && !s.exhausted("dm") && s.ended.is_none())
    }

    /// Wakes the DM, then answers a surrender it offered. A scene's opening that told the player
    /// nothing is asked for once more.
    async fn wake_dm(
        self: &Arc<Self>,
        wake: DmWake,
        events: Option<Vec<Event>>,
        lines: Vec<BriefingLine>,
    ) -> Result<Option<String>, WakeError> {
        let again = (wake == DmWake::SceneOpen).then(|| lines.clone());
        let mut said = self.wake_dm_once(wake, events, lines).await?;
        if let Some(lines) = again.filter(|_| self.opened_on_nothing()) {
            let why = "the scene opened without a word; the Narrator is asked again";
            self.log(RecordKind::Retry, why, "dm", About::default());
            said = self.wake_dm_once(wake, None, lines).await?;
        }
        if self.dm_tools.holds_a_fight() && !self.ended() {
            let broke = self.st(|st| st.dm_wake_failed);
            self.dm_tools.after_the_wake(broke).await?;
        }
        // A surrender the DM offered is answered at once (AGT-30).
        let offered =
            self.table(|s| s.surrender.as_ref().is_some_and(|o| !o.words) && s.ended.is_none());
        if offered {
            self.answer_surrender().await?;
        }
        // A road step the DM proposed is answered at once (AGT-80, decision 0060 F4).
        if self.table(|s| s.road.is_some() && s.ended.is_none()) {
            self.answer_road().await?;
        }
        Ok(said)
    }

    /// Wakes the DM with what it heard, the events it hasn't been told (or `events`), and the ask.
    async fn wake_dm_once(
        &self,
        wake: DmWake,
        events: Option<Vec<Event>>,
        mut lines: Vec<BriefingLine>,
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
            let mut facts: Vec<BriefingLine> = self.reach_line().await.into_iter().collect();
            facts.push(moved_line(&told));
            facts
        } else {
            Vec::new()
        };
        let who = self
            .st(|st| st.who_untold.clone())
            .filter(|_| wake != DmWake::Summary);
        if let Some(who) = &who {
            lines.push(BriefingLine::WhoIsHere { who: who.clone() });
        }
        lines.extend(self.lay_lines(wake, &told).await);
        lines.extend(self.dm_tools.fight_waits().await?);
        let briefing = self.dm_briefing(wake, heard, &told, lines, facts);
        let on = words::Ui(self.language()).dm_thinking().to_string();
        self.wait_for(Wait {
            who: "dm".into(),
            lands: dm_wake_lands(wake),
            on,
        })
        .await;
        let said = self.dm.wake(wake, &briefing, &self.dm_tools).await;
        self.waited("dm").await;
        let result = match said {
            Ok(said) => {
                self.dm_answered(wake);
                if who.is_some() {
                    self.st(|st| st.who_untold = None);
                }
                Ok(said)
            }
            Err(error) if stops_the_run(&error) => Err(error),
            Err(error) => {
                self.dm_wake_broke(wake, &error);
                Ok(None)
            }
        };
        self.table(|s| {
            s.dm_wake = None;
            s.unwritten();
        });
        result
    }

    /// What a DM wake is told: the table's words, the events it hasn't heard, the ask in `lines`
    /// and the engine's facts.
    fn dm_briefing(
        &self,
        wake: DmWake,
        heard: Vec<String>,
        told: &[Event],
        lines: Vec<BriefingLine>,
        facts: Vec<BriefingLine>,
    ) -> Vec<BriefingLine> {
        let mut briefing: Vec<BriefingLine> = Vec::new();
        if !heard.is_empty() {
            briefing.push(BriefingLine::TableSaid);
            briefing.extend(heard.into_iter().map(data));
        }
        if !told.is_empty() {
            briefing.push(BriefingLine::Happened);
            briefing.extend(told.iter().map(|e| data(told_line(e))));
        }
        briefing.extend(self.table(|s| s.away_line()));
        briefing.extend(self.table(|s| s.unmet_line()).map(data));
        briefing.extend(lines);
        // A scene held for a road card is not opened yet: the wakes before it say so (AGT-100).
        if wake != DmWake::SceneOpen && self.st(|st| st.open_later.is_some()) {
            briefing.push(BriefingLine::SceneHeld);
        }
        briefing.extend(facts);
        briefing
    }

    /// The DM answered its wake: a wake that used up its retries leaves the engine lines alone.
    fn dm_answered(&self, wake: DmWake) {
        self.online();
        self.answered("dm");
        if !self.table(|s| s.exhausted("dm")) {
            return;
        }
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

    /// The DM's wake failed: the transcript says why, and the engine lines stand alone.
    fn dm_wake_broke(&self, wake: DmWake, error: &WakeError) {
        self.offline(error);
        self.failed("dm", error);
        let name = crate::agents::dm_wake_name(wake);
        let timeout = matches!(error, WakeError::Timeout(_));
        let narrated = self.table(|s| s.wake_narrated);
        let why = failed_why(error);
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
        } else {
            wake_cause(error)
        };
        let what = if cut {
            format!("the DM's {name} ran out of time after its narration")
        } else if wake == DmWake::Pick && self.dm_tools.picked() {
            "the DM picked a road card but ran out of time before opening it; the card shows alone"
                .into()
        } else {
            format!("the DM's {name} is skipped; the engine lines stand alone")
        };
        self.log(RecordKind::Fallback, &what, "dm", about(Some(cause)));
    }

    /// The reminder to give each illusion just cast its place (AGT-209); none when nothing told in
    /// this wake laid an effect, or the wake only sums up.
    async fn lay_lines(&self, wake: DmWake, told: &[Event]) -> Vec<BriefingLine> {
        let laid = |e: &Event| matches!(e.kind, EventKind::EffectStarted { .. });
        if wake == DmWake::Summary || !told.iter().any(laid) {
            return Vec::new();
        }
        match self.dm_state().await {
            Ok(Some(state)) => crate::marks::lay_lines(told, &state),
            _ => Vec::new(),
        }
    }

    /// The adjacency line from the DM's state now; none when the state can't be read.
    async fn reach_line(&self) -> Option<BriefingLine> {
        let state = self.dm_state().await.ok()??;
        adjacency_line(&crate::tools::value(&state))
    }

    /// A model wake came back: the connection is there.
    fn online(&self) {
        self.st(|st| st.offline_wakes = 0);
    }

    /// Counts the combat rounds in a row in which nothing moved the fight on, and stops the run
    /// as `stalled` at `stall_rounds` of them (AGT-192): a fight where nobody attacks, heals or
    /// rolls a save or check never ends by itself. Only at a table with no human: a human's
    /// evening isn't ended for a fight both sides stopped, which AGT-193 lets end. Whether the
    /// run stopped.
    fn fight_still(&self, kind: &EventKind) -> bool {
        let still = self.st(|st| {
            match stillness(kind) {
                Stillness::Round => st.still_rounds += 1,
                Stillness::Moved => {
                    st.still_rounds = 0;
                    st.truce_asked = 0;
                }
                Stillness::Neither => {}
            }
            st.still_rounds
        });
        if self.stall_rounds == 0
            || still < self.stall_rounds
            || self.ended()
            || self.table(|s| s.human.is_some())
        {
            return false;
        }
        let why = format!(
            "stalled: {still} combat rounds in a row with no attack, save, check, damage or healing"
        );
        self.end(&why, Some(StopKind::Stalled));
        true
    }

    /// A seat's model wake answered: its failures in a row start again.
    fn answered(&self, who: &str) {
        self.st(|st| st.failed_in_a_row.remove(who));
    }

    /// A seat's model wake failed with an error that is neither a timeout nor a lost connection:
    /// `FAILED_WAKES` of them in a row stop the run as `stalled` (AGT-192).
    fn failed(&self, who: &str, error: &WakeError) {
        if matches!(error, WakeError::Timeout(_) | WakeError::Lost(_)) {
            return;
        }
        let n = self.st(|st| {
            let n = st.failed_in_a_row.entry(who.to_string()).or_insert(0);
            *n += 1;
            *n
        });
        if n >= FAILED_WAKES && !self.ended() {
            let why = format!(
                "stalled: {n} model wakes of {who}'s in a row failed: {}",
                error.message()
            );
            self.end(&why, Some(StopKind::Stalled));
        }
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
    async fn wait_for(&self, wait: Wait) {
        let waits = self.st(|st| {
            st.waiting_on.push(wait);
            waits_of(&st.waiting_on)
        });
        if let Some(seat) = &self.seat {
            seat.busy(waits).await;
        }
    }

    /// Tells the seat a model wake of `who`'s ended: those still in flight are shown.
    async fn waited(&self, who: &str) {
        let waits = self.st(|st| {
            if let Some(at) = st.waiting_on.iter().rposition(|w| w.who == who) {
                st.waiting_on.remove(at);
            }
            waits_of(&st.waiting_on)
        });
        if let Some(seat) = &self.seat {
            seat.busy(waits).await;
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

/// A game is a task on the server's multi-thread runtime (design §7.4), so its run must be
/// `Send`: this only compiles while it is.
#[cfg(test)]
#[allow(dead_code)]
fn a_run_is_send(table: Arc<TableLoop>) {
    fn send<T: Send>(_: T) {}
    send(async move { table.run("scene", None).await });
}

#[cfg(test)]
mod stall_tests {
    use super::*;
    use crate::agents::{BoxFuture, DmAgent, PlayerAgent, PlayerWake, Seat, WakeResult};
    use crate::engine::GameEngine;
    use crate::scripted::{ScriptedSeat, SeatPolicy, TrailDm};
    use crate::state::{GameState, TableOptions};
    use crate::tools::DmTools;
    use crate::tools::PlayerTools;
    use crate::transcript::DmWake;
    use std::sync::Mutex;

    /// An AI player whose every model wake fails, as Bren's did with a 400 from round 291 of the
    /// 2026-12-24 all-AI Mill.
    struct Refused(Handle);

    impl PlayerAgent for Refused {
        fn handle(&self) -> &Handle {
            &self.0
        }

        fn reacts(&self) -> bool {
            true
        }

        fn wake<'a>(
            &'a self,
            _wake: PlayerWake,
            _briefing: &'a [BriefingLine],
            _tools: &'a Arc<PlayerTools>,
        ) -> BoxFuture<'a, WakeResult> {
            Box::pin(async {
                Err(WakeError::Failed(
                    "the model refused the request (400: Bad Request)".into(),
                ))
            })
        }
    }

    /// The Mill's yard fight, stopping at `stall_rounds` still rounds, with Bren at the human's
    /// seat if `human`, else an AI player, and Torva an AI player whose wakes fail; the scene
    /// loads already seen by the loop.
    async fn yard_fight(stall_rounds: u32, human: bool) -> (Arc<TableLoop>, Arc<Refused>) {
        let dir = crate::pack::studio().join("scenarios/the_silent_mill");
        let engine = GameEngine::start("table", &dir, Some(1))
            .await
            .expect("the engine");
        let (bren, torva) = (Handle("bren".into()), Handle("torva".into()));
        let refused = Arc::new(Refused(torva.clone()));
        let mut players = vec![refused.clone() as Arc<dyn PlayerAgent>];
        let (seated, ais, seat) = if human {
            let seat = ScriptedSeat::new("bren", vec![], SeatPolicy::Pass, &[]);
            (
                Some(bren),
                vec![torva],
                Some(Arc::new(seat) as Arc<dyn Seat>),
            )
        } else {
            players.push(Arc::new(Refused(bren.clone())));
            (None, vec![bren, torva], None)
        };
        let mut options = TableOptions::new(Arc::new(engine), seated, ais);
        options.seated = human;
        let (game, _emits) = GameState::new(options);
        let mut lo = LoopOptions::new(game, Arc::new(TrailDm::default()), players, seat);
        lo.stall_rounds = stall_rounds;
        let table = TableLoop::new(lo);
        for command in [
            json!({"cmd": "load_scene", "scene_id": "s1_village_green"}),
            json!({"cmd": "load_scene", "scene_id": "s3_mill_yard", "party": ["bren", "torva"]}),
        ] {
            let answer = table.observed("dm", command).await.expect("the yard");
            assert!(answer.ok, "{answer:?}");
        }
        table.new_events("dm", "watch").await.expect("the loads");
        let answer = table
            .observed(
                "dm",
                json!({"cmd": "start_combat", "encounter_id": "yard_fight"}),
            )
            .await
            .expect("the fight");
        assert!(answer.ok, "{answer:?}");
        (table, refused)
    }

    /// An AI player who answers every wake with the same words.
    struct Answers(Handle, &'static str);

    impl PlayerAgent for Answers {
        fn handle(&self) -> &Handle {
            &self.0
        }

        fn wake<'a>(
            &'a self,
            _wake: PlayerWake,
            _briefing: &'a [BriefingLine],
            _tools: &'a Arc<PlayerTools>,
        ) -> BoxFuture<'a, WakeResult> {
            Box::pin(async { Ok(Some(self.1.into())) })
        }
    }

    /// Bren, the human's, answers a goblin's surrender with `words` while Torva would answer
    /// `torva` and Kit `SPARE`: the run's own lines, and whether the offer still stands.
    async fn surrender_answered(words: &str, torva: &'static str) -> (Vec<String>, bool) {
        let dir = crate::pack::studio().join("scenarios/the_silent_mill");
        let engine = GameEngine::start("table", &dir, Some(1))
            .await
            .expect("the engine");
        let [human, companion, kit, goblin] =
            ["bren", "torva", "kit", "goblin_1"].map(|h| Handle(h.into()));
        let mut options = TableOptions::new(
            Arc::new(engine),
            Some(human.clone()),
            vec![companion.clone(), kit.clone()],
        );
        options.seated = true;
        let (game, emits) = GameState::new(options);
        // An ask waits until what was shown has been written.
        let _writer = tokio::spawn(crate::state::write_out(emits, None, None, None));
        // The words, then a closed window: the second ask is reached only while the offer stands.
        let answers = [
            json!({"kind": "text", "text": words}),
            json!({"kind": "command", "name": "quit"}),
        ]
        .map(|v| serde_json::from_value(v).expect("an intent"));
        let seat = ScriptedSeat::new("bren", answers.to_vec(), SeatPolicy::Pass, &[]);
        let players = [Answers(companion, torva), Answers(kit, "SPARE")]
            .map(|a| Arc::new(a) as Arc<dyn PlayerAgent>);
        let table = TableLoop::new(LoopOptions::new(
            game,
            Arc::new(TrailDm::default()),
            players.to_vec(),
            Some(Arc::new(seat) as Arc<dyn Seat>),
        ));
        for command in [
            json!({"cmd": "load_scene", "scene_id": "s1_village_green"}),
            json!({"cmd": "load_scene", "scene_id": "s3_mill_yard", "party": ["bren", "torva", "kit"]}),
            json!({"cmd": "start_combat", "encounter_id": "yard_fight"}),
        ] {
            let answer = table.observed("dm", command).await.expect("the yard");
            assert!(answer.ok, "{answer:?}");
        }
        table.table(|s| {
            s.surrender = Some(crate::state::Surrender {
                handles: vec![goblin],
                words: false,
                terms: Default::default(),
                rest: false,
            });
        });
        table.answer_surrender().await.expect("the answer");
        table.table(|s| {
            let system = s
                .transcript
                .records
                .iter()
                .filter(|e| e.kind == RecordKind::System);
            let system = system.map(|e| e.text.clone()).collect();
            (system, s.surrender.is_some())
        })
    }

    /// The Mill of 2026-12-25: «Кит тебе решать» twice, and nobody asked Kit. A companion the
    /// human leaves a surrender to decides it either way; one only asked for a view, or not named
    /// at all, decides nothing (decision 0162).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_surrender_left_to_a_companion_is_theirs() {
        let (said, open) = surrender_answered("Torva, you decide", "SPARE").await;
        let accepts = "torva accepts the surrender of goblin_1".to_string();
        assert!(said.contains(&accepts) && !open, "{said:?}");
        let (said, open) = surrender_answered("Torva, you decide", "FIGHT").await;
        assert!(
            said.contains(&"torva fights on".into()) && !open,
            "{said:?}"
        );
        // Torva is only spoken of, so Kit is asked too.
        let (said, open) = surrender_answered("Torva is tired; Kit, you decide", "PASS").await;
        let accepts = "kit accepts the surrender of goblin_1".to_string();
        assert!(said.contains(&accepts) && !open, "{said:?}");
        for (words, torva) in [("Torva, what do you say?", "PASS"), ("Speak up!", "SPARE")] {
            let (said, _) = surrender_answered(words, torva).await;
            assert!(!said.iter().any(|l| l.starts_with("torva")), "{said:?}");
        }
    }

    /// Two rounds of turns that only start and end, then a third round.
    fn still_rounds(table: &TableLoop) -> bool {
        let (bren, goblin) = (Handle("bren".into()), Handle("goblin_1".into()));
        for number in 1..=2 {
            assert!(!table.fight_still(&EventKind::Round { number }));
            for actor in [&bren, &goblin] {
                let actor = actor.clone();
                assert!(!table.fight_still(&EventKind::TurnStart {
                    actor: actor.clone()
                }));
                assert!(!table.fight_still(&EventKind::TurnEnd { actor }));
            }
        }
        assert!(!table.ended(), "two still rounds are not a stall");
        table.fight_still(&EventKind::Round { number: 3 })
    }

    /// At a table with no human, a fight where nobody attacks, heals or rolls stops the run as
    /// stalled once `stall_rounds` rounds have begun with nothing that moved it on (AGT-192); one
    /// round short, it plays on.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_fight_where_nobody_acts_stops_the_run() {
        let (table, _) = yard_fight(3, false).await;
        assert!(still_rounds(&table));
        let (ended, stop) = table.table(|s| (s.ended.clone(), s.stop));
        assert_eq!(stop, Some(StopKind::Stalled));
        assert_eq!(
            ended.as_deref(),
            Some(
                "stalled: 3 combat rounds in a row with no attack, save, check, damage or healing"
            )
        );
    }

    /// A human's table plays on through a fight both sides stopped: their evening isn't ended
    /// for it (AGT-193 lets such a fight end).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_still_fight_never_ends_a_humans_evening() {
        let (table, _) = yard_fight(3, true).await;
        assert!(!still_rounds(&table));
        assert!(!table.ended());
    }

    /// Talk that changes nothing in the engine stops an all-AI run at `stall_rounds` rounds in a
    /// row, and never a human's evening, however long they talk (AGT-207).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_long_talk_stops_an_all_ai_run_and_never_a_humans() {
        let (table, _) = yard_fight(3, false).await;
        for same in [true, true, false, true, true] {
            table.talk_still(same);
            assert!(
                !table.ended(),
                "a round that changed something starts the count again"
            );
        }
        table.talk_still(true);
        assert_eq!(table.table(|s| s.stop), Some(StopKind::Stalled));
        let (table, _) = yard_fight(3, true).await;
        for _ in 0..30 {
            table.talk_still(true);
        }
        assert!(!table.ended());
    }

    /// The human doesn't see a companion who went their own way, and a fight they stand in brings
    /// them back (AGT-195).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_away_companion_is_off_the_humans_screen_until_a_fight() {
        let (table, _) = yard_fight(0, true).await;
        let torva = Handle("torva".into());
        let seen = async || match table.human_state().await.expect("the state") {
            Some(State::Player { others, .. }) => others.iter().any(|c| c.handle == torva),
            other => panic!("no player's state: {other:?}"),
        };
        assert!(seen().await);
        assert!(table.reacting().contains(&torva));
        assert!(table.table(|s| s.leave("torva", "the lane", "to walk")).ok);
        assert!(!seen().await);
        assert!(!table.reacting().contains(&torva));
        // What the engine logged while they were gone is never theirs to read.
        let missed = table.events_since(0).await.expect("the log");
        let head = missed.last().expect("the fight's start").seq;
        table.bring_back(std::slice::from_ref(&torva), head + 1);
        assert!(seen().await);
        let brief = table.player_briefing(&torva, []).await.expect("a brief");
        let brief = render(&brief);
        assert!(brief.contains("You went your own way"), "{brief}");
        assert!(!brief.contains("What happened:"), "{brief}");
    }

    /// The yard's own fight, played by the engine's foes while the party only ends its turns:
    /// their attacks and damage move it on, so it runs to its end without a stall.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_fight_with_blows_never_stalls() {
        let (table, _) = yard_fight(2, false).await;
        for _ in 0..400 {
            let Awaiting::Action { actor, prompt_id } = table.awaiting() else {
                break;
            };
            let command = json!({"cmd": "end_turn", "actor": actor, "prompt_id": prompt_id});
            let answer = table.observed("dm", command).await.expect("a turn");
            assert!(answer.ok, "{answer:?}");
        }
        let events = table.events_since(0).await.expect("the log");
        let attack = events.iter().find(|e| {
            matches!(
                &e.kind,
                EventKind::Roll {
                    roll: RollView::Full {
                        kind: RollKind::Attack,
                        ..
                    }
                }
            )
        });
        assert_eq!(
            attack.map(|e| stillness(&e.kind)),
            Some(Stillness::Moved),
            "an attack moves the fight on"
        );
        for event in &events {
            if let EventKind::Roll {
                roll:
                    RollView::Full {
                        kind: RollKind::DeathSave | RollKind::Initiative,
                        ..
                    },
            } = &event.kind
            {
                assert_eq!(stillness(&event.kind), Stillness::Neither);
            }
            assert!(!table.fight_still(&event.kind), "stalled at {event:?}");
        }
    }

    /// One seat whose model wakes fail `FAILED_WAKES` times in a row stops the run as stalled
    /// (AGT-192); an answer in between starts the count again.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_seat_whose_wakes_keep_failing_stops_the_run() {
        let (table, refused) = yard_fight(0, true).await;
        let agent = refused as Arc<dyn PlayerAgent>;
        for _ in 1..FAILED_WAKES {
            let woke = table
                .wake_player(agent.clone(), PlayerWake::CombatTurn, &[], None)
                .await
                .expect("a fallback, not a stop");
            assert_eq!(woke, Woke::Failed);
        }
        table.answered("torva");
        for _ in 1..FAILED_WAKES {
            table
                .wake_player(agent.clone(), PlayerWake::CombatTurn, &[], None)
                .await
                .expect("a fallback");
        }
        assert!(!table.ended(), "the answer started the count again");
        table
            .wake_player(agent, PlayerWake::CombatTurn, &[], None)
            .await
            .expect("a fallback");
        let (ended, stop) = table.table(|s| (s.ended.clone(), s.stop));
        assert_eq!(stop, Some(StopKind::Stalled));
        assert_eq!(
            ended.as_deref(),
            Some(
                "stalled: 5 model wakes of torva's in a row failed: the model refused the request (400: Bad Request)"
            )
        );
    }

    /// A DM that takes a truce whenever the table asks about one, and counts the asks.
    #[derive(Default)]
    struct TruceDm(Mutex<u32>);

    impl DmAgent for TruceDm {
        fn wake<'a>(
            &'a self,
            wake: DmWake,
            briefing: &'a [BriefingLine],
            tools: &'a Arc<DmTools>,
        ) -> BoxFuture<'a, WakeResult> {
            Box::pin(async move {
                if wake == DmWake::Narrate && render(briefing).contains("end_combat with truce") {
                    *self.0.lock().unwrap() += 1;
                    tools.end_combat("truce").await?;
                }
                Ok(None)
            })
        }
    }

    /// A fight both sides stopped ends in a truce (AGT-193): once a whole round has passed with
    /// no blow, the table asks the DM, the DM ends it, and the scene is back in explore mode with
    /// the foes neutral. Before that round has passed, nobody is asked.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_fight_both_sides_stopped_ends_in_a_truce() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("table", &dir, Some(5))
            .await
            .expect("the engine");
        let bren = Handle("bren".into());
        let (game, _emits) = GameState::new(TableOptions::new(
            Arc::new(engine),
            None,
            vec![bren.clone()],
        ));
        let dm = Arc::new(TruceDm::default());
        let lo = LoopOptions::new(
            game,
            dm.clone(),
            vec![Arc::new(Refused(bren)) as Arc<dyn PlayerAgent>],
            None,
        );
        let table = TableLoop::new(lo);
        for command in [
            json!({"cmd": "load_scene", "scene_id": "truce_yard"}),
            json!({"cmd": "start_combat", "encounter_id": "yard_fight"}),
        ] {
            let answer = table.observed("dm", command).await.expect("the yard");
            assert!(answer.ok, "{answer:?}");
        }
        // Round 1 has begun: no whole round has passed yet.
        let feed = async |seen: &mut u64| {
            let events = table.events_since(*seen).await.expect("the log");
            *seen = events.last().map_or(*seen, |e| e.seq);
            for event in &events {
                table.fight_still(&event.kind);
            }
            events
                .iter()
                .any(|e| matches!(e.kind, EventKind::Round { number: 2 }))
        };
        let mut seen = 0;
        assert!(!feed(&mut seen).await);
        table.ask_truce().await.expect("the ask");
        assert_eq!(*dm.0.lock().unwrap(), 0, "asked in round 1");
        // Everyone ends a turn with no blow, and round 2 begins.
        loop {
            let Awaiting::Action { actor, prompt_id } = table.awaiting() else {
                panic!("the fight waits for {:?}", table.awaiting());
            };
            let command = json!({"cmd": "end_turn", "actor": actor, "prompt_id": prompt_id});
            let answer = table.observed("dm", command).await.expect("a turn");
            assert!(answer.ok, "{answer:?}");
            if feed(&mut seen).await {
                break;
            }
        }
        table.ask_truce().await.expect("the ask");
        assert_eq!(*dm.0.lock().unwrap(), 1, "asked once round 2 began");
        assert!(!matches!(table.awaiting(), Awaiting::Action { .. }));
        let events = table.events_since(0).await.expect("the log");
        assert!(events.iter().any(|e| matches!(
            e.kind,
            EventKind::CombatOver {
                reason: nat20_api_contract::CombatOverReason::Truce,
                winner: None
            }
        )));
    }

    #[test]
    fn what_moves_a_fight_on() {
        let h = Handle("bren".into());
        assert_eq!(stillness(&EventKind::Round { number: 2 }), Stillness::Round);
        assert_eq!(
            stillness(&EventKind::TurnEnd { actor: h.clone() }),
            Stillness::Neither
        );
        assert_eq!(
            stillness(&EventKind::TurnStart { actor: h }),
            Stillness::Neither
        );
    }
}

#[cfg(test)]
mod variant_tests {
    use super::*;
    use crate::agents::{BoxFuture, DmAgent, WakeResult};
    use crate::engine::GameEngine;
    use crate::state::{GameState, TableOptions};
    use crate::tools::{Bringing, DmTools};
    use crate::transcript::DmWake;
    use std::collections::BTreeSet;
    use std::sync::Mutex;

    /// A Narrator who keeps what it is told and says nothing; its first `breaks` wakes fail.
    #[derive(Default)]
    struct Told {
        briefings: Mutex<Vec<String>>,
        breaks: usize,
    }

    impl Told {
        fn briefings(&self) -> Vec<String> {
            let told = self.briefings.lock();
            told.unwrap_or_else(PoisonError::into_inner).clone()
        }
    }

    impl DmAgent for Told {
        fn wake<'a>(
            &'a self,
            _wake: DmWake,
            briefing: &'a [BriefingLine],
            _tools: &'a Arc<DmTools>,
        ) -> BoxFuture<'a, WakeResult> {
            let mut told = self
                .briefings
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            told.push(render(briefing));
            let broke = told.len() <= self.breaks;
            Box::pin(async move {
                if broke {
                    return Err(WakeError::Failed("the model broke".into()));
                }
                Ok(None)
            })
        }
    }

    /// The den loaded and opened at `seed` before a Narrator whose first `breaks` wakes fail; and
    /// the variant the engine named.
    async fn den(seed: u32, breaks: usize) -> (Arc<TableLoop>, Arc<Told>, String) {
        let data =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("table", &data, Some(seed))
            .await
            .expect("the engine");
        let bren = Handle("bren".into());
        let (game, _emits) = GameState::new(TableOptions::new(Arc::new(engine), None, vec![bren]));
        let told = Arc::new(Told {
            breaks,
            ..Told::default()
        });
        let mut lo = LoopOptions::new(game, told.clone(), vec![], None);
        let parts = ["wolves_at_home", "goblins_moved_in", "nobody_but_bones"];
        let stands = parts.map(|v| (v.to_string(), format!("The part of {v}.")));
        lo.text_scenes = HashMap::from([(
            "den_variants".to_string(),
            TextSceneTerms {
                here: vec!["hild".into(), "odo".into()],
                later: vec!["asa".into(), "snitt".into()],
                blocks: ["hild", "asa"]
                    .map(|p| (p.to_string(), "villager".to_string()))
                    .into(),
                stands: stands.into(),
                ..TextSceneTerms::default()
            },
        )]);
        let entries = [("wolf", "wolf", 0), ("villager", "commoner", 20)];
        lo.stat_blocks = entries
            .map(|(id, monster, gp)| {
                json!({"id": id, "monster": monster, "side": "neutral", "carries": {"coins": {"gp": gp}}})
            })
            .into_iter()
            .map(|entry| serde_json::from_value(entry).expect("an entry"))
            .collect();
        let table = TableLoop::new(lo);
        let load = json!({"cmd": "load_scene", "scene_id": "den_variants"});
        let answer = table.observed("dm", load).await.expect("the den");
        let variant = answer
            .events
            .iter()
            .find_map(|e| match &e.kind {
                EventKind::SceneStands { variant, .. } => Some(variant.clone()),
                _ => None,
            })
            .expect("a variant");
        table.follow_events(&answer.events).await.expect("opened");
        (table, told, variant)
    }

    /// A table at the vale's old tower, with the party a saved roster carries if there is one,
    /// before a Narrator who keeps what it is told.
    async fn at_the_tower(
        seed: u32,
        roster: Option<&nat20_api_contract::Roster>,
    ) -> (Arc<TableLoop>, Arc<Told>) {
        let data =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let site = json!({"map": "test_vale", "place": "old_tower"});
        let engine =
            GameEngine::start_with_roster("table", &data, Some(seed), Some(site), roster, None)
                .await
                .expect("the engine");
        let party = ["bren", "maren"].map(|h| Handle(h.into())).to_vec();
        let (game, _emits) = GameState::new(TableOptions::new(Arc::new(engine), None, party));
        let told = Arc::new(Told::default());
        let table = TableLoop::new(LoopOptions::new(game, told.clone(), vec![], None));
        (table, told)
    }

    /// Design H6 of the prologue's party (exit row f, API-121): a run at a site whose saved
    /// party's world remembers a deed opens its first scene with that deed named to the
    /// Narrator, as data. The run that wrote it was told nothing of the kind at its own start.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_first_opening_names_what_the_world_remembers() {
        let remembered = "Deeds the world remembers: tracks_lost (by maren, day 1).";
        let opening = |told: &Told| {
            let told = told.briefings();
            let opening = told.iter().find(|b| b.contains("Open it for the table"));
            opening.expect("an opening").clone()
        };
        let (before, told) = at_the_tower(11, None).await;
        let town = json!({"cmd": "load_scene", "scene_id": "vale_town"});
        let loaded = before.observed("dm", town.clone()).await.expect("the town");
        before.follow_events(&loaded.events).await.expect("opened");
        assert!(!opening(&told).contains("Deeds the world remembers"));
        let yard = json!({
            "cmd": "load_scene", "scene_id": "deeds_yard", "party": ["bren", "maren"],
        });
        assert!(before.observed("dm", yard).await.expect("the yard").ok);
        let tracks = json!({
            "cmd": "request_check", "actor": "maren",
            "check": {"kind": "scenario", "check_id": "count_tracks"},
        });
        assert!(before.observed("dm", tracks).await.expect("a check").ok);
        let saved = before.observed("dm", json!({"cmd": "save_roster"})).await;
        let Some(CommandResult::SaveRoster { roster, .. }) = saved.expect("a roster").result else {
            panic!("no roster");
        };

        let (after, told) = at_the_tower(3, Some(&roster)).await;
        let loaded = after.observed("dm", town).await.expect("the town");
        after.follow_events(&loaded.events).await.expect("opened");
        let opening = opening(&told);
        assert!(opening.contains(remembered), "{opening}");
    }

    /// Rule V2 (exit row 8): over eight seeds the engine's die picks every variant, and the
    /// opening tells the Narrator who is here in the one it picked and in no other.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_narrator_is_told_the_variant_the_engine_rolled() {
        let mut met = BTreeSet::new();
        for seed in 1..=8 {
            let (_table, told, variant) = den(seed, 0).await;
            let told = told.briefings();
            let opening = told.iter().find(|b| b.contains("Open it for the table"));
            let opening = opening.expect("an opening");
            assert!(
                opening.contains(&format!("The part of {variant}.")),
                "{opening}"
            );
            assert_eq!(opening.matches("The part of ").count(), 1, "{opening}");
            // The people whose absence would have the opening refused are named before it is tried.
            assert!(opening.contains("- Persons: hild, odo\n"), "{opening}");
            met.insert(variant);
        }
        assert_eq!(met.len(), 3, "{met:?}");
    }

    /// An opening the model broke on doesn't lose who is here: the next wake says it, the one
    /// after a wake that ended well doesn't, and a new session can still ask for it (Codex on
    /// table #985).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_broken_opening_keeps_who_is_here() {
        let (table, told, variant) = den(1, 1).await;
        let part = format!("The part of {variant}.");
        for _ in 0..2 {
            let ask = vec![BriefingLine::TableTurn];
            let said = table.wake_dm(DmWake::TableTurn, None, ask).await;
            assert_eq!(said, Ok(None));
        }
        let heard: Vec<bool> = told.briefings().iter().map(|b| b.contains(&part)).collect();
        assert_eq!(heard, [true, true, false]);
        let who = format!("- Persons: hild, odo\n{part}");
        assert_eq!(table.dm_tools.who_here(), Some(who));
    }

    /// A person stands with their own stat block and coin, whatever entry the Narrator names
    /// (MAP-71): in the first live Yellow Flag each stood as the pack's weretiger, with no coin
    /// to pay a wage from.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_person_stands_as_themselves_whatever_entry_is_named() {
        let (table, _told, _variant) = den(1, 0).await;
        let tools = &table.dm_tools;
        let placed = tools
            .place_creature(Bringing {
                entry: "wolf",
                handle: "hild",
                near: Some("bren"),
                person: Some("hild"),
                ..Bringing::default()
            })
            .await
            .expect("an answer");
        assert!(placed.ok, "{placed:?}");
        let ask = json!({"cmd": "get_state"});
        let state = table.observed("dm", ask).await.expect("the state");
        let state = serde_json::to_value(&state).expect("a value");
        let creatures = state["result"]["state"]["creatures"].as_array();
        let hild = creatures.and_then(|c| c.iter().find(|c| c["handle"] == "hild"));
        assert_eq!(hild.expect("Hild")["hp_max"], 4, "a commoner's: {hild:?}");
        let gives = json!({"cmd": "give", "actor": "hild", "to": "bren",
            "what": {"kind": "coins", "coins": {"gp": 2}}});
        let paid = table.observed("dm", gives).await.expect("the wage");
        assert!(paid.ok, "{paid:?}");
    }

    /// Somebody of the header's `later` walks in as themselves (AGT-208): in a night game of the
    /// Yellow Flag Lora was refused twice, and the second try cost the table its narration.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_person_of_later_walks_in_as_themselves() {
        let (table, _told, _variant) = den(1, 0).await;
        let tools = &table.dm_tools;
        let place = async |handle: &str, person: Option<&str>| {
            let asked = Bringing {
                entry: "wolf",
                handle,
                near: Some("bren"),
                person,
                ..Bringing::default()
            };
            tools.place_creature(asked).await.expect("an answer")
        };
        let asa = place("asa_yard", Some("asa")).await;
        assert!(asa.ok, "{asa:?}");
        assert!(asa.text.starts_with("asa is here"), "{asa:?}");
        assert!(place("goblin_1", None).await.ok);
        // One person is one creature, whichever way they came in.
        let twice = tools.becomes("goblin_1", "asa").await.expect("an answer");
        assert!(!twice.ok, "{twice:?}");
        let yielded = tools.becomes("goblin_1", "snitt").await.expect("an answer");
        assert!(yielded.ok, "{yielded:?}");
        let again = place("snitt_2", Some("snitt")).await;
        assert!(again.text.contains("goblin_1 already"), "{again:?}");
        // Somebody the header doesn't know is still refused.
        assert!(!place("reeve_1", Some("reeve")).await.ok);
    }
}
