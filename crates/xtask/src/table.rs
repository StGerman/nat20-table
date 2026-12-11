//! `cargo run -p xtask -- table <setup.json> <run-dir>`: plays one table with scripted agents and
//! a scripted seat on a seeded engine, as `game/test/loop.test.ts`'s `play` does in TS. It writes
//! the run's files (`transcript.jsonl`, `inputs.jsonl`, `session-log.jsonl`) and what each agent
//! was told (`briefings.json`) to `<run-dir>`, and the run report to stdout.
//! `game/test/loop-parity.test.ts` compares both tables' (CON-54).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use nat20_api_contract::Handle;
use nat20_seat_contract::PlayerIntent;
use nat20_table::agents::{
    BoxFuture, DmAgent, PlayerAgent, PlayerWake, Seat, WakeResult, dm_wake_name,
};
use nat20_table::engine::GameEngine;
use nat20_table::scripted::{
    ScriptedPlayer, ScriptedPlayerPolicy, ScriptedSeat, SeatPolicy, TrailDm, WalkOnDm, YardDm,
};
use nat20_table::state::{GameState, TableOptions, write_out};
use nat20_table::table_loop::{LoopOptions, TableLoop};
use nat20_table::tools::{DmTools, PlayerTools};
use nat20_table::transcript::DmWake;
use serde::Deserialize;
use serde_json::{Value, json};

/// One table to play.
#[derive(Deserialize)]
struct Setup {
    seed: u32,
    /// A scenario pack; the engine's test scenes by default.
    pack: Option<PathBuf>,
    #[serde(default = "bren")]
    human: String,
    scene: String,
    party: Option<Vec<String>>,
    /// The AI players, in seat order.
    players: Vec<Player>,
    #[serde(default)]
    seat: SeatSetup,
    dm: DmSetup,
    #[serde(default)]
    situation: bool,
    #[serde(default = "max_steps")]
    max_steps: u64,
}

fn bren() -> String {
    "bren".into()
}

fn max_steps() -> u64 {
    400
}

#[derive(Deserialize)]
struct Player {
    handle: String,
    #[serde(flatten)]
    policy: ScriptedPlayerPolicy,
}

#[derive(Deserialize, Default)]
struct SeatSetup {
    #[serde(default)]
    answers: Vec<PlayerIntent>,
    #[serde(default)]
    policy: SeatPolicy,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum DmSetup {
    Yard {
        #[serde(default = "yard_fight")]
        encounter: String,
    },
    Trail,
    WalkOn {
        order: Vec<String>,
        #[serde(default)]
        fights: HashMap<String, String>,
        party: Vec<String>,
    },
}

fn yard_fight() -> String {
    "yard_fight".into()
}

pub fn run(setup: &Path, run_dir: &Path, root: &Path) {
    let setup: Setup =
        serde_json::from_str(&std::fs::read_to_string(setup).expect("the setup")).expect("a setup");
    std::fs::create_dir_all(run_dir).expect("the run folder");
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    let report = runtime.block_on(play(setup, run_dir, root));
    println!("{report}");
}

async fn play(setup: Setup, run_dir: &Path, root: &Path) -> String {
    let pack = setup
        .pack
        .unwrap_or_else(|| root.join("crates/nat20-api-server/data"));
    let engine = GameEngine::start("table", &pack, Some(setup.seed))
        .await
        .expect("the engine");
    let handles: Vec<Handle> = setup
        .players
        .iter()
        .map(|p| Handle(p.handle.clone()))
        .collect();
    let mut options = TableOptions::new(
        Arc::new(engine),
        Some(Handle(setup.human.clone())),
        handles.clone(),
    );
    options.seated = true;
    options.record_inputs = true;
    options.clock = Some(Box::new(|| "t".to_string()));
    let (game, emits) = GameState::new(options);
    let seat: Arc<dyn Seat> = Arc::new(ScriptedSeat::new(
        &setup.human,
        setup.seat.answers,
        setup.seat.policy,
        &handles,
    ));
    let writer = tokio::spawn(write_out(
        emits,
        Some(run_dir.join("transcript.jsonl")),
        Some(run_dir.join("inputs.jsonl")),
        Some(seat.clone()),
    ));
    let heard = Heard::default();
    let players: Vec<Arc<dyn PlayerAgent>> = setup
        .players
        .into_iter()
        .map(|p| {
            Arc::new(Told {
                seat: p.handle.clone(),
                agent: ScriptedPlayer::new(&p.handle, p.policy),
                heard: heard.clone(),
            }) as Arc<dyn PlayerAgent>
        })
        .collect();
    let dm: Arc<dyn DmAgent> = match setup.dm {
        DmSetup::Yard { encounter } => Arc::new(Told {
            seat: "dm".into(),
            agent: YardDm { encounter },
            heard: heard.clone(),
        }),
        DmSetup::Trail => Arc::new(Told {
            seat: "dm".into(),
            agent: TrailDm::default(),
            heard: heard.clone(),
        }),
        DmSetup::WalkOn {
            order,
            fights,
            party,
        } => Arc::new(Told {
            seat: "dm".into(),
            agent: WalkOnDm::new(order, fights, party),
            heard: heard.clone(),
        }),
    };
    let mut options = LoopOptions::new(game, dm, players, Some(seat));
    options.situation = setup.situation;
    options.max_steps = setup.max_steps;
    options.run_dir = Some(run_dir.to_path_buf());
    let table = TableLoop::new(options);
    let report = table.run(&setup.scene, setup.party.as_deref()).await;
    // The run is over and its tasks are gone: the writer ends once the table lets go of the
    // game, with the first line it could not write, if any.
    drop(table);
    let written = tokio::time::timeout(std::time::Duration::from_secs(10), writer)
        .await
        .map_err(|_| "the writer did not end after the run".to_string())
        .and_then(|joined| joined.map_err(|e| e.to_string()))
        .and_then(|written| written);
    if let Err(e) = written {
        eprintln!("{e}");
        std::process::exit(1);
    }
    let heard = std::mem::take(&mut *heard.lock().unwrap_or_else(PoisonError::into_inner));
    std::fs::write(
        run_dir.join("briefings.json"),
        serde_json::to_string_pretty(&heard).expect("json"),
    )
    .expect("briefings.json");
    match report {
        Ok(report) => serde_json::to_string(&report).expect("json"),
        Err(e) => {
            eprintln!("the run failed: {e}");
            std::process::exit(1);
        }
    }
}

/// What each agent was told, by seat (`dm` or a player's handle): every wake with its briefing,
/// and every scene summary a player started again from, in the order that agent got them.
type Heard = Arc<Mutex<BTreeMap<String, Vec<Value>>>>;

/// An agent that writes down what it is told, then plays as `agent` does.
struct Told<A> {
    seat: String,
    agent: A,
    heard: Heard,
}

impl<A> Told<A> {
    fn note(&self, entry: Value) {
        self.heard
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(self.seat.clone())
            .or_default()
            .push(entry);
    }
}

impl<A: PlayerAgent> PlayerAgent for Told<A> {
    fn handle(&self) -> &Handle {
        self.agent.handle()
    }
    fn reacts(&self) -> bool {
        self.agent.reacts()
    }
    fn wake<'a>(
        &'a self,
        wake: PlayerWake,
        briefing: &'a str,
        tools: &'a PlayerTools,
    ) -> BoxFuture<'a, WakeResult> {
        self.note(json!({ "wake": wake.name(), "briefing": briefing }));
        self.agent.wake(wake, briefing, tools)
    }
    fn cancel(&self) {
        self.agent.cancel();
    }
    fn new_scene<'a>(&'a self, summary: &'a str) -> BoxFuture<'a, ()> {
        self.note(json!({ "scene": summary }));
        self.agent.new_scene(summary)
    }
    fn close(&self) -> BoxFuture<'_, ()> {
        self.agent.close()
    }
}

impl<A: DmAgent> DmAgent for Told<A> {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        briefing: &'a str,
        tools: &'a DmTools,
    ) -> BoxFuture<'a, WakeResult> {
        self.note(json!({ "wake": dm_wake_name(wake), "briefing": briefing }));
        self.agent.wake(wake, briefing, tools)
    }
    fn new_scene<'a>(&'a self, summary: &'a str) -> BoxFuture<'a, ()> {
        self.agent.new_scene(summary)
    }
    fn close(&self) -> BoxFuture<'_, ()> {
        self.agent.close()
    }
}
