// DEPRECATED(CON-56): drop. Old recordings stop being replayable (N01 dropped by Stas, 2026-12-11).
//! `cargo run -p xtask -- responses-oracle <responses.jsonl[.gz]>` (CON-50, design
//! rust-table-design §7.3, "session replay"): plays a recorded run's model calls again on the Rust
//! Responses session, with no model and no game. The recording is split into each agent's chain of
//! calls (each call's input starts with the one before it); a Rust session per chain is fed the
//! chain's user messages, tools that answer with the recorded outputs, and the recording itself
//! through `ReplayTransport`. Every body Rust posts must find its recorded match by key: one that
//! finds none is a request that differs. Prints a JSON report; exits 1 when any body missed, a
//! turn failed, a tool had no recorded output, or a recorded call or output was never asked for.
//!
//! What the recording does not hold is read from its shape: a turn that ended after tool calls
//! with no further call ended on a stop, so those tools stop it here; a call to a stopping tool
//! earlier in the same turn did not stop it, so it was refused; a turn whose only call was never
//! written (the recording's gap) was cut, so the oracle cancels it once it has posted, as it does
//! a turn once it reaches a call the recording marks as cut.

use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nat20_table::responses::{
    FunctionTool, RecordedCall, ReplayReport, ReplayTransport, SessionConfig, SessionHandle,
    ToolResult, ToolSet, ToolsFuture, TurnError, read_recording,
};
use serde_json::{Value, json};

/// One turn of a chain: its message, whether it was cut before any call was written, and the
/// tools whose call ended it with no further call.
struct PlanTurn {
    message: String,
    cut: bool,
    stop: Vec<String>,
}

/// What a recorded tool call answered: its output, and whether the seat refused it.
#[derive(Clone)]
struct Output {
    text: String,
    refused: bool,
}

/// A recorded tool call: its name, its arguments as sorted JSON, and what it answered.
type Asked = (String, String, Output);

/// One agent's chain, ready to play.
struct Plan {
    first: u64,
    calls: usize,
    model: String,
    effort: String,
    instructions: String,
    tools: Vec<FunctionTool>,
    turns: Vec<PlanTurn>,
    /// Outputs by tool name and arguments (as sorted JSON), in the order they were given.
    outputs: HashMap<(String, String), VecDeque<Output>>,
    /// The chain's last calls, whose outputs no recorded call carries.
    terminal: Vec<(String, String)>,
}

pub fn run(args: &[&str]) {
    let [recording] = args else {
        fail("usage: cargo run -p xtask -- responses-oracle <responses.jsonl[.gz]>");
    };
    let calls = read_recording(Path::new(recording))
        .unwrap_or_else(|e| fail(&format!("responses-oracle: {e}")));
    let plans = chains(&calls)
        .iter()
        .map(|chain| plan(chain))
        .collect::<Result<Vec<_>, _>>()
        .unwrap_or_else(|e| fail(&format!("responses-oracle: {e}")));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a tokio runtime");
    let report = runtime.block_on(play(calls, plans));
    println!(
        "{}",
        serde_json::to_string_pretty(&report).unwrap_or_default()
    );
    let failed = |key: &str| {
        report["chains"].as_array().is_some_and(|c| {
            c.iter()
                .any(|c| c[key].as_array().is_some_and(|e| !e.is_empty()))
        })
    };
    // Rust asking for fewer calls than the run made is a difference too.
    let short = report["report"]["unused"].as_u64() != Some(0)
        || report["chains"]
            .as_array()
            .is_some_and(|c| c.iter().any(|c| c["outputs_left"].as_u64() != Some(0)));
    let missed = report["stops"].as_array().is_some_and(|s| !s.is_empty())
        || failed("errors")
        || failed("missing_outputs")
        || short;
    std::process::exit(i32::from(missed));
}

/// The recording's chains: a call joins the chain whose last call has its instructions and tools
/// and whose input its own input starts with; a retry (the same input again) joins it too.
fn chains(calls: &[RecordedCall]) -> Vec<Vec<&RecordedCall>> {
    let mut chains: Vec<Vec<&RecordedCall>> = Vec::new();
    for call in calls {
        let body = &call.body;
        let input = input_of(body);
        let found = chains.iter_mut().find(|chain| {
            let last = &chain[chain.len() - 1].body;
            let before = input_of(last);
            last["instructions"] == body["instructions"]
                && last["tools"] == body["tools"]
                && input.len() >= before.len()
                && input[..before.len()] == before[..]
        });
        match found {
            Some(chain) => chain.push(call),
            None => chains.push(vec![call]),
        }
    }
    chains
}

fn input_of(body: &Value) -> &[Value] {
    body["input"].as_array().map_or(&[], Vec::as_slice)
}

fn is_user(item: &Value) -> bool {
    item["role"] == "user"
}

/// The sorted JSON of a call's arguments, as the session hands them to its tools.
fn args_key(arguments: &str) -> String {
    if arguments.trim().is_empty() {
        return "{}".into();
    }
    serde_json::from_str::<Value>(arguments).map_or_else(|_| arguments.into(), |v| v.to_string())
}

/// The function calls a recorded response asked for, by name and arguments, read as the stream
/// reader reads it.
fn called(call: &RecordedCall) -> Vec<(String, String)> {
    let mut done = Vec::new();
    let mut completed = Vec::new();
    for event in &call.events {
        let Ok(event) = serde_json::from_str::<Value>(event) else {
            continue;
        };
        match event["type"].as_str() {
            Some("response.output_item.done") => done.push(event["item"].clone()),
            Some("response.completed" | "response.incomplete") => {
                completed = event["response"]["output"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
            }
            _ => {}
        }
    }
    let output = if completed.is_empty() {
        done
    } else {
        completed
    };
    output
        .iter()
        .filter(|item| item["type"] == "function_call")
        .filter_map(|item| {
            let name = item["name"].as_str()?.to_string();
            Some((
                name,
                args_key(item["arguments"].as_str().unwrap_or_default()),
            ))
        })
        .collect()
}

fn plan(chain: &[&RecordedCall]) -> Result<Plan, String> {
    let first = &chain[0].body;
    let tools = serde_json::from_value::<Vec<FunctionTool>>(first["tools"].clone())
        .map_err(|e| format!("call {}: tools: {e}", chain[0].n))?;
    let mut turns: Vec<PlanTurn> = Vec::new();
    let start_turns = |items: &[Value], turns: &mut Vec<PlanTurn>| {
        let users: Vec<&Value> = items.iter().filter(|i| is_user(i)).collect();
        for (i, user) in users.iter().enumerate() {
            turns.push(PlanTurn {
                message: user["content"].as_str().unwrap_or_default().into(),
                cut: i + 1 < users.len(),
                stop: Vec::new(),
            });
        }
    };
    start_turns(input_of(first), &mut turns);
    if turns.is_empty() {
        return Err(format!(
            "call {}: a chain that starts with no user message",
            chain[0].n
        ));
    }
    // Per response: the calls it asked for, each with its output, by turn.
    let mut asked: Vec<(usize, Vec<Asked>)> = Vec::new();
    for pair in chain.windows(2) {
        let (before, after) = (input_of(&pair[0].body), input_of(&pair[1].body));
        let added = &after[before.len()..];
        if added.is_empty() {
            continue; // A retry: the session tries again by itself.
        }
        let split = added.iter().position(is_user).unwrap_or(added.len());
        let (answered, rest) = added.split_at(split);
        let outputs: HashMap<&str, &str> = answered
            .iter()
            .filter(|i| i["type"] == "function_call_output")
            .filter_map(|i| Some((i["call_id"].as_str()?, i["output"].as_str()?)))
            .collect();
        // The session answers an unknown tool and arguments that are not JSON itself; the tools
        // are asked only for the rest.
        let asks_tools = |i: &&Value| {
            let name = i["name"].as_str().unwrap_or_default();
            let arguments = i["arguments"].as_str().unwrap_or_default();
            tools.iter().any(|t| t.name == name)
                && (arguments.trim().is_empty() || serde_json::from_str::<Value>(arguments).is_ok())
        };
        let calls: Vec<Asked> = answered
            .iter()
            .filter(|i| i["type"] == "function_call")
            .filter(asks_tools)
            .map(|i| {
                let output = outputs
                    .get(i["call_id"].as_str().unwrap_or_default())
                    .copied()
                    .unwrap_or_default();
                (
                    i["name"].as_str().unwrap_or_default().to_string(),
                    args_key(i["arguments"].as_str().unwrap_or_default()),
                    Output {
                        text: output.into(),
                        refused: false,
                    },
                )
            })
            .collect();
        let turn = turns.len() - 1;
        // The turn ended after these calls with no further call: they stopped it.
        if !rest.is_empty() && !calls.is_empty() {
            turns[turn].stop = calls.iter().map(|(name, ..)| name.clone()).collect();
        }
        asked.push((turn, calls));
        start_turns(rest, &mut turns);
    }
    // The chain's last response: calls in it ended the turn too, with no output written.
    // Its calls ran, but no later call carries their outputs: they are answered with nothing.
    let last = called(chain[chain.len() - 1]);
    if !last.is_empty() {
        let turn = turns.len() - 1;
        turns[turn].stop = last.iter().map(|(name, _)| name.clone()).collect();
    }
    let mut outputs: HashMap<(String, String), VecDeque<Output>> = HashMap::new();
    for (at, (turn, calls)) in asked.iter().enumerate() {
        // A stopping tool's call in an earlier response of its turn did not stop it: the seat
        // refused it. When the chain's last response stopped the last turn, every response of
        // that turn written here came before it.
        let last_of_turn = asked.get(at + 1).is_none_or(|(next, _)| next != turn);
        let stopped_by_last = *turn == turns.len() - 1 && !last.is_empty();
        let ended_here = last_of_turn && !stopped_by_last;
        for (name, args, output) in calls {
            let mut output = output.clone();
            output.refused = !ended_here && turns[*turn].stop.contains(name);
            outputs
                .entry((name.clone(), args.clone()))
                .or_default()
                .push_back(output);
        }
    }
    Ok(Plan {
        first: chain[0].n,
        calls: chain.len(),
        model: first["model"].as_str().unwrap_or_default().into(),
        effort: first["reasoning"]["effort"]
            .as_str()
            .unwrap_or_default()
            .into(),
        instructions: first["instructions"].as_str().unwrap_or_default().into(),
        tools,
        turns,
        outputs,
        terminal: last,
    })
}

/// A chain's tools: each call answers with its recorded output, in order.
struct Recorded {
    tools: Vec<FunctionTool>,
    outputs: Mutex<HashMap<(String, String), VecDeque<Output>>>,
    terminal: Mutex<Vec<(String, String)>>,
    missing: Mutex<Vec<String>>,
}

impl ToolSet for Recorded {
    fn tools(&self) -> Vec<FunctionTool> {
        self.tools.clone()
    }

    fn run<'a>(&'a self, name: &'a str, args: Value) -> ToolsFuture<'a> {
        let key = (name.to_string(), args.to_string());
        let output = self
            .outputs
            .lock()
            .expect("outputs")
            .get_mut(&key)
            .and_then(VecDeque::pop_front);
        if output.is_none() {
            let mut terminal = self.terminal.lock().expect("terminal");
            match terminal.iter().position(|t| *t == key) {
                Some(at) => {
                    terminal.remove(at);
                }
                None => self
                    .missing
                    .lock()
                    .expect("missing")
                    .push(format!("{name} {args}")),
            }
        }
        Box::pin(async move {
            let output = output.unwrap_or(Output {
                text: String::new(),
                refused: false,
            });
            ToolResult {
                text: output.text,
                is_error: output.refused,
                settles_as: None,
            }
        })
    }
}

async fn play(calls: Vec<RecordedCall>, plans: Vec<Plan>) -> Value {
    let stops = Arc::new(Mutex::new(Vec::<String>::new()));
    let heard = stops.clone();
    let replay = Arc::new(ReplayTransport::new(calls, move |why| {
        heard.lock().expect("stops").push(why.into());
    }));
    let mut chains = Vec::new();
    for plan in plans {
        let agent = format!("chain-{}", plan.first);
        let mut config = SessionConfig::new(&agent, &plan.model, &plan.effort, &plan.instructions);
        config.retry_delays_ms = [0, 0, 0];
        for (i, turn) in plan.turns.iter().enumerate() {
            if !turn.stop.is_empty() {
                config.stop_on.insert(format!("t{i}"), turn.stop.clone());
            }
        }
        let tools = Arc::new(Recorded {
            tools: plan.tools,
            outputs: Mutex::new(plan.outputs),
            terminal: Mutex::new(plan.terminal),
            missing: Mutex::new(Vec::new()),
        });
        let session = SessionHandle::open(config, replay.clone(), tools.clone());
        let mut errors = Vec::new();
        for (i, turn) in plan.turns.iter().enumerate() {
            let pending = tokio::spawn(session.turn(&turn.message, &format!("t{i}")));
            let (held, aborted) = (replay.report().unrecorded, replay.report().cut);
            let mut missed = false;
            let mut cut_here = false;
            if turn.cut {
                // Cut once its first call is out, as the recorded run cut it.
                let seen = |r: ReplayReport| r.answered + r.cut + r.unrecorded;
                let posted = seen(replay.report());
                while seen(replay.report()) == posted && !pending.is_finished() {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
                session.cancel();
            } else {
                // A body the recording doesn't hold is held as a gap would be: cut the turn then.
                while !pending.is_finished() {
                    // A call the recorded run cut is held until it is cut again: cut it.
                    if replay.report().cut > aborted {
                        cut_here = true;
                        session.cancel();
                        break;
                    }
                    if replay.report().unrecorded > held {
                        errors.push(format!("turn {i}: a body the recording does not hold"));
                        missed = true;
                        session.cancel();
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            }
            match pending.await.expect("the turn's task") {
                Ok(_) => {}
                Err(TurnError::Cancelled(_)) if turn.cut || cut_here || missed => {}
                Err(error) => errors.push(format!("turn {i}: {error}")),
            }
            // A replay that stopped answers nothing more: the first miss is the report.
            if replay.report().stopped.is_some() {
                break;
            }
        }
        session.close().await;
        let left: usize = tools
            .outputs
            .lock()
            .expect("outputs")
            .values()
            .map(VecDeque::len)
            .sum();
        chains.push(json!({
            "first": plan.first,
            "calls": plan.calls,
            "turns": plan.turns.len(),
            "errors": errors,
            "outputs_left": left,
            "missing_outputs": *tools.missing.lock().expect("missing"),
        }));
        if replay.report().stopped.is_some() {
            break;
        }
    }
    json!({
        "report": replay.report(),
        "stops": *stops.lock().expect("stops"),
        "chains": chains,
    })
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nat20_table::relay::CallItem;
    use nat20_table::responses::{
        CallEnd, FakeTransport, RecordingTransport, ResponsesCall, ScriptedAnswer, Transport,
    };
    use tokio::sync::{mpsc, oneshot};
    use tokio_util::sync::CancellationToken;

    /// `say` and `end`, both answering `ok`.
    struct Two;

    impl ToolSet for Two {
        fn tools(&self) -> Vec<FunctionTool> {
            ["say", "end"]
                .map(|name| FunctionTool {
                    name: name.into(),
                    description: "Do it.".into(),
                    parameters: json!({"type": "object", "properties": {}}),
                })
                .into()
        }

        fn run<'a>(&'a self, _name: &'a str, _args: Value) -> ToolsFuture<'a> {
            Box::pin(async {
                ToolResult {
                    text: "ok".into(),
                    is_error: false,
                    settles_as: None,
                }
            })
        }
    }

    fn answer(item: Value) -> ScriptedAnswer {
        ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {"output": [item]}}).to_string(),
            )],
            end: None,
        }
    }

    /// Answers from a script, but holds a call whose last message is `wait` until it is cut.
    struct Model(FakeTransport, Arc<tokio::sync::Notify>);

    impl Transport for Model {
        fn post(&self, body: &Value, cancel: CancellationToken) -> ResponsesCall {
            if input_of(body)
                .last()
                .is_some_and(|i| i["content"] == "wait")
            {
                let (items_tx, items) = mpsc::unbounded_channel();
                let (done_tx, done) = oneshot::channel();
                self.1.notify_one();
                tokio::spawn(async move {
                    cancel.cancelled().await;
                    drop(items_tx);
                    let _ = done_tx.send(CallEnd::of(0, None));
                });
                return ResponsesCall { items, done };
            }
            self.0.post(body, cancel)
        }
    }

    /// Records two chains as a run would: one that ends on a call to a stopping tool, and one whose
    /// first turn the table cut while its call was out, then a turn answered by text.
    async fn record(file: &Path) {
        let out = Arc::new(tokio::sync::Notify::new());
        let model = Arc::new(Model(
            FakeTransport::new(|body, _| {
                if body["instructions"] == "A" {
                    answer(
                        json!({"type": "function_call", "call_id": "c1", "name": "end", "arguments": "{}"}),
                    )
                } else {
                    answer(
                        json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "fine"}]}),
                    )
                }
            }),
            out.clone(),
        ));
        let recording = Arc::new(RecordingTransport::new(model, file));
        let mut config = SessionConfig::new("a", "m", "low", "A");
        config.stop_on.insert("t0".into(), vec!["end".into()]);
        let a = SessionHandle::open(config, recording.clone(), Arc::new(Two));
        a.turn("go", "t0").await.expect("a's turn");
        a.close().await;
        let b = SessionHandle::open(
            SessionConfig::new("b", "m", "low", "B"),
            recording.clone(),
            Arc::new(Two),
        );
        let cut = tokio::spawn(b.turn("wait", "t0"));
        out.notified().await;
        b.cancel();
        assert!(matches!(cut.await, Ok(Err(TurnError::Cancelled(_)))));
        b.turn("next", "t1").await.expect("b's next turn");
        b.close().await;
        recording.written().await;
    }

    #[tokio::test]
    async fn a_chain_ending_on_a_stop_and_a_cut_call_with_no_gap_replay_clean() {
        let dir = std::env::temp_dir().join(format!("oracle-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("responses.jsonl");
        record(&file).await;
        let calls = read_recording(&file).unwrap();
        assert_eq!(
            calls.iter().map(|c| c.aborted).collect::<Vec<_>>(),
            [false, true, false]
        );
        let plans = chains(&calls)
            .iter()
            .map(|chain| plan(chain))
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let report = tokio::time::timeout(Duration::from_secs(10), play(calls, plans))
            .await
            .expect("the replay ends");
        assert_eq!(report["report"]["answered"], 2, "{report}");
        assert_eq!(report["report"]["cut"], 1, "{report}");
        assert_eq!(report["report"]["unused"], 0, "{report}");
        assert_eq!(report["stops"], json!([]), "{report}");
        for chain in report["chains"].as_array().unwrap() {
            assert_eq!(chain["errors"], json!([]), "{report}");
            assert_eq!(chain["missing_outputs"], json!([]), "{report}");
            assert_eq!(chain["outputs_left"], 0, "{report}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
