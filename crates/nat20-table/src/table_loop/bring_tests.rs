//! Whom the Narrator brings in (AGT-223, exit row T9), with no model: a creature of the bestiary,
//! and somebody made up, from the moment the human hears the name to their death.

use nat20_api_contract::{Command, CommandResult};
use nat20_seat_contract::{Person, PersonState};

use super::*;
use crate::agents::{BoxFuture, DmAgent, WakeResult};
use crate::engine::GameEngine;
use crate::situation::people_of;
use crate::state::{TableEngine, TableOptions};
use crate::tools::{Bringing, DmTools, FightTerms, PlayerTools};

/// A Narrator who has nothing to say.
struct Silent;

impl DmAgent for Silent {
    fn wake<'a>(
        &'a self,
        _wake: DmWake,
        _briefing: &'a [BriefingLine],
        _tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async { Ok(None) })
    }
}

/// The yard with the party in it, out of a fight, at a table that knows the bestiary.
async fn yard() -> Arc<TableLoop> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
    let engine = GameEngine::start("table", &dir, Some(7)).await;
    let engine = Arc::new(engine.expect("the engine"));
    let asked = engine.request("dm", Command::Bestiary {}).await;
    let Some(CommandResult::Bestiary { creatures }) = asked.expect("answered").result else {
        panic!("no bestiary");
    };
    let mut options = TableOptions::new(engine, Some(Handle("bren".into())), vec![]);
    options.seated = true;
    let (game, emits) = GameState::new(options);
    tokio::spawn(crate::state::write_out(emits, None, None, None));
    let mut lo = LoopOptions::new(game, Arc::new(Silent), vec![], None);
    lo.bestiary = creatures;
    let table = TableLoop::new(lo);
    let load = json!({"cmd": "load_scene", "scene_id": "stand_down_yard"});
    let answer = table.observed("dm", load).await.expect("the yard");
    assert!(answer.ok, "{answer:?}");
    table
}

/// The page "People" as the human has it now.
async fn people(table: &TableLoop) -> Vec<Person> {
    let ask = json!({"cmd": "get_state"});
    let state = table.observed("bren", ask).await.expect("answered");
    let Some(CommandResult::GetState { state }) = state.result else {
        panic!("no state: {state:?}");
    };
    table.table(|s| {
        s.met.sees(&s.names.people, &state);
        people_of(&state, &s.names, &s.met)
    })
}

fn marta<'a>(forms: &'a [String]) -> Bringing<'a> {
    Bringing {
        entry: "commoner",
        handle: "carter_1",
        near: Some("bren"),
        name: Some("a carter"),
        new_person: forms,
        ..Bringing::default()
    }
}

/// Rule B4: nobody is on "People" before the human hears who they are; then they are, and dead
/// once they died, and the dead don't come back in another scene.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn somebody_made_up_is_a_person_of_the_story() {
    let table = yard().await;
    let tools = &table.dm_tools;
    let forms = ["Marta Kell".to_owned(), "Marta".to_owned()];
    let placed = tools.place_creature(marta(&forms)).await.expect("answered");
    assert!(placed.ok, "{}", placed.text);
    assert!(placed.text.contains("person marta_kell"), "{}", placed.text);
    let memory = tools.just_made_up().expect("a line for the memory");
    assert!(memory.contains("Marta Kell"), "{memory}");

    let told = tools.narrate("A carter stops her mule.", None).await;
    assert!(told.expect("answered").ok);
    assert!(people(&table).await.is_empty());
    let told = tools.narrate("“Marta,” she says. “And you?”", None).await;
    assert!(told.expect("answered").ok);
    let met = people(&table).await;
    let [one] = met.as_slice() else {
        panic!("one person: {met:?}");
    };
    assert_eq!(
        (one.name.as_str(), one.state),
        ("Marta Kell", PersonState::Here)
    );

    assert_eq!(one.look.as_deref(), Some("a carter"));

    // One name is one person, and a name is a name.
    let twice = tools.place_creature(marta(&forms[1..])).await;
    let twice = twice.expect("answered");
    assert!(
        twice.text.contains("say person marta_kell"),
        "{}",
        twice.text
    );
    let carter = ["the carter".to_owned()];
    let what = tools
        .place_creature(marta(&carter))
        .await
        .expect("answered");
    assert!(!what.ok, "{}", what.text);

    // A save that starts the scene again keeps the story's people, not the seat's names.
    table.table(|s| {
        s.names.people.npcs.clear();
        s.know_made_up();
    });
    assert_eq!(people(&table).await.len(), 1);

    let both = ["bren".to_owned(), "marta_kell".to_owned()];
    let fight = tools.start_fight(&both, &FightTerms::default()).await;
    let begun = fight.expect("answered");
    let turned = "a foe of the party from here on: marta_kell";
    assert!(begun.ok && begun.text.contains(turned), "{}", begun.text);
    let bren = PlayerTools::new("bren", table.game.clone());
    let blow = json!({"option_id": "melee_attack/longsword", "targets": ["marta_kell"]});
    for _ in 0..12 {
        if !table.in_combat() {
            break;
        }
        if table.is_turn_of(&Handle("bren".into())) {
            bren.submit_decision(&blow).await.expect("answered");
            bren.end_turn().await.expect("answered");
        }
    }
    let told = tools.narrate("It is quiet again.", None).await;
    assert!(told.expect("answered").ok);
    let met = people(&table).await;
    assert_eq!(met[0].state, PersonState::Dead, "{met:?}");

    let again = Bringing {
        person: Some("marta_kell"),
        new_person: &[],
        ..marta(&forms)
    };
    let again = tools.place_creature(again).await.expect("answered");
    assert!(!again.ok && again.text.contains("dead"), "{}", again.text);
}

/// Rules B1 and B2: what no pack names comes from the bestiary, if the party could face it, and
/// one who stands here already can turn out to be somebody.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_bestiary_comes_as_far_as_the_party_can_face_it() {
    let table = yard().await;
    let tools = &table.dm_tools;
    let place = async |entry: &str, handle: &str| {
        let asked = Bringing {
            entry,
            handle,
            near: Some("bren"),
            ..Bringing::default()
        };
        tools.place_creature(asked).await.expect("answered")
    };
    let owlbear = place("owlbear", "owlbear_1").await;
    assert!(
        !owlbear.ok && owlbear.text.contains("Challenge Rating"),
        "{}",
        owlbear.text
    );
    assert!(!place("dragon", "dragon_1").await.ok);
    assert!(place("bandit", "bandit_1").await.ok);

    let forms = ["Dorn".to_owned()];
    let named = tools
        .is_somebody("bandit_1", &forms)
        .await
        .expect("answered");
    assert!(named.ok, "{}", named.text);
    let twice = tools.is_somebody("bandit_1", &["Abe".to_owned()]).await;
    assert!(!twice.expect("answered").ok);
    let told = tools.narrate("“Dorn,” says the bandit.", None).await;
    assert!(told.expect("answered").ok);
    let met = people(&table).await;
    let names: Vec<_> = met.iter().map(|p| (p.name.as_str(), p.state)).collect();
    assert_eq!(names, [("Dorn", PersonState::Here)]);
}

/// The pack's own person whom the scene has several creatures for (the first live game of the
/// rewritten Mill): whichever goblin gives up is Snitt, and nobody the file keeps elsewhere is.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_creature_of_the_scene_turns_out_to_be_the_packs_person() {
    let table = yard().await;
    let tools = &table.dm_tools;
    table.table(|s| {
        s.names.people.npcs.push(crate::seat_lines::PackPerson {
            id: "snitt".into(),
            names: vec!["Snitt".into()],
            stands: vec![crate::people::Stand {
                scene: "stand_down_yard".into(),
                handles: vec!["snag".into(), "rik".into()],
            }],
            ..Default::default()
        });
    });
    // The table knows the scene from the human's own view of it.
    assert!(people(&table).await.is_empty());
    let becomes = async |handle: &str| tools.becomes(handle, "snitt").await.expect("answered");
    let bren = becomes("bren").await;
    assert!(
        !bren.ok && bren.text.contains("one of snag, rik"),
        "{}",
        bren.text
    );
    let one = becomes("snag").await;
    assert!(one.ok, "{}", one.text);
    let other = becomes("rik").await;
    assert!(
        !other.ok && other.text.contains("is snag already"),
        "{}",
        other.text
    );
    // One creature is one person, and a person one creature, whichever way the Narrator asks.
    let named = tools.is_somebody("snag", &["Dorn".to_owned()]).await;
    let named = named.expect("answered");
    assert!(
        !named.ok && named.text.contains("is snitt already"),
        "{}",
        named.text
    );
    let told = tools.narrate("“Snitt,” says the goblin.", None).await;
    assert!(told.expect("answered").ok);
    let met = people(&table).await;
    let names: Vec<_> = met.iter().map(|p| (p.name.as_str(), p.state)).collect();
    assert_eq!(names, [("Snitt", PersonState::Here)]);
}

/// Somebody named where they stand is called on "People" by the name they were given, in the
/// letters it was given in.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_name_given_in_russian_stays_russian() {
    let table = yard().await;
    table.table(|s| s.names.language = Language::Ru);
    let forms = ["Дорн".to_owned(), "Дорна".to_owned()];
    let named = table.dm_tools.is_somebody("rik", &forms).await;
    assert!(named.expect("answered").ok);
    let told = table.dm_tools.narrate("— Дорн, — говорит он.", None).await;
    assert!(told.expect("answered").ok);
    let met = people(&table).await;
    let names: Vec<_> = met.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Дорн"]);
}
