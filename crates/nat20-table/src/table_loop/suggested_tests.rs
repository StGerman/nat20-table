//! The three suggested moves at the Mill's green, with Bren at a real seat and no model
//! (AGT-181): what the seat is sent, what the run keeps, and what no other agent ever reads.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::FutureExt;
use nat20_api_contract::Handle;
use nat20_runtime::{
    CallEnd, CallItem, FakeTransport, OUTBOX, Outgoing, ResponsesCall, ScriptedAnswer,
    SharedTransport, Transport,
};
use nat20_seat_contract::{HumanPrompt, Language, PlayerIntent};
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::{LoopOptions, TableLoop};
use crate::agent_wire::AgentWire;
use crate::agents::Seat;
use crate::engine::GameEngine;
use crate::prompts::{PromptName, Prompts, prompts_dir};
use crate::scripted::TrailDm;
use crate::seat::{SeatConfig, SeatHandle};
use crate::state::{GameState, TableOptions, write_out};
use crate::suggest::{LOG_FILE, NoRows, Suggester, SuggesterConfig, Suggestion};

/// How long this bench waits for rows: less than a table does, so that a late call is cut soon.
const WAIT: Duration = Duration::from_secs(5);
const ROWS: &str =
    "Look over the frozen wheel\nAsk the reeve who saw it last\nSay nothing and watch the others";

/// A model that answers `text`.
fn says(text: &str) -> ScriptedAnswer {
    let item = json!({"type": "message", "role": "assistant",
        "content": [{"type": "output_text", "text": text}]});
    ScriptedAnswer {
        events: vec![CallItem::Data(
            json!({"type": "response.completed", "response": {"output": [item]}}).to_string(),
        )],
        end: None,
    }
}

/// A model that never answers; it says when its call was `posted` and when it was `cut`.
struct Never(mpsc::UnboundedSender<&'static str>);

impl Transport for Never {
    fn post(&self, _body: &Value, cancel: CancellationToken) -> ResponsesCall {
        let (items, done, call) = nat20_runtime::call_pair();
        let says = self.0.clone();
        let _ = says.send("posted");
        tokio::spawn(async move {
            cancel.cancelled().await;
            let _ = says.send("cut");
            drop((items, done));
        });
        call
    }
}

/// A table at the green with its window open and a suggester on `transport`.
struct Bench {
    table: Arc<TableLoop>,
    seat: SeatHandle,
    window: Mutex<mpsc::Receiver<Outgoing>>,
    dir: PathBuf,
}

impl Bench {
    async fn new(transport: SharedTransport) -> Bench {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("nat20-moves-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a run folder");
        let pack = crate::pack::studio().join("scenarios/the_silent_mill");
        let engine = GameEngine::start("table", &pack, Some(1))
            .await
            .expect("the engine");
        let (bren, ilsa) = (Handle("bren".into()), Handle("ilsa".into()));
        let mut options = TableOptions::new(Arc::new(engine), Some(bren.clone()), vec![ilsa]);
        options.seated = true;
        options.record_inputs = true;
        options.speech_guard = Some(Box::new(|text| {
            text.contains("DC 12").then(|| "a target number".into())
        }));
        let (game, emits) = GameState::new(options);
        let seat = SeatHandle::spawn(
            SeatConfig {
                run: "r".into(),
                language: Language::En,
                handle: "bren".into(),
                title: String::new(),
                names: None,
                tape: None,
            },
            CancellationToken::new(),
        );
        let (out, window) = mpsc::channel(OUTBOX);
        seat.connect(1, out).await;
        let shown = Arc::new(seat.clone()) as Arc<dyn Seat>;
        tokio::spawn(write_out(
            emits,
            None,
            Some(dir.join("inputs.jsonl")),
            Some(shown.clone()),
        ));
        let mut lo = LoopOptions::new(game, Arc::new(TrailDm::default()), Vec::new(), Some(shown));
        let prompts = Prompts::from_files(&prompts_dir()).expect("the prompt files");
        let wire = AgentWire::here(transport);
        let suggester = Suggester::new(SuggesterConfig {
            hero: bren,
            card: "# Bren\n\nA farrier's son.\n\n## Voice in Russian\n\nКоротко.\n".into(),
            language: Language::En,
            names: Vec::new(),
            model: "m".into(),
            effort: "low".into(),
            prompt: prompts.get(PromptName::Suggest).clone(),
            wire: wire.clone(),
            run_dir: Some(dir.clone()),
            limit: WAIT,
        })
        .expect("the suggester");
        wire.carry(&prompts.pack(vec![suggester.pack_agent()]))
            .expect("the pack");
        lo.suggester = Some(suggester);
        let table = TableLoop::new(lo);
        let load = json!({"cmd": "load_scene", "scene_id": "s1_village_green"});
        let answer = table.observed("dm", load).await.expect("the green");
        assert!(answer.ok, "{answer:?}");
        Bench {
            table,
            seat,
            window: Mutex::new(window),
            dir,
        }
    }

    /// Asks the open question and answers it with `answers` in turn, each once the seat was sent
    /// a message of the kind beside it.
    async fn asked(&self, answers: &[(&str, Value)]) -> PlayerIntent {
        let human = async {
            for (after, answer) in answers {
                self.sent_until(after).await;
                self.seat.frame(1, answer.to_string()).await;
            }
        };
        let ask = self.table.ask(HumanPrompt::Explore {});
        let both = futures_util::future::join(ask, human);
        let (intent, ()) = tokio::time::timeout(Duration::from_secs(30), both)
            .await
            .expect("the question closes");
        intent.expect("no engine failure").expect("an answer")
    }

    /// The messages the window got up to the first `ask` or `suggest` that reads `last`.
    async fn sent_until(&self, last: &str) -> Vec<String> {
        let mut got = Vec::new();
        loop {
            let next = std::future::poll_fn(|cx| self.window.lock().unwrap().poll_recv(cx)).await;
            let Some(Outgoing::Text(text)) = next else {
                panic!("the window closed after {got:?}")
            };
            let message: Value = serde_json::from_str(&text).expect("a message");
            let word = match message["type"].as_str() {
                Some("ask") => message["id"].as_str().expect("an id").to_string(),
                Some("suggest") => message["state"].as_str().expect("a state").to_string(),
                _ => continue,
            };
            got.push(word.clone());
            if word == last {
                return got;
            }
        }
    }

    async fn narrates(&self, line: &str) {
        let told = self.table.game.narrate(line, None).await;
        assert!(told.expect("a line").ok);
    }

    /// Whether the rows asked for last are there.
    async fn written(&self) -> bool {
        let suggester = self.table.suggester.as_ref().expect("a suggester");
        let written = suggester.written.lock().await;
        let rows = written.as_ref().map(|w| w.rows.clone());
        rows.is_some_and(|rows| rows.now_or_never().is_some())
    }

    /// The ask each message the suggester read was for, null for one no question was given.
    async fn read(&self) -> Vec<Value> {
        let mut inputs = self.inputs().await;
        inputs.retain(|line| line["seat"] == "suggest:bren");
        inputs.iter().map(|line| line["ask"].clone()).collect()
    }

    fn log(&self) -> Vec<Suggestion> {
        std::fs::read_to_string(self.dir.join(LOG_FILE))
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).expect("a record"))
            .collect()
    }

    async fn inputs(&self) -> Vec<Value> {
        self.table.delivered().await.expect("the writer");
        std::fs::read_to_string(self.dir.join("inputs.jsonl"))
            .expect("inputs")
            .lines()
            .map(|line| serde_json::from_str(line).expect("an input"))
            .collect()
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn answer(ask: &str, intent: Value, met: Option<Value>) -> Value {
    let mut message = json!({"type": "intent", "id": ask, "intent": intent});
    if let Some(met) = met {
        message["suggestions"] = met;
    }
    message
}

/// The rows come after the question; `/sheet` in between shows them again with no second call;
/// what the player sent is written beside them, and no agent hears that a line was suggested.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_question_gets_three_moves_and_a_record() {
    let fake = Arc::new(FakeTransport::new(|_, _| says(ROWS)));
    let bench = Bench::new(fake.clone()).await;
    let told = "The wheel stands still under the ice.";
    bench.narrates(told).await;
    let sent = json!({"kind": "text", "text": "Ask the reeve who saw it last, and when",
        "suggestion": {"n": 2, "edited": true}});
    let closing = bench
        .asked(&[
            (
                "rows",
                answer(
                    "a1",
                    json!({"kind": "command", "name": "sheet"}),
                    Some(json!({"seen": true, "tapped": [1]})),
                ),
            ),
            (
                "rows",
                answer("a2", sent, Some(json!({"seen": true, "tapped": [1, 2]}))),
            ),
        ])
        .await;
    let PlayerIntent::Text { text, .. } = closing else {
        panic!("words close it: {closing:?}")
    };
    let rows: Vec<String> = ROWS.lines().map(String::from).collect();
    let log = bench.log();
    let [first, second] = log.as_slice() else {
        panic!("a line for each question: {log:?}")
    };
    assert_eq!((first.ask.as_str(), second.ask.as_str()), ("a1", "a2"));
    assert_eq!(first.scene, None, "the loop loaded no scene itself");
    assert_eq!(first.rows.as_ref(), Some(&rows));
    assert_eq!(first.sent, json!({"kind": "command", "name": "sheet"}));
    assert_eq!(
        (first.seen, first.tapped.clone()),
        (Some(true), Some(vec![1]))
    );
    assert_eq!(second.rows.as_ref(), Some(&rows));
    assert_eq!(second.rows_from.as_deref(), Some("a1"));
    assert_eq!(
        second.sent,
        json!({"kind": "text", "text": text, "n": 2, "edited": true})
    );
    assert!(second.answer_ms >= second.rows_ms.expect("rows"));

    // One call, with no tools, that read the story and the sheet.
    let bodies = fake.bodies();
    assert_eq!(bodies.len(), 1, "nothing happened between the two asks");
    assert!(bodies[0]["tools"].as_array().is_none_or(Vec::is_empty));
    let input = bodies[0]["input"].to_string();
    assert!(input.contains(told) && input.contains("A farrier's son."));
    assert!(
        !input.contains("Коротко"),
        "the card without its Russian voice"
    );

    // The words reach the table as words, and nobody is told where they came from.
    bench.table.game.declare("bren", &text).await.expect("said");
    let inbox = bench
        .table
        .table(|s| [s.drain_inbox("ilsa"), s.drain_dm_inbox()].concat())
        .join("\n");
    assert!(inbox.contains(&text) && !inbox.contains("suggest") && !inbox.contains("edited"));
    let inputs = bench.inputs().await;
    let read: Vec<&Value> = inputs
        .iter()
        .filter(|line| line["seat"] == "suggest:bren")
        .collect();
    assert_eq!(read.len(), 1);
    assert_eq!(read[0]["ask"], "a1");
    assert!(inputs.iter().all(|line| line["seat"] == "suggest:bren"
        || line["human"] == json!(true)
        || !line["text"].as_str().unwrap().contains("suggestion")));

    // Once the player has spoken it is another question: the last words are read with it, marked
    // as theirs for the leak scan.
    let closing = bench
        .asked(&[("rows", answer("a3", json!({"kind": "back"}), None))])
        .await;
    assert_eq!(closing, PlayerIntent::Back {});
    let bodies = fake.bodies();
    assert_eq!(bodies.len(), 2);
    // Only the suggester is reminded of its rows, so it doesn't offer the same again.
    let reminded = |body: &Value| body["input"].to_string().contains("- Look over the frozen");
    assert_eq!((reminded(&bodies[0]), reminded(&bodies[1])), (false, true));
    let inputs = bench.inputs().await;
    let last = inputs
        .iter()
        .rfind(|line| line["seat"] == "suggest:bren")
        .expect("read");
    assert_eq!(last["quoted"], json!([format!("bren: {text}")]));
    let log = bench.log();
    assert_eq!(log[2].sent, json!({"kind": "back"}));
    assert_eq!((log[2].seen, log[2].tapped.clone()), (None, None));
}

/// A question with no rows says so to the seat, and why to the record; the game goes on.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_question_without_rows_says_why() {
    let bench = Bench::new(Arc::new(FakeTransport::new(|_, n| match n {
        1 => says("Look over the wheel\nAsk the reeve"),
        2 => says("Look over the wheel\nTry the DC 12 lock\nAsk the reeve"),
        _ => ScriptedAnswer {
            events: Vec::new(),
            end: Some(CallEnd::of(400, None)),
        },
    })))
    .await;
    for ask in ["a1", "a2", "a3"] {
        let words = json!({"kind": "text", "text": "I wait."});
        bench.asked(&[("none", answer(ask, words, None))]).await;
    }
    let why: Vec<Option<NoRows>> = bench.log().iter().map(|line| line.none).collect();
    assert_eq!(
        why,
        [
            Some(NoRows::Unusable),
            Some(NoRows::Unusable),
            Some(NoRows::Error)
        ]
    );
    assert!(bench.log().iter().all(|line| line.rows.is_none()));
}

/// Chosen silence is recorded as such, and holds for its moment: the same one asked again costs no
/// second call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_moment_left_quiet_stays_quiet() {
    let fake = Arc::new(FakeTransport::new(|_, _| says("-")));
    let bench = Bench::new(fake.clone()).await;
    for ask in ["a1", "a2"] {
        let back = answer(ask, json!({"kind": "back"}), None);
        bench.asked(&[("none", back)]).await;
    }
    let log = bench.log();
    assert_eq!(
        [log[0].none, log[1].none],
        [Some(NoRows::Quiet), Some(NoRows::Quiet)]
    );
    assert_eq!(log[1].rows_from.as_deref(), Some("a1"));
    assert_eq!(fake.bodies().len(), 1);
}

/// The player who answers first is not kept waiting, and the call is cut.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_answer_before_the_rows_cuts_the_call() {
    let (says, mut call) = mpsc::unbounded_channel();
    let bench = Bench::new(Arc::new(Never(says))).await;
    let words = json!({"kind": "text", "text": "I wait."});
    let human = async {
        assert_eq!(bench.sent_until("waiting").await, ["a1", "waiting"]);
        assert_eq!(call.recv().await, Some("posted"));
        bench
            .seat
            .frame(1, answer("a1", words, None).to_string())
            .await;
    };
    let ask = bench.table.ask(HumanPrompt::Explore {});
    let both = futures_util::future::join(ask, human);
    let (intent, ()) = tokio::time::timeout(Duration::from_secs(30), both)
        .await
        .expect("the question closes");
    assert!(matches!(intent, Ok(Some(PlayerIntent::Text { .. }))));
    let end = tokio::time::timeout(Duration::from_secs(30), call.recv()).await;
    assert_eq!(end.expect("the call ends"), Some("cut"));
    let log = bench.log();
    assert_eq!(log[0].none, Some(NoRows::Late));
    assert_eq!(log[0].sent, json!({"kind": "text", "text": "I wait."}));
}

/// Rows that are not there in time after the question are none, and their call is cut.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rows_that_come_too_late_are_none() {
    let (says, mut call) = mpsc::unbounded_channel();
    let bench = Bench::new(Arc::new(Never(says))).await;
    let words = json!({"kind": "text", "text": "I wait."});
    // The call is out before the question, so the wait runs on a call that is there to cut.
    let turn = async {
        bench.narrates("The wheel has stopped.").await;
        assert_eq!(call.recv().await, Some("posted"));
        bench.asked(&[("none", answer("a1", words, None))]).await;
        assert_eq!(call.recv().await, Some("cut"));
    };
    tokio::time::timeout(Duration::from_secs(60), bench.table.with_moves_ahead(turn))
        .await
        .expect("the call goes out and is cut");
    let log = bench.log();
    assert_eq!(log[0].none, Some(NoRows::Timeout));
    assert!(u128::from(log[0].answer_ms) >= WAIT.as_millis());
}

/// The Narrator's line stands, and the rows are asked for while his turn goes on: at the question
/// they are there, with nothing to wait for.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_rows_are_written_while_the_narrator_s_turn_goes_on() {
    let fake = Arc::new(FakeTransport::new(|_, _| says(ROWS)));
    let bench = Bench::new(fake.clone()).await;
    let turn = async {
        bench.narrates("The wheel stands still.").await;
        while !bench.written().await {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let human = async {
            assert_eq!(bench.sent_until("rows").await, ["a1", "rows"]);
            let words = json!({"kind": "text", "text": "I wait."});
            let sent = answer("a1", words, None).to_string();
            bench.seat.frame(1, sent).await;
        };
        let ask = bench.table.ask(HumanPrompt::Explore {});
        futures_util::future::join(ask, human).await.0
    };
    let intent = tokio::time::timeout(Duration::from_secs(30), bench.table.with_moves_ahead(turn))
        .await
        .expect("the question closes");
    assert!(matches!(intent, Ok(Some(PlayerIntent::Text { .. }))));
    assert_eq!(fake.bodies().len(), 1);
    let log = bench.log();
    assert!(log[0].ahead_ms.is_some() && log[0].rows.is_some());
    assert_eq!(bench.read().await, [json!("a1")]);
}

/// When the story goes on after the line, the rows for it are dropped and the question asks for
/// its own; what the first call read is in the run's inputs all the same.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_story_that_goes_on_gets_rows_of_its_own() {
    let (says, mut call) = mpsc::unbounded_channel();
    let bench = Bench::new(Arc::new(Never(says))).await;
    let turn = async {
        bench.narrates("The wheel stands still.").await;
        assert_eq!(call.recv().await, Some("posted"));
        bench.narrates("It turns again.").await;
        // The first call's end and the second's start cross.
        let mut next = [call.recv().await, call.recv().await];
        next.sort_unstable();
        assert_eq!(next, [Some("cut"), Some("posted")]);
    };
    tokio::time::timeout(Duration::from_secs(30), bench.table.with_moves_ahead(turn))
        .await
        .expect("the turn ends");
    assert_eq!(call.recv().await, Some("cut"), "the game is over");
    assert_eq!(bench.read().await, [Value::Null, Value::Null]);
    assert!(bench.log().is_empty(), "no question opened");
}

/// Only an open question out of a fight gets moves, and none once the player turned them off.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_an_open_question_gets_moves() {
    let fake = Arc::new(FakeTransport::new(|_, _| says(ROWS)));
    let bench = Bench::new(fake.clone()).await;
    let asks = |prompt: HumanPrompt| bench.table.suggests_at(&prompt).is_some();
    assert!(asks(HumanPrompt::Explore {}));
    assert!(!asks(HumanPrompt::Answer {}));
    assert!(!asks(HumanPrompt::Pick {}));
    assert!(!asks(HumanPrompt::CombatTurn {}));
    bench.table.st(|st| st.suggest_off = true);
    assert!(!asks(HumanPrompt::Explore {}));
    bench.table.st(|st| st.suggest_off = false);
    let load = json!({"cmd": "load_scene", "scene_id": "s3_mill_yard", "party": ["bren", "torva"]});
    bench.table.observed("dm", load).await.expect("the yard");
    let fight = json!({"cmd": "start_combat", "encounter_id": "yard_fight"});
    let started = bench.table.observed("dm", fight).await.expect("the fight");
    assert!(started.ok, "{started:?}");
    assert!(!asks(HumanPrompt::Explore {}));
    assert!(fake.bodies().is_empty());
}

/// A record that can't be written stops nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_record_that_cannot_be_written_stops_nothing() {
    let bench = Bench::new(Arc::new(FakeTransport::new(|_, _| says(ROWS)))).await;
    std::fs::create_dir(bench.dir.join(LOG_FILE)).expect("a folder in its place");
    for ask in ["a1", "a2"] {
        let option = json!({"kind": "option", "number": 1});
        let closing = bench.asked(&[("rows", answer(ask, option, None))]).await;
        assert_eq!(closing, PlayerIntent::Option { number: 1 });
    }
}
