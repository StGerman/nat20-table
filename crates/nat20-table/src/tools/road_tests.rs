//! The Narrator's road and end (AGT-220, exit rows T2 and T4 of
//! `docs/design/trust-the-narrator-design.md`) on the Mill, with no model.

use std::collections::HashMap;

use super::*;
use crate::engine::GameEngine;
use crate::state::TableOptions;

const SCENES: [&str; 6] = [
    "s1_village_green",
    "s2_mill_road",
    "s3_mill_yard",
    "s4_captured_goblin",
    "s5_mill_cellar",
    "s6_wrap_up",
];

/// The Mill with Bren at the human's seat if `human`, on its green; `with` changes the passes.
async fn mill(human: bool, with: impl FnOnce(&mut ScenePasses)) -> (Arc<GameState>, DmTools) {
    let pack = crate::pack::studio().join("scenarios/the_silent_mill");
    let engine = GameEngine::start("road", &pack, Some(1))
        .await
        .expect("the engine");
    let bren = Handle("bren".into());
    let mut players = ["torva", "kit", "ilsa"].map(|h| Handle(h.into())).to_vec();
    if !human {
        players.push(bren.clone());
    }
    let options = TableOptions::new(Arc::new(engine), human.then_some(bren), players);
    let (game, _emits) = GameState::new(options);
    let mut passes = ScenePasses {
        finale: Some("s6_wrap_up".into()),
        road: Road {
            scenes: SCENES.map(String::from).to_vec(),
            ..Road::default()
        },
        ..ScenePasses::default()
    };
    with(&mut passes);
    let dm = DmTools::new(game.clone(), Some(passes));
    go(&dm, "s1_village_green").await;
    (game, dm)
}

fn party() -> Vec<String> {
    ["bren", "torva", "kit", "ilsa"].map(String::from).to_vec()
}

fn held(outcome: Outcome, says: &str) {
    let outcome = outcome.expect("answered");
    assert!(
        !outcome.ok && outcome.text.contains(says),
        "{}",
        outcome.text
    );
}

fn ok(outcome: Outcome) -> String {
    let outcome = outcome.expect("answered");
    assert!(outcome.ok, "{}", outcome.text);
    outcome.text
}

async fn go(dm: &DmTools, scene: &str) {
    dm.start_wake();
    let first = scene == SCENES[0] && dm.current().is_none();
    let party = party();
    ok(dm.load_scene(scene, (!first).then_some(&party)).await);
    dm.start_wake();
}

/// Any scene, in any order, and back: the party goes to the cellar first, comes back to the
/// green, and only there is told it has been there.
#[tokio::test]
async fn the_party_goes_anywhere_and_comes_back() {
    let (game, dm) = mill(true, |_| {}).await;
    go(&dm, "s5_mill_cellar").await;
    assert!(!dm.returned());
    go(&dm, "s1_village_green").await;
    assert!(dm.returned());
    go(&dm, "s2_mill_road").await;
    assert!(!dm.returned());
    assert_eq!(game.with(|s| s.retries("dm")), 0);
}

/// Who a creature came to be, and who the scene's variant stood there, are the scene's own: they
/// are back with it, and not in the one between.
#[tokio::test]
async fn a_scene_keeps_who_stood_in_it() {
    let (_game, dm) = mill(true, |_| {}).await;
    dm.opens_with("s1_village_green", Some("The reeve alone."));
    dm.with(|d| d.person_of.push(("goblin_1".into(), "snitt".into())));
    go(&dm, "s2_mill_road").await;
    assert_eq!(dm.who_here(), None);
    assert!(dm.with(|d| d.person_of.is_empty()));
    go(&dm, "s1_village_green").await;
    assert_eq!(dm.who_here().as_deref(), Some("The reeve alone."));
    let snitt = ("goblin_1".to_string(), "snitt".to_string());
    assert_eq!(dm.with(|d| d.person_of.clone()), [snitt]);
}

/// The story ends in a middle scene once the human was asked and answered, and not in a fight.
#[tokio::test]
async fn the_story_ends_where_the_human_is_done() {
    let (game, dm) = mill(true, |_| {}).await;
    go(&dm, "s2_mill_road").await;
    held(
        dm.end_adventure("Home.", EndReason::Finished).await,
        "ask_human",
    );
    held(
        dm.end_adventure("Home.", EndReason::Finished).await,
        "ask_human",
    );
    ok(game.declare("bren", "Yes, we are done here.").await);
    ok(dm.end_adventure("Home.", EndReason::Finished).await);
    assert_eq!(game.with(|s| s.ended.clone()).as_deref(), Some(OVER));
}

/// The question is asked again in another scene, and a table nobody sits at plays to the last one.
#[tokio::test]
async fn an_earlier_answer_ends_nothing_in_a_later_scene() {
    let (game, dm) = mill(true, |_| {}).await;
    held(
        dm.end_adventure("Home.", EndReason::Finished).await,
        "ask_human",
    );
    ok(game.declare("bren", "No, on to the mill.").await);
    go(&dm, "s2_mill_road").await;
    held(
        dm.end_adventure("Home.", EndReason::Finished).await,
        "ask_human",
    );
    let (_game, dm) = mill(false, |_| {}).await;
    held(
        dm.end_adventure("Home.", EndReason::Finished).await,
        "s6_wrap_up",
    );
}

/// In a pack another one follows, the last scene waits for each one before it, played or carried,
/// and nothing but that scene finishes the story; turning it down still does.
#[tokio::test]
async fn a_pack_another_follows_keeps_its_order() {
    let (game, dm) = mill(true, |p| p.road.followed = true).await;
    for scene in ["s2_mill_road", "s3_mill_yard"] {
        go(&dm, scene).await;
    }
    let party = party();
    let home = dm.load_scene("s6_wrap_up", Some(&party)).await;
    held(home, "s4_captured_goblin, s5_mill_cellar was neither");
    held(
        dm.end_adventure("Home.", EndReason::Finished).await,
        "s6_wrap_up",
    );
    ok(dm.carry_scene("s4_captured_goblin").await);
    go(&dm, "s5_mill_cellar").await;
    go(&dm, "s6_wrap_up").await;
    ok(dm.end_adventure("Home.", EndReason::Finished).await);
    assert!(game.with(|s| s.ended.is_some()));
    let (_game, dm) = mill(true, |p| p.road.followed = true).await;
    ok(dm.end_adventure("No.", EndReason::TurnedDown).await);
}

/// A scene carried elsewhere is named to the Narrator with its checks, which work here; it is
/// carried once, and the one being played can't be.
#[tokio::test]
async fn a_scene_passed_by_is_played_where_the_party_went() {
    let stands = HashMap::from([("asleep".to_string(), "He sleeps by the sacks.".to_string())]);
    let terms = TextSceneTerms {
        stands,
        later: vec!["snitt".into()],
        ..TextSceneTerms::default()
    };
    let texts = HashMap::from([("s4_captured_goblin".to_string(), terms)]);
    let (game, dm) = mill(true, |p| p.text_scenes = texts).await;
    go(&dm, "s2_mill_road").await;
    held(dm.becomes("torva", "snitt").await, "nobody under later");
    let told = ok(dm.carry_scene("s4_captured_goblin").await);
    assert!(told.contains("He sleeps by the sacks."), "{told}");
    assert!(told.contains("interrogate_persuasion"), "{told}");
    assert!(
        !dm.carry_scene("s4_captured_goblin")
            .await
            .expect("answered")
            .ok
    );
    assert!(!dm.carry_scene("s2_mill_road").await.expect("answered").ok);
    game.with(|s| s.reset_retries("dm"));
    ok(dm.becomes("torva", "snitt").await);
}

/// Somebody the next scene has only if they come along is here and not named: the table asks
/// once, and the same call goes through after it.
#[tokio::test]
async fn nobody_is_left_behind_by_a_slip() {
    let along = HashMap::from([(
        "s2_mill_road".to_string(),
        vec!["bertil_pell".to_string(), "wenna_thorne".to_string()],
    )]);
    let (_game, dm) = mill(true, |p| p.road.come_along = along).await;
    dm.start_wake();
    let mut party = party();
    held(
        dm.load_scene("s2_mill_road", Some(&party)).await,
        "do they stay",
    );
    ok(dm.load_scene("s2_mill_road", Some(&party)).await);
    go(&dm, "s1_village_green").await;
    dm.start_wake();
    party.push("bertil_pell".into());
    ok(dm.load_scene("s2_mill_road", Some(&party)).await);
}

/// Only somebody dead, or kept where the party left them, is not waited for: a slip in the call
/// leaves the scene without its person, and the Narrator places them again.
#[tokio::test]
async fn a_person_whose_call_was_wrong_is_still_to_come() {
    let (_game, dm) = mill(true, |_| {}).await;
    let waits = |data: Value| {
        let mut refused = ToolOutcome::refused(true, "no");
        refused.data = Some(data);
        let _ = dm.dead_or_refused("asa", refused);
        dm.with(|d| !d.dead.remove("asa"))
    };
    assert!(waits(json!({"code": "bad_request"})));
    assert!(!waits(json!({"code": "rejected", "reason": "person_kept"})));
    assert!(!waits(json!({"code": "rejected", "reason": "person_dead"})));
}
