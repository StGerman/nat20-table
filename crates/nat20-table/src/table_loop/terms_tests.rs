//! Foes that stop on the Narrator's word (AGT-222, exit rows T10 and T11's first layer), with no
//! model: the Narrator's own tools on the engine's `stand_down_yard`, and a scripted human, Bren.

use nat20_api_contract::{CombatOverReason, StandDownWhy};

use nat20_seat_contract::PlayerIntent;

use super::*;
use crate::agents::{BoxFuture, DmAgent, WakeResult};
use crate::engine::GameEngine;
use crate::scripted::{ScriptedSeat, SeatPolicy};
use crate::state::TableOptions;
use crate::tools::{DmTools, Terms};

/// A Narrator who takes the human's typed answer for a yes, by making its call again.
struct HearsYes(Terms);

impl DmAgent for HearsYes {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        _briefing: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            assert_eq!(wake, DmWake::SurrenderWords);
            // Only the call that was offered goes through.
            assert!(!tools.end_combat("surrender").await?.ok);
            let again = match self.0.clone() {
                Terms::Yield(why) => {
                    let snag = ["snag".to_owned()];
                    tools.stand_down(&snag, false, why, false).await?
                }
                Terms::Deal(why) => tools.come_to_terms(why, false).await?,
                Terms::Written => unreachable!("the yard writes no surrender"),
            };
            assert!(again.ok, "{}", again.text);
            Ok(None)
        })
    }
}

fn wanted() -> StandDownWhy {
    StandDownWhy::Wanted {
        text: "To keep his skin; he may.".into(),
    }
}

fn says(answer: Value) -> Vec<PlayerIntent> {
    vec![serde_json::from_value(answer).expect("an intent")]
}

/// The yard's fight at Bren's first turn, with Bren's answers to come.
async fn yard(answers: Vec<PlayerIntent>, dm: HearsYes) -> Arc<TableLoop> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
    let engine = GameEngine::start("table", &dir, Some(29))
        .await
        .expect("the engine");
    let bren = Handle("bren".into());
    let mut options = TableOptions::new(Arc::new(engine), Some(bren.clone()), vec![]);
    options.seated = true;
    let (game, emits) = GameState::new(options);
    tokio::spawn(crate::state::write_out(emits, None, None, None));
    let seat = ScriptedSeat::new("bren", answers, SeatPolicy::Pass, &[]);
    let seat = Some(Arc::new(seat) as Arc<dyn Seat>);
    let table = TableLoop::new(LoopOptions::new(game, Arc::new(dm), vec![], seat));
    for command in [
        json!({"cmd": "load_scene", "scene_id": "stand_down_yard"}),
        json!({"cmd": "start_combat", "encounter_id": "yard_fight"}),
    ] {
        let answer = table.observed("dm", command).await.expect("the yard");
        assert!(answer.ok, "{answer:?}");
    }
    assert!(table.is_turn_of(&bren), "Bren goes first");
    table
}

/// Who gave up, how the fight ended if it did, and whether an offer still waits.
async fn came_of_it(table: &TableLoop) -> (Vec<String>, Option<CombatOverReason>, bool) {
    let events = table.events_since(0).await.expect("the log");
    let gave_up = events.iter().filter_map(|e| match &e.kind {
        EventKind::Surrendered { handles } => Some(handles.iter().map(|h| h.0.clone())),
        _ => None,
    });
    let over = events.iter().find_map(|e| match &e.kind {
        EventKind::CombatOver { reason, .. } => Some(*reason),
        _ => None,
    });
    let waits = table.table(|s| s.surrender.is_some());
    (gave_up.flatten().collect(), over, waits)
}

fn snag() -> Vec<String> {
    vec!["snag".into()]
}

/// Rule F5: a surrender nobody asked for is the human's to grant, and nothing happens before
/// their answer; their yes takes that one foe out of a fight that goes on, their no changes
/// nothing, and a yes in words is theirs too.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_foes_surrender_is_the_humans_to_grant() {
    let yes = json!({"kind": "option", "number": 1});
    let words = json!({"kind": "text", "text": "Fine. Sit down and don't move."});
    for (answer, granted) in [
        (yes, true),
        (words, true),
        (json!({"kind": "option", "number": 2}), false),
    ] {
        let table = yard(says(answer), HearsYes(Terms::Yield(wanted()))).await;
        let tools = &table.dm_tools;
        let offered = tools.stand_down(&snag(), false, wanted(), false).await;
        let offered = offered.expect("an answer");
        assert!(offered.ok, "{}", offered.text);
        assert_eq!(came_of_it(&table).await, (vec![], None, true));
        let meanwhile = tools.start_combat("yard_fight").await.expect("an answer");
        assert!(!meanwhile.ok, "{}", meanwhile.text);

        table.answer_surrender().await.expect("the answer");
        let gave_up = if granted { snag() } else { vec![] };
        assert_eq!(came_of_it(&table).await, (gave_up, None, false));
        assert!(table.in_combat(), "the others fight on");
    }
}

/// Rule F5: what the human asked for, in words or by a check of their own, is their word already;
/// what a companion's check brought is not.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_the_human_asked_for_is_not_asked_again() {
    let table = yard(vec![], HearsYes(Terms::Written)).await;
    let asked = table
        .dm_tools
        .stand_down(&snag(), false, wanted(), true)
        .await;
    assert!(asked.expect("an answer").ok);
    assert_eq!(came_of_it(&table).await, (snag(), None, false));

    let mut told = 0;
    for turn in ["bren", "maren"] {
        let table = yard(vec![], HearsYes(Terms::Written)).await;
        while !table.is_turn_of(&Handle(turn.into())) {
            let Awaiting::Action { actor, prompt_id } = table.awaiting() else {
                panic!("{:?}", table.awaiting());
            };
            let end = json!({"cmd": "end_turn", "actor": actor, "prompt_id": prompt_id});
            assert!(table.observed(&actor.0, end).await.expect("a turn").ok);
        }
        let check =
            json!({"kind": "ladder", "ability": "charisma", "skill": "intimidation", "dc": 5});
        let rolled = table.dm_tools.request_check(turn, &check, None).await;
        let rolled = rolled.expect("a roll");
        assert!(
            rolled.ok && rolled.text.contains("success"),
            "{}",
            rolled.text
        );
        let roll_id = rolled.text.trim_start_matches('[').split(']').next();
        let why = crate::tools::why_of(roll_id, None).expect("a reason");
        let called = table.dm_tools.stand_down(&snag(), false, why, false).await;
        assert!(called.expect("an answer").ok);
        let waits = turn == "maren";
        let gave_up = if waits { vec![] } else { snag() };
        assert_eq!(came_of_it(&table).await, (gave_up, None, waits), "{turn}");
        told += 1;
    }
    assert_eq!(told, 2);
}

/// Rule F3: a deal stops the fight at once, with no quiet round, once the human agrees.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_deal_ends_the_fight_when_the_human_agrees() {
    for (answer, agreed) in [
        (json!({"kind": "option", "number": 1}), true),
        (json!({"kind": "text", "text": "Deal."}), true),
        (json!({"kind": "option", "number": 2}), false),
    ] {
        let table = yard(says(answer), HearsYes(Terms::Deal(wanted()))).await;
        let quiet = table.dm_tools.end_combat("truce").await.expect("an answer");
        assert!(!quiet.ok, "no quiet round yet: {}", quiet.text);
        let offered = table.dm_tools.come_to_terms(wanted(), false).await;
        assert!(offered.expect("an answer").ok);
        table.answer_surrender().await.expect("the answer");
        let over = agreed.then_some(CombatOverReason::Truce);
        assert_eq!(came_of_it(&table).await, (vec![], over, false));
    }
}

/// Rules F2 and F5: a foe that runs asks nobody, and the Narrator sees who is about to. Whoever is
/// no foe in the fight is refused before the human is asked.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_runner_asks_nobody_and_a_friend_is_refused() {
    let table = yard(vec![], HearsYes(Terms::Written)).await;
    let tools = &table.dm_tools;
    let run = tools.stand_down(&snag(), true, wanted(), false).await;
    let run = run.expect("an answer");
    assert!(run.ok, "{}", run.text);
    assert_eq!(came_of_it(&table).await, (vec![], None, false));
    let seen = tools.get_state().await.expect("the scene").text;
    assert!(
        seen.contains("running away on their next turn: snag"),
        "{seen}"
    );

    let friend = tools
        .stand_down(&["maren".into()], false, wanted(), false)
        .await;
    let friend = friend.expect("an answer");
    assert!(
        !friend.ok && friend.text.contains("gritch"),
        "{}",
        friend.text
    );
    assert!(table.table(|s| s.surrender.is_none()));
}

/// A yes in words is to the whole offer, as the numbered yes is, and nobody starts to run while
/// the human decides.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_yes_in_words_is_to_all_that_was_offered() {
    let table = yard(vec![], HearsYes(Terms::Written)).await;
    let tools = &table.dm_tools;
    let both = ["snag".to_owned(), "rik".to_owned()];
    let call = async |foes: &[String], runs: bool| {
        let called = tools.stand_down(foes, runs, wanted(), false).await;
        called.expect("an answer")
    };
    assert!(call(&both, false).await.ok);
    let runs = call(&["gritch".into()], true).await;
    assert!(!runs.ok && runs.text.contains("waits"), "{}", runs.text);
    table.table(|s| s.surrender.as_mut().expect("the offer").words = true);
    let one = call(&snag(), false).await;
    assert!(!one.ok && one.text.contains("snag, rik"), "{}", one.text);
    assert_eq!(came_of_it(&table).await, (vec![], None, true));
    assert!(call(&[], false).await.ok);
    assert_eq!(came_of_it(&table).await, (both.to_vec(), None, false));
}
