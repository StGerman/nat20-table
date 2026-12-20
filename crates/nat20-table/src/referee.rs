//! The referee (CON-96, design `docs/design/agents-on-device-design.md` §3 to §5, decision 0140):
//! the table's side of the agent wire. It opens each wake with a capability held here (the tools
//! the wake may call, its budget of calls, its deadline), checks every call the device's runtime
//! sends against it, runs each call once through the table's [`OpJournal`], and fences the devices:
//! a `hello` takes the table over with a new epoch, and a message with an older one changes
//! nothing. A device that comes back with a checkpoint of an open wake is answered with what the
//! wake committed; an open wake it has no checkpoint of is interrupted, its effects kept.
//!
//! It knows no socket: the route that carries the wire and the loop that opens the wakes hand it
//! messages and send what it answers.

use std::collections::{BTreeSet, HashMap};
use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use nat20_seat_contract::{
    AgentToolCall, AgentToolResult, CallRefusal, RefereeMessage, RuntimeMessage, TurnFailure,
    WakeKind,
};
use serde_json::Value;

use crate::journal::{Committed, OpJournal, Refusal};
use crate::responses::ToolResult;

/// The longest arguments a call may carry, in characters.
pub const MAX_ARGUMENTS: usize = 64_000;

/// What the loop asks for when it wakes an agent.
#[derive(Debug, Clone)]
pub struct WakeSpec {
    /// `dm` for the Narrator, else the AI player's handle.
    pub agent: String,
    /// What for.
    pub kind: WakeKind,
    /// The engine events it is about.
    pub events: Vec<u64>,
    /// The tools it may call.
    pub tools: Vec<String>,
    /// How many calls it may make.
    pub budget: u32,
    /// How long the table takes its calls.
    pub deadline: Duration,
}

/// How a wake ended, as the runtime said it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnEnd {
    /// The run finished, with its last text.
    Done(String),
    /// The run did not finish.
    Failed {
        /// Why.
        failure: TurnFailure,
        /// Whether waking the agent again could get further.
        retryable: bool,
    },
}

struct Capability {
    agent: String,
    tools: BTreeSet<String>,
    budget: u32,
    used: u32,
    deadline: Instant,
    open: bool,
}

#[derive(Default)]
struct Desk {
    epoch: u64,
    next_wake: u64,
    wakes: HashMap<String, Capability>,
    ended: Vec<(String, TurnEnd)>,
}

type Revision = dyn Fn() -> u64 + Send + Sync;

/// One table's referee.
pub struct Referee {
    journal: OpJournal,
    revision: Arc<Revision>,
    desk: Mutex<Desk>,
}

impl Referee {
    /// A referee whose results read the table's revision from `revision` (the engine's log head).
    pub fn new(revision: impl Fn() -> u64 + Send + Sync + 'static) -> Self {
        let revision: Arc<Revision> = Arc::new(revision);
        let journal = OpJournal::new({
            let revision = revision.clone();
            move || revision()
        });
        Referee {
            journal,
            revision,
            desk: Mutex::new(Desk::default()),
        }
    }

    fn desk<T>(&self, f: impl FnOnce(&mut Desk) -> T) -> T {
        f(&mut self.desk.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The table's epoch now: 0 until a device said `hello`.
    pub fn epoch(&self) -> u64 {
        self.desk(|d| d.epoch)
    }

    /// Opens a wake: its capability is kept here, and the message goes to the device.
    pub fn wake(&self, spec: WakeSpec) -> RefereeMessage {
        let revision = (self.revision)();
        self.desk(|d| {
            d.next_wake += 1;
            let wake = format!("w{}", d.next_wake);
            d.wakes.insert(
                wake.clone(),
                Capability {
                    agent: spec.agent.clone(),
                    tools: spec.tools.iter().cloned().collect(),
                    budget: spec.budget,
                    used: 0,
                    deadline: Instant::now() + spec.deadline,
                    open: true,
                },
            );
            RefereeMessage::Wake {
                wake,
                agent: spec.agent,
                kind: spec.kind,
                revision,
                events: spec.events,
                tools: spec.tools,
                budget: spec.budget,
                deadline_ms: u64::try_from(spec.deadline.as_millis()).unwrap_or(u64::MAX),
            }
        })
    }

    /// Cancels a wake: its later calls are refused.
    pub async fn cancel(&self, wake: &str) -> RefereeMessage {
        self.end(wake).await;
        RefereeMessage::Cancel { wake: wake.into() }
    }

    /// The wakes that ended since the last ask, with how, in the order they ended.
    pub fn take_ended(&self) -> Vec<(String, TurnEnd)> {
        self.desk(|d| std::mem::take(&mut d.ended))
    }

    async fn end(&self, wake: &str) -> Vec<Committed> {
        self.desk(|d| {
            if let Some(cap) = d.wakes.get_mut(wake) {
                cap.open = false;
            }
        });
        self.journal.interrupt(wake).await.committed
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
            RuntimeMessage::Hello { checkpoints, .. } => self.hello(&checkpoints).await,
            RuntimeMessage::ToolCalls { epoch: e, .. }
            | RuntimeMessage::TurnDone { epoch: e, .. }
            | RuntimeMessage::TurnFailed { epoch: e, .. }
            | RuntimeMessage::Cancelled { epoch: e, .. }
                if e != epoch =>
            {
                vec![RefereeMessage::Stale { epoch }]
            }
            RuntimeMessage::ToolCalls { wake, calls, .. } => {
                vec![self.tool_calls(&wake, calls, &run).await]
            }
            RuntimeMessage::TurnDone { wake, text, .. } => {
                self.finish(&wake, TurnEnd::Done(text)).await;
                Vec::new()
            }
            RuntimeMessage::TurnFailed {
                wake,
                failure,
                retryable,
                ..
            } => {
                self.finish(&wake, TurnEnd::Failed { failure, retryable })
                    .await;
                Vec::new()
            }
            RuntimeMessage::Cancelled { .. } => Vec::new(),
        }
    }

    /// A good `hello` (the route checked its wire and hash): a new epoch, then each open wake
    /// resumed from the device's checkpoint, or interrupted.
    async fn hello(&self, checkpoints: &[String]) -> Vec<RefereeMessage> {
        let (epoch, mut open) = self.desk(|d| {
            d.epoch += 1;
            let open: Vec<(String, String)> = d
                .wakes
                .iter()
                .filter(|(_, cap)| cap.open)
                .map(|(wake, cap)| (wake.clone(), cap.agent.clone()))
                .collect();
            (d.epoch, open)
        });
        open.sort_by_key(|(wake, _)| wake_number(wake));
        let mut out = vec![RefereeMessage::Welcome { epoch }];
        for (wake, agent) in open {
            if checkpoints.contains(&wake) {
                let results = self.journal.committed(&wake).iter().map(result).collect();
                out.push(RefereeMessage::Resumed { wake, results });
            } else {
                let committed = self.end(&wake).await.iter().map(result).collect();
                out.push(RefereeMessage::SceneReset {
                    wake,
                    agent,
                    committed,
                });
            }
        }
        out
    }

    async fn finish(&self, wake: &str, end: TurnEnd) {
        let was_open = self.desk(|d| d.wakes.get(wake).is_some_and(|cap| cap.open));
        if was_open {
            self.end(wake).await;
            self.desk(|d| d.ended.push((wake.into(), end)));
        }
    }

    /// Runs one model response's calls, in order.
    async fn tool_calls<R, Fut>(
        &self,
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
            results.push(self.tool_call(wake, call, run).await);
        }
        RefereeMessage::ToolResults {
            wake: wake.into(),
            results,
        }
    }

    async fn tool_call<R, Fut>(&self, wake: &str, call: AgentToolCall, run: &R) -> AgentToolResult
    where
        R: Fn(String, String, Value) -> Fut,
        Fut: Future<Output = ToolResult> + Send + 'static,
    {
        let args = parse(&call.arguments);
        // A call sent before is the journal's to answer, and spends nothing again.
        let agent = if self.journal.has(wake, call.op) {
            self.desk(|d| d.wakes.get(wake).map(|cap| cap.agent.clone()))
        } else {
            match self.admit(wake, &call.name, args.is_some()) {
                Ok(agent) => Some(agent),
                Err(refusal) => return self.refused(call.op, refusal),
            }
        };
        let (Some(agent), Some(args)) = (agent, args) else {
            return self.refused(call.op, CallRefusal::BadArguments);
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
            Ok(committed) => result(&committed),
            Err(Refusal::OtherCall { .. }) => self.refused(call.op, CallRefusal::OtherCall),
            Err(Refusal::WakeEnded { .. }) => self.refused(call.op, CallRefusal::WakeEnded),
        }
    }

    /// Checks a new call against its wake's capability and spends one call of its budget.
    fn admit(&self, wake: &str, name: &str, args_ok: bool) -> Result<String, CallRefusal> {
        self.desk(|d| {
            let cap = d
                .wakes
                .get_mut(wake)
                .filter(|cap| cap.open)
                .ok_or(CallRefusal::WakeEnded)?;
            if Instant::now() > cap.deadline {
                return Err(CallRefusal::Expired);
            }
            if !cap.tools.contains(name) {
                return Err(CallRefusal::NotAllowed);
            }
            if cap.used >= cap.budget {
                return Err(CallRefusal::BudgetSpent);
            }
            if !args_ok {
                return Err(CallRefusal::BadArguments);
            }
            cap.used += 1;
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

    /// Replays `contract/seat/agent/*.jsonl` (Rule 1) against a referee on a scripted Narrator in
    /// the ground yard, no model. A line is `{"runtime": message}` (what the device sends),
    /// `{"wake": {agent, kind, events?, tools, budget, deadline_ms}}` (the loop wakes an agent) or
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
        let text = text.replace("$AGENT_HASH", &crate::wire::agent().hash);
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
                let strings = |v: &Value| -> Vec<String> {
                    v.as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|s| s.as_str().map(str::to_string))
                        .collect()
                };
                said.push_back(
                    referee.wake(WakeSpec {
                        agent: spec["agent"].as_str().expect("agent").into(),
                        kind: serde_json::from_value(spec["kind"].clone()).expect("kind"),
                        events: spec["events"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_u64)
                            .collect(),
                        tools: strings(&spec["tools"]),
                        budget: u32::try_from(spec["budget"].as_u64().expect("budget"))
                            .expect("budget"),
                        deadline: Duration::from_millis(spec["deadline_ms"].as_u64().expect("ms")),
                    }),
                );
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
