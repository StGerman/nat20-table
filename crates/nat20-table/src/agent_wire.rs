//! The table's end of the agent wire (CON-96, design `docs/design/agents-on-device-design.md` §3 to
//! §5, protocol §10): it carries each wake to the runtime the agents think in, and what the runtime
//! says back to the [`Referee`]. One runtime at a time: the player's device over a socket, or this
//! process ([`AgentWire::here`]). A `hello` takes the table over from the one before.
//!
//! The table seats its agents and hands their prompt pack to [`AgentWire::carry`] once (CON-97); a
//! runtime is welcomed after that, gets the pack and writes every model request from it.
//!
//! An agent opens an [`AgentSession`] and wakes it with [`AgentSession::wake`]. A wake waits while
//! no runtime can think, with its time standing still, and it answers as soon as the agent's move
//! counts; the runtime then finishes on its own, and its late calls still run.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::time::Duration;

use axum::body::Bytes;
use nat20_runtime::{
    AgentRuntime, Cut, OUTBOX, Outbox, Outgoing, Pack, PackSource, SharedTransport, ToolResult,
    ToolSet, TracedTool, TurnError, TurnTraces, UsageRecord, UsageSink, Written,
    api_equivalent_usd, can_read, error_of_failure, out_of_time, pack_id, priced, turn_clock,
    wake_name, wires,
};
use nat20_seat_contract::{
    AgentMind, AgentPack, BriefingLine, CLOSE_AGENTS_OUTDATED, CLOSE_AGENTS_REFUSED,
    CLOSE_AGENTS_REPLACED, HeldSession, PACK_VERSIONS, PlayersEffort, RefereeMessage,
    RuntimeMessage, WakeKind,
};
use serde_json::Value;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::heard_turns::{self, HeardTurn};
use crate::referee::{
    DEADLINE_GRACE, MAX_ARGUMENTS, Referee, TakenOver, TurnEnd, WakeSpec, epoch_of,
};
use crate::seat::Minds;

/// The largest frame a runtime may send: a batch of calls, each up to [`MAX_ARGUMENTS`] characters.
pub const MAX_FRAME: usize = 1024 * 1024;

/// How long a new runtime has to say `hello`.
const HELLO: Duration = Duration::from_secs(5);

/// How many calls one wake may make: far past any real one, it stops a runtime gone wrong.
const WAKE_BUDGET: u32 = 200;

/// How many messages of one wake may wait to be read.
const WAKE_INBOX: usize = 64;

/// How long a wake the table stopped waits for the runtime to say it stopped.
const STOPPING: Duration = Duration::from_secs(5);

/// A wake with no time of its own ends within this.
const NO_LIMIT: Duration = Duration::from_secs(24 * 60 * 60);

/// A table's end of the agent wire. Cheap to clone.
#[derive(Clone)]
pub struct AgentWire {
    inner: Arc<Inner>,
}

struct Inner {
    referee: Referee,
    state: Mutex<State>,
    /// Whether no runtime can think now: none is here, or it said its calls are held.
    held: watch::Sender<bool>,
    /// The table is stopping and no runtime is here: no wake waits any more.
    nobody: CancellationToken,
    /// The table's prompt pack, once its agents are seated: the same for the game's life.
    pack: watch::Sender<Option<CarriedPack>>,
    /// How the player asked the agents to think; nobody asks at an all-AI table.
    minds: OnceLock<watch::Receiver<Minds>>,
    revision: Arc<Revision>,
    /// Who is told of each finished turn; nobody when none.
    traces: Option<TurnTraces>,
}

/// A pack as it is served, and as this process reads it.
struct CarriedPack {
    id: String,
    body: Bytes,
    read: Arc<Pack>,
}

/// What the table holds an agent's wakes to.
#[derive(Debug, Clone, Default)]
pub struct WakeRules {
    /// The tools they may call.
    pub tools: Vec<String>,
    /// How long one may take, in milliseconds.
    pub limit_ms: Option<u64>,
    /// Another limit for the wakes of some kinds.
    pub limits_ms: HashMap<String, u64>,
}

/// How far apart the sessions and wakes of a story's openings are numbered: more than any has.
const NUMBERS_AN_OPENING: u64 = 1_000_000;

/// Gives the table's revision, once its engine runs.
type Revision = OnceLock<Box<dyn Fn() -> u64 + Send + Sync>>;

#[derive(Default)]
struct State {
    /// The sockets still to say `hello`.
    strangers: HashMap<u64, Outbox>,
    device: Option<Device>,
    sessions: HashMap<String, Session>,
    next_session: u64,
    wakes: HashMap<String, OpenWake>,
    usage: Option<UsageSink>,
    /// What each agent's last run cost, until the runtime says that run's end.
    spent: HashMap<String, UsageRecord>,
    /// The table is stopping: nobody waits for a runtime any more.
    stopping: bool,
}

/// The runtime that thinks for the table now.
struct Device {
    conn: u64,
    out: Outbox,
    /// It heard `welcome`.
    welcomed: bool,
    held: bool,
}

/// An agent's session now.
struct Session {
    number: u64,
    /// A runtime was woken in it, so its history is with that runtime alone.
    begun: bool,
}

/// Where a wake's own task hears of it.
struct OpenWake {
    /// What the turn cost, once the runtime said its end.
    usage: Option<UsageRecord>,
    inbox: mpsc::Sender<RuntimeMessage>,
    ended: Option<oneshot::Sender<TurnEnd>>,
    cut: CancellationToken,
    /// Cancelled with the wake, and when another `hello` takes the table: what the device before
    /// was writing then is not shown.
    writing: CancellationToken,
}

/// What a phone says a run cost, at this table's prices: its app may be older than they are. A model
/// this table doesn't price keeps the phone's.
fn priced_here(said: &UsageRecord) -> UsageRecord {
    let mut record = said.clone();
    if priced(&record.model) {
        record.api_equivalent_usd = api_equivalent_usd(
            &record.model,
            record.input_tokens,
            record.cache_read_tokens,
            record.cache_write_tokens,
            record.output_tokens,
        );
    }
    record
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl AgentWire {
    /// A wire with nobody on it.
    pub fn new() -> Self {
        AgentWire::traced(None)
    }

    fn traced(traces: Option<TurnTraces>) -> Self {
        let revision: Arc<Revision> = Arc::default();
        let read = revision.clone();
        AgentWire {
            inner: Arc::new(Inner {
                referee: Referee::new(move || read.get().map_or(0, |now| now())),
                state: Mutex::default(),
                held: watch::Sender::new(true),
                nobody: CancellationToken::new(),
                pack: watch::Sender::new(None),
                minds: OnceLock::new(),
                revision,
                traces,
            }),
        }
    }

    /// A wire whose agents think in this process, over `transport`, until a device takes them over.
    pub fn here(transport: SharedTransport) -> Self {
        AgentWire::here_traced(transport, None)
    }

    /// The same, with each finished turn told to `traces`: one thought here as its session had it,
    /// one thought on a device as the table heard it (`HeardTurn`).
    pub fn here_traced(transport: SharedTransport, traces: Option<TurnTraces>) -> Self {
        let wire = AgentWire::traced(traces.clone());
        wire.run_here(transport, traces);
        wire
    }

    /// The table's revision, the engine's log head, comes from `revision`. The first call counts.
    pub fn follow(&self, revision: impl Fn() -> u64 + Send + Sync + 'static) {
        let _ = self.inner.revision.set(Box::new(revision));
    }

    /// Numbers the sessions and wakes of a story opened for the `opening`-th time apart from those
    /// before: the phone may still hold some of them, under this table's name.
    pub fn number_from(&self, opening: u64) {
        let base = opening * NUMBERS_AN_OPENING;
        lock(&self.inner.state).next_session = base;
        self.inner.referee.number_from(base);
    }

    /// Where each run's usage record goes.
    pub fn usage_to(&self, sink: UsageSink) {
        lock(&self.inner.state).usage = Some(sink);
    }

    /// The prompt pack every agent of this table is written from. A pack a runtime could not use is
    /// an error here, before the game. The first one stays for the game's life.
    pub fn carry(&self, pack: &AgentPack) -> Result<(), String> {
        let body = serde_json::to_vec(pack).map_err(|e| format!("the prompt pack: {e}"))?;
        let id = pack_id(&body);
        let read = Arc::new(Pack::read(&id, &body)?);
        self.inner.referee.carry(id.clone());
        self.inner.pack.send_if_modified(|carried| {
            let first = carried.is_none();
            if first {
                let body = Bytes::from(body);
                *carried = Some(CarriedPack { id, body, read });
            }
            first
        });
        Ok(())
    }

    /// The table's prompt pack by its id, as JSON.
    pub fn pack(&self, id: &str) -> Option<Bytes> {
        self.inner.pack(id)
    }

    /// The human's window, whose `minds` new sessions think as.
    pub fn follow_minds(&self, minds: watch::Receiver<Minds>) {
        let _ = self.inner.minds.set(minds);
    }

    /// Opens a new session for `agent`, which thinks as the player asked; its session before is
    /// over.
    pub fn open(&self, agent: &str, rules: WakeRules) -> AgentSession {
        self.open_with(agent, rules, self.inner.asked_mind(agent))
    }

    /// The same, on the table's own model and effort whatever the player asked.
    pub fn open_own(&self, agent: &str, rules: WakeRules) -> AgentSession {
        self.open_with(agent, rules, None)
    }

    fn open_with(&self, agent: &str, rules: WakeRules, mind: Option<AgentMind>) -> AgentSession {
        let mut state = lock(&self.inner.state);
        state.next_session += 1;
        let number = state.next_session;
        let begun = false;
        state
            .sessions
            .insert(agent.into(), Session { number, begun });
        AgentSession {
            wire: self.clone(),
            agent: agent.into(),
            number,
            mind,
            rules,
            answered: Arc::default(),
            running: Mutex::default(),
        }
    }

    /// Runs the agents in this process, over `transport`, until another runtime takes over or the
    /// wire is dropped.
    fn run_here(&self, transport: SharedTransport, traces: Option<TurnTraces>) {
        let weak = Arc::downgrade(&self.inner);
        let packs: PackSource = {
            let weak = weak.clone();
            Arc::new(move |id| {
                let body = weak.upgrade().and_then(|inner| inner.pack(&id));
                let body = body.ok_or_else(|| "the table has no such pack".to_string());
                Box::pin(async move { body.map(Vec::from) })
            })
        };
        let id = wires::agent();
        let runtime = AgentRuntime::traced((id.version, id.hash), packs, transport, traces);
        let (out, outbox) = mpsc::channel(OUTBOX);
        lock(&self.inner.state).strangers.insert(LOCAL, out);
        tokio::spawn(run_local(weak, runtime, outbox));
    }

    /// The table is stopping: a wake with no runtime to think it through fails now, or as soon as
    /// the one that is here goes, rather than wait for another.
    pub fn stop_waiting(&self) {
        let mut state = lock(&self.inner.state);
        state.stopping = true;
        self.inner.tell_held(&state);
    }

    /// A runtime's socket arrived. Called by the server.
    pub async fn connect(&self, conn: u64, out: Outbox) {
        lock(&self.inner.state).strangers.insert(conn, out);
        let weak = Arc::downgrade(&self.inner);
        tokio::spawn(async move {
            tokio::time::sleep(HELLO).await;
            if let Some(inner) = weak.upgrade()
                && let Some(out) = lock(&inner.state).strangers.remove(&conn)
            {
                let _ = out.try_send(Outgoing::Close(CLOSE_AGENTS_REFUSED, "no hello"));
            }
        });
    }

    /// A text frame from that runtime.
    pub async fn frame(&self, conn: u64, text: String) {
        self.inner.frame(conn, &text);
    }

    /// That runtime's socket closed: its wakes wait for the next one.
    pub async fn gone(&self, conn: u64) {
        let mut state = lock(&self.inner.state);
        state.strangers.remove(&conn);
        if state.device.as_ref().is_some_and(|d| d.conn == conn) {
            self.inner.lose_device(&mut state);
        }
    }
}

impl Default for AgentWire {
    fn default() -> Self {
        AgentWire::new()
    }
}

/// The connection number of the runtime in this process; the server's own start at 1.
const LOCAL: u64 = 0;

/// Carries frames between the wire and the runtime in this process.
async fn run_local(wire: Weak<Inner>, runtime: AgentRuntime, mut outbox: mpsc::Receiver<Outgoing>) {
    let (to_runtime, inbox) = mpsc::channel(OUTBOX);
    let (out, mut from_runtime) = mpsc::channel::<String>(OUTBOX);
    let serving = {
        let runtime = runtime.clone();
        tokio::spawn(async move { runtime.serve(inbox, out).await })
    };
    loop {
        tokio::select! {
            said = outbox.recv() => match said {
                Some(Outgoing::Text(text)) => {
                    let _ = to_runtime.send(text).await;
                }
                Some(Outgoing::Batch(texts)) => {
                    for text in texts {
                        let _ = to_runtime.send(text).await;
                    }
                }
                Some(Outgoing::Close(..)) | None => break,
            },
            Some(text) = from_runtime.recv() => match wire.upgrade() {
                Some(inner) => inner.frame(LOCAL, &text),
                None => break,
            },
        }
    }
    drop(to_runtime);
    runtime.stop();
    drop(from_runtime);
    let _ = serving.await;
}

impl Inner {
    /// How the player asked `agent` to think, when it is not as the pack says: the Narrator's
    /// model, or an AI player's effort. The suggester is nobody at the table, so it is not asked.
    fn asked_mind(&self, agent: &str) -> Option<AgentMind> {
        let minds = self.minds.get()?.borrow().clone();
        let read = self.pack.borrow().as_ref()?.read.clone();
        let own = &read.setup(agent)?.config;
        let mind = match own.role.as_deref()? {
            "dm" => AgentMind {
                model: minds.narrator_model?,
                effort: own.effort.clone(),
            },
            "player" => AgentMind {
                model: own.model.clone(),
                effort: effort_name(minds.players_effort?).into(),
            },
            _ => return None,
        };
        (mind.model != own.model || mind.effort != own.effort).then_some(mind)
    }

    fn pack(&self, id: &str) -> Option<Bytes> {
        let carried = self.pack.borrow();
        let carried = carried.as_ref().filter(|pack| pack.id == id)?;
        Some(carried.body.clone())
    }

    fn frame(self: &Arc<Self>, conn: u64, text: &str) {
        let message = serde_json::from_str::<RuntimeMessage>(text)
            .ok()
            .filter(well_formed);
        let mut state = lock(&self.state);
        let stranger = state.strangers.remove(&conn);
        let here = state.device.as_ref().is_some_and(|d| d.conn == conn);
        match (message, stranger) {
            (
                Some(RuntimeMessage::Hello {
                    sessions,
                    checkpoints,
                    ..
                }),
                Some(out),
            ) => {
                self.take_over(&mut state, conn, out, &sessions, checkpoints);
            }
            (_, Some(out)) => {
                let (code, why) = if outdated(text) {
                    (CLOSE_AGENTS_OUTDATED, "this app needs an update")
                } else {
                    (CLOSE_AGENTS_REFUSED, "wrong hello")
                };
                let _ = out.try_send(Outgoing::Close(code, why));
            }
            _ if !here => {}
            (Some(message), None) if !matches!(message, RuntimeMessage::Hello { .. }) => {
                self.heard(&mut state, message);
            }
            _ => self.refuse_device(&mut state, "not an agent message"),
        }
    }

    /// A good `hello`: this runtime thinks for the table now, and the one before it is closed.
    fn take_over(
        self: &Arc<Self>,
        state: &mut State,
        conn: u64,
        out: Outbox,
        sessions: &[HeldSession],
        checkpoints: Vec<String>,
    ) {
        if let Some(before) = state.device.take() {
            let why = "another device runs the agents";
            let _ = before
                .out
                .try_send(Outgoing::Close(CLOSE_AGENTS_REPLACED, why));
        }
        state.device = Some(Device {
            conn,
            out,
            welcomed: false,
            held: false,
        });
        self.tell_held(state);
        // A session begun on another runtime is over: its agent opens another.
        state.sessions.retain(|agent, now| {
            !now.begun
                || sessions
                    .iter()
                    .any(|held| held.agent == *agent && held.session == now.number)
        });
        for open in state.wakes.values_mut() {
            open.writing.cancel();
            open.writing = open.cut.child_token();
        }
        // The epoch turns with the device, under one lock: a handler of the device before finds
        // itself out of date and changes nothing.
        let taken = self.referee.take_over();
        tokio::spawn(welcome(Arc::downgrade(self), conn, taken, checkpoints));
    }

    /// A message of the runtime that is here.
    fn heard(self: &Arc<Self>, state: &mut State, message: RuntimeMessage) {
        let epoch = self.referee.epoch();
        let stale = epoch_of(&message) != Some(epoch);
        let wake = match &message {
            RuntimeMessage::ToolCalls { wake, .. }
            | RuntimeMessage::Writing { wake, .. }
            | RuntimeMessage::TurnDone { wake, .. }
            | RuntimeMessage::TurnFailed { wake, .. }
            | RuntimeMessage::Cancelled { wake, .. } => wake.clone(),
            _ if stale => String::new(),
            RuntimeMessage::Held { held, .. } => {
                if let Some(device) = &mut state.device {
                    device.held = *held;
                }
                return self.tell_held(state);
            }
            RuntimeMessage::Usage { record, .. } => {
                let record = priced_here(record);
                if let Some(usage) = &state.usage {
                    usage(record.clone());
                }
                state.spent.insert(record.agent.clone(), record);
                return;
            }
            RuntimeMessage::Hello { .. } => return,
        };
        if stale {
            return self.send(state, &RefereeMessage::Stale { epoch });
        }
        if matches!(
            message,
            RuntimeMessage::TurnDone { .. }
                | RuntimeMessage::TurnFailed { .. }
                | RuntimeMessage::Cancelled { .. }
        ) {
            self.settle_usage(state, &wake);
        }
        let Some(open) = state.wakes.get(&wake) else {
            // Its wake is over: a call hears so, and nothing else needs an answer.
            if matches!(message, RuntimeMessage::ToolCalls { .. }) {
                let inner = self.clone();
                tokio::spawn(async move { inner.refer(message, no_tools).await });
            }
            return;
        };
        if let Err(full) = open.inbox.try_send(message)
            && !matches!(full.into_inner(), RuntimeMessage::Writing { .. })
        {
            self.refuse_device(state, "too many messages");
        }
    }

    /// The runtime says `wake`'s end. It says what a run cost just before that run's end, and an
    /// agent's runs come one at a time, so the usage it said last of this agent is this wake's; it
    /// goes with a wake that is over here already, never to the agent's next one.
    fn settle_usage(&self, state: &mut State, wake: &str) {
        let agent = self.referee.agent_of(wake);
        let usage = agent.and_then(|agent| state.spent.remove(&agent));
        if let Some(open) = state.wakes.get_mut(wake) {
            open.usage = usage;
        }
    }

    /// Hands one message to the referee and sends what it answers, unless another `hello` came
    /// meanwhile: that runtime sends each call it still waits for again, and hears it then.
    async fn refer<R, F>(&self, message: RuntimeMessage, run: R)
    where
        R: Fn(String, String, Value) -> F,
        F: Future<Output = ToolResult> + Send + 'static,
    {
        let epoch = epoch_of(&message);
        let said = self.referee.handle(message, run).await;
        let mut state = lock(&self.state);
        self.tell_ends(&mut state);
        if epoch != Some(self.referee.epoch()) {
            return;
        }
        for message in said {
            self.send(&mut state, &message);
        }
    }

    /// What the text a device is writing for `wake` lives by; none for a device that is not here
    /// any more.
    fn writing(&self, epoch: u64, wake: &str) -> Option<CancellationToken> {
        let state = lock(&self.state);
        let open = state.wakes.get(wake)?;
        (epoch == self.referee.epoch()).then(|| open.writing.clone())
    }

    /// Tells each wake that ended how it did.
    fn tell_ends(&self, state: &mut State) {
        for (wake, end) in self.referee.take_ended() {
            let open = state.wakes.get_mut(&wake);
            if let Some(ended) = open.and_then(|open| open.ended.take()) {
                let _ = ended.send(end);
            }
        }
    }

    /// Sends to the runtime that is here; one that left too much unread is dropped, and its socket
    /// closes with its outbox.
    fn send(&self, state: &mut State, message: &RefereeMessage) {
        let Some(device) = state.device.as_ref().filter(|d| d.welcomed) else {
            return;
        };
        let text = serde_json::to_string(message).expect("agent messages serialize");
        if device.out.try_send(Outgoing::Text(text)).is_err() {
            self.lose_device(state);
        }
    }

    fn refuse_device(&self, state: &mut State, why: &'static str) {
        if let Some(device) = &state.device {
            let _ = device
                .out
                .try_send(Outgoing::Close(CLOSE_AGENTS_REFUSED, why));
        }
        self.lose_device(state);
    }

    fn lose_device(&self, state: &mut State) {
        state.device = None;
        self.tell_held(state);
    }

    /// Says whether any runtime can think now. When one can again, every open wake's time starts
    /// over.
    fn tell_held(&self, state: &State) {
        if state.stopping && state.device.is_none() {
            self.nobody.cancel();
        }
        let ready = ready(state);
        self.held.send_if_modified(|held| {
            let changed = *held == ready;
            if changed && ready {
                self.referee.restart_clocks();
            }
            *held = !ready;
            changed
        });
    }
}

/// Whether a runtime can think now.
fn ready(state: &State) -> bool {
    matches!(&state.device, Some(device) if device.welcomed && !device.held)
}

/// The tools of a message whose wake is over: the referee runs none.
async fn no_tools(_agent: String, _name: String, _args: Value) -> ToolResult {
    refused("not now: that wake is over")
}

fn refused(text: &str) -> ToolResult {
    ToolResult {
        text: text.into(),
        is_error: true,
        settles_as: None,
    }
}

/// Says `welcome` and what became of each open wake, unless another runtime came meanwhile. It
/// waits until the table's agents are seated and their pack is here.
async fn welcome(wire: Weak<Inner>, conn: u64, taken: TakenOver, checkpoints: Vec<String>) {
    let Some(mut pack) = wire.upgrade().map(|inner| inner.pack.subscribe()) else {
        return;
    };
    if pack.wait_for(Option::is_some).await.is_err() {
        return;
    }
    let Some(inner) = wire.upgrade() else {
        return;
    };
    let said = inner.referee.settle(taken, &checkpoints).await;
    let mut state = lock(&inner.state);
    inner.tell_ends(&mut state);
    let Some(device) = state.device.as_mut().filter(|d| d.conn == conn) else {
        return;
    };
    device.welcomed = true;
    for message in said {
        inner.send(&mut state, &message);
    }
    inner.tell_held(&state);
}

/// Whether `text` is the `hello` of a runtime that can't run this table's agents as it is built:
/// another version of the wire, whatever else that version says, or a pack too new for it.
fn outdated(text: &str) -> bool {
    let hello: Value = serde_json::from_str(text).unwrap_or_default();
    hello["type"] == "hello" && hello["wire"].is_u64() && hello["hash"].is_string()
}

/// The bounds the types can't say; a `hello` must be of this wire.
fn well_formed(message: &RuntimeMessage) -> bool {
    match message {
        RuntimeMessage::Hello {
            wire, hash, pack, ..
        } => {
            let own = wires::agent();
            *wire == own.version && *hash == own.hash && can_read(pack, &PACK_VERSIONS)
        }
        RuntimeMessage::Writing { arguments, .. } => arguments.chars().count() <= MAX_ARGUMENTS,
        RuntimeMessage::TurnFailed { detail, .. } => detail.chars().count() <= 500,
        _ => true,
    }
}

/// One agent's session: its wakes share the history its runtime keeps.
pub struct AgentSession {
    wire: AgentWire,
    agent: String,
    number: u64,
    /// What it thinks with, when the player chose it.
    mind: Option<AgentMind>,
    rules: WakeRules,
    /// Whether its model has answered: a wake of it wrote a call, made one or ended well.
    answered: Arc<AtomicBool>,
    /// The wakes not over yet, a settled one that still drains included.
    running: Mutex<Vec<Running>>,
}

struct Running {
    cut: Cut,
    over: JoinHandle<()>,
}

/// Where a wake's caller hears its answer; taken by whoever answers first.
type Answer = Arc<Mutex<Option<oneshot::Sender<Result<String, TurnError>>>>>;

fn answer_with(answer: &Answer, result: Result<String, TurnError>) {
    if let Some(answer) = lock(answer).take() {
        let _ = answer.send(result);
    }
}

impl AgentSession {
    /// Whether its history is gone: another runtime thinks for the table now, or a wake was
    /// interrupted. Its agent opens another.
    pub fn lost(&self) -> bool {
        let state = lock(&self.wire.inner.state);
        !holds(&state, &self.agent, self.number)
    }

    /// Wakes the agent and answers its last text, or nothing as soon as its move counts. `tools`
    /// runs the calls it makes, until the runtime is done with the wake.
    pub async fn wake(
        &self,
        kind: WakeKind,
        context: Vec<BriefingLine>,
        tools: Arc<dyn ToolSet>,
    ) -> Result<String, TurnError> {
        let limit = self
            .rules
            .limits_ms
            .get(&wake_name(kind))
            .copied()
            .or(self.rules.limit_ms)
            .filter(|ms| *ms > 0)
            .map_or(NO_LIMIT, Duration::from_millis);
        let cut = Cut::default();
        let over = CancellationToken::new();
        tokio::spawn(turn_clock(
            limit + DEADLINE_GRACE,
            Some(self.wire.inner.held.subscribe()),
            over.clone(),
            cut.clone(),
            out_of_time(&self.agent, limit),
        ));
        let (answer, answered) = oneshot::channel();
        let run = WakeRun {
            wire: self.wire.inner.clone(),
            session: self.number,
            spec: WakeSpec {
                agent: self.agent.clone(),
                session: self.number,
                mind: self.mind.clone(),
                kind,
                events: Vec::new(),
                context,
                tools: self.rules.tools.clone(),
                budget: WAKE_BUDGET,
                deadline: limit,
            },
            tools,
            cut: cut.clone(),
            answer: Arc::new(Mutex::new(Some(answer))),
            answered: self.answered.clone(),
        };
        {
            let mut running = lock(&self.running);
            running.retain(|run| !run.over.is_finished());
            running.push(Running {
                cut: cut.clone(),
                over: tokio::spawn(async move {
                    run.go().await;
                    over.cancel();
                }),
            });
        }
        let cancelled = || TurnError::Cancelled(format!("{}: turn cancelled", self.agent));
        let answer = tokio::select! {
            biased;
            answer = answered => answer.unwrap_or_else(|_| Err(cancelled())),
            () = cut.token().cancelled() => Err(cut.why().unwrap_or_else(cancelled)),
        };
        self.answered.fetch_or(answer.is_ok(), Ordering::Relaxed);
        answer
    }

    /// The model the player chose for it, while that model has answered nothing: a wake that failed
    /// may have asked for one their sign-in no longer has, and it has changed nothing yet.
    pub fn unproven_model(&self) -> Option<&str> {
        let mind = self.mind.as_ref()?;
        (!self.answered.load(Ordering::Relaxed)).then_some(&mind.model)
    }

    /// Stops the latest wake; one that settled just stops draining.
    pub fn cancel(&self) {
        if let Some(run) = lock(&self.running).last() {
            run.cut.with(self.cancelled());
        }
    }

    /// Stops every wake and waits until each is over.
    pub async fn close(&self) {
        let running = std::mem::take(&mut *lock(&self.running));
        for run in &running {
            run.cut.with(self.cancelled());
        }
        for run in running {
            let _ = run.over.await;
        }
    }

    /// Waits until every wake is over by itself, a settled one that still drains included.
    #[cfg(test)]
    pub async fn drained(&self) {
        let running = std::mem::take(&mut *lock(&self.running));
        for run in running {
            let _ = run.over.await;
        }
    }

    fn cancelled(&self) -> TurnError {
        TurnError::Cancelled(format!("{}: turn cancelled", self.agent))
    }
}

/// Whether `agent`'s session now is still this one.
fn holds(state: &State, agent: &str, number: u64) -> bool {
    state
        .sessions
        .get(agent)
        .is_some_and(|now| now.number == number)
}

/// An effort as the pack names it.
pub fn effort_name(effort: PlayersEffort) -> &'static str {
    match effort {
        PlayersEffort::Low => "low",
        PlayersEffort::Medium => "medium",
        PlayersEffort::High => "high",
    }
}

/// The agent's session is another now.
struct SessionGone;

/// A wake a runtime was sent, and where its own task hears of it.
struct SentWake {
    wake: String,
    inbox: mpsc::Receiver<RuntimeMessage>,
    ended: oneshot::Receiver<TurnEnd>,
    /// Its trace so far, when a device thinks it and the table traces.
    turn: Option<Arc<HeardTurn>>,
}

/// One wake, from its opening to the runtime's last word on it.
struct WakeRun {
    wire: Arc<Inner>,
    session: u64,
    spec: WakeSpec,
    tools: Arc<dyn ToolSet>,
    cut: Cut,
    answer: Answer,
    /// Its session's own.
    answered: Arc<AtomicBool>,
}

impl WakeRun {
    async fn go(self) {
        let mut held = self.wire.held.subscribe();
        let sent = loop {
            tokio::select! {
                biased;
                // Cut before any runtime heard of it.
                () = self.cut.token().cancelled() => return,
                () = self.wire.nobody.cancelled() => return self.nobody_thinks(),
                _ = held.wait_for(|held| !held) => {}
            }
            match self.open() {
                Ok(Some(sent)) => break sent,
                // The runtime went as the wake was on its way: it waits for the next one.
                Ok(None) => {}
                Err(SessionGone) => return self.nobody_thinks(),
            }
        };
        let SentWake {
            wake,
            mut inbox,
            mut ended,
            turn,
        } = sent;
        // Until the wake is over, or it was cut.
        let end = loop {
            tokio::select! {
                biased;
                end = &mut ended => {
                    // Traced first: whoever waits for a game's last turn may then end the game.
                    let end = end.unwrap_or(TurnEnd::Cancelled);
                    self.close(&wake, turn, end.clone());
                    return self.ended(end);
                }
                () = self.cut.token().cancelled() => {
                    self.stop(&wake, &mut inbox, &mut held).await;
                    break TurnEnd::Cancelled;
                }
                () = self.wire.nobody.cancelled() => {
                    self.nobody_thinks();
                    self.wire.referee.cancel(&wake).await;
                    break TurnEnd::Interrupted;
                }
                message = inbox.recv() => match message {
                    Some(message) => self.hear(message, turn.as_ref()).await,
                    None => break TurnEnd::Cancelled,
                },
            }
        };
        self.close(&wake, turn, end);
    }

    /// Nobody hears of the wake any more, and its `turn` is traced.
    fn close(&self, wake: &str, turn: Option<Arc<HeardTurn>>, end: TurnEnd) {
        let usage = {
            let mut state = lock(&self.wire.state);
            let said = state.wakes.remove(wake).and_then(|open| open.usage);
            // Its device went away, maybe after it said the cost and before it said the end.
            let unsettled = (end == TurnEnd::Interrupted)
                .then(|| state.spent.remove(&self.spec.agent))
                .flatten();
            said.or(unsettled)
        };
        if let (Some(turn), Some(traces)) = (turn, &self.wire.traces) {
            traces(turn.over(end, usage));
        }
    }

    /// What the table will hear of this wake's turn, for its trace; none when nobody traces, or
    /// when the runtime in this process thinks it and traces it whole.
    fn turn_to_hear(&self, state: &State) -> Option<Arc<HeardTurn>> {
        self.wire.traces.as_ref()?;
        state.device.as_ref().filter(|d| d.conn != LOCAL)?;
        let pack = self.wire.pack.borrow().as_ref()?.read.clone();
        let first = !state.sessions.get(&self.spec.agent)?.begun;
        HeardTurn::new(&pack, &self.spec, first).map(Arc::new)
    }

    fn nobody_thinks(&self) {
        let why = format!("{}: no device holds its session", self.spec.agent);
        answer_with(&self.answer, Err(TurnError::ConnectionLost(why)));
    }

    /// Opens the wake at the referee and sends it; none while no runtime can think.
    fn open(&self) -> Result<Option<SentWake>, SessionGone> {
        let mut state = lock(&self.wire.state);
        if !holds(&state, &self.spec.agent, self.session) {
            return Err(SessionGone);
        }
        if !ready(&state) {
            return Ok(None);
        }
        let message = self.wire.referee.wake(self.spec.clone());
        let RefereeMessage::Wake { wake, .. } = &message else {
            return Ok(None);
        };
        let wake = wake.clone();
        let turn = self.turn_to_hear(&state);
        if let Some(session) = state.sessions.get_mut(&self.spec.agent) {
            session.begun = true;
        }
        let (to_wake, inbox) = mpsc::channel(WAKE_INBOX);
        let (end, ended) = oneshot::channel();
        let open = OpenWake {
            usage: None,
            inbox: to_wake,
            ended: Some(end),
            writing: self.cut.token().child_token(),
            cut: self.cut.token().clone(),
        };
        state.wakes.insert(wake.clone(), open);
        self.wire.send(&mut state, &message);
        Ok(Some(SentWake {
            wake,
            inbox,
            ended,
            turn,
        }))
    }

    async fn hear(&self, message: RuntimeMessage, turn: Option<&Arc<HeardTurn>>) {
        if matches!(
            message,
            RuntimeMessage::Writing { .. } | RuntimeMessage::ToolCalls { .. }
        ) {
            self.answered.store(true, Ordering::Relaxed);
        }
        if let RuntimeMessage::Writing {
            epoch,
            wake,
            name,
            after,
            arguments,
        } = &message
        {
            let Some(turn) = self.wire.writing(*epoch, wake) else {
                return;
            };
            let call = Written {
                name,
                after,
                args: arguments,
            };
            return self.tools.writing(call, &turn).await;
        }
        let run = |_: String, name: String, args: Value| {
            let (tools, cut, answer) = (self.tools.clone(), self.cut.clone(), self.answer.clone());
            let heard = turn.map(|turn| (turn.clone(), args.clone(), heard_turns::now()));
            async move {
                if cut.token().is_cancelled() {
                    return refused("not now: that wake is over");
                }
                let mut result = tools.run(&name, args).await;
                // The move counts unless the wake was cut first; its caller hears now.
                if result.settles_as.is_some()
                    && cut
                        .unless_cut(|| answer_with(&answer, Ok(String::new())))
                        .is_none()
                {
                    result.settles_as = None;
                }
                if let Some((turn, input, started)) = heard {
                    turn.called(TracedTool {
                        name,
                        call: 0,
                        started,
                        ended: heard_turns::now(),
                        input,
                        output: result.text.clone(),
                        refused: result.is_error,
                    });
                }
                result
            }
        };
        self.wire.refer(message, run).await;
    }

    fn ended(&self, end: TurnEnd) {
        let result = match end {
            TurnEnd::Done(text) => Ok(text),
            TurnEnd::Failed {
                failure,
                retryable,
                detail,
            } => Err(error_of_failure(failure, retryable, detail)),
            TurnEnd::Cancelled => Err(TurnError::Cancelled(format!(
                "{}: turn cancelled",
                self.spec.agent
            ))),
            TurnEnd::Interrupted => {
                // The runtime that thought it through is gone, and the history with it.
                let mut state = lock(&self.wire.state);
                if holds(&state, &self.spec.agent, self.session) {
                    state.sessions.remove(&self.spec.agent);
                }
                Err(TurnError::ConnectionLost(format!(
                    "{}: the device that ran its turn is gone",
                    self.spec.agent
                )))
            }
        };
        answer_with(&self.answer, result);
    }

    /// The wake was cut: it takes no more calls, and the runtime hears so. Waits a little for the
    /// runtime to say it stopped, which ends the run's records.
    async fn stop(
        &self,
        wake: &str,
        inbox: &mut mpsc::Receiver<RuntimeMessage>,
        held: &mut watch::Receiver<bool>,
    ) {
        let cancel = self.wire.referee.cancel(wake).await;
        {
            let mut state = lock(&self.wire.state);
            self.wire.tell_ends(&mut state);
            self.wire.send(&mut state, &cancel);
        }
        let stopped = async {
            while let Some(message) = inbox.recv().await {
                match message {
                    RuntimeMessage::Cancelled { .. }
                    | RuntimeMessage::TurnDone { .. }
                    | RuntimeMessage::TurnFailed { .. } => break,
                    RuntimeMessage::ToolCalls { .. } => self.wire.refer(message, no_tools).await,
                    _ => {}
                }
            }
        };
        tokio::select! {
            () = stopped => {}
            _ = held.wait_for(|held| *held) => {}
            () = tokio::time::sleep(STOPPING) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::pin::Pin;
    use std::sync::atomic::{AtomicU32, Ordering};

    use nat20_runtime::{
        CallEnd, CallItem, FakeTransport, FunctionTool, ResponsesCall, ScriptedAnswer, Shelf,
        ToolsFuture, Transport, streamed,
    };
    use nat20_seat_contract::{PackAgent, PackTool};
    use serde_json::json;
    use tokio::sync::Notify;

    use super::*;
    use crate::prompts::{Prompts, prompts_dir};

    const SOON: Duration = Duration::from_secs(5);

    /// A model that never answers, until its call is cancelled.
    #[derive(Default)]
    struct Silent {
        /// Told of each call.
        asked: Notify,
        /// Told of each call cancelled.
        left: Arc<Notify>,
    }

    impl Transport for Silent {
        fn post(&self, _: &Value, cancel: CancellationToken) -> ResponsesCall {
            self.asked.notify_one();
            let left = self.left.clone();
            streamed(Vec::new(), cancel.clone(), async move {
                cancel.cancelled().await;
                left.notify_one();
                CallEnd::of(0, None)
            })
        }
    }

    /// A model that calls each of `calls`, one a reply, then says `end`.
    fn model(calls: &'static [&'static str], end: &'static str) -> Arc<FakeTransport> {
        Arc::new(FakeTransport::new(move |_, n| {
            let item = match calls.get(n - 1) {
                Some(name) => json!({"type": "function_call", "call_id": format!("c{n}"),
                    "name": name, "arguments": "{}"}),
                None => json!({"type": "message", "role": "assistant",
                    "content": [{"type": "output_text", "text": end}]}),
            };
            let done = json!({"type": "response.completed", "response": {"output": [item]}});
            ScriptedAnswer {
                events: vec![CallItem::Data(done.to_string())],
                end: None,
            }
        }))
    }

    /// One tool, `strike`: it counts, waits until it may end, and settles when it is told to.
    #[derive(Default)]
    struct Strike {
        struck: AtomicU32,
        started: Notify,
        slow: Option<Arc<Notify>>,
        settles: bool,
    }

    impl ToolSet for Strike {
        fn tools(&self) -> Vec<FunctionTool> {
            vec![FunctionTool {
                name: "strike".into(),
                description: "Strikes.".into(),
                parameters: json!({"type": "object", "properties": {}}),
            }]
        }

        fn run<'a>(&'a self, name: &'a str, _: Value) -> ToolsFuture<'a> {
            Box::pin(async move {
                self.struck.fetch_add(1, Ordering::SeqCst);
                self.started.notify_one();
                if let Some(go) = &self.slow {
                    go.notified().await;
                }
                ToolResult {
                    settles_as: self.settles.then(|| name.to_string()),
                    ..said("it lands")
                }
            })
        }
    }

    fn said(text: &str) -> ToolResult {
        ToolResult {
            is_error: false,
            ..refused(text)
        }
    }

    /// Maren's prompt pack: the table's own files and her one tool.
    fn pack() -> AgentPack {
        pack_on("m")
    }

    fn pack_on(model: &str) -> AgentPack {
        let maren = PackAgent {
            agent: "maren".into(),
            role: "player".into(),
            model: model.into(),
            effort: "low".into(),
            prompt: Vec::new(),
            tools: vec![PackTool {
                name: "strike".into(),
                description: "Strikes.".into(),
                parameters: json!({"type": "object", "properties": {}}),
                read_early: false,
            }],
            ends_on: BTreeMap::new(),
        };
        let prompts = Prompts::from_files(&prompts_dir()).expect("the prompt files");
        prompts.pack(vec![maren])
    }

    /// A table whose agents are seated.
    fn seated(table: AgentWire) -> AgentWire {
        table.carry(&pack()).expect("the pack");
        table
    }

    fn open(table: &AgentWire) -> Arc<AgentSession> {
        Arc::new(table.open("maren", rules()))
    }

    fn rules() -> WakeRules {
        WakeRules {
            tools: vec!["strike".into()],
            ..WakeRules::default()
        }
    }

    /// A player's phone: a runtime with nothing of the table's in it but the wire. It gets the pack
    /// from `table` as it would over HTTP.
    fn phone(table: &AgentWire, transport: SharedTransport) -> AgentRuntime {
        let id = wires::agent();
        AgentRuntime::new((id.version, id.hash), packs(table), transport)
    }

    /// The same phone, which keeps its agents in `folder`.
    fn keeping(table: &AgentWire, transport: SharedTransport, folder: &Path) -> AgentRuntime {
        let id = wires::agent();
        let shelf = Shelf::new(folder, "the game's token");
        AgentRuntime::kept((id.version, id.hash), packs(table), transport, shelf)
    }

    fn packs(table: &AgentWire) -> PackSource {
        let table = table.clone();
        Arc::new(move |id| {
            let body = table.pack(&id).ok_or_else(|| "no such pack".to_string());
            Box::pin(async move { body.map(Vec::from) })
        })
    }

    /// An empty folder for one test.
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("nat20-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder
    }

    /// What the model read of each tool call, in the last request.
    fn answers(model: &FakeTransport) -> Vec<Value> {
        let bodies = model.bodies();
        let input = bodies.last().and_then(|body| body["input"].as_array());
        let items = input.into_iter().flatten();
        items
            .filter(|item| item["type"] == "function_call_output")
            .map(|item| item["output"].clone())
            .collect()
    }

    /// Connects `phone` as `conn` until the task is aborted or the table closes it, with the close
    /// code.
    async fn connect(wire: &AgentWire, conn: u64, phone: &AgentRuntime) -> JoinHandle<u16> {
        let (out, mut outbox) = mpsc::channel(OUTBOX);
        wire.connect(conn, out).await;
        let (wire, phone) = (wire.clone(), phone.clone());
        tokio::spawn(async move {
            let (to_phone, inbox) = mpsc::channel(OUTBOX);
            let (from, mut from_phone) = mpsc::channel(OUTBOX);
            tokio::spawn(async move { phone.serve(inbox, from).await });
            loop {
                tokio::select! {
                    said = outbox.recv() => match said {
                        Some(Outgoing::Text(text)) => {
                            let _ = to_phone.send(text).await;
                        }
                        Some(Outgoing::Batch(_)) => unreachable!("the wire sends one by one"),
                        Some(Outgoing::Close(code, _)) => return code,
                        None => return 0,
                    },
                    Some(text) = from_phone.recv() => wire.frame(conn, text).await,
                }
            }
        })
    }

    /// The phone's connection drops, and the table hears so.
    async fn drops(wire: &AgentWire, conn: u64, link: JoinHandle<u16>) {
        link.abort();
        let _ = link.await;
        wire.gone(conn).await;
    }

    type Waking = JoinHandle<Result<String, TurnError>>;

    fn wake(session: &Arc<AgentSession>, tools: Arc<Strike>) -> Waking {
        let session = session.clone();
        let context = vec![crate::briefing::data("The yard is quiet.")];
        tokio::spawn(async move { session.wake(WakeKind::Declare, context, tools).await })
    }

    /// Sooner than the time a prompt's reading has (5 seconds).
    async fn at_once<T>(what: impl Future<Output = T>) -> T {
        let limit = Duration::from_secs(2);
        tokio::time::timeout(limit, what).await.expect("at once")
    }

    async fn soon<T>(what: impl Future<Output = T>) -> T {
        tokio::time::timeout(SOON, what).await.expect("in time")
    }

    /// The phone's connection drops while its call runs: the call lands once, and the wake goes on
    /// from where it was on the next connection.
    #[tokio::test]
    async fn a_dropped_connection_costs_no_wake_and_strikes_once() {
        let table = seated(AgentWire::new());
        let phone = phone(&table, model(&["strike"], "It is done."));
        let link = connect(&table, 1, &phone).await;
        let session = open(&table);
        let go = Arc::new(Notify::new());
        let strike = Arc::new(Strike {
            slow: Some(go.clone()),
            ..Strike::default()
        });
        let waking = wake(&session, strike.clone());
        soon(strike.started.notified()).await;
        drops(&table, 1, link).await;
        go.notify_one();
        let _link = connect(&table, 2, &phone).await;
        assert_eq!(soon(waking).await.unwrap(), Ok("It is done.".into()));
        assert_eq!(strike.struck.load(Ordering::SeqCst), 1);
        assert!(!session.lost(), "the phone kept its history");
    }

    /// The system takes the app away while its call runs: the call lands once, and the app opened
    /// anew ends the wake from where it was, in the same session.
    #[tokio::test]
    async fn a_killed_app_goes_on_and_strikes_once() {
        let folder = folder("killed-app");
        let table = seated(AgentWire::new());
        let killed = keeping(&table, model(&["strike"], "Never said."), &folder);
        let link = connect(&table, 1, &killed).await;
        let session = open(&table);
        let go = Arc::new(Notify::new());
        let strike = Arc::new(Strike {
            slow: Some(go.clone()),
            ..Strike::default()
        });
        let waking = wake(&session, strike.clone());
        soon(strike.started.notified()).await;
        drops(&table, 1, link).await;
        killed.stop();
        go.notify_one();

        let anew = model(&[], "It is done.");
        let phone = keeping(&table, anew.clone(), &folder);
        let _link = connect(&table, 2, &phone).await;
        assert_eq!(soon(waking).await.unwrap(), Ok("It is done.".into()));
        assert_eq!(strike.struck.load(Ordering::SeqCst), 1);
        assert_eq!(answers(&anew), [json!("it lands")]);
        assert!(!session.lost(), "the agent kept its history");
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// An app closed between two wakes: the agent thinks the next one with its history.
    #[tokio::test]
    async fn a_closed_app_keeps_its_agents_history() {
        let folder = folder("closed-app");
        let table = seated(AgentWire::new());
        let closed = keeping(&table, model(&["strike"], "I hit it."), &folder);
        let link = connect(&table, 1, &closed).await;
        let session = open(&table);
        let first = soon(wake(&session, Arc::default())).await.unwrap();
        assert_eq!(first, Ok("I hit it.".into()));
        drops(&table, 1, link).await;
        closed.stop();

        let anew = model(&[], "And again.");
        let _link = connect(&table, 2, &keeping(&table, anew.clone(), &folder)).await;
        let next = soon(wake(&session, Arc::default())).await.unwrap();
        assert_eq!(next, Ok("And again.".into()));
        assert_eq!(answers(&anew), [json!("it lands")]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// A seated table whose human asks for its agents' `minds`.
    fn asked(minds: Minds) -> (AgentWire, watch::Sender<Minds>) {
        let table = seated(AgentWire::new());
        let (ask, minds) = watch::channel(minds);
        table.follow_minds(minds);
        (table, ask)
    }

    fn effort(effort: PlayersEffort) -> Minds {
        Minds {
            narrator_model: Some("another".into()),
            players_effort: Some(effort),
        }
    }

    /// The model and effort of each request.
    fn thought_with(model: &FakeTransport) -> Vec<(Value, Value)> {
        let bodies = model.bodies();
        let of = |body: &Value| (body["model"].clone(), body["reasoning"]["effort"].clone());
        bodies.iter().map(of).collect()
    }

    /// An AI player thinks as hard as the human asked when its session began, through a change and
    /// an app the system killed, and as they ask now in the next one. The Narrator's model is not
    /// theirs (CON-142).
    #[tokio::test]
    async fn a_session_keeps_the_effort_it_began_with() {
        let folder = folder("minds");
        let (table, ask) = asked(effort(PlayersEffort::High));
        let first = model(&["strike"], "I hit it.");
        let closed = keeping(&table, first.clone(), &folder);
        let link = connect(&table, 1, &closed).await;
        let session = open(&table);
        let said = soon(wake(&session, Arc::default())).await.unwrap();
        assert_eq!(said, Ok("I hit it.".into()));
        let high = (json!("m"), json!("high"));
        assert_eq!(thought_with(&first), [high.clone(), high.clone()]);
        ask.send_replace(effort(PlayersEffort::Medium));
        drops(&table, 1, link).await;
        closed.stop();

        let anew = model(&[], "And again.");
        let _link = connect(&table, 2, &keeping(&table, anew.clone(), &folder)).await;
        let _ = soon(wake(&session, Arc::default())).await.unwrap();
        let _ = soon(wake(&open(&table), Arc::default())).await.unwrap();
        assert_eq!(thought_with(&anew), [high, (json!("m"), json!("medium"))]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// An app killed while its call ran ends the turn as hard as it began it.
    #[tokio::test]
    async fn a_killed_app_keeps_its_agents_mind() {
        let folder = folder("killed-mind");
        let (table, _ask) = asked(effort(PlayersEffort::High));
        let killed = keeping(&table, model(&["strike"], "Never said."), &folder);
        let link = connect(&table, 1, &killed).await;
        let session = open(&table);
        let go = Arc::new(Notify::new());
        let strike = Arc::new(Strike {
            slow: Some(go.clone()),
            ..Strike::default()
        });
        let waking = wake(&session, strike.clone());
        soon(strike.started.notified()).await;
        drops(&table, 1, link).await;
        killed.stop();
        go.notify_one();

        let anew = model(&[], "It is done.");
        let _link = connect(&table, 2, &keeping(&table, anew.clone(), &folder)).await;
        assert_eq!(soon(waking).await.unwrap(), Ok("It is done.".into()));
        assert_eq!(thought_with(&anew), [(json!("m"), json!("high"))]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// The wake answers as soon as the move counts; the run ends on its own after it.
    #[tokio::test]
    async fn a_move_that_counts_answers_before_the_run_ends() {
        let table = seated(AgentWire::here(model(&["strike"], "And a long goodbye.")));
        let session = open(&table);
        let strike = Arc::new(Strike {
            settles: true,
            ..Strike::default()
        });
        let answer = soon(wake(&session, strike)).await.unwrap();
        assert_eq!(answer, Ok(String::new()));
        let next = soon(wake(&session, Arc::default())).await.unwrap();
        assert_eq!(
            next,
            Ok("And a long goodbye.".into()),
            "the session goes on"
        );
    }

    /// A phone takes the agents over from the table's own process: the wake that was running is
    /// lost with its session, and a new session thinks on the phone.
    #[tokio::test]
    async fn a_phone_takes_the_agents_over() {
        let silent = Arc::new(Silent::default());
        let table = seated(AgentWire::here(silent.clone()));
        let old = open(&table);
        let waking = wake(&old, Arc::default());
        soon(silent.asked.notified()).await;
        let first = connect(&table, 1, &phone(&table, model(&[], "From the phone."))).await;
        let lost = soon(waking).await.unwrap();
        assert!(
            matches!(lost, Err(TurnError::ConnectionLost(_))),
            "{lost:?}"
        );
        assert!(old.lost());
        let session = open(&table);
        let answer = soon(wake(&session, Arc::default())).await.unwrap();
        assert_eq!(answer, Ok("From the phone.".into()));
        // A second phone closes the first.
        let _second = connect(&table, 2, &phone(&table, model(&[], "From another."))).await;
        assert_eq!(soon(first).await.unwrap(), CLOSE_AGENTS_REPLACED);
        assert!(session.lost());
    }

    /// A prompt still being read by itself (AGT-214) is let go when another phone takes the agents,
    /// and when the table calls off the wake behind it.
    #[tokio::test]
    async fn a_prompts_reading_is_let_go_with_its_wake() {
        let silent = Arc::new(Silent::default());
        let table = AgentWire::new();
        table.carry(&pack_on("gpt-6.2-sol")).expect("the pack");
        let first = phone(&table, silent.clone());
        let link = connect(&table, 1, &first).await;
        let session = open(&table);
        let waking = wake(&session, Arc::default());
        soon(silent.asked.notified()).await;
        session.cancel();
        at_once(silent.left.notified()).await;
        assert!(soon(waking).await.unwrap().is_err());

        let session = open(&table);
        let waking = wake(&session, Arc::default());
        soon(silent.asked.notified()).await;
        let _second = connect(&table, 2, &phone(&table, model(&[], "Here."))).await;
        assert_eq!(soon(link).await.unwrap(), CLOSE_AGENTS_REPLACED);
        // As the app does on that code.
        first.stop();
        at_once(silent.left.notified()).await;
        assert!(soon(waking).await.unwrap().is_err());
    }

    /// The table traces each turn a phone thinks: one that ended with the tokens the phone said,
    /// and one the phone went away in the middle of, once another phone takes the table.
    #[tokio::test]
    async fn a_phones_turns_are_traced_by_the_table() {
        let (table, mut traced) = tracing();
        let silent = Arc::new(Silent::default());
        let struck = model(&["strike"], "I hit it.");
        let first = connect(&table, 1, &phone(&table, struck)).await;
        let session = open(&table);
        soon(wake(&session, Arc::default())).await.unwrap().unwrap();
        let turn = soon(traced.recv()).await.unwrap();
        assert_eq!(
            (turn.seat.as_str(), turn.final_text.as_str()),
            ("maren", "I hit it.")
        );
        assert_eq!(
            (turn.tools[0].name.as_str(), turn.tools[0].refused),
            ("strike", false)
        );
        assert_eq!((turn.usage.session_turn, turn.usage.api_calls), (1, 2));
        assert_eq!(turn.calls.len(), 1);
        assert!(turn.system_prompt.is_some());

        drops(&table, 1, first).await;
        let _second = connect(&table, 2, &phone(&table, silent.clone())).await;
        let session = open(&table);
        let waking = wake(&session, Arc::default());
        soon(silent.asked.notified()).await;
        let _third = connect(&table, 3, &phone(&table, model(&[], "Here."))).await;
        assert!(soon(waking).await.unwrap().is_err());
        let turn = soon(traced.recv()).await.unwrap();
        assert_eq!(turn.usage.outcome, nat20_runtime::Outcome::Cancelled);
        assert!(turn.calls.is_empty(), "nobody said what it cost");
    }

    /// With no phone a wake waits and its time stands still; a table that stops waits no more.
    #[tokio::test(start_paused = true)]
    async fn a_wake_waits_for_a_phone_until_the_table_stops() {
        let table = seated(AgentWire::new());
        let quick = WakeRules {
            limit_ms: Some(50),
            ..rules()
        };
        let session = Arc::new(table.open("maren", quick));
        let waking = wake(&session, Arc::default());
        tokio::time::sleep(DEADLINE_GRACE + Duration::from_millis(200)).await;
        assert!(!waking.is_finished(), "no time runs without a phone");
        let phone = phone(&table, model(&[], "Here now."));
        let link = connect(&table, 1, &phone).await;
        assert_eq!(soon(waking).await.unwrap(), Ok("Here now.".into()));
        drops(&table, 1, link).await;
        let waking = wake(&session, Arc::default());
        table.stop_waiting();
        assert!(soon(waking).await.unwrap().is_err());
    }

    /// A table that stops while the phone thinks ends the wake as the phone goes.
    #[tokio::test]
    async fn a_stopped_table_leaves_no_wake_behind() {
        let silent = Arc::new(Silent::default());
        let table = seated(AgentWire::new());
        let link = connect(&table, 1, &phone(&table, silent.clone())).await;
        let session = open(&table);
        let waking = wake(&session, Arc::default());
        soon(silent.asked.notified()).await;
        table.stop_waiting();
        assert!(!waking.is_finished(), "the phone still thinks");
        drops(&table, 1, link).await;
        assert!(soon(waking).await.unwrap().is_err());
    }

    /// The table calls a wake off: it hears so at once, and the agent wakes again after it.
    #[tokio::test]
    async fn a_cancelled_wake_ends_at_once() {
        let silent = Arc::new(Silent::default());
        let table = seated(AgentWire::here(silent.clone()));
        let session = open(&table);
        let waking = wake(&session, Arc::default());
        soon(silent.asked.notified()).await;
        session.cancel();
        let answer = soon(waking).await.unwrap();
        assert!(matches!(answer, Err(TurnError::Cancelled(_))), "{answer:?}");
        assert!(!session.lost());
        soon(session.close()).await;
    }

    /// A device built against another wire is refused, and the agents stay where they were.
    #[tokio::test]
    async fn a_device_of_another_wire_is_refused() {
        let table = seated(AgentWire::here(model(&[], "Still here.")));
        let session = open(&table);
        let own = wires::agent();
        let mut older = PACK_VERSIONS;
        older.templates -= 1;
        for (hello, close) in [
            (
                json!({"type": "hello", "wire": 1, "hash": own.hash}),
                CLOSE_AGENTS_OUTDATED,
            ),
            (
                json!({"type": "hello", "wire": own.version, "hash": "0", "pack": PACK_VERSIONS}),
                CLOSE_AGENTS_OUTDATED,
            ),
            (
                json!({"type": "hello", "wire": own.version, "hash": own.hash, "pack": older}),
                CLOSE_AGENTS_OUTDATED,
            ),
            (json!({"type": "hello"}), CLOSE_AGENTS_REFUSED),
            (json!("not a message"), CLOSE_AGENTS_REFUSED),
        ] {
            let (out, mut outbox) = mpsc::channel(OUTBOX);
            table.connect(1, out).await;
            table.frame(1, hello.to_string()).await;
            let answer = soon(outbox.recv()).await;
            assert!(
                matches!(answer, Some(Outgoing::Close(code, _)) if code == close),
                "{hello} is not closed with {close}"
            );
        }
        let answer = soon(wake(&session, Arc::default())).await.unwrap();
        assert_eq!(answer, Ok("Still here.".into()));
    }

    /// A socket that says what a test tells it to.
    async fn socket(table: &AgentWire, conn: u64) -> mpsc::Receiver<Outgoing> {
        let (out, outbox) = mpsc::channel(OUTBOX);
        table.connect(conn, out).await;
        outbox
    }

    fn hello(sessions: &Value, checkpoints: &Value) -> String {
        let own = wires::agent();
        json!({"type": "hello", "wire": own.version, "hash": own.hash, "pack": PACK_VERSIONS,
            "sessions": sessions, "checkpoints": checkpoints})
        .to_string()
    }

    async fn heard(outbox: &mut mpsc::Receiver<Outgoing>) -> Value {
        match soon(outbox.recv()).await {
            Some(Outgoing::Text(text)) => serde_json::from_str(&text).expect("a message"),
            Some(Outgoing::Close(code, why)) => panic!("closed with {code}: {why}"),
            _ => panic!("the wire let go"),
        }
    }

    /// A table that tells the turns it traces.
    fn tracing() -> (
        AgentWire,
        mpsc::UnboundedReceiver<nat20_runtime::TracedTurn>,
    ) {
        let (told, traced) = mpsc::unbounded_channel();
        let traces: TurnTraces = Arc::new(move |turn| {
            let _ = told.send(turn);
        });
        (seated(AgentWire::traced(Some(traces))), traced)
    }

    /// The usage of maren's run `n`, which read `n` tokens.
    fn usage(epoch: u64, n: u32) -> String {
        json!({"type": "usage", "epoch": epoch, "record": {
            "agent": "maren", "model": "gpt-6.2-sol", "effort": "low", "purpose": "declare",
            "session_turn": n, "outcome": "ok", "input_tokens": n, "cache_read_tokens": 0,
            "cache_write_tokens": 0, "output_tokens": 1, "api_calls": 1, "wall_ms": 5,
            "ttft_ms": null, "api_equivalent_usd": 0.0, "tools": [], "at": "2026-12-26T13:00:00Z"}})
        .to_string()
    }

    /// A wake is stopped while its phone is away, and the phone says what it cost only once the
    /// agent's next wake is open: the next one is traced with its own cost.
    #[tokio::test]
    async fn a_late_usage_is_not_the_next_wakes() {
        let (table, mut traced) = tracing();
        let session = open(&table);
        let mut before = socket(&table, 1).await;
        table.frame(1, hello(&json!([]), &json!([]))).await;
        assert_eq!(heard(&mut before).await["type"], "welcome");
        let waking = wake(&session, Arc::default());
        let first = heard(&mut before).await;
        table.gone(1).await;
        session.cancel();
        assert!(soon(waking).await.unwrap().is_err());
        let turn = soon(traced.recv()).await.unwrap();
        assert_eq!(turn.usage.outcome, nat20_runtime::Outcome::Cancelled);
        assert!(turn.calls.is_empty());

        let mut now = socket(&table, 2).await;
        let held = json!([{"agent": "maren", "session": first["session"]}]);
        table.frame(2, hello(&held, &json!([first["wake"]]))).await;
        assert_eq!(heard(&mut now).await["type"], "welcome");
        let waking = wake(&session, Arc::default());
        let second = heard(&mut now).await;
        let end = |kind: &str, wake: &Value| {
            let mut end = json!({"type": kind, "epoch": 2, "wake": wake});
            if kind == "turn_done" {
                end["text"] = "Done.".into();
            }
            end.to_string()
        };
        table.frame(2, usage(2, 1)).await;
        table.frame(2, end("cancelled", &first["wake"])).await;
        // The second's own cost never comes, and the first's is not put in its place.
        table.frame(2, end("turn_done", &second["wake"])).await;
        assert_eq!(soon(waking).await.unwrap(), Ok("Done.".into()));
        let turn = soon(traced.recv()).await.unwrap();
        assert_eq!(turn.final_text, "Done.");
        assert!(turn.calls.is_empty(), "{:?}", turn.usage);

        let waking = wake(&session, Arc::default());
        let third = heard(&mut now).await;
        table.frame(2, usage(2, 3)).await;
        table.frame(2, end("turn_done", &third["wake"])).await;
        soon(waking).await.unwrap().unwrap();
        assert_eq!(soon(traced.recv()).await.unwrap().usage.input_tokens, 3);
    }

    /// The phone says what a turn cost and goes away before it says the turn's end: the trace keeps
    /// the tokens, and says the turn was cut.
    #[tokio::test]
    async fn a_turn_lost_after_its_usage_is_cancelled_with_its_tokens() {
        let (table, mut traced) = tracing();
        let session = open(&table);
        let mut before = socket(&table, 1).await;
        table.frame(1, hello(&json!([]), &json!([]))).await;
        assert_eq!(heard(&mut before).await["type"], "welcome");
        let waking = wake(&session, Arc::default());
        assert_eq!(heard(&mut before).await["type"], "wake");
        table.frame(1, usage(1, 7)).await;
        let _now = socket(&table, 2).await;
        table.frame(2, hello(&json!([]), &json!([]))).await;
        assert!(soon(waking).await.unwrap().is_err());
        let turn = soon(traced.recv()).await.unwrap();
        assert_eq!(turn.usage.outcome, nat20_runtime::Outcome::Cancelled);
        assert_eq!((turn.usage.input_tokens, turn.calls.len()), (7, 1));
        // 7 tokens in and 1 out on Sol, though the phone's older app said nothing.
        assert_eq!(
            (turn.usage.api_equivalent_usd, turn.calls[0].usd),
            (0.000_024, 0.000_024)
        );
    }

    /// A second device takes the table before the first one was welcomed: the first one's answer,
    /// still on its way, changes nothing for the second.
    #[tokio::test]
    async fn a_late_welcome_leaves_the_next_device_alone() {
        let table = seated(AgentWire::new());
        let mut first = socket(&table, 1).await;
        let mut second = socket(&table, 2).await;
        // Neither welcome has run yet: nothing here waits for them.
        table.inner.frame(1, &hello(&json!([]), &json!([])));
        table.inner.frame(2, &hello(&json!([]), &json!([])));
        let welcome = heard(&mut second).await;
        assert_eq!(
            (&welcome["type"], &welcome["epoch"]),
            (&json!("welcome"), &json!(2))
        );
        let closed = soon(first.recv()).await;
        assert!(matches!(
            closed,
            Some(Outgoing::Close(CLOSE_AGENTS_REPLACED, _))
        ));
        assert_eq!(table.inner.referee.epoch(), 2);
    }

    /// A phone comes back while the first call of a batch still runs: the batch it sent before is
    /// out of date, and the phone hears nothing of that, only its own answers.
    #[tokio::test]
    async fn an_old_batch_tells_the_new_connection_nothing() {
        let table = seated(AgentWire::new());
        let session = open(&table);
        let go = Arc::new(Notify::new());
        let strike = Arc::new(Strike {
            slow: Some(go.clone()),
            ..Strike::default()
        });
        let mut before = socket(&table, 1).await;
        table.frame(1, hello(&json!([]), &json!([]))).await;
        assert_eq!(heard(&mut before).await["type"], "welcome");
        let _waking = wake(&session, strike.clone());
        let sent = heard(&mut before).await;
        let call = |op: u64| json!({"op": op, "name": "strike", "arguments": "{}"});
        let calls = |epoch: u64, calls: Value| {
            json!({"type": "tool_calls", "epoch": epoch, "wake": sent["wake"], "calls": calls})
                .to_string()
        };
        table.frame(1, calls(1, json!([call(1), call(2)]))).await;
        soon(strike.started.notified()).await;
        table.gone(1).await;
        let mut now = socket(&table, 2).await;
        let held = json!([{"agent": "maren", "session": sent["session"]}]);
        table.frame(2, hello(&held, &json!([sent["wake"]]))).await;
        assert_eq!(heard(&mut now).await["type"], "welcome");
        assert_eq!(heard(&mut now).await["type"], "resumed");
        table.frame(2, calls(2, json!([call(1)]))).await;
        go.notify_one();
        let answer = heard(&mut now).await;
        assert_eq!(answer["type"], "tool_results", "{answer}");
        assert_eq!(answer["results"][0]["op"], 1);
        assert_eq!(strike.struck.load(Ordering::SeqCst), 1);
    }

    /// Reads the narration while it is written, slowly, and keeps whether it may still be shown.
    #[derive(Default)]
    struct Slow {
        reading: Notify,
        go: Notify,
        shown: Mutex<Vec<bool>>,
    }

    impl ToolSet for Slow {
        fn tools(&self) -> Vec<FunctionTool> {
            Vec::new()
        }

        fn run<'a>(&'a self, _: &'a str, _: Value) -> ToolsFuture<'a> {
            Box::pin(async { said("it lands") })
        }

        fn writing<'a>(
            &'a self,
            _: Written<'a>,
            turn: &'a CancellationToken,
        ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
            Box::pin(async move {
                self.reading.notify_one();
                self.go.notified().await;
                lock(&self.shown).push(!turn.is_cancelled());
            })
        }
    }

    /// Another device takes the table while the table still reads what the first one was writing:
    /// that text is not shown.
    #[tokio::test]
    async fn a_replaced_device_writes_nothing_more() {
        let table = seated(AgentWire::new());
        let session = open(&table);
        let mut before = socket(&table, 1).await;
        table.frame(1, hello(&json!([]), &json!([]))).await;
        assert_eq!(heard(&mut before).await["type"], "welcome");
        let slow = Arc::new(Slow::default());
        let waking = {
            let (session, slow) = (session.clone(), slow.clone());
            tokio::spawn(async move { session.wake(WakeKind::Narrate, Vec::new(), slow).await })
        };
        let wake = heard(&mut before).await["wake"].clone();
        let writing = json!({"type": "writing", "epoch": 1, "wake": wake, "name": "narrate",
            "after": [], "arguments": "{\"text\":\"The yard"});
        for shown in [true, false] {
            table.frame(1, writing.to_string()).await;
            soon(slow.reading.notified()).await;
            if !shown {
                let _now = socket(&table, 2).await;
                table.frame(2, hello(&json!([]), &json!([]))).await;
            }
            slow.go.notify_one();
        }
        assert!(soon(waking).await.unwrap().is_err(), "its wake is lost");
        assert_eq!(*lock(&slow.shown), [true, false]);
    }

    /// The pack takes longer to come than the wake may take: the wake's time starts once it is here.
    #[tokio::test(start_paused = true)]
    async fn a_slow_pack_costs_no_wake_its_time() {
        let table = seated(AgentWire::new());
        let own = wires::agent();
        let packs: PackSource = {
            let table = table.clone();
            Arc::new(move |id| {
                let table = table.clone();
                Box::pin(async move {
                    tokio::time::sleep(Duration::from_secs(60)).await;
                    let body = table.pack(&id).ok_or("no such pack")?;
                    Ok(Vec::from(body))
                })
            })
        };
        let slow = AgentRuntime::new((own.version, own.hash), packs, model(&[], "Here now."));
        let _link = connect(&table, 1, &slow).await;
        let quick = WakeRules {
            limit_ms: Some(1_000),
            ..rules()
        };
        let session = Arc::new(table.open("maren", quick));
        let answer = tokio::time::timeout(
            Duration::from_secs(90),
            wake(&session, Arc::<Strike>::default()),
        );
        let answer = answer.await.expect("in time").unwrap();
        assert_eq!(answer, Ok("Here now.".into()));
    }

    /// The connection is away for longer than the wake may take: the phone's own clock stands
    /// still too, and the wake goes on.
    #[tokio::test(start_paused = true)]
    async fn a_long_way_off_the_line_is_no_timeout() {
        let table = seated(AgentWire::new());
        let phone = phone(&table, model(&["strike"], "It is done."));
        let link = connect(&table, 1, &phone).await;
        let quick = WakeRules {
            limit_ms: Some(1_000),
            ..rules()
        };
        let session = Arc::new(table.open("maren", quick));
        let go = Arc::new(Notify::new());
        let strike = Arc::new(Strike {
            slow: Some(go.clone()),
            ..Strike::default()
        });
        let waking = wake(&session, strike.clone());
        soon(strike.started.notified()).await;
        drops(&table, 1, link).await;
        tokio::time::sleep(Duration::from_secs(60)).await;
        let _link = connect(&table, 2, &phone).await;
        go.notify_one();
        assert_eq!(soon(waking).await.unwrap(), Ok("It is done.".into()));
    }

    /// A phone that comes before the agents are seated is welcomed once their pack is there; a
    /// table that goes without seating any leaves nothing behind.
    #[tokio::test(start_paused = true)]
    async fn a_phone_waits_for_the_pack() {
        let table = AgentWire::new();
        let mut phone = socket(&table, 1).await;
        table.frame(1, hello(&json!([]), &json!([]))).await;
        let early = tokio::time::timeout(Duration::from_millis(100), phone.recv()).await;
        assert!(early.is_err(), "nothing is said before the pack is there");
        table.carry(&pack()).expect("the pack");
        let said = heard(&mut phone).await;
        let id = said["pack"].as_str().expect("the pack's id");
        assert!(table.pack(id).is_some());
        assert!(table.pack("0").is_none());

        let empty = AgentWire::new();
        let mut phone = socket(&empty, 1).await;
        empty.frame(1, hello(&json!([]), &json!([]))).await;
        drop(empty);
        assert!(soon(phone.recv()).await.is_none(), "the table is gone");
    }
}
