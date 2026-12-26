//! The driven turn with nobody's model at the table (AGT-199, exit row 10): scripted seats and a
//! scripted Narrator on `word_yard`, brought where a test needs it by the requests the contract
//! fixture `compelled.jsonl` recorded.

use super::*;
use crate::agents::{BoxFuture, DmAgent, PlayerAgent, PlayerWake, Seat, WakeResult};
use crate::engine::GameEngine;
use crate::hold_lines::RESIST;
use crate::scripted::{ScriptedSeat, SeatPolicy};
use crate::state::TableOptions;
use crate::tools::{DmTools, DriveStep, PlayerTools};
use nat20_seat_contract::{HumanPrompt, PlayerIntent};

const FIXTURE: &str = include_str!("../../../../contract/fixtures/compelled.jsonl");

/// A Narrator who plays a body by `steps`, one a wake's turn at `drive`, and tells every
/// narration in one sentence. Keeps what it was told.
#[derive(Default)]
struct Drives {
    steps: Mutex<Vec<Vec<DriveStep>>>,
    drive: Mutex<Vec<String>>,
    narrate: Mutex<Vec<String>>,
}

impl Drives {
    fn with(steps: Vec<Vec<DriveStep>>) -> Arc<Self> {
        Arc::new(Drives {
            steps: Mutex::new(steps),
            ..Drives::default()
        })
    }

    fn told(&self) -> Vec<String> {
        self.narrate.lock().unwrap().clone()
    }

    fn driven(&self) -> Vec<String> {
        self.drive.lock().unwrap().clone()
    }
}

impl DmAgent for Drives {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            match wake {
                DmWake::Drive => {
                    self.drive.lock().unwrap().push(render(briefing));
                    let steps = {
                        let mut wakes = self.steps.lock().unwrap();
                        if wakes.is_empty() {
                            Vec::new()
                        } else {
                            wakes.remove(0)
                        }
                    };
                    for step in &steps {
                        let refused = tools.narrate("Too soon.", None).await?;
                        assert!(!refused.ok, "told in the middle of a driven turn");
                        if tools.drive(step).await?.1 {
                            break;
                        }
                    }
                }
                DmWake::Narrate => {
                    self.narrate.lock().unwrap().push(render(briefing));
                    tools.narrate("The yard moves on.", None).await?;
                }
                _ => {}
            }
            Ok(None)
        })
    }
}

/// An AI player nobody may wake: the table acts for a held seat with no model call.
struct Unwoken(Handle);

impl PlayerAgent for Unwoken {
    fn handle(&self) -> &Handle {
        &self.0
    }

    fn wake<'a>(
        &'a self,
        wake: PlayerWake,
        _briefing: &'a [BriefingLine],
        _tools: &'a Arc<PlayerTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move { panic!("{} was woken: {wake:?}", self.0.0) })
    }
}

/// The yard after the fixture's requests from `first` to `last`, Bren the human's with `answers`
/// ready, or an AI player's without.
async fn yard(
    seed: u32,
    (first, last): (u32, u32),
    dm: Arc<Drives>,
    answers: Option<Vec<PlayerIntent>>,
) -> (Arc<TableLoop>, Option<Arc<ScriptedSeat>>) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
    let engine = GameEngine::start("table", &dir, Some(seed))
        .await
        .expect("the engine");
    let bren = Handle("bren".into());
    let mut ais: Vec<Handle> = ["maren", "ilsa"].map(|h| Handle(h.into())).to_vec();
    let seat = answers.map(|a| Arc::new(ScriptedSeat::new("bren", a, SeatPolicy::Pass, &[])));
    if seat.is_none() {
        ais.push(bren.clone());
    }
    let human = seat.as_ref().map(|_| bren);
    let mut options = TableOptions::new(Arc::new(engine), human, ais.clone());
    options.seated = seat.is_some();
    let (game, emits) = GameState::new(options);
    let shows = seat.clone().map(|s| s as Arc<dyn Seat>);
    tokio::spawn(crate::state::write_out(emits, None, None, shows.clone()));
    let agents = ais
        .into_iter()
        .map(|h| Arc::new(Unwoken(h)) as Arc<dyn PlayerAgent>)
        .collect();
    let table = TableLoop::new(LoopOptions::new(game, dm, agents, shows));
    for line in FIXTURE.lines() {
        let line: Value = serde_json::from_str(line).expect("a fixture line");
        let mut request = line["request"].clone();
        let id = request["id"].as_str().unwrap_or_default().to_owned();
        let n: u32 = id.trim_start_matches("cp-").parse().expect("a number");
        if !(first..=last).contains(&n) || line["response"]["ok"] == false {
            continue;
        }
        let viewer = request["viewer"].as_str().unwrap_or("dm").to_owned();
        let fields = request.as_object_mut().expect("a request");
        for key in ["id", "v", "viewer"] {
            fields.remove(key);
        }
        let answer = table.observed(&viewer, request).await.expect("an answer");
        assert!(answer.ok, "{id}: {answer:?}");
    }
    assert!(table.is_turn_of(&Handle("bren".into())), "Bren's turn");
    (table, seat)
}

/// Plays until Bren's turn is over, and gives what the log says since.
async fn play_the_turn(table: &Arc<TableLoop>) -> Vec<Event> {
    let (bren, since) = (Handle("bren".into()), table.log_head());
    for _ in 0..12 {
        if table.turn_over(&bren, since).await.expect("the log") {
            return table.events_since(since).await.expect("the log");
        }
        let awaiting = table.awaiting();
        table.answer_engine(awaiting).await.expect("a step");
    }
    panic!("Bren's turn never ended: {:?}", table.awaiting());
}

fn walk_away() -> DriveStep {
    DriveStep {
        walk: Some(json!({"kind": "point", "point": {"x_ft": -20.0, "y_ft": 0.0, "z_ft": 0.0}})),
        end_turn: true,
        ..DriveStep::default()
    }
}

fn did(events: &[Event], option: &str) -> usize {
    let is = |e: &&Event| matches!(&e.kind, EventKind::Action { option_id, .. } if option_id.0 == option);
    events.iter().filter(is).count()
}

fn shown(seat: &ScriptedSeat) -> String {
    let lines: Vec<String> = seat.shown().iter().map(|e| json!(e).to_string()).collect();
    lines.join("\n")
}

/// The human says something instead of pressing: it is the try all the same. It fails, the
/// Narrator walks the body off, a friend's chance to strike it breaks in and is let pass, and the
/// turn is told once, when it is over.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_try_gives_the_body_to_the_narrator_until_the_turn_ends() {
    let dm = Drives::with(vec![vec![walk_away()]]);
    let words = PlayerIntent::Text {
        text: "No! I hold on to the gate!".into(),
        suggestion: None,
    };
    let (table, seat) = yard(590, (2, 21), dm.clone(), Some(vec![words])).await;
    // The Narrator has told all that led here.
    table.new_events("dm", "brief").await.expect("the log");
    let events = play_the_turn(&table).await;
    let seat = seat.expect("a seat");
    assert_eq!(did(&events, RESIST), 1);
    assert_eq!(
        dm.driven().len(),
        1,
        "one wake, and none after the reaction"
    );
    let brief = &dm.driven()[0];
    assert!(brief.contains("Carry your sword home to Hollin"), "{brief}");
    assert!(!brief.contains("melee_attack"), "{brief}");
    let walked = |e: &Event| matches!(&e.kind, EventKind::Moved { actor, .. } if actor.0 == "bren");
    assert!(events.iter().any(walked));
    let told: Vec<String> = dm.told();
    let told: Vec<&String> = told
        .iter()
        .filter(|t| t.contains("not bren's own"))
        .collect();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].contains("Never say what bren thinks"));
    let shown = shown(&seat);
    assert!(shown.contains("Try to break free"), "{shown}");
    assert!(shown.contains("another try"), "{shown}");
    assert_eq!(seat.prompts(), [HumanPrompt::CombatTurn {}], "asked once");
    assert_eq!(table.table(|s| s.fallbacks), 0);
}

/// A Narrator with nothing to say, or one who twice names what the body can't do: it stands
/// still, the turn ends, and the seat still hears whose the turn was (design §9).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_body_nobody_plays_stands_still() {
    let nonsense = || DriveStep {
        decision: Some(json!({"option_id": "cast/fireball/3"})),
        ..DriveStep::default()
    };
    for steps in [vec![], vec![vec![nonsense(), nonsense(), walk_away()]]] {
        let dm = Drives::with(steps);
        let (table, seat) = yard(590, (2, 21), dm.clone(), Some(vec![])).await;
        let events = play_the_turn(&table).await;
        assert_eq!(dm.driven().len(), 1);
        let moved =
            |e: &Event| matches!(&e.kind, EventKind::Moved { actor, .. } if actor.0 == "bren");
        assert!(!events.iter().any(moved));
        assert_eq!(table.table(|s| s.fallbacks), 1);
        let shown = shown(&seat.expect("a seat"));
        assert!(shown.contains("another try"), "{shown}");
    }
}

/// An AI player's try is the table's to press: its model is never woken.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ai_seats_try_costs_no_model_call() {
    let dm = Drives::with(vec![vec![walk_away()]]);
    let (table, _) = yard(590, (2, 21), dm.clone(), None).await;
    let events = play_the_turn(&table).await;
    assert_eq!(did(&events, RESIST), 1);
    assert_eq!(dm.driven().len(), 1);
    let turns = table.driven_turns().expect("a driven turn");
    let bren = turns.seats.iter().find(|s| s.handle.0 == "bren");
    let bren = bren.expect("Bren's count");
    assert_eq!(
        (bren.turns, bren.bound_turns),
        (0, 2),
        "Command's, then this one"
    );
    assert!(!turns.no_attack && !turns.human_lost_many);
}

/// Command's word leaves nothing to choose: the table has the body obey, and the Narrator is
/// woken only to tell it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_one_word_order_needs_nobody_to_choose() {
    let dm = Drives::with(vec![]);
    let (table, seat) = yard(590, (2, 8), dm.clone(), Some(vec![])).await;
    let events = play_the_turn(&table).await;
    assert_eq!(did(&events, "drop"), 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e.kind, EventKind::ItemDropped { .. }))
    );
    assert!(dm.driven().is_empty());
    let told: Vec<String> = dm.told();
    let told: Vec<&String> = told.iter().filter(|t| t.contains("one word")).collect();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        seat.expect("a seat").prompts().is_empty(),
        "nothing to press"
    );
    assert_eq!(table.table(|s| s.fallbacks), 0);
}

/// The save holds: the whole turn is the human's own, and nobody plays the body.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_try_that_works_gives_the_turn_back() {
    let dm = Drives::with(vec![]);
    let (table, seat) = yard(590, (2, 37), dm.clone(), Some(vec![])).await;
    let events = play_the_turn(&table).await;
    assert_eq!(did(&events, RESIST), 1);
    assert!(dm.driven().is_empty());
    let seat = seat.expect("a seat");
    let shown = shown(&seat);
    assert!(shown.contains("breaks free"), "{shown}");
    assert_eq!(seat.prompts().len(), 2, "the try, then the turn");
}

/// The course is run: the hold ends in the middle of the turn, what the body did is told, and the
/// rest is the human's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_course_that_is_run_gives_the_rest_of_the_turn_back() {
    let done = DriveStep {
        let_go: Some("completed".into()),
        ..DriveStep::default()
    };
    let dm = Drives::with(vec![vec![done]]);
    let (table, seat) = yard(6, (43, 51), dm.clone(), Some(vec![])).await;
    let events = play_the_turn(&table).await;
    let freed = |e: &Event| {
        matches!(
            &e.kind,
            EventKind::EffectEnded {
                reason: Some(_),
                ..
            }
        )
    };
    assert!(events.iter().any(freed));
    assert_eq!(dm.driven().len(), 1);
    assert_eq!(
        seat.expect("a seat").prompts().len(),
        2,
        "the try, then the rest"
    );
}

/// A step may free the body it moves, by a blow it provokes. Its driver asked for the turn to end
/// with it, but the rest of the turn is the hero's own by then.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_that_frees_the_body_does_not_end_its_turn() {
    let (table, _seat) = yard(590, (2, 37), Drives::with(vec![]), Some(vec![])).await;
    let bren = Handle("bren".into());
    let prompt = json!(table.awaiting())["prompt_id"].clone();
    let resist = json!({"cmd": "submit", "actor": bren, "prompt_id": prompt, "option_id": RESIST});
    assert!(table.observed("bren", resist).await.expect("the try").ok);
    table.dm_tools.set_driving(Some(&bren));
    let ends = DriveStep {
        end_turn: true,
        ..DriveStep::default()
    };
    let (said, over) = table.dm_tools.drive(&ends).await.expect("a step");
    assert!(over && said.text.contains("theirs"), "{}", said.text);
    assert!(table.is_turn_of(&bren), "the rest of the turn is his");
}
