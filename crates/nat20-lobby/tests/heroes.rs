//! A hero of the player's own in the cloud (CON-129, CON-144): made in the arrivals book on one
//! Machine, kept by the lobby, and seated at a story on another. The Machines are in this process.
//! No model: the phone says of every turn that it came to nothing, and the clerk goes by his book.
//!
//! One test in its own binary: it points `NAT20_CHARACTERS_DIR` at a temporary folder.

use std::time::Duration;

use cloud::{World, account, heard, of_link, sit_down, until};
use nat20_lobby::{
    open::NotOpened,
    pieces::{Gained, Piece},
};
use nat20_runtime::{TableLine, TableWindow};
use nat20_seat_contract::{Language, OpenStory, PACK_VERSIONS};
use serde_json::json;

mod cloud;

/// The phone's side of the agent wire, and its epoch.
async fn no_model(phone: &TableLine, link: &str) -> (TableWindow, u64) {
    let said = of_link(link);
    let path = format!("/table/{}/agents?relay={}", said["table"], said["relay"]);
    let mut agents = phone.window(&path).await.unwrap();
    let id = nat20_runtime::wires::agent();
    let hello =
        json!({"type": "hello", "wire": id.version, "hash": id.hash, "pack": PACK_VERSIONS});
    agents.say.send(hello.to_string()).await.unwrap();
    let welcome = heard(&mut agents).await;
    assert_eq!(welcome["type"], "welcome", "{welcome}");
    (agents, welcome["epoch"].as_u64().unwrap())
}

/// Answers the clerk to the book's last page: the first answer to each question, and nothing to any
/// "but". Every turn of his model fails.
async fn fill_the_book(seat: &mut TableWindow, (agents, epoch): &mut (TableWindow, u64)) {
    let resume = json!({"type": "resume", "seq": 0}).to_string();
    seat.say.send(resume).await.unwrap();
    let (mut choices, mut asked) = (Vec::new(), None);
    loop {
        let said = tokio::select! {
            said = heard(seat) => said,
            wake = heard(agents) => {
                if wake["type"] == "wake" {
                    let failed = json!({"type": "turn_failed", "epoch": epoch, "wake": wake["wake"],
                        "failure": "model_error", "retryable": false});
                    agents.say.send(failed.to_string()).await.unwrap();
                }
                continue;
            }
        };
        let event = &said["event"];
        if event["kind"] == "end" {
            return;
        }
        if event["kind"] == "options" {
            choices = event["choices"].as_array().unwrap().clone();
        }
        if said["type"] == "ask" {
            asked = Some(said["id"].clone());
        }
        let Some(id) = &asked else { continue };
        let choice = ["Sign.", "That's me.", "Say nothing."]
            .into_iter()
            .find_map(|label| choices.iter().find(|choice| choice["label"] == label));
        let intent = if let Some(choice) = choice {
            json!({"kind": "option", "number": choice["number"]})
        } else if said["type"] == "suggest" && said["state"] == "rows" {
            json!({"kind": "text", "text": said["rows"][0],
                "suggestion": {"n": 1, "edited": false}})
        } else {
            continue;
        };
        let answer = json!({"type": "intent", "id": id, "intent": intent});
        seat.say.send(answer.to_string()).await.unwrap();
        (choices, asked) = (Vec::new(), None);
    }
}

fn with(hero: &str, request: &str, adventure: &str) -> OpenStory {
    OpenStory::New {
        request: request.into(),
        adventure: adventure.into(),
        hero: Some(hero.into()),
        language: Language::En,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_hero_made_on_one_machine_sits_at_a_table_on_another() {
    let heroes = std::env::temp_dir().join(format!("nat20-cloud-heroes-{}", std::process::id()));
    // SAFETY: the only test in this binary, and nothing of it reads the environment yet.
    unsafe { std::env::set_var("NAT20_CHARACTERS_DIR", &heroes) };
    let mut world = World::new("heroes", false, 2).await;
    let lobby = world.lobby("registry.fly.io/tables@sha256:one").await;
    let book = lobby.book();
    let reader = account(book, "reader");
    let gone = || book.tables().unwrap().is_empty();

    let language = Language::En;
    let visit = lobby
        .open(&reader, OpenStory::Arrivals { language }, None)
        .await;
    let visit = visit.unwrap();
    assert_eq!(visit.story, None);
    let (phone, mut seat, _) = sit_down(&visit.link).await;
    let mut agents = no_model(&phone, &visit.link).await;
    let filled = fill_the_book(&mut seat, &mut agents);
    let filled = tokio::time::timeout(Duration::from_secs(60), filled).await;
    filled.expect("the book closes");
    until("the lobby has the hero", || {
        !book.heroes(&reader).unwrap().is_empty()
    })
    .await;
    assert!(!gone(), "the book's last page is still open");
    let hero = book.heroes(&reader).unwrap().remove(0).listed();
    assert_eq!((hero.level, hero.travelled, &hero.story), (1, false, &None));
    let doodle = hero.doodle.unwrap().light;
    assert!(doodle.starts_with("heroes/light/"), "{doodle}");

    // The first story of their own, on a Machine whose disk has never seen them.
    let first = with(&hero.id, "one", "the_lodgers_birthday");
    let opened = lobby.open(&reader, first, None).await.unwrap();
    let (phone, _seat, hello) = sit_down(&opened.link).await;
    assert!(hello.to_string().contains(&hero.name), "{hello}");
    let now = book.heroes(&reader).unwrap().remove(0);
    assert_eq!(now.story, opened.story);
    let second = with(&hero.id, "two", "the_silent_mill");
    let refused = lobby.open(&reader, second, None).await;
    assert_eq!(refused.unwrap_err(), NotOpened::HeroBusy);

    // Left and opened again, the hero comes with the story.
    phone.close().await;
    until("the Machine goes", gone).await;
    let build = format!("characters/{}/build.json", now.hero.files.id);
    let kept = world.objects.lock().unwrap().values().any(|piece| {
        let piece: Piece = serde_json::from_str(piece).unwrap();
        piece.files.iter().any(|file| file.path == build)
    });
    assert!(kept, "{build}");
    let story = opened.story.unwrap();
    let again = || OpenStory::Continue {
        story: story.clone(),
    };
    let second = lobby.open(&reader, again(), None).await;
    let (phone, _seat, hello) = sit_down(&second.unwrap().link).await;
    assert!(hello.to_string().contains(&hero.name), "{hello}");
    phone.close().await;
    until("the last Machine goes", gone).await;
    assert_eq!(world.cloud.seen().len(), 3);

    // Over, the story gives its hero back as it left them, and they are free for another.
    let path = format!("characters/{}/last.md", now.hero.files.id);
    let (from, text) = (0, "The end.".to_owned());
    let files = vec![Gained { path, from, text }];
    let last = Piece {
        files,
        ..Piece::default()
    };
    let name = format!("accounts/{reader}/{story}/000002/00099.json");
    let last = serde_json::to_string(&last).unwrap();
    world.objects.lock().unwrap().insert(name, last);
    let over = lobby.open(&reader, again(), None).await;
    assert_eq!(over.unwrap_err(), NotOpened::NoStory);
    let now = book.heroes(&reader).unwrap().remove(0);
    assert_eq!(now.story, None);
    assert_eq!(now.hero.files.files["last.md"], "The end.");

    assert!(lobby.delete_account(&reader).await.unwrap());
    assert!(book.heroes(&reader).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&heroes);
}
