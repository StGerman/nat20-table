//! What the DM's tools remind the Narrator of, played on the engine with no model (design
//! `what-never-worked-design.md`, exit rows E10, E12, E13 and E19): Bren is the human's, Maren an
//! AI player, and three goblins who expect nothing stand beside Bren.

use std::path::Path;

use super::reminders::Start;
use super::*;
use crate::engine::GameEngine;
use crate::state::TableOptions;

/// The yard, with the foes about to be surprised, in the wake after what was said.
async fn yard() -> (Arc<GameState>, DmTools) {
    yard_of("bren", "maren").await
}

/// The same yard with `human` at the phone and `ai` an AI player.
async fn yard_of(human: &str, ai: &str) -> (Arc<GameState>, DmTools) {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
    let engine = GameEngine::start("reminders", &data, Some(1))
        .await
        .expect("the engine");
    let (human, ai) = (Handle(human.into()), Handle(ai.into()));
    let options = TableOptions::new(Arc::new(engine), Some(human), vec![ai]);
    let (game, _emits) = GameState::new(options);
    let dm = DmTools::new(game.clone(), None);
    dm.start_wake();
    ok(dm.load_scene("captive_yard", None).await);
    let creep = json!({"kind": "scenario", "check_id": "creep_up"});
    ok(dm.request_check("bren", &creep, None).await);
    dm.start_wake();
    (game, dm)
}

fn ok(outcome: Outcome) -> ToolOutcome {
    let outcome = outcome.expect("answered");
    assert!(outcome.ok, "{}", outcome.text);
    outcome
}

/// A refusal that costs the Narrator nothing, with `says` in its reason.
fn held(game: &GameState, outcome: Outcome, says: &str) -> String {
    let outcome = outcome.expect("answered");
    assert!(!outcome.ok, "not held back: {}", outcome.text);
    assert!(outcome.text.contains(says), "{}", outcome.text);
    assert_eq!(game.with(|s| s.retries("dm")), 0, "it cost a retry");
    outcome.text
}

fn fights(game: &GameState) -> bool {
    game.with(|s| s.in_combat())
}

/// The lines of the log since the start whose kind is `kind`.
async fn logged(dm: &DmTools, kind: &str) -> Vec<Value> {
    let events = dm.log_since(0).await.expect("the log");
    let events = events.iter().map(value);
    events.filter(|e| e["kind"] == kind).collect()
}

/// Ends turns until it is `who`'s.
async fn turn_of(game: &GameState, who: &str) -> Value {
    for _ in 0..12 {
        let Awaiting::Action { actor, prompt_id } = game.with(|s| s.awaiting.clone()) else {
            panic!("nobody's turn");
        };
        if actor.0 == who {
            return value(&prompt_id);
        }
        let end = json!({"cmd": "end_turn", "actor": actor, "prompt_id": prompt_id});
        ok(send(game, "dm", end, |_| String::new(), None, None).await);
    }
    panic!("{who} never had a turn");
}

/// E10: the first call names who declared, the grant is waited for, the spoken spell owes one
/// check, and then the fight begins with the deed already done.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_fight_waits_for_a_declared_deed_and_its_noise() {
    let (game, dm) = yard().await;
    ok(game.declare("maren", "I bless the three of us.").await);
    held(
        &game,
        dm.start_combat("yard").await,
        "maren declared something",
    );
    assert!(!fights(&game) && dm.holds_a_fight());

    ok(dm.grant_action("maren").await);
    held(
        &game,
        dm.start_combat("yard").await,
        "maren may still take the action",
    );
    dm.after_the_wake(false).await.expect("over");
    assert!(dm.holds_a_fight(), "the action it granted is still to come");

    let maren = PlayerTools::new("maren", game.clone());
    let bless = json!({"option_id": "cast/bless/1", "targets": ["maren", "bren"]});
    ok(maren.submit_decision(&bless).await);

    dm.start_wake();
    let lines = dm.fight_waits().await.expect("the lines");
    assert_eq!(
        lines,
        [
            BriefingLine::FightWaits {
                call: "start_combat yard".into()
            },
            BriefingLine::SpellHeard {
                caster: "maren".into()
            },
        ]
    );
    // One quick deed each: the second waits for a turn.
    held(&game, dm.grant_action("maren").await, "the one quick thing");
    let green = json!({"kind": "creature", "handle": "bren"});
    held(
        &game,
        dm.move_to("maren", &green).await,
        "the one quick thing",
    );
    held(&game, dm.start_combat("yard").await, "stealth");
    let hush = json!({"kind": "ladder", "ability": "dexterity", "skill": "stealth", "dc": 5});
    ok(dm.request_check("maren", &hush, None).await);
    let quiet = logged(&dm, "roll").await.pop().expect("the check")["roll"]["outcome"] == "success";
    ok(dm.start_combat("yard").await);
    assert!(fights(&game) && !dm.holds_a_fight());

    let log = dm.log_since(0).await.expect("the log");
    let at = |found: &dyn Fn(&Value) -> bool| log.iter().map(value).position(|e| found(&e));
    let cast = at(&|e| e["option_id"] == "cast/bless/1").expect("the spell");
    let first = at(&|e| e["roll"]["kind"] == "initiative").expect("initiative");
    assert!(cast < first, "the deed comes before the fight");
    // A side caught unready rolls Initiative with Disadvantage; one that heard the spell doesn't.
    let goblins = logged(&dm, "roll")
        .await
        .into_iter()
        .map(|e| e["roll"].clone());
    let caught = goblins
        .filter(|r| r["kind"] == "initiative" && str_of(&r["roller"]).starts_with("goblin"))
        .all(|r| r["advantage"] == "disadvantage");
    assert_eq!(caught, quiet);
    assert_eq!(game.with(|s| s.take_undone(&Handle("maren".into()))), None);
}

/// Rule P5 holds for a spell that took the last slot: it is offered no more, and it was still said
/// aloud.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_last_slot_is_heard_too() {
    let (game, dm) = yard().await;
    let maren = PlayerTools::new("maren", game.clone());
    let bless = json!({"option_id": "cast/bless/1", "targets": ["maren", "bren"]});
    let offered = async || {
        let ask = Command::LegalActions {
            actor: Handle("maren".into()),
        };
        let answer = game.engine.request("dm", ask).await.expect("answered");
        let Some(CommandResult::LegalActions { options, .. }) = answer.result else {
            panic!("no options");
        };
        options.iter().any(|o| o.option_id.0 == "cast/bless/1")
    };
    while offered().await {
        dm.start_wake();
        ok(dm.grant_action("maren").await);
        ok(maren.submit_decision(&bless).await);
    }
    held(&game, dm.start_combat("yard").await, "stealth");
}

/// Rule P5 holds for a spell said a beat before the signal: the check is owed all the same, one
/// already failed, even just before the spell, costs the surprise and is not rolled again, and a
/// spell from before the scene's last fight is forgotten.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_spell_before_the_signal_is_heard() {
    for asked in ["before the spell", "with it", "at the signal"] {
        let (game, dm) = yard().await;
        let maren = PlayerTools::new("maren", game.clone());
        let hush = json!({"kind": "ladder", "ability": "dexterity", "skill": "stealth", "dc": 30});
        if asked == "before the spell" {
            ok(dm.request_check("maren", &hush, None).await);
        }
        ok(dm.grant_action("maren").await);
        let bless = json!({"option_id": "cast/bless/1", "targets": ["maren", "bren"]});
        ok(maren.submit_decision(&bless).await);
        if asked == "with it" {
            ok(dm.request_check("maren", &hush, None).await);
        }
        dm.start_wake();
        if asked == "at the signal" {
            held(&game, dm.start_combat("yard").await, "stealth");
            ok(dm.request_check("maren", &hush, None).await);
        }
        ok(dm.start_combat("yard").await);
        let rolls = logged(&dm, "roll").await.into_iter();
        let caught = rolls
            .map(|e| e["roll"].clone())
            .filter(|r| r["kind"] == "initiative" && r["advantage"] == "disadvantage")
            .count();
        assert_eq!(
            caught, 0,
            "a failed check, and somebody was still surprised"
        );

        let over = json!({"cmd": "end_combat", "reason": "surrender"});
        ok(send(&game, "dm", over, |_| String::new(), None, None).await);
        let quick = dm.quick(0).await.expect("the log");
        assert!(quick.cast.is_empty() && quick.noise.is_none());
    }
}

/// Rule P1: a walk to a bare place is measured like any other.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_place_too_far_for_one_walk_waits() {
    let (game, dm) = yard().await;
    ok(game.declare("maren", "I bless the three of us.").await);
    held(&game, dm.start_combat("yard").await, "maren");
    let to = |x: f64| json!({"kind": "point", "point": {"x_ft": x, "y_ft": 0.0, "z_ft": 0.0}});
    let state = dm.dm_state_value().await.expect("asked").expect("a state");
    let me = creatures(&state)
        .find(|c| c["handle"] == "maren")
        .expect("maren");
    let x = me["position_ft"]["x_ft"].as_f64().expect("a place");
    let beyond = me["speed_ft"].as_f64().expect("a Speed") + 3.0;
    held(
        &game,
        dm.move_to("maren", &to(x - beyond)).await,
        "feet, more than",
    );
    let near = dm.one_quick_deed("maren", Some(&to(x - 5.0))).await;
    assert!(near.expect("asked").is_none());
}

/// The second call starts the fight over a deed nobody did, and the deed waits for its hero's
/// first turn.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_deed_left_undone_waits_for_the_first_turn() {
    let (game, dm) = yard().await;
    ok(game.declare("maren", "I bless the three of us.").await);
    held(&game, dm.start_combat("yard").await, "maren");
    ok(dm.start_combat("yard").await);
    let undone = game.with(|s| s.take_undone(&Handle("maren".into())));
    assert_eq!(undone.as_deref(), Some("I bless the three of us."));
}

/// The table may talk while the fight is held: the round that opens doesn't lose the deed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_deed_outlives_the_talk_of_a_held_fight() {
    let (game, dm) = yard().await;
    ok(game.declare("maren", "I bless the three of us.").await);
    held(&game, dm.start_combat("yard").await, "maren");
    game.with(|s| s.begin_talk());
    dm.start_wake();
    ok(dm.start_combat("yard").await);
    let undone = game.with(|s| s.take_undone(&Handle("maren".into())));
    assert_eq!(undone.as_deref(), Some("I bless the three of us."));
}

/// A wake that broke starts the fight as it was called; one that went by without calling it lets
/// it go.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_held_fight_starts_when_the_narrator_is_gone_and_is_let_go_when_not_called() {
    let (game, dm) = yard().await;
    ok(game.declare("maren", "I bless the three of us.").await);
    held(&game, dm.start_combat("yard").await, "maren");
    dm.start_wake();
    dm.after_the_wake(false).await.expect("over");
    assert!(!dm.holds_a_fight() && !fights(&game));

    held(&game, dm.start_combat("yard").await, "maren");
    dm.after_the_wake(true).await.expect("over");
    assert!(!dm.holds_a_fight() && fights(&game));
}

/// A fight held in one scene is not carried into the next.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_held_fight_stays_in_its_scene() {
    let (game, dm) = yard().await;
    ok(game.declare("maren", "I bless the three of us.").await);
    held(&game, dm.start_combat("yard").await, "maren");
    let party = ["bren", "maren"].map(String::from);
    ok(dm.leave_for("deeds_home", Some(&party), &[]).await);
    assert!(!dm.holds_a_fight());
    dm.after_the_wake(false).await.expect("over");
    assert!(dm.fight_waits().await.expect("the lines").is_empty());
}

/// The foes see it coming: no window, and what was declared is the hero's first turn.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn with_no_surprise_a_fight_starts_at_once() {
    let (game, dm) = yard().await;
    ok(game.declare("maren", "I bless the three of us.").await);
    let everyone = ["bren", "maren", "goblin_1", "goblin_2", "goblin_3"].map(String::from);
    let start = Start::Fight(everyone.to_vec(), FightTerms::default());
    let cmd = json!({"cmd": "start_fight", "participants": everyone});
    ok(dm.starts(start, cmd, Some(&everyone)).await);
    assert!(fights(&game));
    assert!(
        game.with(|s| s.take_undone(&Handle("maren".into())))
            .is_some()
    );
}

/// E13: a turn does not end on a deed the engine refused, until it is asked for again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_turn_does_not_end_on_a_refused_deed() {
    let (game, dm) = yard().await;
    ok(dm.start_combat("yard").await);
    turn_of(&game, "bren").await;
    dm.start_wake();
    let torch = json!({"option_id": "item/strike_with_torch", "targets": ["goblin_1"]});
    let refused = dm.submit(&torch).await.expect("answered");
    assert!(!refused.ok, "the torch is not lit");
    game.with(|s| s.reset_retries("dm"));
    held(&game, dm.end_turn().await, "nothing was spent");
    ok(dm.end_turn().await);
}

/// E12: walking away from one who yielded is asked about once, and one let go or tied up is not.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_captive_nobody_asked_about_is_asked_about_once() {
    let (game, dm) = yard().await;
    ok(dm.start_combat("yard").await);
    ok(send(
        &game,
        "dm",
        json!({"cmd": "end_combat", "reason": "surrender"}),
        |_| String::new(),
        None,
        None,
    )
    .await);
    ok(dm
        .submit(&json!({"option_id": "item/tie_up_with_rope", "targets": ["goblin_2"]}))
        .await);
    // A picture that shows a knot waits for one (rule C1).
    let state = dm
        .dm_state_value()
        .await
        .expect("the engine")
        .expect("the state");
    let creatures: Vec<_> = serde_json::from_value(state["creatures"].clone()).expect("read");
    let facts = crate::pack::pick::facts_of(&creatures, &[], None, &[], None);
    assert_eq!(facts.flags, [crate::pack::pick::CAPTIVE_ROPED]);
    let party = ["bren", "maren"].map(String::from);
    let freed = ["goblin_3".to_string()];
    let asked = held(
        &game,
        dm.leave_for("deeds_home", Some(&party), &freed).await,
        "goblin_1 gave up",
    );
    assert!(!asked.contains("goblin_2") && !asked.contains("goblin_3 gave"));
    ok(dm.break_free("goblin_2", "slip", None).await);
    ok(dm.leave_for("deeds_home", Some(&party), &freed).await);
    let left = logged(&dm, "left_behind").await;
    let how: Vec<&str> = left.iter().map(|e| str_of(&e["how"])).collect();
    assert_eq!(how.len(), 3);
    assert_eq!(how[2], "released");
    // Rule C6: later scenes open with it
    game.flush().await.expect("the state hears it");
    let kept = game.with(|s| s.left_behind.clone());
    assert_eq!(
        kept,
        [
            "goblin_1 in captive_yard, not tied",
            "goblin_2 in captive_yard, tied with a rope by bren",
            "goblin_3 in captive_yard, let go",
        ]
    );
}

/// E19: the wish holds for every blow of the hero's at that foe, a tapped one too, and the end of
/// the fight takes it away.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wish_to_spare_holds_until_the_fight_is_over() {
    let (game, dm) = yard().await;
    ok(dm.start_combat("yard").await);
    ok(dm.spare("goblin_1", true).await);
    let tapped = |option: &str, prompt: &Value| json!({"cmd": "submit", "actor": "bren", "option_id": option, "targets": ["goblin_1"], "prompt_id": prompt});
    let mut struck = false;
    for _ in 0..12 {
        let prompt = turn_of(&game, "bren").await;
        ok(send(
            &game,
            "bren",
            tapped("melee_attack/longsword", &prompt),
            |_| String::new(),
            None,
            None,
        )
        .await);
        struck = logged(&dm, "life_state")
            .await
            .iter()
            .any(|e| e["state"] == "knocked_out");
        if struck {
            break;
        }
        let end =
            json!({"cmd": "end_turn", "actor": "bren", "prompt_id": turn_of(&game, "bren").await});
        ok(send(&game, "bren", end, |_| String::new(), None, None).await);
    }
    assert!(struck, "the blow that would have killed knocks out");
    ok(send(
        &game,
        "dm",
        json!({"cmd": "end_combat", "reason": "surrender"}),
        |_| String::new(),
        None,
        None,
    )
    .await);
    let cmd = game.with(|s| {
        let bren = Handle("bren".into());
        s.spares
            .on(tapped("melee_attack/longsword", &json!("p1")), Some(&bren))
    });
    assert!(cmd["spare"].is_null(), "{cmd}");
}

/// E19: a spell that can't be held back is refused once, with nothing spent; asked for again, it
/// flies.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_cannot_be_held_back_is_said_once() {
    let (game, dm) = yard_of("maren", "bren").await;
    ok(dm.start_combat("yard").await);
    ok(dm.spare("goblin_1", true).await);
    let prompt = turn_of(&game, "maren").await;
    let flame = json!({"cmd": "submit", "actor": "maren", "option_id": "cast/sacred_flame",
        "targets": ["goblin_1"], "prompt_id": prompt});
    let refused = send(&game, "maren", flame.clone(), |_| String::new(), None, None)
        .await
        .expect("answered");
    assert_eq!(refused.data.expect("why")["reason"], "cannot_spare");
    ok(send(&game, "maren", flame, |_| String::new(), None, None).await);
}

/// AGT-225: a blow before the fight is refused with the call that starts one. It costs a retry,
/// not the whole decision, so the Narrator can make that call in the same turn.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_blow_before_the_fight_leaves_room_to_start_it() {
    let (game, dm) = yard_of("maren", "bren").await;
    let blow = json!({"cmd": "submit", "actor": "bren", "option_id": "melee_attack/longsword",
        "targets": ["goblin_1"]});
    let refused = send(&game, "dm", blow, |_| String::new(), None, None)
        .await
        .expect("answered");
    assert!(refused.text.contains("start_combat"), "{}", refused.text);
    assert_eq!(game.with(|s| s.retries("dm")), 1, "one retry");
    ok(dm.start_combat("yard").await);
    assert!(fights(&game));
}

/// Rule K4 on a reaction: an Opportunity Attack before any blow at the foe carries the wish, and
/// one that can't be held back is said once for its prompt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wish_to_spare_reaches_a_reaction() {
    let (game, dm) = yard().await;
    ok(dm.start_combat("yard").await);
    ok(dm.spare("goblin_1", true).await);
    let react = |choice: Value| json!({"cmd": "react", "actor": "bren", "prompt_id": "p7", "choice": choice});
    let bren = Handle("bren".into());
    game.with(|s| {
        let taken = s.spares.on(react(json!(0)), Some(&bren));
        assert_eq!(taken["spare"], json!(["goblin_1"]));
        let declined = s.spares.on(react(Value::Null), Some(&bren));
        assert!(declined.get("spare").is_none(), "{declined}");
        assert!(s.spares.cannot(&taken) && !s.spares.cannot(&taken));
        s.spares.wish(&Handle("goblin_1".into()), false);
        let after = s.spares.on(react(json!(0)), Some(&bren));
        assert_eq!(after["spare"], json!([]), "the word is taken back");
    });
}

/// API-126: whoever is not one of the heroes cuts a knot through `break_free`, with no roll.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_foe_unties_the_one_they_tied() {
    let (_game, dm) = yard().await;
    ok(dm.load_scene("tied_cellar", None).await);
    for by in [None, Some("apprentice"), Some("maren")] {
        let refused = dm.break_free("apprentice", "untied", by).await;
        assert!(!refused.expect("answered").ok, "{by:?}");
    }
    let cut = ok(dm.break_free("apprentice", "untied", Some("boss")).await);
    assert!(cut.text.contains("no longer restrained"), "{}", cut.text);
    let again = dm.break_free("apprentice", "untied", Some("boss")).await;
    assert!(!again.expect("answered").ok);
}
