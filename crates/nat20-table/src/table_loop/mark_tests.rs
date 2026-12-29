//! A told illusion with nobody's model at the table (AGT-209, exit row E4): Kit casts Minor
//! Illusion in a yard with three wolves, a scripted Narrator does what its wake asks, and the
//! human's map shows the sound, who heeds it and where each came from.

use super::*;
use crate::agents::{BoxFuture, DmAgent, Seat, WakeResult};
use crate::engine::GameEngine;
use crate::scripted::{ScriptedSeat, SeatPolicy};
use crate::state::TableOptions;
use crate::tools::DmTools;
use nat20_seat_contract::SeatMark;

const WOLVES: [&str; 3] = ["wolf_1", "wolf_2", "wolf_3"];

/// What the wake after a cast that can carry a mark says, and no other wake.
const NO_PLACE: &str = "kit's Minor Illusion lasts and has no place yet";

/// A Narrator who lays the squeal and sends the wolves to it when its wake says that a cast has
/// no place, unless it is `deaf`. Keeps what it was told.
#[derive(Default)]
struct Lays {
    deaf: bool,
    briefings: Mutex<Vec<String>>,
}

impl Lays {
    fn told(&self) -> String {
        let told = self.briefings.lock().unwrap();
        told.last().cloned().unwrap_or_default()
    }
}

impl DmAgent for Lays {
    fn wake<'a>(
        &'a self,
        _wake: DmWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            let told = render(briefing);
            let lay = told.contains(NO_PLACE) && !self.deaf;
            self.briefings.lock().unwrap().push(told);
            if lay {
                let squeal = json!({
                    "by": "kit", "mark": "squeal", "name": "a hare's squeal", "kind": "sound",
                    "near": "kennel", "toward": "hedge_gap", "ft": 10
                });
                let laid = tools.lay_mark(&squeal).await?;
                assert!(laid.ok, "{}", laid.text);
                let wolves = WOLVES.map(String::from);
                let heard = tools.heed_mark("squeal", &wolves, &wolves).await?;
                assert!(heard.ok, "{}", heard.text);
                let there = format!("at it now: {}", WOLVES.join(", "));
                assert!(heard.text.contains(&there), "{}", heard.text);
            }
            tools
                .narrate("Something squeals by the hedge.", None)
                .await?;
            Ok(None)
        })
    }
}

/// The yard, with Kit an AI player's and Bren the human's.
async fn yard(dm: Arc<Lays>) -> (Arc<TableLoop>, Arc<ScriptedSeat>) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
    let engine = GameEngine::start("table", &dir, Some(41))
        .await
        .expect("the engine");
    let seat = Arc::new(ScriptedSeat::new("bren", vec![], SeatPolicy::Pass, &[]));
    let mut options = TableOptions::new(
        Arc::new(engine),
        Some(Handle("bren".into())),
        vec![Handle("kit".into())],
    );
    options.seated = true;
    let (game, emits) = GameState::new(options);
    let shows = Some(seat.clone() as Arc<dyn Seat>);
    tokio::spawn(crate::state::write_out(emits, None, None, shows.clone()));
    let mut lo = LoopOptions::new(game, dm, vec![], shows);
    lo.situation = true;
    let table = TableLoop::new(lo);
    let scene = json!({"cmd": "load_scene", "scene_id": "squeal_yard"});
    ask(&table, "dm", scene).await;
    (table, seat)
}

async fn ask(table: &Arc<TableLoop>, who: &str, command: Value) {
    let answer = table.observed(who, command).await.expect("an answer");
    assert!(answer.ok, "{answer:?}");
}

async fn cast(table: &Arc<TableLoop>) {
    let spell = json!({
        "cmd": "submit", "actor": "kit", "option_id": "cast/minor_illusion", "targets": []
    });
    ask(table, "kit", spell).await;
}

async fn narrate(table: &Arc<TableLoop>) {
    table
        .wake_dm(DmWake::Narrate, None, vec![])
        .await
        .expect("a wake");
}

/// The marks on the human's map now.
async fn on_the_map(table: &Arc<TableLoop>, seat: &ScriptedSeat) -> Vec<SeatMark> {
    let before = seat.shown().len();
    table.show_situation(None, None).await.expect("a situation");
    table.game.delivered().await.expect("the writer runs");
    let positions = seat.shown().into_iter().skip(before).find_map(|e| match e {
        TableEvent::Situation { positions, .. } => positions,
        _ => None,
    });
    positions.expect("a situation was shown").marks
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cast_that_can_carry_a_mark_is_laid_and_heeded_in_one_beat() {
    let dm = Arc::new(Lays::default());
    let (table, seat) = yard(dm.clone()).await;
    narrate(&table).await;
    assert!(!dm.told().contains("has no place yet"), "{}", dm.told());
    assert!(on_the_map(&table, &seat).await.is_empty());

    cast(&table).await;
    narrate(&table).await;
    assert!(dm.told().contains(NO_PLACE), "{}", dm.told());
    assert!(dm.told().contains("within 30 feet of kit"));
    let marks = on_the_map(&table, &seat).await;
    let [squeal] = marks.as_slice() else {
        panic!("one mark: {marks:?}");
    };
    assert_eq!(squeal.name, "a hare's squeal");
    assert_eq!(squeal.noticed, WOLVES);
    let came: Vec<&String> = squeal.came.keys().collect();
    assert_eq!(came, WOLVES.iter().collect::<Vec<_>>());
    assert!((squeal.came["wolf_1"].x_ft - 35.0).abs() < 0.1);
    let wire = json!(squeal).to_string();
    assert!(
        !wire.contains("kit") && !wire.contains("illusion"),
        "{wire}"
    );

    // Laid, it is not asked for again; the wolves go home, and the map forgets their way.
    narrate(&table).await;
    assert!(!dm.told().contains("has no place yet"), "{}", dm.told());
    let away =
        json!({"cmd": "move", "actor": "wolf_1", "to": {"kind": "anchor", "anchor": "far_gate"}});
    ask(&table, "dm", away).await;
    let marks = on_the_map(&table, &seat).await;
    assert!(!marks[0].came.contains_key("wolf_1"), "{marks:?}");

    // Cast again, the old sound is gone and the new one needs a place.
    cast(&table).await;
    assert!(on_the_map(&table, &seat).await.is_empty());
}

/// The reminder comes with the wake that tells the cast, once: a Narrator who lets it pass is not
/// asked again, and `get_state` still names the spell.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cast_left_without_a_place_is_asked_for_once() {
    let dm = Arc::new(Lays {
        deaf: true,
        ..Lays::default()
    });
    let (table, _) = yard(dm.clone()).await;
    cast(&table).await;
    narrate(&table).await;
    assert!(dm.told().contains(NO_PLACE), "{}", dm.told());
    narrate(&table).await;
    assert!(!dm.told().contains("has no place yet"), "{}", dm.told());
    let state = table.dm_tools.get_state().await.expect("the state");
    let line = "Without a place yet: kit's Minor Illusion (within 30 ft).";
    assert!(state.text.contains(line), "{}", state.text);
}

/// The tools refuse in the Narrator's words: a mark with no cast behind it, and a creature moved
/// two ways at once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mark_needs_a_cast() {
    let (table, _) = yard(Arc::new(Lays::default())).await;
    let squeal = json!({
        "by": "kit", "mark": "squeal", "name": "a hare's squeal", "kind": "sound", "near": "kennel"
    });
    let refused = table.dm_tools.lay_mark(&squeal).await.expect("an answer");
    assert!(!refused.ok);
    assert!(
        refused.text.contains("the spell is cast first"),
        "{}",
        refused.text
    );
}

/// A sound laid at the company's feet says so, and only who notices it can go to it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_narrator_hears_who_stands_by_the_mark() {
    let (table, _) = yard(Arc::new(Lays::default())).await;
    cast(&table).await;
    let squeal = json!({
        "by": "kit", "mark": "squeal", "name": "a hare's squeal", "kind": "sound",
        "near": "kit", "toward": "bren", "ft": 30
    });
    let laid = table.dm_tools.lay_mark(&squeal).await.expect("an answer");
    assert!(laid.ok, "{}", laid.text);
    assert!(
        laid.text.contains("right by kit (5 ft), bren (0 ft)"),
        "{}",
        laid.text
    );
    let (all, first) = (WOLVES.map(String::from), [WOLVES[0].to_string()]);
    let refused = table
        .dm_tools
        .heed_mark("squeal", &first, &all)
        .await
        .expect("an answer");
    assert!(!refused.ok, "{}", refused.text);
    let went = table
        .dm_tools
        .heed_mark("squeal", &all, &first)
        .await
        .expect("an answer");
    let told = format!("at it now: {}, right by kit", WOLVES[0]);
    assert!(went.ok && went.text.contains(&told), "{}", went.text);
}
