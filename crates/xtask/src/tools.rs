// DEPRECATED(CON-56): drop; the TS parity test it serves goes with the TS table, and byte-equal
// output with it (N02 dropped by Stas, 2026-12-11).
//! `cargo run -p xtask -- tools < games.json`: plays agent tool calls on `nat20_table::tools` over
//! the engine in process, for `game/test/tools-parity.test.ts` (CON-53). A game names a pack, a
//! seed, the run's language, the human, the AI players and the run's scene passes, and lists the
//! calls the TS walk made, each with its seat, wake and arguments. The calls are played in order
//! as written; the output is, per game, each call's answer, the requests the engine got (their ids
//! left out), the transcript (its time left out), the input records, what the seat was shown, who
//! was heard on a bark floor and the scenes passed over.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use nat20_api_contract::{Command, Handle, Request, Response};
use nat20_seat_contract::Language;
use nat20_table::engine::{EngineLog, GameEngine};
use nat20_table::pack::adventure::StatBlock;
use nat20_table::seat_lines::SeatNames;
use nat20_table::state::{Emit, GameState, RoadStep, TableEngine, TableOptions, ToolOutcome};
use nat20_table::tools::{
    CardWords, DmTools, FightTerms, OwnMoveSpec, PlayerTools, ReactionFloor, ScenePasses,
    SurrenderTerms, TextSceneTerms, TurnState,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Game {
    pack: PathBuf,
    seed: u32,
    lang: Language,
    human: Option<String>,
    players: Vec<String>,
    passes: Option<Passes>,
    ops: Vec<Op>,
}

#[derive(Deserialize)]
struct Passes {
    instead: HashMap<String, String>,
    finale: Option<String>,
    rests: HashSet<String>,
    stat_blocks: Vec<StatBlock>,
    text_scenes: HashMap<String, TextScene>,
}

#[derive(Deserialize)]
struct TextScene {
    here: Vec<String>,
    later: Vec<String>,
    on_end: Vec<Value>,
    names: HashMap<String, String>,
}

#[derive(Deserialize)]
struct Op {
    seat: String,
    mode: Option<String>,
    floor: Option<u32>,
    tool: String,
    args: Vec<Value>,
}

pub fn run() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).expect("stdin");
    let games: Vec<Game> = serde_json::from_str(&input).expect("games");
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    let out: Vec<Value> = games
        .into_iter()
        .map(|g| runtime.block_on(play(g)))
        .collect();
    println!("{}", serde_json::to_string(&out).expect("json"));
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn opt(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str).map(str::to_string)
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

fn outcome(o: Result<ToolOutcome, String>) -> Value {
    match o {
        Ok(o) => serde_json::to_value(o).expect("outcome"),
        Err(e) => json!({"error": e}),
    }
}

fn terms(v: &Value) -> FightTerms {
    FightTerms {
        surprised: opt(v.get("surprised")),
        surrender: v.get("surrender").map(|s| SurrenderTerms {
            creatures: strings(&s["creatures"]),
            standing_at_most: s.get("standing_at_most").cloned(),
            hp_fraction_at_most: s.get("hp_fraction_at_most").and_then(Value::as_f64),
            leader_down: opt(s.get("leader_down")),
        }),
        flee: v["flee"].as_bool().unwrap_or(false),
    }
}

/// The tools of one game: the DM's, and each seat's in each wake.
struct Tools {
    game: Arc<GameState>,
    dm: DmTools,
    players: HashMap<String, PlayerTools>,
    floors: HashMap<u32, Arc<ReactionFloor>>,
    heard: Arc<Mutex<Vec<String>>>,
}

impl Tools {
    fn player(&mut self, op: &Op) -> &PlayerTools {
        let mode = op.mode.as_deref().unwrap_or("play");
        let floor = op.floor.unwrap_or(0);
        let key = format!("{}/{mode}/{floor}", op.seat);
        if !self.players.contains_key(&key) {
            let game = self.game.clone();
            let tools = match mode {
                "hand" => PlayerTools::hand(&op.seat, game),
                "bark" => {
                    let heard = self.heard.clone();
                    let floor = self
                        .floors
                        .entry(floor)
                        .or_insert_with(|| {
                            Arc::new(ReactionFloor::new(move |h: &Handle| {
                                heard.lock().expect("heard").push(h.0.clone())
                            }))
                        })
                        .clone();
                    PlayerTools::bark(&op.seat, game, floor)
                }
                _ => PlayerTools::new(&op.seat, game),
            };
            self.players.insert(key.clone(), tools);
        }
        &self.players[&key]
    }

    async fn call(&mut self, op: &Op, engine: &GameEngine) -> Value {
        let a = &op.args;
        let arg = |i: usize| a.get(i).cloned().unwrap_or(Value::Null);
        match op.seat.as_str() {
            "engine" => {
                let command: Command = serde_json::from_value(arg(1)).expect("command");
                let r = engine.request(&s(&arg(0)), command).await;
                return json!({"ok": r.map(|r| r.ok).unwrap_or(false)});
            }
            "table" => {
                return match op.tool.as_str() {
                    "scout_offered" => {
                        let on = arg(0).as_bool().unwrap_or(false);
                        self.game.with(|s| s.scout_offered = on);
                        Value::Null
                    }
                    "surrender_words" => {
                        self.game.with(|s| {
                            if let Some(offer) = s.surrender.as_mut() {
                                offer.words = true;
                            }
                        });
                        Value::Null
                    }
                    "reset" => {
                        let seat = s(&arg(0));
                        self.game.with(|t| t.reset_retries(&seat));
                        Value::Null
                    }
                    "fields" => {
                        let mut fields = self.game.with(|s| {
                            let mut grants: Vec<&str> = s.grants.iter().map(|h| h.0.as_str()).collect();
                            grants.sort_unstable();
                            json!({
                                "grants": grants,
                                "surrender": s.surrender.as_ref().map(|o| json!({"handles": o.handles, "words": o.words})),
                                "road": s.road.map(|step| json!({"step": step})),
                                "acted": s.acted,
                                "awaiting": nat20_table::tools::value(&s.awaiting),
                            })
                        });
                        fields["picked"] = json!(self.dm.picked());
                        fields["last_line"] = json!(self.dm.last_line());
                        fields["own_move_made"] = json!(self.dm.own_move_made());
                        fields["card_answer"] = json!(self.dm.card_answer());
                        fields
                    }
                    other => panic!("unknown table op {other}"),
                };
            }
            "dm" => return self.dm_call(op).await,
            _ => {}
        }
        let p = self.player(op);
        let o = match op.tool.as_str() {
            "my_sheet" => p.my_sheet().await,
            "look" => p.look().await,
            "legal_actions" => p.legal_actions(None).await,
            "turn_state" => {
                return json!(match p.turn_state() {
                    TurnState::Open => "open",
                    TurnState::Reaction => "reaction",
                    TurnState::Over => "over",
                });
            }
            "submit_decision" => p.submit_decision(&arg(0)).await,
            "move" => p.move_to(&arg(0)).await,
            "end_turn" => p.end_turn().await,
            "react" => p.react(arg(0).as_i64()).await,
            "say" => p.say(&s(&arg(0)), opt(a.get(1)).as_deref()).await,
            "note" => Ok(p.note(&s(&arg(0)), &s(&arg(1)))),
            "travel" => p.travel(&arg(0), opt(a.get(1)).as_deref()).await,
            "rest_night" => p.rest_night(&arg(0)).await,
            "scout" => p.scout().await,
            "choose_card" => p.choose_card(&s(&arg(0))).await,
            "own_move" => p.own_move(&s(&arg(0))).await,
            "take_own_move" => {
                return p
                    .take_own_move()
                    .map(|w| json!({"words": w.words, "chose": w.chose}))
                    .unwrap_or(Value::Null);
            }
            "level_up" => p.level_up().await,
            "answer_level_up" => p.answer_level_up(&strings(&arg(0))).await,
            "own_moves_fell" => {
                let n = arg(0).as_u64().unwrap_or(0) as u32;
                p.own_moves_fell
                    .store(n, std::sync::atomic::Ordering::SeqCst);
                return Value::Null;
            }
            "end" => {
                p.end();
                return Value::Null;
            }
            other => panic!("unknown player tool {other}"),
        };
        outcome(o)
    }

    async fn dm_call(&self, op: &Op) -> Value {
        let a = &op.args;
        let arg = |i: usize| a.get(i).cloned().unwrap_or(Value::Null);
        let dm = &self.dm;
        let o = match op.tool.as_str() {
            "get_state" => dm.get_state().await,
            "get_sheet" => dm.get_sheet(&s(&arg(0))).await,
            "load_scene" => {
                let party = arg(1).as_array().map(|_| strings(&arg(1)));
                dm.load_scene(&s(&arg(0)), party.as_deref()).await
            }
            "start_combat" => dm.start_combat(&s(&arg(0))).await,
            "end_combat" => dm.end_combat(&s(&arg(0))).await,
            "offer_surrender" => dm.offer_surrender(&strings(&arg(0))).await,
            "place_creature" => {
                let at = arg(2);
                dm.place_creature(
                    &s(&arg(0)),
                    &s(&arg(1)),
                    at["place"].as_str(),
                    at["near"].as_str(),
                    arg(3).as_str(),
                    arg(4).as_str(),
                )
                .await
            }
            "pass_time" => dm.pass_time(&arg(0)).await,
            "pick_card" => dm.pick_card(&s(&arg(0)), &s(&arg(1))).await,
            "give" => dm.give(&s(&arg(0)), &s(&arg(1)), &arg(2)).await,
            "steal" => dm.steal(&s(&arg(0)), &s(&arg(1)), &arg(2)).await,
            "loot" => dm.loot(&s(&arg(0)), &s(&arg(1))).await,
            "start_fight" => dm.start_fight(&strings(&arg(0)), &terms(&arg(1))).await,
            "becomes" => dm.becomes(&s(&arg(0)), &s(&arg(1))).await,
            "spawn" => dm.spawn(&s(&arg(0))).await,
            "request_check" => dm.request_check(&s(&arg(0)), &arg(1)).await,
            "help" => dm.help(&s(&arg(0)), &arg(1)).await,
            "short_rest" => {
                let dice = arg(1);
                let dice = (!dice.is_null()).then_some(&dice);
                dm.short_rest(&strings(&arg(0)), dice).await
            }
            "move" => dm.move_to(&s(&arg(0)), &arg(1)).await,
            "legal_actions" => dm.legal_actions(None).await,
            "submit" => dm.submit(&arg(0)).await,
            "end_turn" => dm.end_turn().await,
            "propose_road" => {
                let step: RoadStep = serde_json::from_value(arg(0)).expect("road step");
                dm.propose_road(step).await
            }
            "grant_action" => Ok(dm.grant_action(&s(&arg(0)))),
            "own_move_or_answer" => {
                let m = arg(1);
                let spec = (!m.is_null()).then(|| OwnMoveSpec {
                    ability: m["ability"].clone(),
                    skill: m["skill"].clone(),
                    dc: m["dc"].clone(),
                    success: s(&m["success"]),
                    failure: opt(m.get("failure")),
                });
                dm.own_move_or_answer(&s(&arg(0)), spec).await
            }
            "narrate" => dm.narrate(&s(&arg(0)), opt(a.get(1)).as_deref()).await,
            "ask_human" => dm.ask_human(&s(&arg(0))).await,
            "remember" => Ok(dm.remember(&s(&arg(0)))),
            "end_adventure" => dm.end_adventure(&s(&arg(0))).await,
            "start_wake" => {
                dm.start_wake();
                return Value::Null;
            }
            "scene_heard" => {
                dm.scene_heard(&s(&arg(0)));
                return Value::Null;
            }
            "card_words" => {
                let w = arg(0);
                dm.set_card_words((!w.is_null()).then(|| CardWords {
                    actor: Handle(s(&w["actor"])),
                    words: s(&w["words"]),
                    answer_only: opt(w.get("answer_only")),
                }));
                return Value::Null;
            }
            other => panic!("unknown DM tool {other}"),
        };
        outcome(o)
    }
}

async fn play(g: Game) -> Value {
    let requests: Arc<Mutex<Vec<Value>>> = Arc::default();
    let written = requests.clone();
    let log: EngineLog = Box::new(move |request: &Request, _: &Response| {
        let mut request = nat20_table::tools::value(request);
        let fields = request.as_object_mut().expect("object");
        fields.remove("v");
        fields.remove("id");
        written.lock().expect("requests").push(request);
    });
    let engine = GameEngine::start_with_log("tools", &g.pack, Some(g.seed), Some(log))
        .await
        .expect("the engine");
    let engine = Arc::new(engine);
    let mut options = TableOptions::new(
        engine.clone(),
        g.human.clone().map(Handle),
        g.players.iter().cloned().map(Handle).collect(),
    );
    options.seated = g.human.is_some();
    options.record_inputs = true;
    options.names = Some(SeatNames::new(g.lang, [], Default::default()));
    options.clock = Some(Box::new(String::new));
    let (game, mut emits) = GameState::new(options);
    let passed: Arc<Mutex<Vec<[String; 2]>>> = Arc::default();
    let passes = g.passes.map(|p| {
        let passed = passed.clone();
        ScenePasses {
            instead: p.instead,
            passed_over: Some(Box::new(move |id: &str, next: &str| {
                passed
                    .lock()
                    .expect("passed")
                    .push([id.into(), next.into()])
            })),
            finale: p.finale,
            current: None,
            rests: p.rests,
            stat_blocks: p.stat_blocks,
            text_scenes: p
                .text_scenes
                .into_iter()
                .map(|(id, t)| {
                    let terms = TextSceneTerms {
                        here: t.here,
                        later: t.later,
                        on_end: t.on_end,
                        names: t.names,
                    };
                    (id, terms)
                })
                .collect(),
        }
    });
    let mut tools = Tools {
        game: game.clone(),
        dm: DmTools::new(game.clone(), passes),
        players: HashMap::new(),
        floors: HashMap::new(),
        heard: Arc::default(),
    };
    let mut results = Vec::new();
    for op in &g.ops {
        results.push(tools.call(op, &engine).await);
    }
    let transcript: Vec<Value> = game.with(|s| {
        s.transcript
            .records
            .iter()
            .map(|r| {
                let mut r = serde_json::to_value(r).expect("record");
                r.as_object_mut().expect("object").remove("at");
                r
            })
            .collect()
    });
    let heard = tools.heard.lock().expect("heard").clone();
    drop(tools);
    drop(game);
    let (mut inputs, mut seat) = (Vec::new(), Vec::new());
    while let Ok(emit) = emits.try_recv() {
        match emit {
            Emit::Transcript(_) => {}
            Emit::Input(line) => inputs.push(serde_json::from_str::<Value>(&line).expect("input")),
            Emit::Show(event) => seat.push(nat20_table::tools::value(&event)),
            Emit::Unnarrated => seat.push(json!("unnarrated")),
            Emit::Barrier(barrier) => barrier.reached(),
        }
    }
    let requests = requests.lock().expect("requests").clone();
    let passed = passed.lock().expect("passed").clone();
    json!({
        "results": results,
        "requests": requests,
        "transcript": transcript,
        "inputs": inputs,
        "seat": seat,
        "heard": heard,
        "passed_over": passed,
    })
}
