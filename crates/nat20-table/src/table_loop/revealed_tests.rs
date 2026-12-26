//! What a hunter learns of the quarry (CON-113), said at the hunter's own seat, from the sheets
//! the contract fixture `hunters_lore.jsonl` recorded.

use super::*;
use crate::agents::Seat;
use crate::engine::GameEngine;
use crate::scripted::{ScriptedSeat, SeatPolicy, TrailDm};
use crate::state::TableOptions;

const FIXTURE: &str = include_str!("../../../../contract/fixtures/hunters_lore.jsonl");

/// The sheets Reed read of his own, in order: the skeleton marked, then the goblin boss.
fn reeds_sheets() -> Vec<nat20_api_contract::Sheet> {
    FIXTURE
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a fixture line"))
        .filter(|line| line["request"]["cmd"] == "get_sheet" && line["request"]["viewer"] == "reed")
        .map(|mut line| line["response"]["result"]["sheet"].take())
        .map(|sheet| serde_json::from_value(sheet).expect("a sheet"))
        .collect()
}

/// How often the seat was shown a line of its own with `words` in it.
fn told(seat: &ScriptedSeat, words: &str) -> usize {
    let is = |event: &TableEvent| {
        matches!(event, TableEvent::Engine { text, own: Some(true), event: None, .. }
            if text.contains(words))
    };
    seat.shown().iter().filter(|event| is(event)).count()
}

/// Once for each quarry, however often the list is laid out; a goblin with nothing to learn of is
/// said to have nothing; and the skeleton of the next scene is told of again, by the same handle.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hunter_is_told_what_the_mark_shows() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
    let engine = GameEngine::start("table", &dir, Some(11))
        .await
        .expect("the engine");
    let mut options = TableOptions::new(Arc::new(engine), Some(Handle("reed".into())), vec![]);
    options.seated = true;
    let (game, emits) = GameState::new(options);
    let seat = Arc::new(ScriptedSeat::new("reed", vec![], SeatPolicy::Pass, &[]));
    let shows = seat.clone() as Arc<dyn Seat>;
    let writing = tokio::spawn(crate::state::write_out(
        emits,
        None,
        None,
        Some(shows.clone()),
    ));
    let (agents, dm) = (vec![], Arc::new(TrailDm::default()));
    let table = Arc::new(TableLoop::new(LoopOptions::new(
        game,
        dm,
        agents,
        Some(shows),
    )));
    let sheets = reeds_sheets();
    assert_eq!(sheets.len(), 2);
    for sheet in sheets.iter().flat_map(|sheet| [sheet, sheet]) {
        table.tell_revealed(sheet, 1);
    }
    let skeleton = &sheets[0];
    let next = json!({"seq": 90, "visibility": {"scope": "public"}, "text": "",
        "kind": "scene_loaded", "scene_id": "next", "mode": "explore"});
    let next: Event = serde_json::from_value(next).expect("an event");
    let _ = table.follow_events(&[next]).await;
    table.tell_revealed(skeleton, 91);
    drop(table);
    let _ = writing.await.expect("the seat is written");
    assert_eq!(told(&seat, "Blunt blows will hurt twice as much."), 2);
    assert_eq!(told(&seat, "No weak spot"), 1);
}
