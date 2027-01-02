//! Tables on Fly, with a pretended Machines API that runs each game's Machine in this process
//! (CON-77, CON-104): the lobby makes one, a phone that knows only the link's key and a relay sits
//! down at it, and it goes when the phone is gone. No model, nothing off this machine.

use std::sync::Arc;

use cloud::{KEY, TOKEN, World, account, between, http, sit_down, until};
use nat20_lobby::{
    open::NotOpened,
    pass::Passes,
    pieces::{Gained, Piece},
};
use nat20_seat_contract::{Language, OpenStory};
use serde_json::{Value, json};
use tokio::sync::Notify;

mod cloud;

fn new(request: &str) -> OpenStory {
    OpenStory::New {
        request: request.into(),
        adventure: "the_silent_mill".into(),
        hero: None,
        language: Language::En,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_plays_on_its_own_machine_until_it_is_gone() {
    let mut world = World::new("plays", false, 4).await;
    let lobby = world.lobby("registry.fly.io/tables@sha256:one").await;
    let reader = account(lobby.book(), "reader-subject");
    let opened = lobby.open(&reader, new("one"), None).await.unwrap();
    let story = opened.story.clone().unwrap();

    // The link names the Machine's own key, and the phone needs nothing but it and the relay.
    let (phone, _seat, _) = sit_down(&opened.link).await;

    // Asked again, it is the same table; a player who has one is given no second Machine.
    let same = OpenStory::Continue {
        story: story.clone(),
    };
    assert_eq!(lobby.open(&reader, same, None).await.unwrap(), opened);
    let (state, asked) = world.cloud.seen().remove(0);
    assert_eq!((world.cloud.seen().len(), state), (1, "started"));
    let config = &asked["config"];
    assert_eq!(config["image"], "registry.fly.io/tables@sha256:one");
    assert_eq!(
        (&config["auto_destroy"], &config["restart"]["policy"]),
        (&json!(true), &json!("no"))
    );
    // Fly is told nothing of who plays (spec R2), and the record names our own id.
    for private in ["reader-subject", "reader@example.org", "A Reader", TOKEN] {
        assert!(!asked.to_string().contains(private), "{private}");
    }

    // A build that comes out meanwhile is for new games only.
    let newer = world.lobby("registry.fly.io/tables@sha256:two").await;
    let other = account(newer.book(), "another");
    newer.open(&other, new("one"), None).await.unwrap();
    let images: Vec<Value> = world.cloud.seen().into_iter().map(|(_, a)| a).collect();
    assert_eq!(
        images[0]["config"]["image"],
        "registry.fly.io/tables@sha256:one"
    );
    assert_eq!(
        images[1]["config"]["image"],
        "registry.fly.io/tables@sha256:two"
    );
    assert_eq!(world.cloud.seen()[0].0, "started", "a deploy stops no game");

    // The phone is gone: so is the Machine, and the story waits on the list.
    phone.close().await;
    until("the Machines go", || {
        world
            .cloud
            .seen()
            .iter()
            .all(|(state, _)| *state == "destroyed")
    })
    .await;
    until("the tables are out of the book", || {
        lobby.book().tables().unwrap().is_empty()
    })
    .await;
    let listed = lobby.book().stories(&reader).unwrap();
    assert_eq!((listed.len(), &listed[0].id), (1, &story));
    let runs = world.dir.join("00000000000001/runs");
    let run = std::fs::read_dir(runs)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let record = std::fs::read(run.join("run.json")).unwrap();
    let record: Value = serde_json::from_slice(&record).unwrap();
    assert_eq!(record["account"], *reader);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_machine_that_falls_over_leaves_nothing() {
    let mut world = World::new("falls", true, 2).await;
    let lobby = world.lobby("registry.fly.io/tables@sha256:one").await;
    let reader = account(lobby.book(), "reader");
    let refused = lobby.open(&reader, new("one"), None).await.unwrap_err();
    assert!(
        matches!(&refused, NotOpened::Failed(why) if why.contains("ended")),
        "{refused:?}"
    );
    assert_eq!(lobby.book().tables().unwrap(), []);
    assert!(lobby.book().stories(&reader).unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_table_is_stopped_to_make_room_for_another_story() {
    let mut world = World::new("stops", false, 600).await;
    let lobby = world.lobby("registry.fly.io/tables@sha256:one").await;
    let reader = account(lobby.book(), "reader");
    lobby.open(&reader, new("one"), None).await.unwrap();
    lobby.open(&reader, new("two"), None).await.unwrap();
    let states: Vec<_> = world.cloud.seen().iter().map(|(s, _)| *s).collect();
    assert_eq!(states, ["destroyed", "started"]);
    lobby.tidy().await.unwrap();
    assert_eq!(world.cloud.seen()[1].0, "started", "a live table is kept");
    assert_eq!(lobby.book().stories(&reader).unwrap().len(), 2);

    // A Machine that did not hear the answer says it is ready again.
    let held = lobby.book().tables().unwrap().remove(0);
    for (link, wanted) in [
        (held.link.unwrap(), true),
        ("nat20://cloud/other".into(), false),
    ] {
        let asked = http()
            .post(format!("{}/games/{}/ready", world.lobby_at, held.id))
            .bearer_auth(Passes::new(KEY).unwrap().of(&held.id))
            .json(&json!({"link": link}));
        let heard: Value = asked.send().await.unwrap().json().await.unwrap();
        assert_eq!(heard["wanted"], wanted);
    }

    // Nobody else speaks for a table.
    let table = lobby.book().tables().unwrap().remove(0).id;
    let passes = Passes::new(KEY).unwrap();
    for (pass, status) in [(passes.of("another"), 401), (passes.of(&table), 200)] {
        let url = format!("{}/games/{table}/left", world.lobby_at);
        let asked = http()
            .post(url)
            .bearer_auth(pass)
            .json(&json!({"place": "the yard"}));
        assert_eq!(asked.send().await.unwrap().status().as_u16(), status);
    }
    let listed = lobby.book().stories(&reader).unwrap();
    assert_eq!(listed[0].place.as_deref(), Some("the yard"));
}

/// The player leaves, and comes back to a new Machine that knows the story by its pieces alone
/// (CON-76, CON-150).
#[tokio::test(flavor = "multi_thread")]
async fn a_story_goes_on_on_another_machine() {
    let mut world = World::new("again", false, 1).await;
    let lobby = world.lobby("registry.fly.io/tables@sha256:one").await;
    let reader = account(lobby.book(), "reader");
    let opened = lobby.open(&reader, new("one"), None).await.unwrap();
    let story = opened.story.unwrap();
    let gone = || lobby.book().tables().unwrap().is_empty();
    until("the first Machine goes", gone).await;

    let folder = format!("accounts/{reader}/{story}");
    let names = || -> Vec<String> { world.objects.lock().unwrap().keys().cloned().collect() };
    // One piece, or two when the end of the game met the first on its way.
    let sent = names();
    assert!((1..=2).contains(&sent.len()), "{sent:?}");
    assert_eq!(sent[0], format!("{folder}/000001/00001.json"));
    let first: Piece = {
        let objects = world.objects.lock().unwrap();
        serde_json::from_str(objects.values().next().unwrap()).unwrap()
    };
    let run = first.story.as_ref().unwrap().run.clone();
    let record = first
        .files
        .iter()
        .find(|f| f.path == format!("runs/{run}/run.json"));
    assert!(record.unwrap().text.contains(&reader));

    // As if the party had reached the cellar before the player left: no model plays here.
    let save = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../nat20-table/tests/fixtures/scene-save.json"
    );
    let mut save: Value = serde_json::from_str(&std::fs::read_to_string(save).unwrap()).unwrap();
    for player in ["torva", "kit", "ilsa"] {
        save["agents"][player] = json!({"notes": [], "summaries": []});
    }
    save["agents"]["dm"] = json!({"memory": [], "summaries": []});
    let second = Piece {
        files: vec![Gained {
            path: format!("runs/{run}/scene-save.json"),
            from: 0,
            text: save.to_string(),
        }],
        ..first
    };
    let second = serde_json::to_string(&second).unwrap();
    let name = format!("{folder}/000001/{:05}.json", sent.len() + 1);
    world.objects.lock().unwrap().insert(name, second);

    let again = || OpenStory::Continue {
        story: story.clone(),
    };
    let opened = lobby.open(&reader, again(), None).await.unwrap();
    let (phone, _seat, _) = sit_down(&opened.link).await;
    // It begins at the scene the save is of, in a run of its own.
    let runs = world.dir.join("00000000000002/runs");
    let told = |run: std::io::Result<std::fs::DirEntry>| {
        std::fs::read_to_string(run.unwrap().path().join("transcript.jsonl")).unwrap_or_default()
    };
    let mut told = std::fs::read_dir(runs).unwrap().map(told);
    assert!(told.any(|run| run.contains("s5_mill_cellar starts again")));
    phone.close().await;
    until("the second Machine goes", gone).await;
    // Its folder has all of the story, so the next one reads no other.
    let objects = world.objects.lock().unwrap().clone();
    let own: Vec<_> = objects
        .iter()
        .filter(|(name, _)| name.contains("/000002/"))
        .collect();
    assert!(!own.is_empty());
    let whole: Piece = serde_json::from_str(own[0].1).unwrap();
    assert!(
        whole
            .files
            .iter()
            .any(|f| f.path.ends_with("/scene-save.json") && f.from == 0)
    );
    // No piece has a way into a table.
    let token = between(&opened.link, "token=", "&");
    assert!(objects.values().all(|piece| !piece.contains(token)));

    // Deleted, nothing of it is left.
    assert!(lobby.delete_story(&reader, &story).await.unwrap());
    assert_eq!(names(), Vec::<String>::new());
    assert!(matches!(
        lobby.open(&reader, again(), None).await,
        Err(NotOpened::NoStory)
    ));

    // Lost between its last piece and its word to the lobby, a story is over, not begun anew.
    let opened = lobby.open(&reader, new("two"), None).await.unwrap();
    let story = opened.story.unwrap();
    until("the third Machine goes", gone).await;
    let last = serde_json::to_string(&Piece::default()).unwrap();
    let name = format!("accounts/{reader}/{story}/000001/00009.json");
    world.objects.lock().unwrap().insert(name, last);
    assert_eq!(lobby.book().stories(&reader).unwrap().len(), 1);
    let refused = lobby
        .open(&reader, OpenStory::Continue { story }, None)
        .await;
    assert_eq!(refused.unwrap_err(), NotOpened::NoStory);
    assert!(lobby.book().stories(&reader).unwrap().is_empty());
}

/// A friend's app is as old as its last update (CON-167): it is given the newest build it can talk
/// to, whose image Fly keeps, and a story a later build played is not handed to an earlier one.
#[tokio::test(flavor = "multi_thread")]
async fn an_app_gets_the_newest_build_it_can_talk_to() {
    let mut world = World::new("builds", false, 600).await;
    world.lobby_of("tables:one", "old").await;
    world.lobby_of("tables:two", "old").await;
    let lobby = world.lobby_of("tables:three", "new").await;
    let reader = account(lobby.book(), "reader");
    let image = |world: &World| {
        let (_, asked) = world.cloud.seen().pop().unwrap();
        asked["config"]["image"].as_str().unwrap().to_owned()
    };

    let opened = lobby.open(&reader, new("one"), Some("old")).await.unwrap();
    assert_eq!(image(&world), "tables:two");
    let refused = lobby.open(&reader, new("one"), Some("unheard")).await;
    assert_eq!(refused, Err(NotOpened::OtherBuild));
    let same = lobby.open(&reader, new("one"), Some("old")).await;
    assert_eq!(same.as_ref(), Ok(&opened), "the table stands");

    // The player's other device was updated: the table it can't talk to gives way, and then the
    // story is too new for the first one, which changes nothing.
    let again = lobby.open(&reader, new("one"), Some("new")).await.unwrap();
    assert_ne!(again.link, opened.link);
    assert_eq!(image(&world), "tables:three");
    let refused = lobby.open(&reader, new("one"), Some("old")).await;
    assert_eq!(refused, Err(NotOpened::OtherBuild));
    let same = lobby.open(&reader, new("one"), None).await;
    assert_eq!(same, Ok(again));

    // The image an older app asked for is held by a Machine that never runs, and is no table.
    lobby.keep_builds().await.unwrap();
    lobby.keep_builds().await.unwrap();
    lobby.tidy().await.unwrap();
    let held = |world: &World| -> Vec<String> {
        let seen = world.cloud.seen().into_iter();
        let held = seen.filter(|(state, asked)| {
            *state == "created" && asked["config"]["metadata"]["nat20_keeps"].is_string()
        });
        let held = held.map(|(_, asked)| asked["config"]["image"].as_str().unwrap().into());
        let mut held: Vec<String> = held.collect();
        held.sort();
        held
    };
    assert_eq!(held(&world), ["tables:two"], "the lobby runs the other");
    // The lobby looks as it starts.
    world.lobby_of("tables:four", "newer").await;
    until("the next image is held", || {
        held(&world) == ["tables:three", "tables:two"]
    })
    .await;
}

/// A lobby that went back to an earlier image (CON-167) leaves the table that runs alone, and does
/// not hand that image a story the later one played.
#[tokio::test(flavor = "multi_thread")]
async fn a_rollback_opens_no_story_of_the_later_build() {
    let mut world = World::new("rollback", false, 600).await;
    world.lobby_of("tables:one", "old").await;
    let lobby = world.lobby_of("tables:two", "old").await;
    let reader = account(lobby.book(), "reader");
    let opened = lobby.open(&reader, new("one"), Some("old")).await.unwrap();

    let lobby = world.lobby_of("tables:one", "old").await;
    let same = lobby.open(&reader, new("one"), Some("old")).await;
    assert_eq!(same, Ok(opened), "its table still runs");
    lobby.open(&reader, new("two"), Some("old")).await.unwrap();
    let (_, asked) = world.cloud.seen().pop().unwrap();
    assert_eq!(asked["config"]["image"], "tables:one");
    for wires in [Some("old"), None] {
        let refused = lobby.open(&reader, new("one"), wires).await;
        assert_eq!(refused, Err(NotOpened::OtherBuild));
    }

    let lobby = world.lobby_of("tables:three", "old").await;
    lobby.open(&reader, new("one"), Some("old")).await.unwrap();
}

/// A later build may save a story although `/open` failed (CON-167): Fly's answer that its Machine
/// was made got lost, and the Machine had been told to go on. The story is then not for an earlier one.
#[tokio::test(flavor = "multi_thread")]
async fn a_machine_that_saved_before_its_open_failed_counts() {
    let mut world = World::new("lost", false, 600).await;
    let lobby = world.lobby_of("tables:one", "old").await;
    let reader = account(lobby.book(), "reader");
    let opened = lobby.open(&reader, new("one"), None).await.unwrap();
    lobby.open(&reader, new("two"), None).await.unwrap();

    let lobby = world.lobby_of("tables:two", "new").await;
    let lost = Arc::new(Notify::new());
    *world.cloud.loses.lock().unwrap() = Some(lost.clone());
    let (asked, who) = (lobby.clone(), reader.clone());
    let opening = tokio::spawn(async move { asked.open(&who, new("one"), Some("new")).await });
    let second = format!("accounts/{reader}/{}/000002/", opened.story.unwrap());
    until("the later build saves", || {
        let objects = world.objects.lock().unwrap();
        objects.keys().any(|name| name.starts_with(&second))
    })
    .await;
    lost.notify_one();
    let failed = opening.await.unwrap();
    assert!(matches!(failed, Err(NotOpened::Failed(_))), "{failed:?}");
    let refused = lobby.open(&reader, new("one"), Some("old")).await;
    assert_eq!(refused, Err(NotOpened::OtherBuild));
}
