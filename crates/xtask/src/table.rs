// DEPRECATED(CON-56): drop; the TS parity test it serves goes with the TS table, and byte-equal
// output with it (N02 dropped by Stas, 2026-12-11).
//! `cargo run -p xtask -- table <setup.json> <run-dir>`: plays one table with scripted agents and
//! a scripted seat on a seeded engine, as `game/test/loop.test.ts`'s `play` does in TS. It writes
//! the run's files (`transcript.jsonl`, `inputs.jsonl`, `session-log.jsonl`) and what each agent
//! was told (`briefings.json`) to `<run-dir>`, and the run report to stdout.
//! `game/test/loop-parity.test.ts` compares both tables' (CON-54).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use nat20_api_contract::Handle;
use nat20_seat_contract::{PlayerIntent, TableEvent};
use nat20_table::agents::{
    BoxFuture, DmAgent, PlayerAgent, PlayerWake, Seat, WakeResult, dm_wake_name,
};
use nat20_table::engine::GameEngine;
use nat20_table::guards;
use nat20_table::pack::adventure::Adventure;
use nat20_table::pack::read::read_skeleton;
use nat20_table::scripted::{
    CardWordsDm, ChainDm, ProposingDm, RoadDm, RoutDm, ScriptedPlayer, ScriptedPlayerPolicy,
    ScriptedSeat, SeatPolicy, SilentDm, TrailDm, WalkOnDm, YardDm, chain_scenes,
};
use nat20_table::state::{GameState, RoadStep, TableOptions, write_out};
use nat20_table::table_loop::{CampaignLoop, LoopOptions, TableLoop};
use nat20_table::tools::{DmTools, PlayerTools};
use nat20_table::transcript::DmWake;
use serde::Deserialize;
use serde_json::{Value, json};

/// One table to play.
#[derive(Deserialize)]
struct Setup {
    seed: u32,
    /// A scenario pack, from the repo root; the engine's test scenes by default. With a pack the
    /// table checks text with the pack's guards and names the party as the pack's cards do (TS
    /// `guards`, `castParty(...).names`).
    pack: Option<PathBuf>,
    #[serde(default = "bren")]
    human: String,
    /// No human at the table (AGT-40): every character is in `players` and nothing has a seat.
    #[serde(default)]
    no_human: bool,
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
    /// The living world's campaign (AGT-80), as TS `LoopOptions.campaign` takes it.
    campaign: Option<CampaignSetup>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CampaignSetup {
    party: Vec<String>,
    day_limit: Option<i64>,
    #[serde(default)]
    keeps_party: bool,
    start_day: Option<i64>,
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
    /// Lines typed at road cards, one a prompt, before the policy answers them.
    #[serde(default)]
    card_lines: Vec<String>,
    /// Lines typed at the road question, one a prompt, before the policy answers it.
    #[serde(default)]
    road_lines: Vec<String>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum DmSetup {
    Yard {
        #[serde(default = "yard_fight")]
        encounter: String,
    },
    Trail,
    /// TS `chainDm(chainScenes(<pack scenes>), party, checker)`.
    Chain {
        party: Vec<String>,
        checker: String,
    },
    WalkOn {
        order: Vec<String>,
        #[serde(default)]
        fights: HashMap<String, String>,
        party: Vec<String>,
    },
    /// TS `roadDm()`.
    Road,
    /// The road DM that proposes `steps` at each table turn, round and round.
    Propose {
        steps: Vec<RoadStep>,
    },
    /// The road DM that makes a player's words on a card an own move (TS `benchDm`).
    CardWords {
        dc: i64,
        #[serde(default)]
        falls: bool,
    },
    /// TS `new ScriptedDm({})`: does nothing at any wake.
    Silent,
    /// The level-up table test's DM: the fight's bosses flee at once, and `leaves_open` leaves
    /// a level-up open.
    Rout {
        encounter: String,
        leaves_open: Option<String>,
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
    let pack = setup.pack.as_ref().map_or_else(
        || root.join("crates/nat20-api-server/data"),
        |p| root.join(p),
    );
    let engine = Arc::new(
        GameEngine::start("table", &pack, Some(setup.seed))
            .await
            .expect("the engine"),
    );
    let handles: Vec<Handle> = setup
        .players
        .iter()
        .map(|p| Handle(p.handle.clone()))
        .collect();
    let human = (!setup.no_human).then(|| Handle(setup.human.clone()));
    let mut options = TableOptions::new(engine.clone(), human, handles.clone());
    options.seated = !setup.no_human;
    options.record_inputs = true;
    options.clock = Some(Box::new(|| "t".to_string()));
    let mut names = HashMap::new();
    let mut scenes = Vec::new();
    if setup.pack.is_some() {
        let ids = guards::pack_ids(&pack).expect("the pack's ids");
        let rolls = engine.clone();
        options.speech_guard = Some(guards::speech_guard(
            ids.shown.clone(),
            false,
            Some(ids.dm_only.clone()),
        ));
        options.narration_guard = Some(guards::narration_guard(
            ids,
            move |id| {
                rolls
                    .rolls
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .contains(id)
            },
            false,
        ));
        let adventure = read_skeleton(&pack).expect("the pack's skeleton");
        names = party_names(&pack, &adventure);
        scenes = chain_scenes(&adventure.scenes);
    }
    let (game, emits) = GameState::new(options);
    let scripted_seat: Option<Arc<ScriptedSeat>> = (!setup.no_human).then(|| {
        Arc::new(
            ScriptedSeat::new(
                &setup.human,
                setup.seat.answers,
                setup.seat.policy,
                &handles,
            )
            .with_card_lines(setup.seat.card_lines)
            .with_road_lines(setup.seat.road_lines),
        )
    });
    let seat: Option<Arc<dyn Seat>> = scripted_seat.clone().map(|s| s as Arc<dyn Seat>);
    let writer = tokio::spawn(write_out(
        emits,
        Some(run_dir.join("transcript.jsonl")),
        Some(run_dir.join("inputs.jsonl")),
        seat.clone(),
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
        DmSetup::Chain { party, checker } => Arc::new(Told {
            seat: "dm".into(),
            agent: ChainDm::new(scenes, party, &checker),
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
        DmSetup::Road => Arc::new(Told {
            seat: "dm".into(),
            agent: RoadDm,
            heard: heard.clone(),
        }),
        DmSetup::Rout {
            encounter,
            leaves_open,
        } => Arc::new(Told {
            seat: "dm".into(),
            agent: RoutDm {
                game: game.clone(),
                encounter,
                leaves_open,
            },
            heard: heard.clone(),
        }),
        DmSetup::CardWords { dc, falls } => Arc::new(Told {
            seat: "dm".into(),
            agent: CardWordsDm { dc, falls },
            heard: heard.clone(),
        }),
        DmSetup::Propose { steps } => Arc::new(Told {
            seat: "dm".into(),
            agent: ProposingDm {
                steps,
                turns: std::sync::atomic::AtomicUsize::new(0),
            },
            heard: heard.clone(),
        }),
        DmSetup::Silent => Arc::new(Told {
            seat: "dm".into(),
            agent: SilentDm,
            heard: heard.clone(),
        }),
    };
    let mut options = LoopOptions::new(game, dm, players, seat);
    options.situation = setup.situation;
    options.names = names;
    options.max_steps = setup.max_steps;
    options.run_dir = Some(run_dir.to_path_buf());
    options.campaign = setup.campaign.map(|c| CampaignLoop {
        party: c.party.into_iter().map(Handle).collect(),
        day_limit: c.day_limit,
        on_night: None,
        keeps_party: c.keeps_party,
        start_day: c.start_day,
    });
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
    // The title of every list of options the seat was shown, in order.
    let lists: Vec<Option<String>> = scripted_seat
        .map(|seat| seat.shown())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|e| match e {
            TableEvent::Options { title, .. } => Some(title),
            _ => None,
        })
        .collect();
    std::fs::write(
        run_dir.join("seat-lists.json"),
        serde_json::to_string(&lists).expect("json"),
    )
    .expect("seat-lists.json");
    match report {
        Ok(report) => serde_json::to_string(&report).expect("json"),
        Err(e) => {
            eprintln!("the run failed: {e}");
            std::process::exit(1);
        }
    }
}

/// Each party member's names (TS `castParty(...).names`): the handle, the name the card's first
/// heading gives (TS `cardName`), then the pack's own, each once.
fn party_names(pack: &Path, adventure: &Adventure) -> HashMap<Handle, Vec<String>> {
    adventure
        .party
        .iter()
        .map(|p| {
            let card = p
                .card
                .as_ref()
                .and_then(|c| std::fs::read_to_string(pack.join(c)).ok())
                .unwrap_or_default();
            let heading = card
                .lines()
                .find_map(|l| {
                    l.strip_prefix('#')
                        .filter(|r| r.starts_with(char::is_whitespace))
                })
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .unwrap_or(&p.handle)
                .to_string();
            let mut names = vec![p.handle.clone()];
            for n in std::iter::once(heading).chain(p.names.clone().unwrap_or_default()) {
                if !names.contains(&n) {
                    names.push(n);
                }
            }
            (Handle(p.handle.clone()), names)
        })
        .collect()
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
        tools: &'a Arc<PlayerTools>,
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
        tools: &'a Arc<DmTools>,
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
