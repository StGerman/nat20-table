//! The device's end of the agent wire (CON-96, CON-98, design `docs/design/agents-on-device-design.md`
//! §3 to §5): the table wakes an agent, and the agent thinks here, in one [`SessionHandle`] per
//! agent. Each tool call its model makes goes to the table, which runs it once and answers.
//!
//! Runs outlive the connection: [`AgentRuntime::serve`] carries one, and while there is none a run
//! waits on its call. The next `hello` names every run held here, and each call without an answer
//! goes out again under its own number, so the table never runs one twice. With a [`Shelf`] they
//! outlive the process too: a run goes on from its last checkpoint.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde_json::Value;
use tokio::sync::{mpsc, oneshot, watch};
use tokio_util::sync::CancellationToken;

use nat20_seat_contract::{
    AgentMind, AgentToolCall, AgentToolResult, BriefingLine, CallRefusal, HeldSession,
    PACK_VERSIONS, RefereeMessage, RuntimeMessage, TurnFailure, WakeKind,
};

use crate::body::{FunctionTool, TurnError};
use crate::cache::{PromptsRead, share_the_prompt};
use crate::pack::{Pack, PackSource};
use crate::session::{
    Checkpoint, Cut, NOT_RUN, SessionConfig, SessionHandle, ToolResult, ToolSet, ToolsFuture,
    TurnResult,
};
use crate::shelf::{Kept, Shelf};
use crate::traced::TurnTraces;
use crate::transport::SharedTransport;
use crate::writing::Written;

/// The longest `detail` of a failed run, in characters.
const DETAIL: usize = 500;

/// How much more of a call must be written before the table hears of it again, in bytes.
const WRITING_STEP: usize = 16;

/// What an agent's session is opened with.
#[derive(Clone)]
pub struct AgentSetup {
    /// Its model, instructions and rules; `usage` is the runtime's to fill.
    pub config: SessionConfig,
    /// Its tools.
    pub tools: Vec<FunctionTool>,
    /// The tools whose calls the table reads while they are written.
    pub read_early: Vec<String>,
}

/// Why a connection to the table is over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkEnd {
    /// It closed: connect again, and the runs go on.
    Lost,
    /// Another device runs the table's agents now: every run here was stopped.
    Replaced,
    /// The table's prompt pack did not come, or can't be used here: why.
    NoPack(String),
}

/// The agents of one table, thinking on this device.
#[derive(Clone)]
pub struct AgentRuntime {
    inner: Arc<Inner>,
}

struct Inner {
    /// The agent wire's version and hash, as `hello` says them.
    wire: (u32, String),
    packs: PackSource,
    transport: SharedTransport,
    /// Who is told of each finished turn, whole; nobody when none.
    traces: Option<TurnTraces>,
    /// Where every agent's last turn is kept; nowhere when none.
    shelf: Option<Shelf>,
    /// Whether no run's time counts now: the table is not on the line, or the calls are held.
    paused: watch::Sender<bool>,
    /// Which agents' prompts are in the model's cache.
    prompts: PromptsRead,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    link: Option<Link>,
    /// The table's pack, from its first `welcome` on.
    pack: Option<Arc<Pack>>,
    agents: HashMap<String, Agent>,
    runs: BTreeMap<String, Run>,
    /// What an earlier process kept, by agent, until the table resumes or wakes that agent.
    kept: HashMap<String, Kept>,
}

/// The connection now.
struct Link {
    out: mpsc::Sender<String>,
    /// Set by `welcome`: nothing but `hello` goes out before it.
    epoch: Option<u64>,
}

/// An agent's open session.
struct Agent {
    session: u64,
    wakes: mpsc::UnboundedSender<Job>,
    /// Cuts the reading of its prompt, which comes before its first wake.
    reading: Cut,
}

impl Drop for Agent {
    fn drop(&mut self) {
        self.reading
            .with(TurnError::Cancelled("the session was closed".into()));
    }
}

/// A wake on its way to its agent.
struct Job {
    wake: String,
    /// What the session it opens thinks with, when not the pack's.
    mind: Option<AgentMind>,
    work: Work,
    limit: Duration,
    cut: Cut,
}

/// What a wake has its agent do.
enum Work {
    Think(WakeKind, Vec<BriefingLine>),
    GoOn(Box<Checkpoint>),
}

/// A wake's run, kept until its agent is woken again.
struct Run {
    agent: String,
    cut: Cut,
    limit: Duration,
    ops: u64,
    calls: BTreeMap<u64, Waiting>,
    /// How it ended, once it has.
    end: Option<End>,
}

/// A call the table has not answered yet.
struct Waiting {
    call: AgentToolCall,
    answer: oneshot::Sender<ToolResult>,
}

#[derive(Clone)]
enum End {
    Done(String),
    Failed(TurnError),
}

impl AgentRuntime {
    /// A runtime that speaks `wire` (its version and hash), gets a table's pack from `packs` and
    /// calls the model over `transport`.
    pub fn new(wire: (u32, String), packs: PackSource, transport: SharedTransport) -> Self {
        AgentRuntime::with(wire, packs, transport, None, None)
    }

    /// The same, with every agent's last turn kept on `shelf`, and what is there already taken up.
    pub fn kept(
        wire: (u32, String),
        packs: PackSource,
        transport: SharedTransport,
        shelf: Shelf,
    ) -> Self {
        AgentRuntime::with(wire, packs, transport, None, Some(shelf))
    }

    /// The same, with every agent's finished turns told to `traces`.
    pub fn traced(
        wire: (u32, String),
        packs: PackSource,
        transport: SharedTransport,
        traces: Option<TurnTraces>,
    ) -> Self {
        AgentRuntime::with(wire, packs, transport, traces, None)
    }

    fn with(
        wire: (u32, String),
        packs: PackSource,
        transport: SharedTransport,
        traces: Option<TurnTraces>,
        shelf: Option<Shelf>,
    ) -> Self {
        let kept = shelf.as_ref().map(Shelf::read).unwrap_or_default();
        let state = State {
            kept: kept.into_iter().map(|k| (k.agent.clone(), k)).collect(),
            ..State::default()
        };
        AgentRuntime {
            inner: Arc::new(Inner {
                wire,
                packs,
                transport,
                traces,
                shelf,
                paused: watch::Sender::new(true),
                prompts: PromptsRead::default(),
                state: Mutex::new(state),
            }),
        }
    }

    /// Carries one connection to the table: `inbox` brings its frames and `out` takes ours. Ends
    /// when `inbox` closes or another device takes over.
    pub async fn serve(
        &self,
        mut inbox: mpsc::Receiver<String>,
        out: mpsc::Sender<String>,
    ) -> LinkEnd {
        let inner = &self.inner;
        inner.hello(out).await;
        let mut held = inner.transport.held();
        let end = loop {
            tokio::select! {
                text = inbox.recv() => {
                    let Some(text) = text else { break LinkEnd::Lost };
                    // The table is never newer than `hello` allowed, so what doesn't read is lost.
                    let Ok(message) = serde_json::from_str(&text) else { continue };
                    if matches!(message, RefereeMessage::Stale { .. }) {
                        break LinkEnd::Replaced;
                    }
                    if let RefereeMessage::Welcome { epoch, pack } = &message
                        && let Err(why) = inner.take_pack(*epoch, pack).await
                    {
                        break LinkEnd::NoPack(why);
                    }
                    inner.receive(message, &held).await;
                }
                now = changed(&mut held) => {
                    inner.tell_paused(now);
                    inner.say_held(now).await;
                }
            }
        };
        inner.lose_link();
        if end == LinkEnd::Replaced {
            self.stop();
        }
        end
    }

    /// Stops every run and closes every session.
    pub fn stop(&self) {
        let mut state = self.inner.state();
        for run in state.runs.values_mut() {
            run.stop();
        }
        state.agents.clear();
    }
}

/// Whether the calls are held, each time it changes; a transport that is gone holds nothing.
async fn changed(held: &mut Option<watch::Receiver<bool>>) -> bool {
    let Some(watch) = held else {
        return std::future::pending().await;
    };
    if watch.changed().await.is_err() {
        *held = None;
        return false;
    }
    *watch.borrow_and_update()
}

impl Run {
    /// Stops the run: a call the table hasn't answered never is.
    fn stop(&mut self) {
        self.cut
            .with(TurnError::Cancelled("the table stopped the wake".into()));
        self.calls.clear();
    }

    /// What the table hears once the run has ended.
    fn end_message(&self, epoch: u64, wake: &str) -> Option<RuntimeMessage> {
        let wake = wake.to_string();
        Some(match self.end.clone()? {
            End::Done(text) => RuntimeMessage::TurnDone { epoch, wake, text },
            End::Failed(TurnError::Cancelled(_)) => RuntimeMessage::Cancelled { epoch, wake },
            End::Failed(error) => {
                let (failure, retryable) = failure_of(&error);
                RuntimeMessage::TurnFailed {
                    epoch,
                    wake,
                    failure,
                    retryable,
                    detail: error.to_string().chars().take(DETAIL).collect(),
                }
            }
        })
    }
}

impl Inner {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn hello(&self, out: mpsc::Sender<String>) {
        let hello = {
            let mut state = self.state();
            state.link = Some(Link {
                out: out.clone(),
                epoch: None,
            });
            RuntimeMessage::Hello {
                wire: self.wire.0,
                hash: self.wire.1.clone(),
                pack: PACK_VERSIONS,
                sessions: state
                    .agents
                    .iter()
                    .map(|(agent, held)| (agent, held.session))
                    .chain(state.kept.iter().map(|(agent, k)| (agent, k.session)))
                    .map(|(agent, session)| HeldSession {
                        agent: agent.clone(),
                        session,
                    })
                    .collect(),
                checkpoints: state
                    .runs
                    .keys()
                    .chain(state.kept.values().map(|k| &k.wake))
                    .cloned()
                    .collect(),
            }
        };
        send(&out, &hello).await;
    }

    /// Gets the table's pack, unless it is the one held. No agent can think before it is here, so
    /// the table holds its wakes' time meanwhile.
    async fn take_pack(&self, epoch: u64, id: &str) -> Result<(), String> {
        {
            let mut state = self.state();
            if state.pack.as_ref().is_some_and(|p| p.id() == id) {
                return Ok(());
            }
            if let Some(link) = &mut state.link {
                link.epoch = Some(epoch);
            }
        }
        self.say_held(true).await;
        let bytes = (self.packs)(id.into()).await?;
        let pack = Pack::read(id, &bytes)?;
        self.state().pack = Some(Arc::new(pack));
        Ok(())
    }

    /// The connection now, once the table welcomed it.
    fn link(&self) -> Option<(mpsc::Sender<String>, u64)> {
        let state = self.state();
        let link = state.link.as_ref()?;
        Some((link.out.clone(), link.epoch?))
    }

    /// Says something of the game's; lost with the connection, and said again after the next
    /// `welcome` if it still stands.
    async fn say(&self, message: impl FnOnce(u64) -> Option<RuntimeMessage>) {
        if let Some((out, epoch)) = self.link()
            && let Some(message) = message(epoch)
        {
            send(&out, &message).await;
        }
    }

    /// Says something no turn waits for: dropped when the connection is behind.
    fn mention(&self, message: impl FnOnce(u64) -> RuntimeMessage) {
        if let Some((out, epoch)) = self.link()
            && let Ok(text) = serde_json::to_string(&message(epoch))
        {
            let _ = out.try_send(text);
        }
    }

    /// Lets the runs' time go on, or stops it: it runs only on a welcomed line with no call held.
    fn tell_paused(&self, held: bool) {
        self.paused.send_replace(held || self.link().is_none());
    }

    async fn say_held(&self, held: bool) {
        self.say(|epoch| Some(RuntimeMessage::Held { epoch, held }))
            .await;
    }

    async fn receive(
        self: &Arc<Self>,
        message: RefereeMessage,
        held: &Option<watch::Receiver<bool>>,
    ) {
        match message {
            RefereeMessage::Welcome { epoch, .. } => {
                if let Some(link) = &mut self.state().link {
                    link.epoch = Some(epoch);
                }
                let held = held.as_ref().is_some_and(|h| *h.borrow());
                self.tell_paused(held);
                self.say_held(held).await;
                self.say_again(epoch).await;
            }
            RefereeMessage::Wake {
                wake,
                agent,
                session,
                mind,
                kind,
                context,
                deadline_ms,
                ..
            } => {
                let job = Job {
                    wake,
                    mind,
                    work: Work::Think(kind, context),
                    limit: Duration::from_millis(deadline_ms),
                    cut: Cut::default(),
                };
                self.wake(agent, session, job).await;
            }
            RefereeMessage::ToolResults { wake, results } => self.answered(&wake, results),
            RefereeMessage::Resumed { wake, results } => {
                self.answered(&wake, results);
                self.go_on(&wake).await;
            }
            RefereeMessage::Cancel { wake } => self.cancel(wake).await,
            RefereeMessage::SceneReset { wake, .. } => {
                if let Some(mut run) = self.state().runs.remove(&wake) {
                    run.stop();
                }
            }
            RefereeMessage::Stale { .. } => {}
        }
    }

    /// After `welcome`: every call the table hasn't answered, and every end it may not have heard.
    async fn say_again(&self, epoch: u64) {
        let messages: Vec<RuntimeMessage> = {
            let state = self.state();
            state
                .runs
                .iter()
                .flat_map(|(wake, run)| {
                    let calls = run.calls.values().map(|waiting| RuntimeMessage::ToolCalls {
                        epoch,
                        wake: wake.clone(),
                        calls: vec![waiting.call.clone()],
                    });
                    calls.chain(run.end_message(epoch, wake))
                })
                .collect()
        };
        for message in messages {
            self.say(|_| Some(message)).await;
        }
    }

    /// Hands a wake to its agent's session, opening the one it names when it isn't the open one.
    async fn wake(self: &Arc<Self>, agent: String, session: u64, job: Job) {
        let before = self.state().kept.remove(&agent);
        let before = before.filter(|kept| kept.session == session);
        self.begin(agent, session, job, 0, before.map(|kept| kept.turn))
            .await;
    }

    /// The table goes on with `wake`. A run held since before this process began again goes on from
    /// its checkpoint: the call it was at goes out under the number it had, so the table answers one
    /// it ran already and runs none twice.
    async fn go_on(self: &Arc<Self>, wake: &str) {
        let kept = {
            let mut state = self.state();
            let found = state.kept.values().find(|kept| kept.wake == wake);
            let agent = found.map(|kept| kept.agent.clone());
            agent.and_then(|agent| state.kept.remove(&agent))
        };
        let Some(kept) = kept else { return };
        let job = Job {
            wake: kept.wake,
            mind: kept.mind,
            work: Work::GoOn(Box::new(kept.turn.clone())),
            limit: Duration::from_millis(kept.limit_ms),
            cut: Cut::default(),
        };
        self.begin(kept.agent, kept.session, job, kept.ops, Some(kept.turn))
            .await;
    }

    /// Begins a run whose first `ops` calls are answered, in a session that goes on after `before`
    /// when it is not open yet.
    async fn begin(
        self: &Arc<Self>,
        agent: String,
        session: u64,
        job: Job,
        ops: u64,
        before: Option<Checkpoint>,
    ) {
        let wake = job.wake.clone();
        let opened = {
            let mut state = self.state();
            // The agent's ended runs were kept for a table that hadn't heard their end; it has.
            state
                .runs
                .retain(|_, run| run.agent != agent || run.end.is_none());
            state.runs.insert(
                wake.clone(),
                Run {
                    agent: agent.clone(),
                    cut: job.cut.clone(),
                    limit: job.limit,
                    ops,
                    calls: BTreeMap::new(),
                    end: None,
                },
            );
            let held = state.agents.get(&agent).filter(|a| a.session == session);
            let wakes = match held {
                Some(held) => Some(held.wakes.clone()),
                None => {
                    let pack = state.pack.clone();
                    let mind = job.mind.clone();
                    let opened =
                        pack.and_then(|pack| self.open(&agent, (session, mind), pack, before));
                    opened.map(|opened| {
                        let wakes = opened.wakes.clone();
                        state.agents.insert(agent.clone(), opened);
                        wakes
                    })
                }
            };
            wakes.map(|wakes| {
                let _ = wakes.send(job);
            })
        };
        if opened.is_none() {
            let why = TurnError::Failed(format!("{agent}: the prompt pack doesn't have it"));
            self.ended(&wake, Err(why)).await;
        }
    }

    /// Keeps `agent`'s turn as it stands, with its session's number and mind.
    fn keep(
        &self,
        agent: &str,
        (session, mind): (u64, Option<AgentMind>),
        wake: &str,
        turn: Checkpoint,
    ) {
        let Some(shelf) = &self.shelf else { return };
        let run = {
            let state = self.state();
            state.runs.get(wake).map(|run| (run.ops, run.limit))
        };
        if let Some((ops, limit)) = run {
            shelf.keep(&Kept {
                agent: agent.into(),
                session,
                mind,
                wake: wake.into(),
                limit_ms: limit.as_millis().try_into().unwrap_or(u64::MAX),
                ops,
                turn,
            });
        }
    }

    /// Opens a session for `agent`: a task that takes its wakes one at a time, until a newer
    /// session replaces it. It thinks with `mind`, or as the pack says.
    fn open(
        self: &Arc<Self>,
        agent: &str,
        (session, mind): (u64, Option<AgentMind>),
        pack: Arc<Pack>,
        before: Option<Checkpoint>,
    ) -> Option<Agent> {
        let mut setup = pack.setup(agent)?.clone();
        if let Some(mind) = mind.clone() {
            setup.config.model = mind.model;
            setup.config.effort = mind.effort;
        }
        share_the_prompt(&mut setup.config);
        setup.config.held = Some(self.paused.subscribe());
        setup.config.tracer.clone_from(&self.traces);
        let inner = Arc::downgrade(self);
        setup.config.usage = Some(Arc::new(move |record| {
            if let Some(inner) = inner.upgrade() {
                let record = Box::new(record);
                inner.mention(|epoch| RuntimeMessage::Usage { epoch, record });
            }
        }));
        let (wakes, mut jobs) = mpsc::unbounded_channel::<Job>();
        let inner = self.clone();
        let tools = Arc::new(TableTools {
            inner: inner.clone(),
            tools: setup.tools,
            read_early: setup.read_early,
            wake: Mutex::default(),
            written: Mutex::new(0),
        });
        if self.shelf.is_some() {
            let (tools, agent) = (tools.clone(), agent.to_string());
            setup.config.keeper = Some(Arc::new(move |turn| {
                let wake = lock(&tools.wake).clone();
                let session = (session, mind.clone());
                tools.inner.keep(&agent, session, &wake, turn);
            }));
        }
        let reading = Cut::default();
        let cut = reading.clone();
        tokio::spawn(async move {
            let transport = inner.transport.clone();
            if before.is_none() {
                let (config, tools) = (&setup.config, tools.tools.clone());
                let transport = transport.clone();
                inner.prompts.read(config, tools, transport, cut).await;
            }
            let session =
                SessionHandle::open_after(setup.config, transport, tools.clone(), before.as_ref());
            while let Some(job) = jobs.recv().await {
                *lock(&tools.wake) = job.wake.clone();
                let limit = Some(job.limit);
                let ended = match job.work {
                    Work::Think(kind, context) => match pack.briefing().render(&context) {
                        Ok(message) => {
                            let purpose = wake_name(kind);
                            session
                                .turn_to_end(&message, &purpose, limit, job.cut)
                                .await
                        }
                        Err(why) => Err(TurnError::Failed(why)),
                    },
                    Work::GoOn(from) => session.go_on(*from, limit, job.cut).await,
                };
                inner.ended(&job.wake, ended).await;
            }
            session.close().await;
        });
        Some(Agent {
            session,
            wakes,
            reading,
        })
    }

    async fn ended(&self, wake: &str, ended: Result<TurnResult, TurnError>) {
        if let Some(run) = self.state().runs.get_mut(wake) {
            run.end = Some(match ended {
                Ok(result) => End::Done(result.final_text),
                Err(error) => End::Failed(error),
            });
        }
        self.say(|epoch| self.state().runs.get(wake)?.end_message(epoch, wake))
            .await;
    }

    /// The table stopped a wake: its run says `cancelled` once it has stopped, a run that is over
    /// or unknown here at once.
    async fn cancel(&self, wake: String) {
        let running = {
            let state = self.state();
            let run = state.runs.get(&wake).filter(|run| run.end.is_none());
            if let Some(run) = run {
                let why = TurnError::Cancelled("the table stopped the wake".into());
                // Its calls stay: the table answers the one it was running.
                run.cut.with(why.clone());
                // It may be waiting for its prompt to be read.
                if let Some(agent) = state.agents.get(&run.agent) {
                    agent.reading.with(why);
                }
            }
            run.is_some()
        };
        if !running {
            self.say(|epoch| Some(RuntimeMessage::Cancelled { epoch, wake }))
                .await;
        }
    }

    fn answered(&self, wake: &str, results: Vec<AgentToolResult>) {
        let mut state = self.state();
        let Some(run) = state.runs.get_mut(wake) else {
            return;
        };
        for result in results {
            if result.refused == Some(CallRefusal::WakeEnded) {
                run.cut
                    .with(TurnError::Cancelled("the wake is over at the table".into()));
            }
            if let Some(waiting) = run.calls.remove(&result.op) {
                let _ = waiting.answer.send(ToolResult {
                    text: result.text,
                    is_error: result.is_error,
                    settles_as: result.settles_as,
                });
            }
        }
    }

    /// Sends one call of `wake`'s and waits for the table's answer, over as many connections as
    /// it takes.
    async fn call(&self, wake: &str, name: &str, args: &Value) -> ToolResult {
        let not_run = || ToolResult {
            text: NOT_RUN.into(),
            is_error: true,
            settles_as: None,
        };
        let (answer, answered) = oneshot::channel();
        let call = {
            let mut state = self.state();
            let Some(run) = state.runs.get_mut(wake) else {
                return not_run();
            };
            run.ops += 1;
            let call = AgentToolCall {
                op: run.ops,
                name: name.into(),
                arguments: args.to_string(),
            };
            let waiting = Waiting {
                call: call.clone(),
                answer,
            };
            run.calls.insert(call.op, waiting);
            call
        };
        self.say(|epoch| {
            Some(RuntimeMessage::ToolCalls {
                epoch,
                wake: wake.into(),
                calls: vec![call],
            })
        })
        .await;
        answered.await.unwrap_or_else(|_| not_run())
    }

    /// The connection is gone. A run the table cancelled is not resumed, so its call has no answer
    /// to wait for.
    fn lose_link(&self) {
        self.paused.send_replace(true);
        let mut state = self.state();
        state.link = None;
        for run in state.runs.values_mut() {
            if run.cut.token().is_cancelled() {
                run.calls.clear();
            }
        }
    }
}

async fn send(out: &mpsc::Sender<String>, message: &RuntimeMessage) {
    if let Ok(text) = serde_json::to_string(message) {
        let _ = out.send(text).await;
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The wake's kind as the wire writes it: the turn's purpose.
pub fn wake_name(kind: WakeKind) -> String {
    serde_json::to_value(kind)
        .ok()
        .and_then(|name| name.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// How a run's error goes over the wire, and whether waking the agent again could get further.
fn failure_of(error: &TurnError) -> (TurnFailure, bool) {
    match error {
        TurnError::Cancelled(_) => (TurnFailure::Stopped, true),
        TurnError::Timeout(_) => (TurnFailure::BudgetSpent, true),
        TurnError::LoginExpired(_) => (TurnFailure::SignedOut, false),
        TurnError::UsageLimit { .. } => (TurnFailure::PlanLimit, false),
        TurnError::PlanNotEligible => (TurnFailure::PlanNotEligible, false),
        TurnError::ConnectionLost(_) => (TurnFailure::ModelError, true),
        TurnError::Failed(_) => (TurnFailure::ModelError, false),
    }
}

/// The error a failure on the wire was.
pub fn error_of_failure(failure: TurnFailure, retryable: bool, detail: String) -> TurnError {
    match failure {
        TurnFailure::SignedOut => TurnError::LoginExpired(detail),
        TurnFailure::PlanLimit => TurnError::UsageLimit {
            resets_at: None,
            message: detail,
        },
        TurnFailure::PlanNotEligible => TurnError::PlanNotEligible,
        TurnFailure::ModelError if retryable => TurnError::ConnectionLost(detail),
        TurnFailure::ModelError => TurnError::Failed(detail),
        TurnFailure::BudgetSpent => TurnError::Timeout(detail),
        TurnFailure::Stopped => TurnError::Cancelled(detail),
    }
}

/// An agent's tools as its session runs them: each call is the table's to run.
struct TableTools {
    inner: Arc<Inner>,
    tools: Vec<FunctionTool>,
    read_early: Vec<String>,
    /// The wake the session is on.
    wake: Mutex<String>,
    /// How much of the call being written the table has heard.
    written: Mutex<usize>,
}

impl ToolSet for TableTools {
    fn tools(&self) -> Vec<FunctionTool> {
        self.tools.clone()
    }

    fn run<'a>(&'a self, name: &'a str, args: Value) -> ToolsFuture<'a> {
        Box::pin(async move {
            let wake = lock(&self.wake).clone();
            self.inner.call(&wake, name, &args).await
        })
    }

    fn writing<'a>(
        &'a self,
        call: Written<'a>,
        _turn: &'a CancellationToken,
    ) -> std::pin::Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            if !self.read_early.iter().any(|name| name == call.name) {
                return;
            }
            {
                // Shorter than before: another call, or the reply started over.
                let mut written = lock(&self.written);
                if call.args.len() >= *written && call.args.len() < *written + WRITING_STEP {
                    return;
                }
                *written = call.args.len();
            }
            let wake = lock(&self.wake).clone();
            self.inner.mention(|epoch| RuntimeMessage::Writing {
                epoch,
                wake,
                name: call.name.into(),
                after: call.after.to_vec(),
                arguments: call.args.into(),
            });
        })
    }
}
