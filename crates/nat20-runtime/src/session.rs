//! The session (TS `session.ts`, `turn.ts`, `clock.ts`): one task per agent that takes turns one at
//! a time, so the history grows in order. Each turn is one rig [`AgentRun`] (decision 0123, agent
//! harness design §3.1, step R2), a sans-I/O state machine this task steps: call, run the tools it
//! asked for, call again, until the model stops. The task keeps what the run doesn't know: when a
//! turn settles or stops early, the cut and its `NOT_RUN` answers, the clock that stands still while
//! the phone is away, and retries. A [`SessionHandle`] is what callers hold.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use rig_agent::run::{
    AgentRun, AgentRunStep, InvalidToolCallAction, InvalidToolCallReason, ModelTurn,
    ModelTurnOutcome, PendingToolCall, PromptError, RunSpec, ToolAnswer, prepare_request,
};
use rig_core::completion::{
    CompletionRequest, CompletionResponse, Effort, Message, ProviderCapabilities, Reasoning,
    ToolDefinition, Usage,
};
use rig_core::message::{AssistantContent, ToolName};
use rig_core::tool::{ToolOutput, ToolResult as RigToolResult};

use crate::body::{FunctionTool, RETRY_DELAYS_MS, TurnError, error_of, retryable};
use crate::clock::{now_iso, now_ms};
use crate::traced::{TracedCall, TracedTool, TracedTurn, TurnTraces};
use crate::transport::SharedTransport;
use crate::usage::{ApiCallTiming, Outcome, UsageRecord, api_equivalent_usd};
use crate::wire::{ModelWire, read_payloads};
use crate::writing::Written;

/// A tool's answer: text for the model, flagged when the call was refused. `settles_as` is set when
/// the agent's move counts as made by this call, and names the tool it counts as.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolResult {
    /// What the model reads.
    pub text: String,
    /// Whether the call was refused.
    pub is_error: bool,
    /// The tool the agent's move counts as made by, when this call makes it.
    pub settles_as: Option<String>,
}

/// What a tool call returns.
pub type ToolsFuture<'a> = Pin<Box<dyn Future<Output = ToolResult> + Send + 'a>>;

/// A seat's tools (CON-53's seat tools): their definitions, and what runs a call. The session
/// answers an unknown tool and arguments that are not JSON itself; checking the arguments against
/// the tool's shape is the tool's.
pub trait ToolSet: Send + Sync {
    /// The tools as the request lists them.
    fn tools(&self) -> Vec<FunctionTool>;
    /// Runs one call of a listed tool with arguments that parsed as JSON.
    fn run<'a>(&'a self, name: &'a str, args: Value) -> ToolsFuture<'a>;
    /// A call is being written: what the model has said of it so far. It runs, or is refused, only
    /// once it is whole, and it may never be: the reply can fail, start over or be cut. `turn` is
    /// cancelled once the turn is: whoever asked for it has gone on, though this may still run.
    fn writing<'a>(
        &'a self,
        _call: Written<'a>,
        _turn: &'a CancellationToken,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async {})
    }
}

/// A turn between two of its steps: all it takes to go on from there in another process.
#[derive(Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    /// The session's id in every request, so the model still finds it in its cache.
    cache_key: String,
    /// The turn's number in its session.
    number: u64,
    purpose: String,
    message: String,
    texts: Vec<String>,
    /// The tools it called.
    tools: Vec<String>,
    settled: bool,
    stopped: bool,
    run: AgentRun,
}

impl Checkpoint {
    /// The session's history when the turn goes no further: its calls with no answer get one.
    fn history(&self) -> Vec<Arc<Message>> {
        let mut run = self.run.clone();
        if let Ok(AgentRunStep::CallTools { calls }) = run.next_step() {
            let _ = run.answer_all(calls.into_iter().filter_map(not_run));
        }
        run.full_history().into_iter().map(Arc::new).collect()
    }
}

/// Told of each checkpoint, before the turn takes its next step.
pub type Keeper = Arc<dyn Fn(Checkpoint) + Send + Sync>;

/// Where usage records go.
pub type UsageSink = Arc<dyn Fn(UsageRecord) + Send + Sync>;

/// A session's config (TS `SessionConfig` and `ResponsesConfig`).
#[derive(Clone)]
pub struct SessionConfig {
    /// The seat: `dm` or a character handle.
    pub agent: String,
    /// What the seat is, for a trace's name.
    pub role: Option<String>,
    /// The model.
    pub model: String,
    /// The table's effort name.
    pub effort: String,
    /// The instructions.
    pub system_prompt: String,
    /// A turn that runs longer fails with a timeout.
    pub turn_timeout_ms: Option<u64>,
    /// A longer or shorter limit for turns of some purposes.
    pub turn_timeouts_ms: HashMap<String, u64>,
    /// Per purpose, the tools whose successful call ends the loop with no further call, by the name
    /// the call settles as when it settles.
    pub stop_on: HashMap<String, Vec<String>>,
    /// Where a turn's usage record goes, once its loop is over.
    pub usage: Option<UsageSink>,
    /// While it is true a turn's clock stands still; the transport's own hold when none.
    pub held: Option<watch::Receiver<bool>>,
    /// Where turns are traced.
    pub tracer: Option<TurnTraces>,
    /// Where turns are kept as they go.
    pub keeper: Option<Keeper>,
    /// The cache key its calls go under, one for every session of the same prompt; the session's
    /// own when none.
    pub cache_key: Option<String>,
    /// The message its history begins with, the same in every session, so a prompt read once is in
    /// the cache for all of them; none when the model needs none.
    pub opening: Option<String>,
    /// Waits before each try again; a test sets them to 0.
    pub retry_delays_ms: [u64; 3],
}

impl SessionConfig {
    /// A config with no limits, stops, usage log or tracer.
    pub fn new(agent: &str, model: &str, effort: &str, system_prompt: &str) -> Self {
        SessionConfig {
            agent: agent.into(),
            role: None,
            model: model.into(),
            effort: effort.into(),
            system_prompt: system_prompt.into(),
            turn_timeout_ms: None,
            turn_timeouts_ms: HashMap::new(),
            stop_on: HashMap::new(),
            usage: None,
            held: None,
            tracer: None,
            keeper: None,
            cache_key: None,
            opening: None,
            retry_delays_ms: RETRY_DELAYS_MS,
        }
    }

    fn stops(&self, purpose: &str, tool: &str) -> bool {
        self.stop_on
            .get(purpose)
            .is_some_and(|tools| tools.iter().any(|t| t == tool))
    }
}

/// What the model reads for a call its turn was cut before (TS `NOT_RUN`).
pub const NOT_RUN: &str = "Not run: the turn was stopped first.";

/// What a turn produced.
#[derive(Debug, Clone, PartialEq)]
pub struct TurnResult {
    /// Everything the agent wrote in the turn, between tool calls included.
    pub text: String,
    /// Its last message alone.
    pub final_text: String,
    /// Its usage record.
    pub usage: UsageRecord,
}

/// How a loop that failed is recorded: a settled turn's was a drain, whatever cut it.
pub fn outcome_of(error: &TurnError, settled: bool) -> Outcome {
    if settled {
        return Outcome::Drained;
    }
    match error {
        TurnError::Cancelled(_) => Outcome::Cancelled,
        TurnError::Timeout(_) => Outcome::Timeout,
        TurnError::UsageLimit { .. } => Outcome::Limit,
        _ => Outcome::Failed,
    }
}

/// What cuts a turn short: why, set once by its clock or a cancel, then its token cancelled.
#[derive(Clone, Default)]
pub struct Cut {
    token: CancellationToken,
    why: Arc<Mutex<Option<TurnError>>>,
}

impl Cut {
    /// Cancelled once the turn is cut.
    pub fn token(&self) -> &CancellationToken {
        &self.token
    }

    /// Cuts the turn; the first reason stays.
    pub fn with(&self, why: TurnError) {
        self.lock().get_or_insert(why);
        self.token.cancel();
    }

    /// Why it was cut, if it was.
    pub fn why(&self) -> Option<TurnError> {
        self.lock().clone()
    }

    /// Does `f` unless the turn is cut, and holds a cut back while it runs: a cut that came first
    /// wins, and one that comes now finds `f` done.
    pub fn unless_cut<T>(&self, f: impl FnOnce() -> T) -> Option<T> {
        let why = self.lock();
        why.is_none().then(f)
    }

    fn lock(&self) -> MutexGuard<'_, Option<TurnError>> {
        self.why.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn reason(&self, agent: &str) -> TurnError {
        self.why()
            .unwrap_or_else(|| TurnError::Cancelled(format!("{agent}: turn cancelled")))
    }
}

struct Turn {
    asked: Asked,
    cut: Cut,
    answer: oneshot::Sender<Result<TurnResult, TurnError>>,
    clock: CancellationToken,
    sent_at: Instant,
    sent_epoch: f64,
}

/// What a turn begins with.
enum Asked {
    New {
        number: u64,
        message: String,
        purpose: String,
    },
    Again(Box<Checkpoint>),
}

/// An agent's session: turns go to its task in order.
pub struct SessionHandle {
    agent: String,
    config: SessionConfig,
    held: Option<watch::Receiver<bool>>,
    tx: Mutex<Option<mpsc::UnboundedSender<Turn>>>,
    task: Mutex<Option<JoinHandle<()>>>,
    latest: Mutex<Option<Cut>>,
    turns: AtomicU64,
    closed: AtomicBool,
}

impl SessionHandle {
    /// Opens a session; its task runs until it is closed. Called inside a tokio runtime.
    pub fn open(
        config: SessionConfig,
        transport: SharedTransport,
        tools: Arc<dyn ToolSet>,
    ) -> Self {
        SessionHandle::open_after(config, transport, tools, None)
    }

    /// Opens a session that goes on after the turn `before`, kept by an earlier process.
    pub fn open_after(
        config: SessionConfig,
        transport: SharedTransport,
        tools: Arc<dyn ToolSet>,
        before: Option<&Checkpoint>,
    ) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let held = config.held.clone().or_else(|| transport.held());
        let mut worker = Worker::new(config.clone(), transport, tools);
        if let Some(before) = before {
            worker.history = before.history();
            worker.wire.session.clone_from(&before.cache_key);
        }
        let task = tokio::spawn(worker.run(rx));
        SessionHandle {
            agent: config.agent.clone(),
            config,
            held,
            tx: Mutex::new(Some(tx)),
            task: Mutex::new(Some(task)),
            latest: Mutex::new(None),
            turns: AtomicU64::new(before.map_or(0, |turn| turn.number)),
            closed: AtomicBool::new(false),
        }
    }

    /// Asks for a turn within the config's time for its purpose. A timeout or a cancel answers at
    /// once, and the loop stops at its next step.
    pub fn turn(
        &self,
        message: &str,
        purpose: &str,
    ) -> impl Future<Output = Result<TurnResult, TurnError>> + Send + 'static {
        let limit = self
            .config
            .turn_timeouts_ms
            .get(purpose)
            .copied()
            .or(self.config.turn_timeout_ms)
            .filter(|ms| *ms > 0)
            .map(Duration::from_millis);
        let cut = Cut::default();
        let ended = self.turn_to_end(message, purpose, limit, cut.clone());
        let agent = self.agent.clone();
        async move {
            tokio::select! {
                biased;
                answer = ended => answer,
                () = cut.token.cancelled() => Err(cut.reason(&agent)),
            }
        }
    }

    /// Asks for a turn that `cut` cuts short, and answers once its loop is over, cut or not.
    pub fn turn_to_end(
        &self,
        message: &str,
        purpose: &str,
        limit: Option<Duration>,
        cut: Cut,
    ) -> impl Future<Output = Result<TurnResult, TurnError>> + Send + 'static {
        let asked = Asked::New {
            number: self.turns.fetch_add(1, Ordering::SeqCst) + 1,
            message: message.into(),
            purpose: purpose.into(),
        };
        self.ask(asked, limit, cut)
    }

    /// Goes on with a turn from its checkpoint, in the session opened after it. Its time starts
    /// over.
    pub fn go_on(
        &self,
        from: Checkpoint,
        limit: Option<Duration>,
        cut: Cut,
    ) -> impl Future<Output = Result<TurnResult, TurnError>> + Send + 'static {
        self.ask(Asked::Again(Box::new(from)), limit, cut)
    }

    fn ask(
        &self,
        asked: Asked,
        limit: Option<Duration>,
        cut: Cut,
    ) -> impl Future<Output = Result<TurnResult, TurnError>> + Send + 'static {
        let closed = TurnError::Failed(format!("{}: the session is closed", self.agent));
        let sender = self.tx.lock().ok().and_then(|tx| tx.clone());
        let (answer, answered) = oneshot::channel();
        if let Some(sender) = sender.filter(|_| !self.closed.load(Ordering::SeqCst)) {
            if let Ok(mut latest) = self.latest.lock() {
                *latest = Some(cut.clone());
            }
            let clock = CancellationToken::new();
            if let Some(limit) = limit {
                tokio::spawn(turn_clock(
                    limit,
                    self.held.clone(),
                    clock.clone(),
                    cut.clone(),
                    out_of_time(&self.agent, limit),
                ));
            }
            // A send that fails drops the answer, which reads as a closed session.
            let _ = sender.send(Turn {
                asked,
                cut,
                answer,
                clock,
                sent_at: Instant::now(),
                sent_epoch: now_ms(),
            });
        }
        async move { answered.await.unwrap_or(Err(closed)) }
    }

    /// Interrupts the latest turn, which fails with a cancel; a draining one just stops.
    pub fn cancel(&self) {
        if let Some(cut) = self.latest.lock().ok().and_then(|l| l.clone()) {
            cut.with(TurnError::Cancelled(format!(
                "{}: turn cancelled",
                self.agent
            )));
        }
    }

    /// Closes the session: the latest turn is cancelled, and this waits for the loop to end.
    pub async fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        self.cancel();
        if let Ok(mut tx) = self.tx.lock() {
            tx.take();
        }
        let task = self.task.lock().ok().and_then(|mut t| t.take());
        if let Some(task) = task {
            let _ = task.await;
        }
    }
}

/// A turn that ran past its limit.
pub fn out_of_time(agent: &str, limit: Duration) -> TurnError {
    TurnError::Timeout(format!(
        "{agent}: turn timed out after {} ms, time without the phone not counted",
        limit.as_millis()
    ))
}

/// A turn's clock (TS `TurnClock`): cuts the turn once `limit` is out. While the transport holds
/// its calls the clock stands still, and when they go out again it starts over, so a locked phone
/// is a pause, never a timeout. It ends when `done` is cancelled.
pub async fn turn_clock(
    limit: Duration,
    held: Option<watch::Receiver<bool>>,
    done: CancellationToken,
    cut: Cut,
    why: TurnError,
) {
    let mut held = held;
    let mut is_held = held.as_ref().is_some_and(|h| *h.borrow());
    let mut deadline = (!is_held).then(|| tokio::time::Instant::now() + limit);
    loop {
        let sleep = async {
            match deadline {
                Some(at) => tokio::time::sleep_until(at).await,
                None => std::future::pending().await,
            }
        };
        let changed = async {
            match held.as_mut() {
                Some(h) => h.changed().await.is_ok(),
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            biased;
            () = done.cancelled() => return,
            ok = changed => {
                if !ok {
                    // The hub is gone: nothing will release the calls, so the clock runs again.
                    held = None;
                    if std::mem::replace(&mut is_held, false) {
                        deadline = Some(tokio::time::Instant::now() + limit);
                    }
                    continue;
                }
                let now = held.as_mut().is_some_and(|h| *h.borrow_and_update());
                let was = std::mem::replace(&mut is_held, now);
                if now {
                    deadline = None;
                } else if was {
                    deadline = Some(tokio::time::Instant::now() + limit);
                }
            }
            // After a hold that came at the same moment, so the clock stands still instead.
            () = sleep => {
                cut.with(why);
                return;
            }
        }
    }
}

struct Worker {
    tools: Arc<dyn ToolSet>,
    tool_list: Vec<FunctionTool>,
    definitions: Vec<Arc<ToolDefinition>>,
    spec: RunSpec,
    wire: ModelWire,
    config: SessionConfig,
    transport: SharedTransport,
    history: Vec<Arc<Message>>,
}

/// The table's effort names in rig's: `max` and `xhigh` have no higher step than `high`.
fn effort_of(effort: &str) -> Effort {
    match effort {
        "low" => Effort::Low,
        "medium" => Effort::Medium,
        _ => Effort::High,
    }
}

/// A tool as rig lists it; a nameless tool is a bug of the seat that lists it.
fn definition(tool: &FunctionTool) -> Option<Arc<ToolDefinition>> {
    let name = ToolName::new(tool.name.clone()).ok()?;
    Some(Arc::new(ToolDefinition::new(
        name,
        tool.description.clone(),
        tool.parameters.clone(),
    )))
}

/// A protocol error of the run: the table drove it out of order, which is a bug.
fn broken(agent: &str, error: &PromptError) -> TurnError {
    TurnError::Failed(format!("{agent}: the agent run broke: {error}"))
}

/// The text a reply wrote, one entry per output message with its parts joined, as the reply's
/// raw `output` holds them (rig flattens every message's parts into one list, which would lose
/// where one message ends: Copilot on table #879).
fn texts_of(response: &CompletionResponse) -> Vec<String> {
    let messages = response.raw.get("output").and_then(Value::as_array);
    messages
        .into_iter()
        .flatten()
        .filter(|item| item.get("type").and_then(Value::as_str) == Some("message"))
        .map(|item| {
            item.get("content")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|part| part.get("text").and_then(Value::as_str))
                .collect::<String>()
        })
        .filter(|text| !str::trim(text).is_empty())
        .collect()
}

/// Whether the reply called at least one tool the turn offers: then an invalid call beside it is
/// dropped and the rest run, since rig's `Skip` would leave every call of the reply unrun
/// (Copilot on table #879).
fn calls_a_tool(response: &CompletionResponse, tools: &[Arc<ToolDefinition>]) -> bool {
    response.choice.iter().any(|item| match item {
        AssistantContent::ToolCall(call) => tools
            .iter()
            .any(|tool| tool.name.as_str() == call.function.name.as_str()),
        _ => false,
    })
}

/// What the model reads for a call to a tool it was not given.
fn no_tool(name: &str) -> String {
    format!("No tool named {name}.")
}

/// What the model reads for a call whose arguments are not a JSON object.
fn not_json(name: &str) -> String {
    format!("The arguments for {name} are not valid JSON.")
}

impl Worker {
    fn new(config: SessionConfig, transport: SharedTransport, tools: Arc<dyn ToolSet>) -> Self {
        let tool_list = tools.tools();
        let definitions = tool_list.iter().filter_map(definition).collect();
        let mut spec = RunSpec::new();
        spec.preamble = Some(config.system_prompt.clone());
        spec.options.reasoning = Some(Reasoning::Effort(effort_of(&config.effort)));
        spec.options.parallel_tool_calls = Some(true);
        let mut wire = ModelWire::new(&config.model);
        if let Some(key) = &config.cache_key {
            wire.session.clone_from(key);
        }
        let opening = config.opening.iter().map(Message::user).map(Arc::new);
        Worker {
            tools,
            tool_list,
            definitions,
            spec,
            wire,
            history: opening.collect(),
            config,
            transport,
        }
    }

    async fn run(mut self, mut rx: mpsc::UnboundedReceiver<Turn>) {
        while let Some(turn) = rx.recv().await {
            self.take(turn).await;
        }
    }

    /// One turn, from the queue to its usage record.
    async fn take(&mut self, turn: Turn) {
        let Turn {
            asked,
            cut,
            answer,
            clock,
            sent_at,
            sent_epoch,
        } = turn;
        let mut run = TurnRun {
            number: 0,
            purpose: String::new(),
            message: String::new(),
            sent_at,
            sent_epoch,
            texts: Vec::new(),
            tools: Vec::new(),
            tool_calls: Vec::new(),
            model: self.config.model.clone(),
            settled_at: None,
            stopped: false,
            calls: Vec::new(),
        };
        let looped = self.turn_loop(asked, &mut run, &cut).await;
        // The agent's move counts once it settled, whatever cut the drain after it.
        let settled = run.settled_at.is_some();
        let error = cut.why().or(looped.err());
        let outcome = match &error {
            Some(error) => outcome_of(error, settled),
            None if settled => Outcome::Drained,
            None => Outcome::Ok,
        };
        let result = self.finish(&run, outcome);
        let _ = answer.send(match error {
            Some(error) if !settled => Err(error),
            _ => Ok(result),
        });
        clock.cancel();
    }

    /// The loop of one turn on its own [`AgentRun`]: call, run the tools it asked for, call again,
    /// until the model stops. However it ends, the run's history, every call answered, is the
    /// session's history for the next turn.
    async fn turn_loop(
        &mut self,
        asked: Asked,
        run: &mut TurnRun,
        cut: &Cut,
    ) -> Result<(), TurnError> {
        let begun = run.begin(asked);
        // A turn cut while it waited behind a drain never starts.
        if cut.token.is_cancelled() {
            return Err(cut.reason(&self.config.agent));
        }
        let mut agent = begun.unwrap_or_else(|| {
            AgentRun::new(Message::user(run.message.clone()))
                .with_history(self.history.clone())
                .max_turns(usize::MAX)
        });
        self.keep(&agent, run, cut);
        let looped = self.drive(&mut agent, run, cut).await;
        if looped.is_ok() {
            self.keep(&agent, run, cut);
        }
        self.history = agent.full_history().into_iter().map(Arc::new).collect();
        looped
    }

    /// Keeps the turn as it stands. Not once it is cut: a call the cut left without an answer may
    /// have run at the table, and only the checkpoint before it asks again.
    fn keep(&self, agent: &AgentRun, run: &TurnRun, cut: &Cut) {
        if let Some(keeper) = &self.config.keeper
            && !cut.token.is_cancelled()
        {
            keeper(run.checkpoint(self.wire.session.clone(), agent.clone()));
        }
    }

    /// Steps the run until it is done, the model stops, or a settling call also stops it.
    async fn drive(
        &self,
        agent: &mut AgentRun,
        run: &mut TurnRun,
        cut: &Cut,
    ) -> Result<(), TurnError> {
        let name = &self.config.agent;
        loop {
            match agent.next_step().map_err(|e| broken(name, &e))? {
                AgentRunStep::CallModel { .. } if run.stopped => return Ok(()),
                AgentRunStep::CallModel {
                    prompt, history, ..
                } => {
                    let prepared = prepare_request(
                        &self.spec,
                        &ProviderCapabilities::default(),
                        Message::clone(&prompt),
                        &history,
                        self.definitions.clone(),
                        agent.output_tool_name(),
                        None,
                    )
                    .map_err(|e| TurnError::Failed(format!("{name}: {e}")))?;
                    let response = self.call(run, &prepared.request, cut).await?;
                    run.texts.extend(texts_of(&response));
                    let valid_beside = calls_a_tool(&response, &self.definitions);
                    let turn = ModelTurn::from_policy(&response, prepared.policy);
                    let mut outcome = agent.model_response(turn).map_err(|e| broken(name, &e))?;
                    while let ModelTurnOutcome::NeedsResolution(context) = outcome {
                        let text = match context.reason {
                            InvalidToolCallReason::MalformedArguments { .. } => {
                                not_json(&context.tool_name)
                            }
                            _ => no_tool(&context.tool_name),
                        };
                        let input = Value::String(context.args.clone().unwrap_or_default());
                        run.add_tool(
                            &context.tool_name,
                            Instant::now(),
                            self.traced(input, &text),
                        );
                        // Beside a good call the bad one is dropped, so the good ones run; alone,
                        // it is answered, so the model hears what went wrong and tries again.
                        outcome = if valid_beside {
                            agent.ignore_invalid_tool_call()
                        } else {
                            agent.resolve_invalid_tool_call(InvalidToolCallAction::Skip {
                                reason: text,
                            })
                        }
                        .map_err(|e| broken(name, &e))?;
                    }
                }
                AgentRunStep::CallTools { calls } => {
                    self.run_calls(agent, run, calls, cut).await?;
                }
                AgentRunStep::Done(_) => return Ok(()),
            }
        }
    }

    /// What a refused call's trace holds, when the session traces.
    fn traced(&self, input: Value, text: &str) -> Option<(Value, String, bool)> {
        self.config
            .tracer
            .is_some()
            .then(|| (input, text.to_string(), true))
    }

    /// Runs the response's function calls in order and answers each. A settling call may also end
    /// the loop (`stop_on`), once the rest of that response's calls have run.
    async fn run_calls(
        &self,
        agent: &mut AgentRun,
        run: &mut TurnRun,
        calls: Vec<PendingToolCall>,
        cut: &Cut,
    ) -> Result<(), TurnError> {
        let agent_name = &self.config.agent;
        self.keep(agent, run, cut);
        let mut calls = calls.into_iter();
        while let Some(call) = calls.next() {
            // A turn cut by its limit or a cancel runs none of its remaining tools. Each still gets
            // an output in the history: a call with none makes the API refuse every later call.
            if cut.token.is_cancelled() {
                let unrun = std::iter::once(call).chain(calls).filter_map(not_run);
                agent
                    .answer_all(unrun)
                    .map_err(|e| broken(agent_name, &e))?;
                return Err(cut.reason(agent_name));
            }
            let exec = match call {
                PendingToolCall::Execute(exec) => exec,
                PendingToolCall::Malformed(malformed) => {
                    let name = malformed.name().as_str().to_string();
                    let text = not_json(&name);
                    let input = Value::String(malformed.raw_arguments().to_string());
                    run.add_tool(&name, Instant::now(), self.traced(input, &text));
                    let skip = InvalidToolCallAction::Skip { reason: text };
                    agent
                        .answer(malformed.answer(Some(skip)))
                        .map_err(|e| broken(agent_name, &e))?;
                    continue;
                }
                other => {
                    return Err(TurnError::Failed(format!(
                        "{agent_name}: a tool call of a kind the table can't run: {other:?}"
                    )));
                }
            };
            let name = exec.name().as_str().to_string();
            let input = exec.arguments();
            let started = Instant::now();
            let result = if self.tool_list.iter().any(|t| t.name == name) {
                self.tools.run(&name, input.clone()).await
            } else {
                ToolResult {
                    text: no_tool(&name),
                    is_error: true,
                    settles_as: None,
                }
            };
            let output = RigToolResult::success(ToolOutput::text(result.text.clone()));
            agent
                .answer(exec.answer(output))
                .map_err(|e| broken(agent_name, &e))?;
            let traced = self
                .config
                .tracer
                .is_some()
                .then(|| (input, result.text.clone(), result.is_error));
            run.add_tool(&name, started, traced);
            if !result.is_error {
                let settles = result.settles_as.is_some();
                let counts_as = result.settles_as.unwrap_or(name);
                run.stopped |= self.config.stops(&run.purpose, &counts_as);
                if settles && run.settled_at.is_none() {
                    run.settled_at = cut.unless_cut(Instant::now);
                }
            }
            self.keep(agent, run, cut);
        }
        Ok(())
    }

    /// One call, tried again after a server error or no answer; a refused one fails the turn.
    async fn call(
        &self,
        run: &mut TurnRun,
        request: &CompletionRequest,
        cut: &Cut,
    ) -> Result<CompletionResponse, TurnError> {
        let agent = &self.config.agent;
        let body = self
            .wire
            .body(request, &self.config.system_prompt)
            .map_err(|e| TurnError::Failed(format!("{agent}: {e}")))?;
        for attempt in 0.. {
            // A turn cut while its last tool ran posts nothing more.
            if cut.token.is_cancelled() {
                return Err(cut.reason(agent));
            }
            let started = run.next_start();
            let call = self.transport.post(&body, cut.token.clone());
            let payloads = read_payloads(call, &cut.token, self.tools.as_ref())
                .await
                .ok_or_else(|| cut.reason(agent))?;
            let first_at = payloads.first_at;
            let replied = if payloads.end.status == 200 {
                self.wire.reply(request, payloads.data)
            } else {
                Err(payloads.end)
            };
            let end = match replied {
                Ok(response) => {
                    let tracing = self.config.tracer.is_some();
                    run.add_call(started, first_at, response.usage, &response.raw, tracing);
                    return Ok(response);
                }
                Err(end) => end,
            };
            let delays = self.config.retry_delays_ms;
            if !retryable(&end) || attempt >= delays.len() {
                let fix = self.transport.sign_in_fix();
                return Err(error_of(agent, &end, fix.as_deref()));
            }
            tokio::select! {
                biased;
                () = cut.token.cancelled() => return Err(cut.reason(agent)),
                () = tokio::time::sleep(Duration::from_millis(delays[attempt])) => {}
            }
            if cut.token.is_cancelled() {
                return Err(cut.reason(agent));
            }
        }
        unreachable!("the loop returns")
    }

    /// The turn's answer as it stands; its usage record waits for the end of its loop.
    fn result(&self, run: &TurnRun, outcome: Outcome) -> TurnResult {
        let text = str::trim(&run.texts.join("\n")).to_string();
        let final_text = run
            .texts
            .last()
            .map(|t| str::trim(t).to_string())
            .unwrap_or_default();
        TurnResult {
            text,
            final_text,
            usage: run.record(&self.config, outcome),
        }
    }

    /// The loop ended: the usage record and the trace. Returns the turn's result.
    fn finish(&self, run: &TurnRun, outcome: Outcome) -> TurnResult {
        let result = self.result(run, outcome);
        if let Some(usage) = &self.config.usage {
            usage(result.usage.clone());
        }
        if let Some(tracer) = &self.config.tracer {
            tracer(run.trace(&self.config, &result));
        }
        result
    }
}

/// The answer a call its cut turn never ran gets.
fn not_run(call: PendingToolCall) -> Option<ToolAnswer> {
    match call {
        PendingToolCall::Execute(exec) => {
            Some(exec.answer(RigToolResult::success(ToolOutput::text(NOT_RUN))))
        }
        PendingToolCall::Malformed(malformed) => {
            let skip = InvalidToolCallAction::Skip {
                reason: NOT_RUN.into(),
            };
            Some(malformed.answer(Some(skip)))
        }
        _ => None,
    }
}

struct CallRun {
    started: Instant,
    ended: Instant,
    first_at: Option<Instant>,
    tools: Vec<String>,
    tool_ms: f64,
    tools_done: Option<Instant>,
    input: u64,
    cache_read: u64,
    output: u64,
    content: Vec<Value>,
}

/// One turn as the table records it (TS `TurnRun`).
struct TurnRun {
    number: u64,
    purpose: String,
    message: String,
    sent_at: Instant,
    sent_epoch: f64,
    texts: Vec<String>,
    tools: Vec<String>,
    tool_calls: Vec<TracedTool>,
    model: String,
    settled_at: Option<Instant>,
    /// Whether a call ended the loop.
    stopped: bool,
    calls: Vec<CallRun>,
}

impl TurnRun {
    /// Takes in what the turn begins with; gives the run of one that goes on.
    fn begin(&mut self, asked: Asked) -> Option<AgentRun> {
        match asked {
            Asked::New {
                number,
                message,
                purpose,
            } => {
                (self.number, self.message, self.purpose) = (number, message, purpose);
                None
            }
            Asked::Again(from) => {
                (self.number, self.message, self.purpose) =
                    (from.number, from.message, from.purpose);
                self.texts = from.texts;
                self.tools = from.tools;
                // What the calls before cost is this turn's too; how long they took is lost.
                for call in from.run.completion_calls() {
                    self.add_call(self.sent_at, None, call.usage, &call.raw, false);
                }
                self.settled_at = from.settled.then_some(self.sent_at);
                self.stopped = from.stopped;
                Some(from.run)
            }
        }
    }

    fn checkpoint(&self, cache_key: String, run: AgentRun) -> Checkpoint {
        Checkpoint {
            cache_key,
            number: self.number,
            purpose: self.purpose.clone(),
            message: self.message.clone(),
            texts: self.texts.clone(),
            tools: self.tools.clone(),
            settled: self.settled_at.is_some(),
            stopped: self.stopped,
            run,
        }
    }

    fn ms(&self, t: Instant) -> f64 {
        t.saturating_duration_since(self.sent_at).as_secs_f64() * 1000.0
    }

    fn epoch(&self, t: Instant) -> i64 {
        (self.sent_epoch + self.ms(t)).trunc() as i64
    }

    /// A time offset, rounded to whole ms.
    fn at(&self, t: Instant) -> u64 {
        f64::round(self.ms(t)) as u64
    }

    /// When the next call goes out: the message, or the last call's last tool answer.
    fn next_start(&self) -> Instant {
        self.calls
            .last()
            .map_or(self.sent_at, |c| c.tools_done.unwrap_or(c.ended))
    }

    fn add_call(
        &mut self,
        started: Instant,
        first_at: Option<Instant>,
        usage: Usage,
        raw: &Value,
        tracing: bool,
    ) {
        let cached = usage.cached_input_tokens.unwrap_or(0);
        if let Some(model) = raw.get("model").and_then(Value::as_str) {
            self.model = model.to_string();
        }
        let content = raw
            .get("output")
            .and_then(Value::as_array)
            .filter(|_| tracing)
            .cloned()
            .unwrap_or_default();
        self.calls.push(CallRun {
            started,
            ended: Instant::now(),
            first_at,
            tools: Vec::new(),
            tool_ms: 0.0,
            tools_done: None,
            // OpenAI counts cached tokens inside `input_tokens`; the record counts them apart.
            input: usage.input_tokens.unwrap_or(0).saturating_sub(cached),
            cache_read: cached,
            output: usage.output_tokens.unwrap_or(0),
            content,
        });
    }

    fn add_tool(&mut self, name: &str, started: Instant, traced: Option<(Value, String, bool)>) {
        let now = Instant::now();
        self.tools.push(name.into());
        let index = self.calls.len().saturating_sub(1);
        if let Some(call) = self.calls.last_mut() {
            call.tools.push(name.into());
            call.tool_ms += now.saturating_duration_since(started).as_secs_f64() * 1000.0;
            call.tools_done = Some(now);
        }
        if let Some((input, output, refused)) = traced {
            let tool = TracedTool {
                name: name.into(),
                call: index,
                started: self.epoch(started),
                ended: self.epoch(now),
                input,
                output,
                refused,
            };
            self.tool_calls.push(tool);
        }
    }

    fn record(&self, config: &SessionConfig, outcome: Outcome) -> UsageRecord {
        let input: u64 = self.calls.iter().map(|c| c.input).sum();
        let cache_read: u64 = self.calls.iter().map(|c| c.cache_read).sum();
        let output: u64 = self.calls.iter().map(|c| c.output).sum();
        let first = self.calls.first().and_then(|c| c.first_at);
        let calls = self
            .calls
            .iter()
            .enumerate()
            .map(|(i, call)| ApiCallTiming {
                n: i as u64 + 1,
                started_ms: self.at(call.started),
                first_token_ms: if i == 0 {
                    first.map(|f| self.at(f))
                } else {
                    None
                },
                ended_ms: self.at(call.ended),
                tools: call.tools.clone(),
                tool_ms: f64::round(call.tool_ms) as u64,
            })
            .collect();
        let tool_ms: f64 = self.calls.iter().map(|c| c.tool_ms).sum();
        UsageRecord {
            agent: config.agent.clone(),
            model: self.model.clone(),
            effort: config.effort.clone(),
            purpose: self.purpose.clone(),
            session_turn: self.number,
            outcome,
            input_tokens: input,
            cache_read_tokens: cache_read,
            cache_write_tokens: 0,
            output_tokens: output,
            api_calls: self.calls.len() as u64,
            wall_ms: self.at(Instant::now()),
            ttft_ms: first.map(|f| self.at(f)),
            api_equivalent_usd: api_equivalent_usd(&self.model, input, cache_read, 0, output),
            tools: self.tools.clone(),
            calls: Some(calls),
            tool_ms: Some(f64::round(tool_ms) as u64),
            settled_early: self.settled_at.map(|_| true),
            waited_ms: self.settled_at.map(|t| self.at(t)),
            at: now_iso(),
        }
    }

    fn trace(&self, config: &SessionConfig, result: &TurnResult) -> TracedTurn {
        let usage = &result.usage;
        let started = self.sent_epoch.trunc() as i64;
        TracedTurn {
            role: config.role.clone(),
            seat: config.agent.clone(),
            purpose: self.purpose.clone(),
            system_prompt: (self.number == 1).then(|| config.system_prompt.clone()),
            message: self.message.clone(),
            final_text: result.final_text.clone(),
            started,
            ended: (self.sent_epoch + usage.wall_ms as f64).trunc() as i64,
            usage: usage.clone(),
            calls: self
                .calls
                .iter()
                .map(|call| TracedCall {
                    model: self.model.clone(),
                    started: self.epoch(call.started),
                    ended: self.epoch(call.ended),
                    first_token: call.first_at.map(|f| self.epoch(f)),
                    input: call.input,
                    cache_read: call.cache_read,
                    cache_write: 0,
                    output: call.output,
                    usd: api_equivalent_usd(
                        &self.model,
                        call.input,
                        call.cache_read,
                        0,
                        call.output,
                    ),
                    content: call.content.clone(),
                })
                .collect(),
            tools: self.tool_calls.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::{
        CallEnd, CallItem, FakeTransport, ResponsesCall, ScriptedAnswer, Transport, call_pair,
    };
    use serde_json::json;

    /// One tool, `say`, that answers `said`.
    struct Say;

    impl ToolSet for Say {
        fn tools(&self) -> Vec<FunctionTool> {
            vec![FunctionTool {
                name: "say".into(),
                description: "Say it.".into(),
                parameters: json!({"type": "object", "properties": {}}),
            }]
        }

        fn run<'a>(&'a self, _name: &'a str, _args: Value) -> ToolsFuture<'a> {
            Box::pin(async {
                ToolResult {
                    text: "said".into(),
                    is_error: false,
                    settles_as: None,
                }
            })
        }
    }

    fn text(t: &str) -> ScriptedAnswer {
        let item = json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": t}]});
        ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {"output": [item]}}).to_string(),
            )],
            end: None,
        }
    }

    fn ending(status: u16, code: Option<&str>) -> ScriptedAnswer {
        ScriptedAnswer {
            events: Vec::new(),
            end: Some(CallEnd::of(status, code)),
        }
    }

    fn open(transport: SharedTransport, limit: Option<u64>) -> SessionHandle {
        let mut config =
            SessionConfig::new("dm", "gpt-6.1-terra", "medium", "You are the Narrator.");
        config.retry_delays_ms = [0, 0, 0];
        config.turn_timeout_ms = limit;
        SessionHandle::open(config, transport, Arc::new(Say))
    }

    /// A call that never answers until it is cut; its calls are held while `held` says so.
    struct Never(Option<watch::Receiver<bool>>);

    impl Transport for Never {
        fn post(&self, _body: &Value, cancel: CancellationToken) -> ResponsesCall {
            let (items, done, call) = call_pair();
            tokio::spawn(async move {
                cancel.cancelled().await;
                drop(items);
                let _ = done.send(CallEnd::of(0, None));
            });
            call
        }

        fn held(&self) -> Option<watch::Receiver<bool>> {
            self.0.clone()
        }
    }

    #[tokio::test]
    async fn errors_become_the_tables_stops_and_a_server_error_is_tried_three_times_at_most() {
        type Case = (ScriptedAnswer, usize, fn(&TurnError) -> bool);
        let cases: [Case; 4] = [
            (ending(401, None), 1, |e| {
                matches!(e, TurnError::LoginExpired(_))
            }),
            (
                ending(429, Some("subscription_sharing_usage_limit_exceeded")),
                1,
                |e| matches!(e, TurnError::UsageLimit { .. }),
            ),
            (
                ending(403, Some("subscription_sharing_user_not_eligible")),
                1,
                |e| matches!(e, TurnError::PlanNotEligible),
            ),
            (ending(503, None), 4, |e| {
                matches!(e, TurnError::ConnectionLost(_))
            }),
        ];
        for (end, calls, kind) in cases {
            let fake = Arc::new(FakeTransport::new(move |_, _| end.clone()));
            let session = open(fake.clone(), None);
            let error = session.turn("x", "summary").await.unwrap_err();
            assert!(kind(&error), "{error:?}");
            assert_eq!(fake.bodies().len(), calls);
            session.close().await;
        }
        let flaky = Arc::new(FakeTransport::new(|_, n| {
            if n == 1 {
                ending(502, None)
            } else {
                text("back")
            }
        }));
        let session = open(flaky, None);
        assert_eq!(
            session.turn("x", "summary").await.unwrap().final_text,
            "back"
        );
        session.close().await;
    }

    #[tokio::test]
    async fn a_turn_past_its_limit_times_out_a_cancelled_one_is_cancelled_and_the_session_goes_on()
    {
        let slow = open(Arc::new(Never(None)), Some(5));
        let error = slow.turn("x", "summary").await.unwrap_err();
        assert!(
            matches!(error, TurnError::Timeout(ref m) if m == "dm: turn timed out after 5 ms, time without the phone not counted"),
            "{error:?}"
        );
        slow.close().await;

        let never = open(Arc::new(Never(None)), None);
        let pending = tokio::spawn(never.turn("x", "summary"));
        tokio::task::yield_now().await;
        never.cancel();
        assert_eq!(
            pending.await.unwrap().unwrap_err(),
            TurnError::Cancelled("dm: turn cancelled".into())
        );
        never.close().await;
        assert!(
            matches!(never.turn("y", "summary").await, Err(TurnError::Failed(_))),
            "a closed session takes no turn"
        );

        let fake = Arc::new(FakeTransport::new(|_, n| {
            if n == 1 {
                ScriptedAnswer {
                    events: Vec::new(),
                    end: Some(CallEnd::of(0, Some("aborted"))),
                }
            } else {
                text("again")
            }
        }));
        let session = open(fake, None);
        let first = tokio::spawn(session.turn("x", "summary"));
        session.cancel();
        let _ = first.await.unwrap();
        assert_eq!(
            session.turn("y", "summary").await.unwrap().final_text,
            "again",
            "the session goes on after a cancel"
        );
        session.close().await;
    }

    /// `say`, slow: it answers after 200 ms.
    struct Slow;

    impl ToolSet for Slow {
        fn tools(&self) -> Vec<FunctionTool> {
            Say.tools()
        }

        fn run<'a>(&'a self, name: &'a str, args: Value) -> ToolsFuture<'a> {
            Box::pin(async move {
                tokio::time::sleep(Duration::from_millis(200)).await;
                Say.run(name, args).await
            })
        }
    }

    /// A call to a tool the turn doesn't offer, beside a good one: the good one still runs and the
    /// bad one is dropped (rig's `Skip` would have left both unrun). A reply whose message comes
    /// in two parts is one text (Copilot on table #879).
    #[tokio::test]
    async fn a_good_call_beside_an_unknown_one_still_runs_and_a_message_keeps_its_parts() {
        let output = json!([
            {"type": "function_call", "call_id": "c1", "name": "say", "arguments": "{}"},
            {"type": "function_call", "call_id": "c2", "name": "nope", "arguments": "{}"},
        ]);
        let last = json!([{"type": "message", "role": "assistant", "content": [
            {"type": "output_text", "text": "Ilsa checks the latch "},
            {"type": "output_text", "text": "before opening the door."},
        ]}]);
        let fake = Arc::new(FakeTransport::new(move |_, n| {
            let output = if n == 1 { output.clone() } else { last.clone() };
            ScriptedAnswer {
                events: vec![CallItem::Data(
                    json!({"type": "response.completed", "response": {"output": output}})
                        .to_string(),
                )],
                end: None,
            }
        }));
        let session = open(fake.clone(), None);
        let answer = session.turn("x", "summary").await.unwrap();
        assert_eq!(
            answer.final_text,
            "Ilsa checks the latch before opening the door."
        );
        let input = fake.bodies()[1]["input"].as_array().unwrap().clone();
        let outputs: Vec<_> = input
            .iter()
            .filter(|i| i["type"] == "function_call_output")
            .map(|i| (i["call_id"].clone(), i["output"].clone()))
            .collect();
        assert_eq!(outputs, vec![(json!("c1"), json!("said"))]);
        assert!(
            !input.iter().any(|i| i["call_id"] == "c2"),
            "the unknown call is dropped: {input:?}"
        );
        session.close().await;
    }

    /// Every call of a session sends the call before it as the start of its input, word for
    /// word, so the model's prompt cache holds across calls and turns; and no call asks for a
    /// reasoning summary (CON-94 live check, 2026-12-23).
    #[tokio::test]
    async fn each_call_starts_with_the_one_before_it_and_asks_no_summary() {
        let fake = Arc::new(FakeTransport::new(move |_, n| {
            let reasoning = json!({"type": "reasoning", "id": format!("rs_{n}"),
                "encrypted_content": format!("E{n}"), "status": "completed",
                "summary": [{"type": "summary_text", "text": "Thinking."}]});
            let message = |t: &str| {
                json!({"type": "message", "id": format!("msg_{n}"), "role": "assistant",
                    "status": "completed",
                    "content": [{"type": "output_text", "text": t, "annotations": []}]})
            };
            let output = if n % 2 == 1 {
                json!([reasoning, message("I look."),
                    {"type": "function_call", "id": format!("fc_{n}"), "call_id": format!("c{n}"),
                     "name": "say", "arguments": "{\"a\":1}", "status": "completed"}])
            } else {
                json!([reasoning, message("Done.")])
            };
            ScriptedAnswer {
                events: vec![CallItem::Data(
                    json!({"type": "response.completed", "response": {"output": output}})
                        .to_string(),
                )],
                end: None,
            }
        }));
        let session = open(fake.clone(), None);
        session.turn("first", "summary").await.unwrap();
        session.turn("second", "summary").await.unwrap();
        session.close().await;
        let bodies = fake.bodies();
        assert_eq!(bodies.len(), 4);
        for body in &bodies {
            assert_eq!(body["reasoning"], json!({"effort": "medium"}), "{body}");
        }
        for pair in bodies.windows(2) {
            let (before, after) = (&pair[0], &pair[1]);
            for key in [
                "instructions",
                "tools",
                "model",
                "reasoning",
                "include",
                "prompt_cache_key",
            ] {
                assert_eq!(before[key], after[key], "{key}");
            }
            let (a, b) = (
                before["input"].as_array().unwrap(),
                after["input"].as_array().unwrap(),
            );
            assert!(a.len() < b.len());
            assert_eq!(a[..], b[..a.len()], "{a:#?}\nvs\n{b:#?}");
        }
    }

    /// An unknown call alone is answered, so the model hears what went wrong.
    #[tokio::test]
    async fn an_unknown_call_alone_is_answered() {
        let output = json!([
            {"type": "function_call", "call_id": "c1", "name": "nope", "arguments": "{}"},
        ]);
        let fake = Arc::new(FakeTransport::new(move |_, n| {
            if n > 1 {
                return text("again");
            }
            ScriptedAnswer {
                events: vec![CallItem::Data(
                    json!({"type": "response.completed", "response": {"output": output}})
                        .to_string(),
                )],
                end: None,
            }
        }));
        let session = open(fake.clone(), None);
        assert_eq!(
            session.turn("x", "summary").await.unwrap().final_text,
            "again"
        );
        let input = fake.bodies()[1]["input"].as_array().unwrap().clone();
        let answered: Vec<_> = input
            .iter()
            .filter(|i| i["type"] == "function_call_output")
            .map(|i| i["output"].clone())
            .collect();
        assert_eq!(answered, vec![json!("No tool named nope.")]);
        session.close().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_call_its_cut_turn_never_ran_is_still_answered_in_the_history() {
        let call = |id: &str| json!({"type": "function_call", "call_id": id, "name": "say", "arguments": "{}"});
        let output = json!([call("c1"), call("c2")]);
        let fake = Arc::new(FakeTransport::new(move |_, n| {
            if n > 1 {
                return text("again");
            }
            ScriptedAnswer {
                events: vec![CallItem::Data(
                    json!({"type": "response.completed", "response": {"output": output}})
                        .to_string(),
                )],
                end: None,
            }
        }));
        let mut config =
            SessionConfig::new("dm", "gpt-6.1-terra", "medium", "You are the Narrator.");
        config.turn_timeout_ms = Some(50);
        let session = SessionHandle::open(config, fake.clone(), Arc::new(Slow));
        assert!(matches!(
            session.turn("x", "summary").await,
            Err(TurnError::Timeout(_))
        ));
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(
            session.turn("y", "summary").await.unwrap().final_text,
            "again"
        );
        let input = fake.bodies()[1]["input"].as_array().unwrap().clone();
        let outputs: Vec<_> = input
            .iter()
            .filter(|i| i["type"] == "function_call_output")
            .map(|i| (i["call_id"].clone(), i["output"].clone()))
            .collect();
        assert_eq!(
            outputs,
            vec![(json!("c1"), json!("said")), (json!("c2"), json!(NOT_RUN))]
        );
        session.close().await;
    }

    #[tokio::test(start_paused = true)]
    async fn the_clock_runs_again_when_the_hub_goes_away_while_held() {
        let (set, held) = watch::channel(true);
        let session = open(Arc::new(Never(Some(held))), Some(50));
        let turn = tokio::spawn(session.turn("x", "summary"));
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert!(!turn.is_finished());
        drop(set);
        let ended = tokio::time::timeout(Duration::from_secs(5), turn).await;
        let ended = ended.expect("the clock ran again and cut the turn");
        assert!(matches!(ended.unwrap(), Err(TurnError::Timeout(_))));
        session.close().await;
    }

    /// `say`, which waits for the test to let it answer, and tells the test when it started.
    struct Gate {
        started: tokio::sync::Notify,
        go: tokio::sync::Notify,
    }

    impl ToolSet for Gate {
        fn tools(&self) -> Vec<FunctionTool> {
            Say.tools()
        }

        fn run<'a>(&'a self, name: &'a str, args: Value) -> ToolsFuture<'a> {
            Box::pin(async move {
                self.started.notify_one();
                self.go.notified().await;
                ToolResult {
                    settles_as: Some("say".into()),
                    ..Say.run(name, args).await
                }
            })
        }
    }

    #[tokio::test]
    async fn a_cut_that_comes_while_a_settling_tool_runs_wins_over_its_success() {
        let call =
            json!({"type": "function_call", "call_id": "c1", "name": "say", "arguments": "{}"});
        let fake = Arc::new(FakeTransport::new(move |_, _| ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {"output": [call]}}).to_string(),
            )],
            end: None,
        }));
        let config = SessionConfig::new("dm", "gpt-6.1-terra", "medium", "x");
        let gate = Arc::new(Gate {
            started: tokio::sync::Notify::new(),
            go: tokio::sync::Notify::new(),
        });
        let session = SessionHandle::open(config, fake.clone(), gate.clone());
        let turn = session.turn("x", "narrate");
        gate.started.notified().await;
        session.cancel();
        gate.go.notify_one();
        tokio::task::yield_now().await;
        assert_eq!(
            turn.await,
            Err(TurnError::Cancelled("dm: turn cancelled".into()))
        );
        session.close().await;
        assert_eq!(
            fake.bodies().len(),
            1,
            "a turn cut while its tool ran posts nothing more"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn the_clock_stands_still_while_the_phone_is_away_and_starts_over_when_it_is_back() {
        let (set, held) = watch::channel(true);
        let session = open(Arc::new(Never(Some(held))), Some(50));
        let turn = tokio::spawn(session.turn("x", "summary"));
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert!(!turn.is_finished(), "no timeout while held");
        set.send(false).unwrap();
        tokio::time::sleep(Duration::from_millis(40)).await;
        set.send(true).unwrap();
        tokio::time::sleep(Duration::from_millis(500)).await;
        set.send(false).unwrap();
        tokio::time::sleep(Duration::from_millis(40)).await;
        assert!(
            !turn.is_finished(),
            "the clock started over: 40 + 40 ms is not past 50"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(matches!(turn.await.unwrap(), Err(TurnError::Timeout(_))));
        session.close().await;
    }

    /// A model that goes by how far the turn is: two calls, a line and a call, then `Done.`
    fn steps() -> Arc<FakeTransport> {
        Arc::new(FakeTransport::new(|body, _| {
            let input = body["input"].as_array().expect("an input");
            let turn = input.iter().rposition(|i| i["role"] == "user");
            let answers = input[turn.expect("a message")..]
                .iter()
                .filter(|i| i["type"] == "function_call_output")
                .count();
            let call = |n: usize| {
                json!({"type": "function_call", "call_id": format!("c{n}"), "name": "say",
                    "arguments": "{}"})
            };
            let line = |t: &str| {
                json!({"type": "message", "id": "msg_1", "role": "assistant", "status": "completed",
                    "content": [{"type": "output_text", "text": t, "annotations": []}]})
            };
            let reasoning = json!({"type": "reasoning", "id": "rs_1", "encrypted_content": "E",
                "status": "completed", "summary": []});
            let output = match answers {
                0 => json!([reasoning, call(1), call(2)]),
                2 => json!([line("I look."), call(3)]),
                _ => json!([line("Done.")]),
            };
            let usage = json!({"input_tokens": 100 + answers, "output_tokens": 7,
                "total_tokens": 107 + answers, "input_tokens_details": {"cached_tokens": 40},
                "output_tokens_details": {"reasoning_tokens": 0}});
            let done = json!({"type": "response.completed",
                "response": {"model": "m-2026", "output": output, "usage": usage}});
            ScriptedAnswer {
                events: vec![CallItem::Data(done.to_string())],
                end: None,
            }
        }))
    }

    /// The config of a session whose `declare` ends on `say`, and where its checkpoints go, each
    /// as a file would hold it.
    fn keeping() -> (SessionConfig, Arc<Mutex<Vec<String>>>) {
        let mut config = SessionConfig::new("dm", "m", "medium", "You are the Narrator.");
        let ends = ("declare".to_string(), vec!["say".to_string()]);
        config.stop_on = HashMap::from([ends]);
        let kept = Arc::new(Mutex::new(Vec::new()));
        let shelf = kept.clone();
        config.keeper = Some(Arc::new(move |turn| {
            let text = serde_json::to_string(&turn).expect("a checkpoint is JSON");
            shelf.lock().expect("a lock").push(text);
        }));
        (config, kept)
    }

    /// What a turn's record says of it, its times apart.
    fn cost(usage: &UsageRecord) -> impl PartialEq + std::fmt::Debug + use<> {
        let UsageRecord {
            input_tokens,
            cache_read_tokens,
            output_tokens,
            api_calls,
            ..
        } = *usage;
        let tokens = [input_tokens, cache_read_tokens, output_tokens, api_calls];
        let (model, tools) = (usage.model.clone(), usage.tools.clone());
        (usage.session_turn, model, tokens, tools)
    }

    /// A turn taken up from any of its checkpoints, in a session opened anew, asks the model for
    /// nothing it was answered, ends as it would have at the same cost, and leaves the same history
    /// (CON-98).
    #[tokio::test]
    async fn a_turn_goes_on_from_any_of_its_checkpoints() {
        for (purpose, end, steps_kept) in [("summary", "Done.", 7), ("declare", "", 4)] {
            let (config, kept) = keeping();
            let whole = steps();
            let session = SessionHandle::open(config.clone(), whole.clone(), Arc::new(Say));
            let first = session.turn("Look.", purpose).await.unwrap();
            assert_eq!(first.final_text, end);
            let calls = whole.bodies().len();
            session.turn("And now?", "summary").await.unwrap();
            session.close().await;
            let next = &whole.bodies()[calls];

            let kept: Vec<String> = kept.lock().unwrap()[..steps_kept].to_vec();
            let mut asked = Vec::new();
            for text in &kept {
                let turn: Checkpoint = serde_json::from_str(text).unwrap();
                let again = steps();
                let session = SessionHandle::open_after(
                    config.clone(),
                    again.clone(),
                    Arc::new(Say),
                    Some(&turn),
                );
                let ended = session.go_on(turn, None, Cut::default()).await.unwrap();
                assert_eq!(
                    (ended.text, ended.final_text),
                    (first.text.clone(), end.into())
                );
                assert_eq!(cost(&ended.usage), cost(&first.usage));
                asked.push(again.bodies().len());
                session.turn("And now?", "summary").await.unwrap();
                session.close().await;
                assert_eq!(&again.bodies()[*asked.last().unwrap()], next);
            }
            let expected: &[usize] = match purpose {
                "summary" => &[3, 2, 2, 2, 1, 1, 0],
                _ => &[1, 0, 0, 0],
            };
            assert_eq!(asked, expected, "{purpose}");
        }
    }

    /// A turn that is not taken up leaves its history to the next one, each of its calls answered.
    #[tokio::test]
    async fn a_dropped_turn_leaves_its_history() {
        let (config, kept) = keeping();
        let session = SessionHandle::open(config.clone(), steps(), Arc::new(Say));
        session.turn("Look.", "summary").await.unwrap();
        session.close().await;
        // The first call was answered, the second was not.
        let turn = serde_json::from_str(&kept.lock().unwrap()[2]).unwrap();
        let fake = steps();
        let session = SessionHandle::open_after(config, fake.clone(), Arc::new(Say), Some(&turn));
        let next = session.turn("And now?", "summary").await.unwrap();
        session.close().await;
        assert_eq!(next.usage.session_turn, 2);
        let input = fake.bodies()[0]["input"].as_array().unwrap().clone();
        let answers: Vec<_> = input
            .iter()
            .filter(|i| i["type"] == "function_call_output")
            .map(|i| i["output"].clone())
            .collect();
        assert_eq!(answers, [json!("said"), json!(NOT_RUN)]);
    }
}
