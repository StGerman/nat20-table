//! The referee (CON-96, design `docs/design/agents-on-device-design.md` §3 to §5, decision 0140):
//! the table's side of the agent wire. It opens each wake with a capability held here (the tools
//! the wake may call, its budget of calls, its deadline), checks every call the device's runtime
//! sends against it, runs each call once through the table's [`OpJournal`], and fences the devices:
//! a `hello` takes the table over with a new epoch, and a message with an older one changes
//! nothing. A device that comes back with a checkpoint of an open wake is answered with what the
//! wake committed; an open wake it has no checkpoint of is interrupted, its effects kept.
//!
//! It knows no socket: the table's end of the wire (`agent_wire`) hands it messages and sends what
//! it answers.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::future::Future;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use nat20_seat_contract::{
    AgentMind, AgentToolCall, AgentToolResult, BriefingLine, CallRefusal, RefereeMessage,
    RuntimeMessage, TurnFailure, WakeKind,
};
use serde_json::Value;
use tokio::sync::watch;

use crate::journal::{Committed, OpJournal, Refusal};
use crate::responses::ToolResult;

/// The longest arguments a call may carry, in characters.
pub const MAX_ARGUMENTS: usize = 64_000;

/// How long past a wake's deadline the table still takes its calls: the device's own clock, which
/// stops the run at the deadline, speaks first.
pub const DEADLINE_GRACE: Duration = Duration::from_secs(2);

/// What the loop asks for when it wakes an agent.
#[derive(Debug, Clone)]
pub struct WakeSpec {
    /// `dm` for the Narrator, else the AI player's handle.
    pub agent: String,
    /// The agent's session it belongs to.
    pub session: u64,
    /// What that session thinks with, when not the pack's.
    pub mind: Option<AgentMind>,
    /// What for.
    pub kind: WakeKind,
    /// The engine events it is about.
    pub events: Vec<u64>,
    /// What it tells the agent.
    pub context: Vec<BriefingLine>,
    /// The tools it may call.
    pub tools: Vec<String>,
    /// How many calls it may make.
    pub budget: u32,
    /// How long its run may take.
    pub deadline: Duration,
}

/// How a wake ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnEnd {
    /// The runtime said its run finished, with its last text.
    Done(String),
    /// The runtime said its run did not finish.
    Failed {
        /// Why.
        failure: TurnFailure,
        /// Whether waking the agent again could get further.
        retryable: bool,
        /// What happened, in the runtime's words.
        detail: String,
    },
    /// The table cancelled it.
    Cancelled,
    /// A device took over with no checkpoint of it: its agent starts its scene afresh.
    Interrupted,
}

/// What claiming a wake gave.
enum Claim {
    /// This caller ends it, alone, with its own reason.
    Owned,
    /// The device holds its checkpoint and nobody began to end it: it goes on.
    Resume,
    /// Someone else is ending it: this turns true once it is closed.
    Closing(watch::Receiver<bool>),
    /// It is closed, or was never opened.
    Gone,
    /// Another device's `hello` overtook the caller's.
    Stale,
}

/// Why a call was not admitted.
enum Admission {
    /// Another device took the table over: the table's epoch now.
    Stale(u64),
    /// The capability refuses it.
    Refused(CallRefusal),
}

struct Capability {
    agent: String,
    tools: BTreeSet<String>,
    budget: u32,
    used: u32,
    /// The ops that spent a call of the budget.
    charged: BTreeSet<u64>,
    /// How long the table takes its calls, and until when.
    time: Duration,
    deadline: Instant,
    open: bool,
    /// Someone began to end it: it is never resumed again, and nobody else ends it.
    ending: bool,
    /// True once it is closed, for whoever waits on the one ending it.
    closed: watch::Sender<bool>,
}

/// A wake interrupted with no checkpoint, whose `scene_reset` every `hello` carries until the
/// loop wakes its agent again.
struct PendingReset {
    agent: String,
    committed: Vec<AgentToolResult>,
}

#[derive(Default)]
struct Desk {
    epoch: u64,
    next_wake: u64,
    wakes: HashMap<String, Capability>,
    ended: Vec<(String, TurnEnd)>,
    resets: BTreeMap<u64, (String, PendingReset)>,
}

/// A `hello` that took the table: its epoch, and the wakes that were open.
pub struct TakenOver {
    epoch: u64,
    open: Vec<String>,
}

type Revision = dyn Fn() -> u64 + Send + Sync;

/// One table's referee.
pub struct Referee {
    journal: Arc<OpJournal>,
    revision: Arc<Revision>,
    desk: Arc<Mutex<Desk>>,
    /// The id of the table's prompt pack.
    pack: OnceLock<String>,
}

impl Referee {
    /// A referee whose results read the table's revision from `revision` (the engine's log head).
    pub fn new(revision: impl Fn() -> u64 + Send + Sync + 'static) -> Self {
        let revision: Arc<Revision> = Arc::new(revision);
        let journal = Arc::new(OpJournal::new({
            let revision = revision.clone();
            move || revision()
        }));
        Referee {
            journal,
            revision,
            desk: Arc::new(Mutex::new(Desk::default())),
            pack: OnceLock::new(),
        }
    }

    /// Names the table's prompt pack in every `welcome`. The first call counts.
    pub fn carry(&self, pack: String) {
        let _ = self.pack.set(pack);
    }

    fn desk<T>(&self, f: impl FnOnce(&mut Desk) -> T) -> T {
        f(&mut self.desk.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The table's epoch now: 0 until a device said `hello`.
    pub fn epoch(&self) -> u64 {
        self.desk(|d| d.epoch)
    }

    /// Counts the wakes on from `base`: a device that kept a wake of this table before its server
    /// started again never takes a new one for it.
    pub fn number_from(&self, base: u64) {
        self.desk(|d| d.next_wake = base);
    }

    /// Opens a wake: its capability is kept here, and the message goes to the device.
    pub fn wake(&self, spec: WakeSpec) -> RefereeMessage {
        let revision = (self.revision)();
        self.desk(|d| {
            // The agent is woken again: its reset has done its work.
            d.resets.retain(|_, (_, reset)| reset.agent != spec.agent);
            d.next_wake += 1;
            let wake = format!("w{}", d.next_wake);
            let time = spec.deadline + DEADLINE_GRACE;
            d.wakes.insert(
                wake.clone(),
                Capability {
                    agent: spec.agent.clone(),
                    tools: spec.tools.iter().cloned().collect(),
                    budget: spec.budget,
                    used: 0,
                    charged: BTreeSet::new(),
                    time,
                    deadline: Instant::now() + time,
                    open: true,
                    ending: false,
                    closed: watch::Sender::new(false),
                },
            );
            RefereeMessage::Wake {
                wake,
                agent: spec.agent,
                session: spec.session,
                mind: spec.mind,
                kind: spec.kind,
                revision,
                events: spec.events,
                context: spec.context,
                tools: spec.tools,
                budget: spec.budget,
                deadline_ms: u64::try_from(spec.deadline.as_millis()).unwrap_or(u64::MAX),
            }
        })
    }

    /// Whose wake `wake` is, over or not.
    pub fn agent_of(&self, wake: &str) -> Option<String> {
        self.desk(|d| d.wakes.get(wake).map(|cap| cap.agent.clone()))
    }

    /// Starts every open wake's time over: the device can think again after it could not, and time
    /// it had no part in is never counted.
    pub fn restart_clocks(&self) {
        self.desk(|d| {
            for cap in d.wakes.values_mut().filter(|cap| cap.open) {
                cap.deadline = Instant::now() + cap.time;
            }
        });
    }

    /// Cancels a wake: its later calls are refused.
    /// A wake someone else is ending ends their way, and this waits for it to close.
    pub async fn cancel(&self, wake: &str) -> RefereeMessage {
        match self.claim(wake, None, false) {
            Claim::Owned => self.end(wake, TurnEnd::Cancelled).await,
            Claim::Closing(closed) => closing(closed).await,
            Claim::Resume | Claim::Gone | Claim::Stale => {}
        }
        RefereeMessage::Cancel { wake: wake.into() }
    }

    /// The wakes that ended since the last ask, with how, in the order they ended.
    pub fn take_ended(&self) -> Vec<(String, TurnEnd)> {
        self.desk(|d| std::mem::take(&mut d.ended))
    }

    /// Claims an open wake, in one hold of the desk. The first claim owns its end, and its
    /// reason is the one written; every later one waits on that close and never starts a second
    /// (Copilot on table #884). With `checkpoint` (a `hello` that holds the wake's checkpoint)
    /// a wake nobody began to end is resumed instead. With `epoch`, only while the table's epoch
    /// is still that one, so a `hello` that another device's `hello` overtook ends nothing more
    /// (Copilot on table #883).
    fn claim(&self, wake: &str, epoch: Option<u64>, checkpoint: bool) -> Claim {
        self.desk(|d| {
            if epoch.is_some_and(|e| e != d.epoch) {
                return Claim::Stale;
            }
            let Some(cap) = d.wakes.get_mut(wake).filter(|cap| cap.open) else {
                return Claim::Gone;
            };
            if cap.ending {
                return Claim::Closing(cap.closed.subscribe());
            }
            if checkpoint && !self.journal.ended(wake) {
                return Claim::Resume;
            }
            cap.ending = true;
            Claim::Owned
        })
    }

    /// Ends a claimed wake once its running calls are done. The journal takes no new call of it
    /// from the start. The wait and the closing run in a task of their own, so a handler dropped
    /// while it waits (the device went away) still closes the wake and writes how it ended, once,
    /// for [`Referee::take_ended`]; an interrupted wake's `scene_reset` is kept for every later
    /// `hello` until its agent is woken again (Copilot on table #882, #883).
    async fn end(&self, wake: &str, how: TurnEnd) {
        let (journal, desk, wake) = (self.journal.clone(), self.desk.clone(), wake.to_string());
        let closing = tokio::spawn(async move {
            let committed = journal.interrupt(&wake).await.committed;
            let mut d = desk.lock().unwrap_or_else(PoisonError::into_inner);
            let Some(cap) = d.wakes.get_mut(&wake).filter(|cap| cap.open) else {
                return;
            };
            cap.open = false;
            cap.closed.send_replace(true);
            let agent = cap.agent.clone();
            if how == TurnEnd::Interrupted {
                let committed = committed.iter().map(result).collect();
                d.resets.insert(
                    wake_number(&wake),
                    (wake.clone(), PendingReset { agent, committed }),
                );
            }
            d.ended.push((wake, how));
        });
        let _ = closing.await;
    }

    /// Answers one message of the device's runtime. `run` runs a tool call that passed the
    /// wake's capability: `(agent, name, arguments)`.
    pub async fn handle<R, Fut>(&self, message: RuntimeMessage, run: R) -> Vec<RefereeMessage>
    where
        R: Fn(String, String, Value) -> Fut,
        Fut: Future<Output = ToolResult> + Send + 'static,
    {
        let epoch = self.epoch();
        match message {
            RuntimeMessage::Hello { checkpoints, .. } => {
                let taken = self.take_over();
                self.settle(taken, &checkpoints).await
            }
            message if epoch_of(&message).is_some_and(|e| e != epoch) => {
                vec![RefereeMessage::Stale { epoch }]
            }
            RuntimeMessage::ToolCalls { wake, calls, .. } => {
                vec![self.tool_calls(epoch, &wake, calls, &run).await]
            }
            RuntimeMessage::TurnDone { wake, text, .. } => {
                self.finish(epoch, &wake, TurnEnd::Done(text)).await
            }
            RuntimeMessage::TurnFailed {
                wake,
                failure,
                retryable,
                detail,
                ..
            } => {
                let end = TurnEnd::Failed {
                    failure,
                    retryable,
                    detail,
                };
                self.finish(epoch, &wake, end).await
            }
            // The wire's own end answers these: they change no wake.
            RuntimeMessage::Cancelled { .. }
            | RuntimeMessage::Writing { .. }
            | RuntimeMessage::Held { .. }
            | RuntimeMessage::Usage { .. } => Vec::new(),
        }
    }

    /// A good `hello` (the route checked its wire and hash) takes the table: a new epoch, at once.
    /// What it means for the wakes open now is for [`Referee::settle`].
    pub fn take_over(&self) -> TakenOver {
        let (epoch, mut open) = self.desk(|d| {
            d.epoch += 1;
            let open: Vec<String> = d
                .wakes
                .iter()
                .filter(|(_, cap)| cap.open)
                .map(|(wake, _)| wake.clone())
                .collect();
            (d.epoch, open)
        });
        open.sort_by_key(|wake| wake_number(wake));
        TakenOver { epoch, open }
    }

    /// Answers the `hello` that took the table: each wake open then is resumed from the device's
    /// checkpoint, or interrupted. Once a later `hello` took the table, this ends nothing more.
    pub async fn settle(&self, taken: TakenOver, checkpoints: &[String]) -> Vec<RefereeMessage> {
        let TakenOver { epoch, open } = taken;
        let pack = self.pack.get().cloned().unwrap_or_default();
        let mut out = vec![RefereeMessage::Welcome { epoch, pack }];
        for wake in open {
            // A wake someone began to end takes no new call: it is never resumed, even when this
            // device holds its checkpoint (Copilot on table #882). It ends the way its first
            // closer said: interrupted, with its reset below, or done, failed or cancelled, which
            // the loop learns from `take_ended` and which needs no reset (Copilot on table #884).
            match self.claim(&wake, Some(epoch), checkpoints.contains(&wake)) {
                Claim::Resume => {
                    let results = self.journal.committed(&wake).iter().map(result).collect();
                    out.push(RefereeMessage::Resumed { wake, results });
                }
                Claim::Owned => self.end(&wake, TurnEnd::Interrupted).await,
                Claim::Closing(closed) => closing(closed).await,
                Claim::Gone => {}
                // Another device took over while this one waited: it ends nothing more.
                Claim::Stale => break,
            }
        }
        // Every reset not yet followed by a new wake for its agent, this hello's and earlier ones.
        let resets = self.desk(|d| {
            d.resets
                .values()
                .map(|(wake, reset)| RefereeMessage::SceneReset {
                    wake: wake.clone(),
                    agent: reset.agent.clone(),
                    committed: reset.committed.clone(),
                })
                .collect::<Vec<_>>()
        });
        out.extend(resets);
        out
    }

    /// The runtime's own end of a wake, unless someone else is already ending it their way. A
    /// device another one took over after its message was read hears `stale` all the same
    /// (Copilot on table #884).
    async fn finish(&self, epoch: u64, wake: &str, end: TurnEnd) -> Vec<RefereeMessage> {
        match self.claim(wake, Some(epoch), false) {
            Claim::Owned => self.end(wake, end).await,
            Claim::Stale => {
                return vec![RefereeMessage::Stale {
                    epoch: self.epoch(),
                }];
            }
            Claim::Resume | Claim::Closing(_) | Claim::Gone => {}
        }
        Vec::new()
    }

    /// Runs one model response's calls, in order. Once another device takes the table over, the
    /// rest of the batch is not run and the device hears `stale` (Copilot on table #881).
    async fn tool_calls<R, Fut>(
        &self,
        epoch: u64,
        wake: &str,
        calls: Vec<AgentToolCall>,
        run: &R,
    ) -> RefereeMessage
    where
        R: Fn(String, String, Value) -> Fut,
        Fut: Future<Output = ToolResult> + Send + 'static,
    {
        let mut results = Vec::with_capacity(calls.len());
        for call in calls {
            match self.tool_call(epoch, wake, call, run).await {
                Ok(result) => results.push(result),
                Err(now) => return RefereeMessage::Stale { epoch: now },
            }
        }
        RefereeMessage::ToolResults {
            wake: wake.into(),
            results,
        }
    }

    /// One call; `Err` with the table's epoch when another device took the table over first.
    async fn tool_call<R, Fut>(
        &self,
        epoch: u64,
        wake: &str,
        call: AgentToolCall,
        run: &R,
    ) -> Result<AgentToolResult, u64>
    where
        R: Fn(String, String, Value) -> Fut,
        Fut: Future<Output = ToolResult> + Send + 'static,
    {
        let args = parse(&call.arguments);
        // A call sent before is the journal's to answer, and spends nothing again.
        let agent = if self.journal.has(wake, call.op) {
            let now = self.epoch();
            if now != epoch {
                return Err(now);
            }
            self.desk(|d| d.wakes.get(wake).map(|cap| cap.agent.clone()))
        } else {
            match self.admit(epoch, wake, call.op, &call.name, args.is_some()) {
                Ok(agent) => Some(agent),
                Err(Admission::Stale(now)) => return Err(now),
                Err(Admission::Refused(refusal)) => return Ok(self.refused(call.op, refusal)),
            }
        };
        let (Some(agent), Some(args)) = (agent, args) else {
            return Ok(self.refused(call.op, CallRefusal::BadArguments));
        };
        let name = call.name.clone();
        let running = {
            let args = args.clone();
            move || run(agent, name, args)
        };
        match self
            .journal
            .run(wake, call.op, &call.name, &args, running)
            .await
        {
            Ok(committed) => Ok(result(&committed)),
            Err(Refusal::OtherCall { .. }) => Ok(self.refused(call.op, CallRefusal::OtherCall)),
            Err(Refusal::WakeEnded { .. }) => Ok(self.refused(call.op, CallRefusal::WakeEnded)),
        }
    }

    /// Checks a new call against the epoch and its wake's capability, in one hold of the desk,
    /// and spends one call of its budget; an op already charged (the same op sent twice at once)
    /// spends nothing again (Copilot on table #881).
    fn admit(
        &self,
        epoch: u64,
        wake: &str,
        op: u64,
        name: &str,
        args_ok: bool,
    ) -> Result<String, Admission> {
        self.desk(|d| {
            if d.epoch != epoch {
                return Err(Admission::Stale(d.epoch));
            }
            let refused = |r| Err(Admission::Refused(r));
            // A wake someone began to end takes no new call, even before its closer reaches the
            // journal (Copilot on table #884).
            let Some(cap) = d.wakes.get_mut(wake).filter(|cap| cap.open && !cap.ending) else {
                return refused(CallRefusal::WakeEnded);
            };
            if Instant::now() > cap.deadline {
                return refused(CallRefusal::Expired);
            }
            if !cap.tools.contains(name) {
                return refused(CallRefusal::NotAllowed);
            }
            if cap.charged.contains(&op) {
                return Ok(cap.agent.clone());
            }
            if cap.used >= cap.budget {
                return refused(CallRefusal::BudgetSpent);
            }
            if !args_ok {
                return refused(CallRefusal::BadArguments);
            }
            cap.used += 1;
            cap.charged.insert(op);
            Ok(cap.agent.clone())
        })
    }

    fn refused(&self, op: u64, refusal: CallRefusal) -> AgentToolResult {
        AgentToolResult {
            op,
            revision: (self.revision)(),
            text: refusal_text(refusal).into(),
            is_error: true,
            settles_as: None,
            refused: Some(refusal),
        }
    }
}

/// The epoch a message carries; `hello` alone has none.
pub fn epoch_of(message: &RuntimeMessage) -> Option<u64> {
    match message {
        RuntimeMessage::Hello { .. } => None,
        RuntimeMessage::ToolCalls { epoch, .. }
        | RuntimeMessage::Writing { epoch, .. }
        | RuntimeMessage::TurnDone { epoch, .. }
        | RuntimeMessage::TurnFailed { epoch, .. }
        | RuntimeMessage::Cancelled { epoch, .. }
        | RuntimeMessage::Held { epoch, .. }
        | RuntimeMessage::Usage { epoch, .. } => Some(*epoch),
    }
}

/// Waits until the wake whose `closed` this is was closed by the one ending it.
async fn closing(mut closed: watch::Receiver<bool>) {
    let _ = closed.wait_for(|closed| *closed).await;
}

/// The arguments, when they are a JSON object no longer than [`MAX_ARGUMENTS`].
fn parse(arguments: &str) -> Option<Value> {
    if arguments.chars().count() > MAX_ARGUMENTS {
        return None;
    }
    serde_json::from_str::<Value>(arguments)
        .ok()
        .filter(Value::is_object)
}

fn wake_number(wake: &str) -> u64 {
    wake.trim_start_matches('w').parse().unwrap_or(u64::MAX)
}

fn result(committed: &Committed) -> AgentToolResult {
    AgentToolResult {
        op: committed.op,
        revision: committed.revision,
        text: committed.result.text.clone(),
        is_error: committed.result.is_error,
        settles_as: committed.result.settles_as.clone(),
        refused: None,
    }
}

/// What the model reads for a refused call: plain, and nothing it could take for a rule.
fn refusal_text(refusal: CallRefusal) -> &'static str {
    match refusal {
        CallRefusal::NotAllowed => "not now: that tool is not yours on this wake",
        CallRefusal::BudgetSpent => "not now: this wake has made all the calls it may",
        CallRefusal::Expired => "not now: that wake is over",
        CallRefusal::BadArguments => "the arguments are not a JSON object the tool can read",
        CallRefusal::OtherCall => "that call was already made with other arguments",
        CallRefusal::WakeEnded => "not now: that wake is over",
    }
}

#[cfg(test)]
mod tests {
    use nat20_seat_contract::PACK_VERSIONS;
    use std::collections::VecDeque;
    use std::path::Path;

    use super::*;
    use crate::engine::GameEngine;
    use crate::state::{GameState, TableOptions};
    use crate::tools::DmTools;

    fn tool_result(result: Result<crate::state::ToolOutcome, String>) -> ToolResult {
        match result {
            Ok(o) => ToolResult {
                text: o.text,
                is_error: !o.ok,
                settles_as: None,
            },
            Err(e) => ToolResult {
                text: e,
                is_error: true,
                settles_as: None,
            },
        }
    }

    fn calls(epoch: u64, wake: &str, ops: &[(u64, &str)]) -> RuntimeMessage {
        RuntimeMessage::ToolCalls {
            epoch,
            wake: wake.into(),
            calls: ops
                .iter()
                .map(|(op, name)| AgentToolCall {
                    op: *op,
                    name: (*name).into(),
                    arguments: "{}".into(),
                })
                .collect(),
        }
    }

    fn hello() -> RuntimeMessage {
        RuntimeMessage::Hello {
            wire: 1,
            hash: String::new(),
            pack: PACK_VERSIONS,
            sessions: Vec::new(),
            checkpoints: vec!["w1".into()],
        }
    }

    fn spec(budget: u32) -> WakeSpec {
        WakeSpec {
            agent: "dm".into(),
            session: 1,
            mind: None,
            kind: WakeKind::Narrate,
            events: Vec::new(),
            context: Vec::new(),
            tools: vec!["slow".into(), "quick".into()],
            budget,
            deadline: Duration::from_secs(600),
        }
    }

    /// Device A's batch is running when device B takes over with A's checkpoint: the call that
    /// started finishes, the rest of A's batch never runs, and A hears `stale` (Copilot on table
    /// #881).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_takeover_stops_the_rest_of_the_old_devices_batch() {
        let referee = Arc::new(Referee::new(|| 0));
        let started = Arc::new(tokio::sync::Notify::new());
        let go = Arc::new(tokio::sync::Notify::new());
        let ran = Arc::new(Mutex::new(Vec::<String>::new()));
        let run = {
            let (started, go, ran) = (started.clone(), go.clone(), ran.clone());
            move |_: String, name: String, _: Value| {
                let (started, go, ran) = (started.clone(), go.clone(), ran.clone());
                async move {
                    if name == "slow" {
                        started.notify_one();
                        go.notified().await;
                    }
                    ran.lock().unwrap().push(name);
                    ToolResult {
                        text: "ok".into(),
                        is_error: false,
                        settles_as: None,
                    }
                }
            }
        };
        referee.handle(hello(), run.clone()).await;
        referee.wake(spec(5));
        let device_a = tokio::spawn({
            let (referee, run) = (referee.clone(), run.clone());
            async move {
                referee
                    .handle(calls(1, "w1", &[(1, "slow"), (2, "quick")]), run)
                    .await
            }
        });
        started.notified().await;
        let welcome = referee.handle(hello(), run.clone()).await;
        assert_eq!(welcome[0], welcomed(2));
        go.notify_one();
        assert_eq!(
            device_a.await.unwrap(),
            vec![RefereeMessage::Stale { epoch: 2 }]
        );
        assert_eq!(*ran.lock().unwrap(), vec!["slow".to_string()]);
    }

    /// A `hello` with no checkpoint is dropped while it waits for the wake's running call: the
    /// next `hello` still finds the wake and resets it, with the call in it (Copilot on table #882).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_reset_cut_short_comes_with_the_next_hello() {
        let referee = Arc::new(Referee::new(|| 0));
        let (started, go, run) = gated();
        referee.handle(hello(), run.clone()).await;
        referee.wake(spec(5));
        let device_a = tokio::spawn({
            let (referee, run) = (referee.clone(), run.clone());
            async move { referee.handle(calls(1, "w1", &[(1, "slow")]), run).await }
        });
        started.notified().await;
        let cut = tokio::spawn({
            let (referee, run) = (referee.clone(), run.clone());
            async move { referee.handle(lost_hello(), run).await }
        });
        while !referee.journal.ended("w1") {
            tokio::task::yield_now().await;
        }
        cut.abort();
        let _ = cut.await;
        go.notify_one();
        let _ = device_a.await;
        // The task that closes the wake runs on after the dropped `hello`; let it finish, then
        // the next `hello` still carries the reset, with the call in it (Copilot on table #883).
        for _ in 0..200 {
            if referee.desk(|d| !d.resets.is_empty()) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let said = referee.handle(lost_hello(), run).await;
        assert_eq!(said[0], welcomed(3));
        assert!(
            matches!(&said[1], RefereeMessage::SceneReset { wake, committed, .. }
                if wake == "w1" && committed.len() == 1 && committed[0].text == "dropped"),
            "{said:?}"
        );
        // Once the loop wakes the agent again, the reset is no longer carried.
        referee.wake(spec(5));
        let resume_w2 = RuntimeMessage::Hello {
            wire: 1,
            hash: String::new(),
            pack: PACK_VERSIONS,
            sessions: Vec::new(),
            checkpoints: vec!["w2".into()],
        };
        let said = referee
            .handle(resume_w2, |_, _, _| async { unreachable!() })
            .await;
        assert!(
            !said
                .iter()
                .any(|m| matches!(m, RefereeMessage::SceneReset { .. })),
            "{said:?}"
        );
    }

    /// A `hello` with no checkpoint waits on the wake's running call; a newer `hello` that holds
    /// the wake's checkpoint gets `scene_reset` too, not `resumed`, since the wake takes no new
    /// call; the end is written once (Copilot on table #882).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_wake_being_reset_is_reset_for_a_newer_device_too() {
        let referee = Arc::new(Referee::new(|| 0));
        let (started, go, run) = gated();
        referee.handle(hello(), run.clone()).await;
        referee.wake(spec(5));
        let device_a = tokio::spawn({
            let (referee, run) = (referee.clone(), run.clone());
            async move { referee.handle(calls(1, "w1", &[(1, "slow")]), run).await }
        });
        started.notified().await;
        let lost = tokio::spawn({
            let (referee, run) = (referee.clone(), run.clone());
            async move { referee.handle(lost_hello(), run).await }
        });
        while !referee.journal.ended("w1") {
            tokio::task::yield_now().await;
        }
        let newer = tokio::spawn({
            let (referee, run) = (referee.clone(), run.clone());
            async move { referee.handle(hello(), run).await }
        });
        while referee.epoch() < 3 {
            tokio::task::yield_now().await;
        }
        go.notify_one();
        let _ = device_a.await;
        let _ = lost.await;
        let said = newer.await.unwrap();
        assert!(
            matches!(&said[1], RefereeMessage::SceneReset { wake, committed, .. }
                if wake == "w1" && committed.len() == 1),
            "{said:?}"
        );
        assert_eq!(
            referee.take_ended(),
            vec![("w1".to_string(), TurnEnd::Interrupted)]
        );
    }

    /// Two open wakes: an older `hello` with no checkpoint waits on the first wake's running call
    /// while a newer `hello` takes over and resumes the second; the older one, going on, ends
    /// nothing more, and the newer device's wake still takes calls (Copilot on table #883).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_overtaken_hello_ends_nothing_more() {
        let referee = Arc::new(Referee::new(|| 0));
        let (started, go, run) = gated();
        referee.handle(hello(), run.clone()).await;
        referee.wake(spec(5));
        referee.wake(WakeSpec {
            agent: "maren".into(),
            ..spec(5)
        });
        let device_a = tokio::spawn({
            let (referee, run) = (referee.clone(), run.clone());
            async move { referee.handle(calls(1, "w1", &[(1, "slow")]), run).await }
        });
        started.notified().await;
        let older = tokio::spawn({
            let (referee, run) = (referee.clone(), run.clone());
            async move { referee.handle(lost_hello(), run).await }
        });
        while !referee.journal.ended("w1") {
            tokio::task::yield_now().await;
        }
        let newer = tokio::spawn({
            let (referee, run) = (referee.clone(), run.clone());
            async move {
                let checkpoints = RuntimeMessage::Hello {
                    wire: 1,
                    hash: String::new(),
                    pack: PACK_VERSIONS,
                    sessions: Vec::new(),
                    checkpoints: vec!["w1".into(), "w2".into()],
                };
                referee.handle(checkpoints, run).await
            }
        });
        while referee.epoch() < 3 {
            tokio::task::yield_now().await;
        }
        go.notify_one();
        let _ = device_a.await;
        let _ = older.await;
        let said = newer.await.unwrap();
        assert!(
            said.iter()
                .any(|m| matches!(m, RefereeMessage::Resumed { wake, .. } if wake == "w2")),
            "{said:?}"
        );
        assert!(
            said.iter()
                .any(|m| matches!(m, RefereeMessage::SceneReset { wake, .. } if wake == "w1")),
            "{said:?}"
        );
        go.notify_one();
        let next = referee.handle(calls(3, "w2", &[(1, "quick")]), run).await;
        let RefereeMessage::ToolResults { results, .. } = &next[0] else {
            panic!("{next:?}");
        };
        assert_eq!(
            results[0].refused, None,
            "w2 is the newer device's: {next:?}"
        );
    }

    /// `turn_done`'s handler is dropped while the wake's last call runs: the wake still closes and
    /// its end is written (Copilot on table #882).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_end_cut_short_is_still_written() {
        let referee = Arc::new(Referee::new(|| 0));
        let (started, go, run) = gated();
        referee.handle(hello(), run.clone()).await;
        referee.wake(spec(5));
        let device_a = tokio::spawn({
            let (referee, run) = (referee.clone(), run.clone());
            async move { referee.handle(calls(1, "w1", &[(1, "slow")]), run).await }
        });
        started.notified().await;
        let done = RuntimeMessage::TurnDone {
            epoch: 1,
            wake: "w1".into(),
            text: String::new(),
        };
        let ending = tokio::spawn({
            let (referee, run) = (referee.clone(), run.clone());
            async move { referee.handle(done, run).await }
        });
        while !referee.journal.ended("w1") {
            tokio::task::yield_now().await;
        }
        ending.abort();
        let _ = ending.await;
        go.notify_one();
        let _ = device_a.await;
        let mut ended = Vec::new();
        for _ in 0..200 {
            ended = referee.take_ended();
            if !ended.is_empty() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert_eq!(
            ended,
            vec![("w1".to_string(), TurnEnd::Done(String::new()))]
        );
    }

    /// What the table and the devices said when two closers raced for one wake.
    struct Race {
        first: Vec<RefereeMessage>,
        second: Vec<RefereeMessage>,
        ended: Vec<(String, TurnEnd)>,
        later: Vec<RefereeMessage>,
    }

    /// Device A's call on `w1` is running when `first` arrives and begins to end the wake; then
    /// `second` arrives while that end waits on the call. The call finishes, and a newer device
    /// says `hello` with `w1`'s checkpoint afterwards (`later`).
    async fn race(first: Option<RuntimeMessage>, second: Option<RuntimeMessage>) -> Race {
        let referee = Arc::new(Referee::new(|| 0));
        let (started, go, run) = gated();
        referee.handle(hello(), run.clone()).await;
        referee.wake(spec(5));
        let device_a = tokio::spawn({
            let (referee, run) = (referee.clone(), run.clone());
            async move { referee.handle(calls(1, "w1", &[(1, "slow")]), run).await }
        });
        started.notified().await;
        // `None` is the table's `cancel`.
        let send = |message: Option<RuntimeMessage>| {
            let (referee, run) = (referee.clone(), run.clone());
            tokio::spawn(async move {
                match message {
                    Some(message) => referee.handle(message, run).await,
                    None => vec![referee.cancel("w1").await],
                }
            })
        };
        let first = send(first);
        while !referee.journal.ended("w1") {
            tokio::task::yield_now().await;
        }
        let second = send(second);
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
        go.notify_one();
        let _ = device_a.await;
        let (first, second) = (first.await.unwrap(), second.await.unwrap());
        let ended = referee.take_ended();
        let later = referee.handle(hello(), run).await;
        Race {
            first,
            second,
            ended,
            later,
        }
    }

    fn turn_done(epoch: u64) -> RuntimeMessage {
        RuntimeMessage::TurnDone {
            epoch,
            wake: "w1".into(),
            text: "all said".into(),
        }
    }

    fn resets(said: &[RefereeMessage]) -> usize {
        said.iter()
            .filter(|m| matches!(m, RefereeMessage::SceneReset { .. }))
            .count()
    }

    fn resumed(said: &[RefereeMessage]) -> usize {
        said.iter()
            .filter(|m| matches!(m, RefereeMessage::Resumed { .. }))
            .count()
    }

    /// `turn_done` begins to end the wake, then a device takes over holding its checkpoint: the
    /// turn ends done, once; the `hello` neither resumes it nor resets it, then or later
    /// (Copilot on table #884).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_takeover_after_turn_done_leaves_it_done() {
        let race = race(Some(turn_done(1)), Some(hello())).await;
        assert_eq!(
            race.ended,
            vec![("w1".to_string(), TurnEnd::Done("all said".into()))]
        );
        assert_eq!((resumed(&race.second), resets(&race.second)), (0, 0));
        assert_eq!((resumed(&race.later), resets(&race.later)), (0, 0));
    }

    /// A device takes over with no checkpoint, then the old device's `turn_done` arrives: it is
    /// stale, the wake ends interrupted, once, and every later `hello` carries its reset
    /// (Copilot on table #884).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn turn_done_after_a_takeover_is_stale() {
        let race = race(Some(lost_hello()), Some(turn_done(1))).await;
        assert_eq!(race.second, vec![RefereeMessage::Stale { epoch: 2 }]);
        assert_eq!(race.ended, vec![("w1".to_string(), TurnEnd::Interrupted)]);
        assert_eq!(resets(&race.first), 1, "{:?}", race.first);
        assert_eq!(resets(&race.later), 1, "{:?}", race.later);
    }

    /// The table cancels the wake, then a device takes over holding its checkpoint: the wake
    /// ends cancelled, once, and is neither resumed nor reset (Copilot on table #884).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_takeover_after_cancel_leaves_it_cancelled() {
        let race = race(None, Some(hello())).await;
        assert_eq!(
            race.first,
            vec![RefereeMessage::Cancel { wake: "w1".into() }]
        );
        assert_eq!(race.ended, vec![("w1".to_string(), TurnEnd::Cancelled)]);
        assert_eq!((resumed(&race.second), resets(&race.second)), (0, 0));
        assert_eq!((resumed(&race.later), resets(&race.later)), (0, 0));
    }

    /// A device takes over with no checkpoint, then the table cancels the wake: the cancel waits
    /// for the close and ends nothing of its own; the wake ends interrupted, once, and its reset
    /// stays (Copilot on table #884).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_cancel_after_a_takeover_leaves_it_interrupted() {
        let race = race(Some(lost_hello()), None).await;
        assert_eq!(
            race.second,
            vec![RefereeMessage::Cancel { wake: "w1".into() }]
        );
        assert_eq!(race.ended, vec![("w1".to_string(), TurnEnd::Interrupted)]);
        assert_eq!(resets(&race.first), 1, "{:?}", race.first);
        assert_eq!(resets(&race.later), 1, "{:?}", race.later);
    }

    /// A wake is claimed for ending and its closer has not reached the journal yet: a new call of
    /// the same epoch is refused `wake_ended` and never runs (Copilot on table #884).
    #[tokio::test]
    async fn a_claimed_wake_takes_no_new_call_before_its_closer_runs() {
        let referee = Referee::new(|| 0);
        let run = |_: String, _: String, _: Value| async {
            ToolResult {
                text: "ran".into(),
                is_error: false,
                settles_as: None,
            }
        };
        referee.handle(hello(), run).await;
        referee.wake(spec(5));
        assert!(matches!(referee.claim("w1", None, false), Claim::Owned));
        assert!(!referee.journal.ended("w1"));
        let said = referee.handle(calls(1, "w1", &[(1, "quick")]), run).await;
        let RefereeMessage::ToolResults { results, .. } = &said[0] else {
            panic!("{said:?}");
        };
        assert_eq!(results[0].refused, Some(CallRefusal::WakeEnded), "{said:?}");
    }

    /// Another device takes over after the old one's `turn_done` was read but before it claims
    /// the wake: the old device hears `stale` with the epoch now, and the wake is not ended by it
    /// (Copilot on table #884).
    #[tokio::test]
    async fn turn_done_overtaken_before_its_claim_hears_stale() {
        let referee = Referee::new(|| 0);
        let (_, _, run) = gated();
        referee.handle(hello(), run.clone()).await;
        referee.wake(spec(5));
        referee.handle(hello(), run).await;
        let said = referee.finish(1, "w1", TurnEnd::Done(String::new())).await;
        assert_eq!(said, vec![RefereeMessage::Stale { epoch: 2 }]);
        assert!(
            referee
                .take_ended()
                .iter()
                .all(|(_, how)| *how != TurnEnd::Done(String::new()))
        );
    }

    type ToolFuture = std::pin::Pin<Box<dyn Future<Output = ToolResult> + Send>>;
    type Notice = Arc<tokio::sync::Notify>;

    /// A tool that tells the test it started and answers once the test says go.
    fn gated() -> (
        Notice,
        Notice,
        impl Fn(String, String, Value) -> ToolFuture + Clone,
    ) {
        let started = Arc::new(tokio::sync::Notify::new());
        let go = Arc::new(tokio::sync::Notify::new());
        let run = {
            let (started, go) = (started.clone(), go.clone());
            move |_: String, _: String, _: Value| {
                let (started, go) = (started.clone(), go.clone());
                Box::pin(async move {
                    started.notify_one();
                    go.notified().await;
                    ToolResult {
                        text: "dropped".into(),
                        is_error: false,
                        settles_as: None,
                    }
                }) as ToolFuture
            }
        };
        (started, go, run)
    }

    fn lost_hello() -> RuntimeMessage {
        RuntimeMessage::Hello {
            wire: 1,
            hash: String::new(),
            pack: PACK_VERSIONS,
            sessions: Vec::new(),
            checkpoints: Vec::new(),
        }
    }

    /// The same new op sent twice at once spends one call of the budget (Copilot on table #881).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_same_op_sent_twice_at_once_spends_one_call() {
        let referee = Arc::new(Referee::new(|| 0));
        let go = Arc::new(tokio::sync::Notify::new());
        let run = {
            let go = go.clone();
            move |_: String, name: String, _: Value| {
                let go = go.clone();
                async move {
                    if name == "slow" {
                        go.notified().await;
                    }
                    ToolResult {
                        text: "ok".into(),
                        is_error: false,
                        settles_as: None,
                    }
                }
            }
        };
        referee.handle(hello(), run.clone()).await;
        referee.wake(spec(2));
        let twice: Vec<_> = (0..2)
            .map(|_| {
                let (referee, run) = (referee.clone(), run.clone());
                tokio::spawn(
                    async move { referee.handle(calls(1, "w1", &[(1, "slow")]), run).await },
                )
            })
            .collect();
        // One tool runs; `notify_one` keeps its permit if the tool is not waiting yet (Copilot on
        // table #882).
        go.notify_one();
        for one in twice {
            let said = one.await.unwrap();
            let RefereeMessage::ToolResults { results, .. } = &said[0] else {
                panic!("{said:?}");
            };
            assert_eq!(results[0].refused, None, "{said:?}");
        }
        let next = referee.handle(calls(1, "w1", &[(2, "quick")]), run).await;
        let RefereeMessage::ToolResults { results, .. } = &next[0] else {
            panic!("{next:?}");
        };
        assert_eq!(
            results[0].refused, None,
            "the second call of the budget is still there"
        );
    }

    /// Replays `contract/seat/agent/*.jsonl` (Rule 1) against a referee on a scripted Narrator in
    /// the ground yard, no model. A line is `{"runtime": message}` (what the device sends),
    /// `{"wake": {agent, mind?, kind, events?, tools, budget, deadline_ms}}` (the loop wakes an agent) or
    /// `{"referee": message}`: the next message the device must get, exactly. `$AGENT_HASH` is the
    /// agent wire's hash.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_agent_wire_fixtures_replay() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contract/seat/agent");
        let mut files: Vec<_> = std::fs::read_dir(&dir)
            .expect("contract/seat/agent/")
            .map(|e| e.expect("entry").path())
            .filter(|p| p.extension().is_some_and(|e| e == "jsonl"))
            .collect();
        files.sort();
        assert!(!files.is_empty());
        for file in files {
            replay(&file).await;
        }
    }
    /// The wake a fixture line asks for.
    fn wake_spec(spec: &Value) -> WakeSpec {
        let list = |key: &str| spec[key].as_array().into_iter().flatten();
        WakeSpec {
            agent: spec["agent"].as_str().expect("agent").into(),
            session: spec["session"].as_u64().expect("session"),
            mind: serde_json::from_value(spec["mind"].clone()).expect("mind"),
            kind: serde_json::from_value(spec["kind"].clone()).expect("kind"),
            events: list("events").filter_map(Value::as_u64).collect(),
            context: serde_json::from_value(Value::Array(list("context").cloned().collect()))
                .expect("context"),
            tools: list("tools")
                .filter_map(|s| s.as_str().map(str::to_string))
                .collect(),
            budget: u32::try_from(spec["budget"].as_u64().expect("budget")).expect("budget"),
            deadline: Duration::from_millis(spec["deadline_ms"].as_u64().expect("ms")),
        }
    }

    fn welcomed(epoch: u64) -> RefereeMessage {
        let pack = String::new();
        RefereeMessage::Welcome { epoch, pack }
    }

    async fn replay(file: &Path) {
        let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("agent-wire", &pack, Some(1))
            .await
            .expect("the engine");
        let options = TableOptions::new(Arc::new(engine), None, Vec::new());
        let (game, _emits) = GameState::new(options);
        let dm = Arc::new(DmTools::new(game.clone(), None));
        dm.start_wake();
        assert!(dm.load_scene("ground_yard", None).await.expect("loaded").ok);
        let base = game.engine.log_head();
        let referee = Referee::new({
            let game = game.clone();
            move || game.engine.log_head() - base
        });
        referee.carry("ab".repeat(32));
        let run = |agent: String, name: String, args: Value| {
            let dm = dm.clone();
            async move {
                assert_eq!(agent, "dm", "only the Narrator's calls get this far");
                match name.as_str() {
                    "drop_item" => tool_result(
                        dm.drop_item(
                            args["actor"].as_str().unwrap_or(""),
                            args["item"].as_str().unwrap_or(""),
                        )
                        .await,
                    ),
                    "remember" => tool_result(Ok(dm.remember(args["fact"].as_str().unwrap_or("")))),
                    other => panic!("no tool {other} in this test"),
                }
            }
        };
        let text = std::fs::read_to_string(file).expect("the fixture");
        let text = text.replace("$AGENT_HASH", &nat20_runtime::wires::agent().hash);
        let mut said: VecDeque<RefereeMessage> = VecDeque::new();
        for (n, line) in text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
        {
            let at = format!("{}:{}", file.display(), n + 1);
            let line: Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("{at}: {e}"));
            if let Some(message) = line.get("runtime") {
                assert!(said.is_empty(), "{at}: unread {said:?}");
                let message: RuntimeMessage =
                    serde_json::from_value(message.clone()).unwrap_or_else(|e| panic!("{at}: {e}"));
                said.extend(referee.handle(message, run).await);
            } else if let Some(spec) = line.get("wake") {
                assert!(said.is_empty(), "{at}: unread {said:?}");
                said.push_back(referee.wake(wake_spec(spec)));
            } else if let Some(expected) = line.get("referee") {
                let got = said
                    .pop_front()
                    .unwrap_or_else(|| panic!("{at}: nothing said"));
                assert_eq!(
                    serde_json::to_value(&got).expect("json"),
                    *expected,
                    "{at}: got {}",
                    serde_json::to_string(&got).expect("json")
                );
            } else {
                panic!("{at}: a line of no kind");
            }
        }
        assert!(
            said.is_empty(),
            "{}: unread at the end {said:?}",
            file.display()
        );
        // The world shows the calls once: one scimitar on the ground, each fact once.
        let state = dm.get_state().await.expect("answered").text;
        assert!(state.contains("scimitar_1"), "{state}");
        assert!(!state.contains("scimitar_2"), "{state}");
        let facts = game.with(|s| s.dm_memory.clone());
        assert!(
            facts
                .iter()
                .all(|f| facts.iter().filter(|g| *g == f).count() == 1),
            "{facts:?}"
        );
    }
}
