//! The operation journal (CON-95, `docs/design/agents-on-device-design.md` §3, decision 0140).
//! Once the agents think on the phone, a tool call reaches the table over a connection that can
//! drop at any moment, and the phone may send the same call again: after a reconnect, from its
//! checkpoint, or from another device that took the game over. The journal makes every call count
//! once.
//!
//! - Every call is keyed by its wake and its op number within the wake (one journal per table, so
//!   the table is the third part of the key), and holds a digest of its tool and arguments, whether
//!   it is still running, its result and the table's revision once it ran.
//! - The same key with the same digest gets the stored result and never runs again. The same key
//!   with other arguments is refused. A call that is still running is awaited, not run twice.
//! - A call runs to its end on the table whatever happens to the connection that sent it: it runs
//!   in its own task, so a dropped phone can't leave half an effect behind.
//! - A wake the phone can't resume (no checkpoint: a new device, a reinstall) is interrupted: its
//!   committed effects stay, every later call of it is refused, and what it committed seeds the
//!   agent's next wake (the `SceneReset` of design §3, which CON-96 puts on the wire).
//!
//! Nothing here knows a model: a phone's runtime, a script or a test drives it alike.

use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::sync::watch;

use crate::responses::ToolResult;

/// One call as the table keeps it once it ran.
#[derive(Debug, Clone, PartialEq)]
pub struct Committed {
    /// The op's number within its wake.
    pub op: u64,
    /// The tool it called.
    pub name: String,
    /// What the tool answered.
    pub result: ToolResult,
    /// The table's revision right after it ran (the engine's log head).
    pub revision: u64,
}

/// Why a call was not run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The key was used before by a call with another tool or other arguments.
    OtherCall {
        /// The wake.
        wake: String,
        /// The op.
        op: u64,
    },
    /// The wake was interrupted: it takes no more calls.
    WakeEnded {
        /// The wake.
        wake: String,
    },
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::OtherCall { wake, op } => write!(
                f,
                "op {op} of wake {wake} was already sent with another tool or other arguments"
            ),
            Refusal::WakeEnded { wake } => write!(f, "wake {wake} has ended: it takes no calls"),
        }
    }
}

impl std::error::Error for Refusal {}

/// What an interrupted wake leaves: every call it committed, in op order.
#[derive(Debug, Clone, PartialEq)]
pub struct Interrupted {
    /// The wake.
    pub wake: String,
    /// Its committed calls.
    pub committed: Vec<Committed>,
}

enum Slot {
    /// The call runs now; the receiver hears its end.
    Running {
        digest: String,
        done: watch::Receiver<Option<Committed>>,
    },
    /// The call ran.
    Done {
        digest: String,
        committed: Committed,
    },
}

#[derive(Default)]
struct WakeLog {
    ops: BTreeMap<u64, Slot>,
    ended: bool,
}

type Revision = dyn Fn() -> u64 + Send + Sync;

/// One table's journal of tool calls.
pub struct OpJournal {
    wakes: Arc<Mutex<HashMap<String, WakeLog>>>,
    revision: Arc<Revision>,
}

/// The digest of a call: its tool and its arguments, keys sorted at every depth and numbers as
/// written, so the same call in another key order is the same call and two integers past `f64`'s
/// precision stay two calls (Copilot on table #880).
pub fn digest(name: &str, args: &Value) -> String {
    let mut text = String::new();
    canonical(&Value::String(name.into()), &mut text);
    text.push('\n');
    canonical(args, &mut text);
    let hash = Sha256::digest(text.as_bytes());
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

/// JSON text of `value` with every object's keys sorted; leaves as serde_json writes them.
fn canonical(value: &Value, out: &mut String) {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (n, key) in keys.into_iter().enumerate() {
                if n > 0 {
                    out.push(',');
                }
                canonical(&Value::String(key.clone()), out);
                out.push(':');
                canonical(&map[key], out);
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for (n, item) in items.iter().enumerate() {
                if n > 0 {
                    out.push(',');
                }
                canonical(item, out);
            }
            out.push(']');
        }
        leaf => out.push_str(&leaf.to_string()),
    }
}

impl OpJournal {
    /// A journal whose committed calls read the table's revision from `revision`.
    pub fn new(revision: impl Fn() -> u64 + Send + Sync + 'static) -> Self {
        OpJournal {
            wakes: Arc::new(Mutex::new(HashMap::new())),
            revision: Arc::new(revision),
        }
    }

    /// Runs `call` once for `(wake, op)`: the first time it runs, in its own task; again with the
    /// same tool and arguments, the stored (or awaited) result comes back; with others, refused.
    /// Called inside a tokio runtime.
    pub async fn run<F, Fut>(
        &self,
        wake: &str,
        op: u64,
        name: &str,
        args: &Value,
        call: F,
    ) -> Result<Committed, Refusal>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = ToolResult> + Send + 'static,
    {
        let digest = digest(name, args);
        let mut done = {
            let mut wakes = self.wakes.lock().unwrap_or_else(PoisonError::into_inner);
            let log = wakes.entry(wake.to_string()).or_default();
            match log.ops.get(&op) {
                Some(Slot::Done { digest: d, .. } | Slot::Running { digest: d, .. })
                    if *d != digest =>
                {
                    return Err(Refusal::OtherCall {
                        wake: wake.into(),
                        op,
                    });
                }
                Some(Slot::Done { committed, .. }) => return Ok(committed.clone()),
                Some(Slot::Running { done, .. }) => done.clone(),
                None if log.ended => return Err(Refusal::WakeEnded { wake: wake.into() }),
                None => {
                    let (tell, done) = watch::channel(None);
                    log.ops.insert(
                        op,
                        Slot::Running {
                            digest: digest.clone(),
                            done: done.clone(),
                        },
                    );
                    self.start(wake, op, name, digest, call(), tell);
                    done
                }
            }
        };
        loop {
            if let Some(committed) = done.borrow_and_update().clone() {
                return Ok(committed);
            }
            if done.changed().await.is_err() {
                // The task that ran it is gone without an answer: only a panic in the tool does
                // that, and the table stops on a panic anyway.
                let committed = done.borrow().clone();
                return committed.ok_or(Refusal::WakeEnded { wake: wake.into() });
            }
        }
    }

    /// Runs the call in its own task and writes it down as done when it ends.
    fn start<Fut>(
        &self,
        wake: &str,
        op: u64,
        name: &str,
        digest: String,
        call: Fut,
        tell: watch::Sender<Option<Committed>>,
    ) where
        Fut: Future<Output = ToolResult> + Send + 'static,
    {
        let revision = self.revision.clone();
        let name = name.to_string();
        let wake = wake.to_string();
        let wakes = self.wakes.clone();
        tokio::spawn(async move {
            // The tool runs in a task of its own, so a panic in it is caught here: the call is
            // written down as failed, every waiter hears it, and it never runs again (Copilot on
            // table #880).
            let result = match tokio::spawn(call).await {
                Ok(result) => result,
                Err(e) => {
                    eprintln!("nat20: {name} (op {op} of wake {wake}) broke on the table: {e}");
                    ToolResult {
                        text: format!("{name} broke on the table; its effect is unknown"),
                        is_error: true,
                        settles_as: None,
                    }
                }
            };
            // The revision is read the same way: a panic there leaves the tool's answer standing,
            // with revision 0 for unknown, so the slot still ends (Copilot on table #882).
            let revision = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| revision()))
                .unwrap_or_else(|_| {
                    eprintln!("nat20: the table's revision broke after {name} (op {op})");
                    0
                });
            let committed = Committed {
                op,
                name,
                result,
                revision,
            };
            {
                let mut wakes = wakes.lock().unwrap_or_else(PoisonError::into_inner);
                let log = wakes.entry(wake).or_default();
                let done = Slot::Done {
                    digest,
                    committed: committed.clone(),
                };
                log.ops.insert(op, done);
            }
            let _ = tell.send(Some(committed));
        });
    }

    /// Whether `(wake, op)` was sent before, running or done: such a call is answered from the
    /// journal, so it spends nothing of the wake's capability again.
    pub fn has(&self, wake: &str, op: u64) -> bool {
        let wakes = self.wakes.lock().unwrap_or_else(PoisonError::into_inner);
        wakes.get(wake).is_some_and(|log| log.ops.contains_key(&op))
    }

    /// Whether `wake` was interrupted: it takes no new call.
    pub fn ended(&self, wake: &str) -> bool {
        let wakes = self.wakes.lock().unwrap_or_else(PoisonError::into_inner);
        wakes.get(wake).is_some_and(|log| log.ended)
    }

    /// Every call `wake` committed so far, in op order: what a phone that resumes from its
    /// checkpoint gets back (design §3, `Resume`).
    pub fn committed(&self, wake: &str) -> Vec<Committed> {
        let wakes = self.wakes.lock().unwrap_or_else(PoisonError::into_inner);
        wakes.get(wake).map(done_of).unwrap_or_default()
    }

    /// Ends `wake` as interrupted, for a phone that has no checkpoint to resume it from: what it
    /// committed stays, and it takes no more calls. A call still running is awaited first, so the
    /// answer holds every effect the wake had and nothing of it changes the world after (Copilot
    /// on table #880).
    pub async fn interrupt(&self, wake: &str) -> Interrupted {
        let running: Vec<watch::Receiver<Option<Committed>>> = {
            let mut wakes = self.wakes.lock().unwrap_or_else(PoisonError::into_inner);
            let log = wakes.entry(wake.to_string()).or_default();
            log.ended = true;
            log.ops
                .values()
                .filter_map(|slot| match slot {
                    Slot::Running { done, .. } => Some(done.clone()),
                    Slot::Done { .. } => None,
                })
                .collect()
        };
        for mut done in running {
            while done.borrow_and_update().is_none() {
                if done.changed().await.is_err() {
                    break;
                }
            }
        }
        Interrupted {
            wake: wake.into(),
            committed: self.committed(wake),
        }
    }
}

fn done_of(log: &WakeLog) -> Vec<Committed> {
    log.ops
        .values()
        .filter_map(|slot| match slot {
            Slot::Done { committed, .. } => Some(committed.clone()),
            Slot::Running { .. } => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use serde_json::json;
    use tokio::sync::Notify;

    use super::*;
    use crate::engine::GameEngine;
    use crate::state::{GameState, TableOptions};
    use crate::tools::DmTools;

    fn said(text: &str) -> ToolResult {
        ToolResult {
            text: text.into(),
            is_error: false,
            settles_as: None,
        }
    }

    /// The same key and call runs once; other arguments under it are refused; a call still running
    /// is awaited by the second sender rather than run again.
    #[tokio::test]
    async fn a_call_counts_once_by_its_key_and_its_arguments() {
        let journal = OpJournal::new(|| 7);
        let runs = Arc::new(AtomicUsize::new(0));
        let call = || {
            let runs = runs.clone();
            async move {
                runs.fetch_add(1, Ordering::SeqCst);
                said("time passed")
            }
        };
        let args = json!({"span": "hour", "why": "a meal"});
        let first = journal.run("w1", 1, "pass_time", &args, call).await;
        let first = first.expect("ran");
        assert_eq!((first.op, first.revision), (1, 7));
        let reordered = json!({"why": "a meal", "span": "hour"});
        let again = journal.run("w1", 1, "pass_time", &reordered, call).await;
        assert_eq!(
            again,
            Ok(first.clone()),
            "the same call in another key order"
        );
        let other = journal
            .run("w1", 1, "pass_time", &json!({"span": "watch"}), call)
            .await;
        assert_eq!(
            other,
            Err(Refusal::OtherCall {
                wake: "w1".into(),
                op: 1
            })
        );
        let next_wake = journal.run("w2", 1, "pass_time", &args, call).await;
        assert!(next_wake.is_ok(), "op numbers are per wake");
        assert_eq!(runs.load(Ordering::SeqCst), 2);

        let gate = Arc::new(Notify::new());
        let slow = {
            let (gate, runs) = (gate.clone(), runs.clone());
            move || {
                let gate = gate.clone();
                let runs = runs.clone();
                async move {
                    gate.notified().await;
                    runs.fetch_add(1, Ordering::SeqCst);
                    said("slow")
                }
            }
        };
        let journal = Arc::new(journal);
        let one = tokio::spawn({
            let journal = journal.clone();
            let slow = slow.clone();
            async move { journal.run("w3", 1, "remember", &json!({}), slow).await }
        });
        tokio::task::yield_now().await;
        let empty = json!({});
        let two = journal.run("w3", 1, "remember", &empty, slow);
        gate.notify_one();
        let (one, two) = (one.await.expect("joined"), two.await);
        assert_eq!(one, two);
        assert_eq!(runs.load(Ordering::SeqCst), 3, "the slow call ran once");
    }

    /// The revision callback panics after the tool ran: the tool's answer stands with revision 0,
    /// the slot ends, and the call never runs again (Copilot on table #882).
    #[tokio::test]
    async fn a_revision_that_panics_still_ends_the_call() {
        let journal = OpJournal::new(|| panic!("no revision"));
        let runs = Arc::new(AtomicUsize::new(0));
        let call = {
            let runs = runs.clone();
            move || async move {
                runs.fetch_add(1, Ordering::SeqCst);
                said("dropped")
            }
        };
        let args = json!({});
        let first = journal
            .run("w1", 1, "drop_item", &args, call.clone())
            .await
            .unwrap();
        assert_eq!((first.result.text.as_str(), first.revision), ("dropped", 0));
        assert_eq!(
            journal
                .run("w1", 1, "drop_item", &args, call)
                .await
                .unwrap(),
            first
        );
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        assert_eq!(journal.interrupt("w1").await.committed, vec![first]);
    }

    /// Two integers past `f64`'s precision are two calls; key order is not (Copilot on table #880).
    #[test]
    fn the_digest_keeps_every_digit_and_ignores_key_order() {
        let a =
            json!({"n": 9_007_199_254_740_992_u64, "deep": {"b": 1, "a": [2, {"y": 1, "x": 0}]}});
        let b =
            json!({"n": 9_007_199_254_740_993_u64, "deep": {"b": 1, "a": [2, {"y": 1, "x": 0}]}});
        let a_again: Value = serde_json::from_str(
            r#"{"deep": {"a": [2, {"x": 0, "y": 1}], "b": 1}, "n": 9007199254740992}"#,
        )
        .unwrap();
        assert_ne!(digest("t", &a), digest("t", &b));
        assert_eq!(digest("t", &a), digest("t", &a_again));
        assert_ne!(digest("t", &a), digest("u", &a));
    }

    /// A wake interrupted while one of its calls runs waits for that call, and its answer holds
    /// the call's effect (Copilot on table #880).
    #[tokio::test]
    async fn an_interrupt_waits_for_the_call_still_running() {
        let journal = Arc::new(OpJournal::new(|| 7));
        let go = Arc::new(Notify::new());
        let started = Arc::new(Notify::new());
        let call = {
            let (go, started) = (go.clone(), started.clone());
            move || async move {
                started.notify_one();
                go.notified().await;
                said("dropped")
            }
        };
        let first = tokio::spawn({
            let journal = journal.clone();
            async move { journal.run("w1", 1, "drop_item", &json!({}), call).await }
        });
        started.notified().await;
        let interrupting = tokio::spawn({
            let journal = journal.clone();
            async move { journal.interrupt("w1").await }
        });
        tokio::task::yield_now().await;
        assert!(
            !interrupting.is_finished(),
            "the interrupt waits for the running call"
        );
        go.notify_one();
        let ended = interrupting.await.unwrap();
        assert_eq!(ended.committed.len(), 1);
        assert_eq!(ended.committed[0].result.text, "dropped");
        assert_eq!(first.await.unwrap().unwrap().result.text, "dropped");
    }

    /// A tool that panics is written down as failed: every waiter hears it, and the same call is
    /// answered from the journal, never run again (Copilot on table #880).
    #[tokio::test]
    async fn a_tool_that_panics_is_answered_once_and_never_runs_again() {
        let journal = OpJournal::new(|| 3);
        let runs = Arc::new(AtomicUsize::new(0));
        let call = {
            let runs = runs.clone();
            move || async move {
                runs.fetch_add(1, Ordering::SeqCst);
                panic!("the tool broke");
            }
        };
        let args = json!({});
        let first = journal
            .run("w1", 1, "boom", &args, call.clone())
            .await
            .unwrap();
        assert!(first.result.is_error, "{}", first.result.text);
        let again = journal.run("w1", 1, "boom", &args, call).await.unwrap();
        assert_eq!(again, first);
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        assert_eq!(journal.committed("w1"), vec![first]);
    }

    /// A wake with no checkpoint to resume from ends as interrupted: what it committed stays, and
    /// it takes no more calls.
    #[tokio::test]
    async fn an_interrupted_wake_keeps_its_effects_and_takes_no_more_calls() {
        let journal = OpJournal::new(|| 3);
        let call = || async { said("remembered") };
        journal
            .run("w1", 1, "remember", &json!({"fact": "a"}), call)
            .await
            .expect("ran");
        let ended = journal.interrupt("w1").await;
        assert_eq!(ended.committed.len(), 1);
        assert_eq!(ended.committed[0].name, "remember");
        let late = journal
            .run("w1", 2, "remember", &json!({"fact": "b"}), call)
            .await;
        assert_eq!(late, Err(Refusal::WakeEnded { wake: "w1".into() }));
        let resent = journal
            .run("w1", 1, "remember", &json!({"fact": "a"}), call)
            .await;
        assert_eq!(
            resent,
            Ok(ended.committed[0].clone()),
            "a committed op still answers"
        );
    }

    /// A phone's runtime, scripted: the Narrator's turn for one wake, op by op, and the checkpoint
    /// it keeps (which ops it sent, and the results it has).
    #[derive(Clone, Default)]
    struct Checkpoint {
        sent: Vec<u64>,
        results: BTreeMap<u64, Committed>,
    }

    fn outcome(result: Result<crate::state::ToolOutcome, String>) -> ToolResult {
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

    /// The gate of design §3 and §9 step 2, with a scripted Narrator and no model: the Narrator's
    /// `drop_item` commits on the table, the phone's connection drops while it runs, the turn
    /// resumes on another device from the first one's checkpoint, and the world shows exactly one
    /// change: one scimitar on the ground, the Narrator's memory holds its fact once.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_turn_cut_after_its_tool_committed_resumes_on_another_device_with_one_change() {
        let pack =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("resume", &pack, Some(1))
            .await
            .expect("the engine");
        let options = TableOptions::new(Arc::new(engine), None, Vec::new());
        let (game, _emits) = GameState::new(options);
        let dm = Arc::new(DmTools::new(game.clone(), None));
        dm.start_wake();
        assert!(dm.load_scene("ground_yard", None).await.expect("loaded").ok);
        let head = {
            let game = game.clone();
            move || game.engine.log_head()
        };
        let journal = Arc::new(OpJournal::new(head.clone()));
        let before = head();

        // The table holds the tool until the test has cut the phone's connection.
        let arrived = Arc::new(Notify::new());
        let release = Arc::new(Notify::new());
        let args = json!({"actor": "goblin", "item": "scimitar"});
        let drop_item = {
            let (dm, arrived, release) = (dm.clone(), arrived.clone(), release.clone());
            move || async move {
                arrived.notify_one();
                release.notified().await;
                outcome(dm.drop_item("goblin", "scimitar").await)
            }
        };

        // Device A: the Narrator sends op 1 and writes it in its checkpoint; the connection drops
        // while the table runs it.
        let mut checkpoint = Checkpoint::default();
        checkpoint.sent.push(1);
        let device_a = tokio::spawn({
            let journal = journal.clone();
            let (args, drop_item) = (args.clone(), drop_item.clone());
            async move { journal.run("w1", 1, "drop_item", &args, drop_item).await }
        });
        arrived.notified().await;
        device_a.abort();
        assert!(device_a.await.is_err(), "device A never heard the result");
        release.notify_one();

        // Device B takes over with A's checkpoint: op 1 was sent and has no result, so it is sent
        // again, the same call; the table answers it from the journal.
        let device_b = checkpoint.clone();
        assert!(device_b.results.is_empty());
        let resumed = journal
            .run("w1", 1, "drop_item", &args, drop_item.clone())
            .await
            .expect("resumed");
        assert!(!resumed.result.is_error, "{}", resumed.result.text);
        assert!(
            resumed.result.text.contains("scimitar_1"),
            "{}",
            resumed.result.text
        );
        let after_one = head();
        assert!(after_one > before, "the drop is in the engine log");
        assert_eq!(resumed.revision, after_one);
        assert_eq!(journal.committed("w1"), vec![resumed.clone()]);

        // The turn goes on from there: the Narrator's op 2.
        let fact = "The goblin dropped its scimitar in the yard.";
        let remember = {
            let dm = dm.clone();
            move || async move { outcome(Ok(dm.remember(fact))) }
        };
        let note = json!({"fact": fact});
        let second = journal
            .run("w1", 2, "remember", &note, remember.clone())
            .await
            .expect("ran");
        assert!(!second.result.is_error, "{}", second.result.text);
        // A late copy of op 2 from device A changes nothing either.
        journal
            .run("w1", 2, "remember", &note, remember)
            .await
            .expect("answered");

        assert_eq!(head(), after_one, "the engine ran one drop, not two");
        let state = dm.get_state().await.expect("answered").text;
        assert!(state.contains("scimitar_1"), "{state}");
        assert!(!state.contains("scimitar_2"), "{state}");
        let facts = game.with(|s| s.dm_memory.iter().filter(|f| *f == fact).count());
        assert_eq!(facts, 1, "the fact is in memory once");
    }
}
