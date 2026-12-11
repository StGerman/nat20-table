// DEPRECATED(CON-56): drop; the TS parity test it serves goes with the TS table, and byte-equal
// output with it (N02 dropped by Stas, 2026-12-11).
//! `cargo run -p xtask -- state < scripts.json`: plays scripts on `nat20_table::state`, for
//! `game/test/state-parity.test.ts` (CON-53). A script sets up a table (the language, the human,
//! the AI players, guards that refuse lines naming a listed word, the roster, the Russian cards)
//! over a stand-in engine that hands out a fixed log as the script releases it, then runs its
//! steps one after another. The output is, per script, each step's result, the transcript (its
//! `at` left out), the input records, what the seat was shown, the mentions sent and the state's
//! fields at the end.

use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use nat20_api_contract::{Awaiting, Command, Event, Handle, Response};
use nat20_seat_contract::{Language, PlayerIntent, TableEvent};
use nat20_table::mentions::RosterNames;
use nat20_table::pack::campaign::CardRu;
use nat20_table::seat_lines::SeatNames;
use nat20_table::state::{
    About, Emit, EngineFuture, GameState, TableEngine, TableOptions, TextGuard, ToolOutcome,
};
use nat20_table::transcript::{DmWake, FallbackCause, RecordKind};
use nat20_table::words::Ui;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Script {
    lang: Language,
    human: Option<String>,
    seated: bool,
    players: Vec<String>,
    max_retries: Option<u32>,
    #[serde(default)]
    refuse_narration: Vec<String>,
    #[serde(default)]
    refuse_speech: Vec<String>,
    #[serde(default)]
    roster: Vec<RosterNames>,
    #[serde(default)]
    cards: HashMap<String, Cards>,
    events: Vec<Event>,
    steps: Vec<Value>,
}

#[derive(Deserialize)]
struct Cards {
    text_ru: Option<String>,
    choices: indexmap::IndexMap<String, Option<String>>,
}

/// A stand-in engine: every reader reads the same log, up to what the script has released.
struct Log {
    events: Vec<Event>,
    released: AtomicUsize,
    cursors: Mutex<HashMap<String, usize>>,
    mentions: Mutex<Vec<Vec<String>>>,
}

impl TableEngine for Log {
    fn new_events<'a>(
        &'a self,
        _viewer: &'a str,
        reader: &'a str,
    ) -> EngineFuture<'a, Result<Vec<Event>, String>> {
        let released = self.released.load(Ordering::SeqCst);
        let mut cursors = self.cursors.lock().expect("cursors");
        let from = cursors.insert(reader.into(), released).unwrap_or(0);
        let events = self.events[from.min(released)..released].to_vec();
        Box::pin(async move { Ok(events) })
    }

    fn request<'a>(
        &'a self,
        _viewer: &'a str,
        command: Command,
    ) -> EngineFuture<'a, Result<Response, String>> {
        let Command::Mention { npcs } = command else {
            return Box::pin(async { Err("the stand-in engine takes mentions only".into()) });
        };
        let refused = npcs.iter().any(|n| n.starts_with('x'));
        self.mentions.lock().expect("mentions").push(npcs);
        let head = self.log_head();
        let answer = if refused {
            json!({"v": 1, "id": "m", "ok": false, "error": {"code": "unknown_creature", "message": "nobody by that name", "retryable": false}, "events": [], "awaiting": {"kind": "none"}, "log_head": head})
        } else {
            json!({"v": 1, "id": "m", "ok": true, "events": [], "awaiting": {"kind": "none"}, "log_head": head})
        };
        Box::pin(async move { serde_json::from_value(answer).map_err(|e| e.to_string()) })
    }

    fn log_head(&self) -> u64 {
        self.released.load(Ordering::SeqCst) as u64
    }
}

/// A guard that refuses a line naming any of `words`.
fn guard(words: Vec<String>) -> TextGuard {
    Box::new(move |text: &str| {
        words
            .iter()
            .find(|w| text.contains(w.as_str()))
            .map(|w| format!("it names {w}"))
    })
}

pub fn run() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).expect("stdin");
    let scripts: Vec<Script> = serde_json::from_str(&input).expect("scripts");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    let out: Vec<Value> = scripts
        .into_iter()
        .map(|s| runtime.block_on(play(s)))
        .collect();
    println!("{}", serde_json::to_string(&out).expect("json"));
}

fn text(step: &Value, key: &str) -> String {
    step[key].as_str().unwrap_or_default().to_string()
}

fn outcome(o: Result<ToolOutcome, String>) -> Value {
    match o {
        Ok(o) => serde_json::to_value(o).expect("outcome"),
        Err(e) => json!({"error": e}),
    }
}

async fn play(script: Script) -> Value {
    let engine = Arc::new(Log {
        events: script.events,
        released: AtomicUsize::new(0),
        cursors: Mutex::new(HashMap::new()),
        mentions: Mutex::new(Vec::new()),
    });
    let mut options = TableOptions::new(
        engine.clone(),
        script.human.clone().map(Handle),
        script.players.into_iter().map(Handle).collect(),
    );
    options.seated = script.seated;
    options.record_inputs = true;
    options.max_retries = script.max_retries;
    options.narration_guard = Some(guard(script.refuse_narration));
    options.speech_guard = Some(guard(script.refuse_speech));
    options.names = Some(SeatNames::new(script.lang, [], Default::default()));
    options.cards = script
        .cards
        .into_iter()
        .map(|(id, c)| {
            let card = CardRu {
                text_ru: c.text_ru,
                choices: c.choices,
            };
            (id, card)
        })
        .collect();
    options.clock = Some(Box::new(String::new));
    let (game, mut emits) = GameState::new(options);
    game.with(|s| s.roster = script.roster);
    let ui = Ui(script.lang);
    let mut results = Vec::new();
    for step in &script.steps {
        let result = match step["op"].as_str().unwrap_or_default() {
            "release" => {
                let n = step["n"].as_u64().unwrap_or(0) as usize;
                engine
                    .released
                    .store(n.min(engine.events.len()), Ordering::SeqCst);
                Value::Null
            }
            "narrate" => outcome(game.narrate(&text(step, "text"), step["to"].as_str()).await),
            "ask" => outcome(game.ask_human(&text(step, "text")).await),
            "speak" => outcome(
                game.speak(
                    &text(step, "from"),
                    &text(step, "text"),
                    step["to"].as_str(),
                    step["once"].as_bool().unwrap_or(false),
                )
                .await,
            ),
            "declare" => outcome(game.declare(&text(step, "from"), &text(step, "text")).await),
            "note" => {
                let o = game.with(|s| {
                    s.note(
                        &text(step, "player"),
                        &text(step, "kind"),
                        &text(step, "text"),
                    )
                });
                outcome(Ok(o))
            }
            "remember" => outcome(Ok(game.with(|s| s.remember(&text(step, "text"))))),
            "collect" => {
                game.with(|s| s.collect());
                Value::Null
            }
            "commit" => match game.commit().await {
                Ok(()) => Value::Null,
                Err(e) => json!({"error": e}),
            },
            "begin_talk" => {
                game.with(|s| s.begin_talk());
                Value::Null
            }
            "talk" => {
                let t = game.with(|s| s.talk_so_far());
                json!({"spoke": t.spoke, "declared": t.declared, "shown": t.first_line_ms.is_some()})
            }
            "take_narrations" => json!(game.with(|s| s.take_narrations())),
            "take_addresses" => {
                let a = game.with(|s| s.take_addresses());
                json!(
                    a.iter()
                        .map(|a| json!({"from": a.from, "to": a.to}))
                        .collect::<Vec<_>>()
                )
            }
            "flush" => match game.flush().await {
                Ok(()) => Value::Null,
                Err(e) => json!({"error": e}),
            },
            "flush_limit" => {
                game.with(|s| s.flush_limit = step["seq"].as_u64());
                Value::Null
            }
            "hold" => {
                let kind = step["kind"].as_str().map(str::to_string);
                game.with(|s| {
                    s.hold = kind.map(|k| {
                        Arc::new(move |e: &Event| kind_of(e) == k) as nat20_table::state::HoldFn
                    });
                });
                Value::Null
            }
            "retry" => {
                game.with(|s| s.retry(&text(step, "seat"), &text(step, "why")));
                Value::Null
            }
            "spend" => {
                game.with(|s| s.spend(&text(step, "seat")));
                Value::Null
            }
            "reset" => {
                game.with(|s| s.reset_retries(&text(step, "seat")));
                Value::Null
            }
            "exhausted" => json!(game.with(|s| s.exhausted(&text(step, "seat")))),
            "observe" => {
                let awaiting: Awaiting =
                    serde_json::from_value(step["awaiting"].clone()).expect("awaiting");
                game.with(|s| s.awaiting = awaiting);
                Value::Null
            }
            "show" => {
                let event: TableEvent =
                    serde_json::from_value(step["event"].clone()).expect("table event");
                let typed = step["typed"].as_bool().unwrap_or(false);
                game.with(|s| s.show(event, typed));
                Value::Null
            }
            "echo" => {
                let intent: PlayerIntent =
                    serde_json::from_value(step["intent"].clone()).expect("intent");
                json!(game.with(|s| s.echo(&intent, ui)))
            }
            "end" => {
                let stop = serde_json::from_value(step["stop"].clone()).ok();
                game.with(|s| s.end(&text(step, "reason"), stop));
                Value::Null
            }
            "hand" => {
                game.with(|s| {
                    s.log_hand(
                        &text(step, "handle"),
                        &text(step, "word"),
                        &text(step, "said"),
                    )
                });
                Value::Null
            }
            "log" => {
                let kind: RecordKind =
                    serde_json::from_value(step["kind"].clone()).expect("record kind");
                let about = About {
                    cause: serde_json::from_value::<Option<FallbackCause>>(step["cause"].clone())
                        .unwrap_or(None),
                    decision: step["decision"].as_str().map(str::to_string),
                    wake: serde_json::from_value::<Option<DmWake>>(step["wake"].clone())
                        .unwrap_or(None),
                    narrated: step["narrated"].as_bool(),
                };
                let speaker = step["speaker"].as_str().unwrap_or("table").to_string();
                game.with(|s| s.log(kind, &text(step, "text"), &speaker, about));
                Value::Null
            }
            "drain" => json!(game.with(|s| s.drain_inbox(&text(step, "player")))),
            "drain_dm" => json!(game.with(|s| s.drain_dm_inbox())),
            "tell_dm" => {
                game.with(|s| s.tell_dm(&text(step, "line")));
                Value::Null
            }
            "fight_open" => {
                game.with(|s| s.fight_open = step["on"].as_bool().unwrap_or(false));
                Value::Null
            }
            "wake" => {
                let wake =
                    serde_json::from_value::<Option<DmWake>>(step["wake"].clone()).unwrap_or(None);
                game.with(|s| s.dm_wake = wake);
                Value::Null
            }
            "input" => {
                let human = step["human"].as_bool().unwrap_or(false);
                game.with(|s| s.record_input(&text(step, "seat"), &text(step, "text"), human));
                Value::Null
            }
            "guarded" => json!(game.with(|s| s.guarded(&text(step, "text")))),
            "narration_refused" => json!(game.with(|s| s.narration_refused(&text(step, "text")))),
            other => panic!("unknown step {other}"),
        };
        results.push(result);
    }
    let (transcript, fields) = game.with(|s| {
        let transcript: Vec<Value> = s
            .transcript
            .records
            .iter()
            .map(|r| {
                let mut r = serde_json::to_value(r).expect("record");
                r.as_object_mut().expect("object").remove("at");
                r
            })
            .collect();
        let card = s.card_on_seat().map(|c| {
            json!({
                "id": c.id,
                "target": c.target,
                "text": c.text,
                "choices": c.choices.iter().collect::<BTreeMap<_, _>>(),
                "own_move": c.own_move,
            })
        });
        let notes: BTreeMap<&str, Value> = s
            .notes
            .iter()
            .map(|(h, n)| (h.0.as_str(), json!(n)))
            .collect();
        let fields = json!({
            "narrated_to": s.narrated_to,
            "narrated_to_human": s.narrated_to_human,
            "dm_to_human": s.dm_to_human,
            "fight_lines": s.fight_lines,
            "heard": s.heard,
            "recent": s.recent,
            "card": card,
            "question": s.question,
            "ended": s.ended,
            "stop": s.stop,
            "wake_narrated": s.wake_narrated,
            "dm_memory": s.dm_memory,
            "notes": notes,
            "fight_narrations": s.fight_narrations,
        });
        (transcript, fields)
    });
    drop(game);
    let (mut lines, mut inputs, mut seat) = (Vec::new(), Vec::new(), Vec::new());
    while let Ok(emit) = emits.try_recv() {
        match emit {
            Emit::Transcript(line) => {
                let mut r: Value = serde_json::from_str(&line).expect("line");
                r.as_object_mut().expect("object").remove("at");
                lines.push(r);
            }
            Emit::Input(line) => inputs.push(serde_json::from_str::<Value>(&line).expect("input")),
            // Through JSON text, as the seat sends it, so an `f32` reads as it is written.
            Emit::Show(event) => seat.push(
                serde_json::from_str(&serde_json::to_string(&event).expect("event"))
                    .expect("event"),
            ),
            Emit::Unnarrated => seat.push(json!("unnarrated")),
            Emit::Barrier(barrier) => barrier.reached(),
        }
    }
    assert_eq!(
        lines, transcript,
        "the outbox carries the transcript in order"
    );
    let mentions = engine.mentions.lock().expect("mentions").clone();
    json!({
        "results": results,
        "transcript": transcript,
        "inputs": inputs,
        "seat": seat,
        "mentions": mentions,
        "state": fields,
    })
}

/// An event's `kind`, as the wire names it.
fn kind_of(event: &Event) -> String {
    serde_json::to_value(event)
        .ok()
        .and_then(|v| v["kind"].as_str().map(str::to_string))
        .unwrap_or_default()
}
