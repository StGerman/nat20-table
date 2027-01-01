//! CON-92: a made hero the arrivals book saved sits at the Mill (own-hero design §6.2). The cast
//! puts the hero at the human's seat in the seat of the companion who shares the hero's trade,
//! with the hero's name, and the Narrator's party text reads the hero's look there; the engine
//! builds that seat from the hero's build at the first scene. No model.
//!
//! One test in its own binary: it points `NAT20_CHARACTERS_DIR` at a temporary folder.

use std::path::Path;

use nat20_api_contract::{Handle, PregenFile};
use nat20_api_server::{Server, template};
use nat20_table::live;
use nat20_table::made_hero::{self, Header};
use serde_json::{Value, json};

fn save(build: &PregenFile, name: &str, pronouns: &str, look: &str) {
    let header = Header {
        name: name.into(),
        pronouns: pronouns.into(),
        look: look.into(),
        oath: None,
    };
    made_hero::save(build, &header).unwrap();
}

/// A story that goes on from its scene's start (CON-149) has Ann in the seat again.
fn goes_on(
    call: &mut impl FnMut(&str, Value) -> Value,
    scene: &str,
    seats: &impl serde::Serialize,
    seat: &str,
) {
    let saved = call("dm", json!({ "cmd": "save_roster" }));
    let roster = &saved["result"]["roster"];
    let resume = json!({ "flags": [] });
    call(
        "dm",
        json!({ "cmd": "new_session", "roster": roster, "resume": resume }),
    );
    call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": scene, "cast": seats }),
    );
    let sheet = call("dm", json!({ "cmd": "get_sheet", "actor": seat }));
    assert_eq!(sheet["result"]["sheet"]["name"], "Ann", "{sheet}");
}

/// A hero whose saved party holds a companion dead sits with the two who are left (API-122,
/// CON-155): nobody plays the third seat.
fn sits_with_those_who_are_left(repo: &Path, cast: &live::Cast) {
    let fell = cast.ai[0].0.0.clone();
    let dead = (
        std::slice::from_ref(&fell),
        nat20_seat_contract::Language::En,
    );
    let fewer =
        live::cast_hero_without(repo, "the_silent_mill", ("ann", live::HeroAt::Phone), dead)
            .expect("fewer");
    assert_eq!(fewer.ai.len(), 2);
    assert!(fewer.ai.iter().all(|(h, _, _)| h.0 != fell));
    assert_eq!(fewer.human, cast.human);
    assert!(fewer.fallen_line.is_some(), "the Narrator is told");
}

#[test]
fn a_saved_hero_takes_the_companions_seat_at_the_mill() {
    let dir = std::env::temp_dir().join(format!("hero-at-the-mill-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: the only test in this binary, so no other thread reads the environment.
    unsafe { std::env::set_var(nat20_api_server::paths::CHARACTERS_DIR_VAR, &dir) };
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

    let species = template::read_species().unwrap();
    let human = species
        .species
        .iter()
        .find(|s| s.species == "nat20_core::species.human")
        .unwrap();
    let wizard = template::read("wizard").unwrap();
    let build = template::compose(&wizard, human, None, "ann", "Ann").unwrap();
    let build = template::at_level_two(&wizard, &build);
    save(
        &build,
        "Ann",
        "she/her",
        "Human. Tall, and thin as a mast. A burn on the left hand.",
    );

    let cast = live::cast_hero(&repo, "the_silent_mill", "ann").expect("the cast");
    let seat = made_hero::party_by_role("wizard").unwrap().left;
    assert_eq!(cast.human, Some(Handle(seat.to_owned())));
    assert_eq!(cast.seat_names().get(seat).map(String::as_str), Some("Ann"));
    // A Russian seat names the hero, who has no Russian name, by the name on the card (CON-82).
    let ru = nat20_seat_contract::Language::Ru;
    assert_eq!(
        cast.seat_names_in(ru).get(seat).map(String::as_str),
        Some("Ann")
    );
    let words = cast.seat_ru_names(ru).expect("the words");
    assert_eq!(words.get(seat).map(String::as_str), Some("Ann"));
    assert!(cast.ai.iter().all(|(h, _, _)| h.0 != seat));
    assert_eq!(cast.ai.len(), 3);
    assert!(
        cast.pack.text.contains("thin as a mast"),
        "the Narrator reads the hero's look"
    );
    assert_eq!(cast.seats.len(), 1);
    assert_eq!(cast.seats[0].pregen, "ann");
    // The party record carries her name (Copilot on table #836): the Narrator's party block and
    // the people book read it.
    let member = cast
        .pack
        .adventure
        .party
        .iter()
        .find(|m| m.handle == seat)
        .unwrap();
    assert_eq!(member.names, Some(vec!["Ann".to_string()]));

    // The engine builds the seat from the hero's build: the sheet is Ann's, a level 2 wizard.
    let mut server = Server::with_data_dir(cast.dir.clone());
    let mut n = 0;
    let mut call = |viewer: &str, mut request: Value| -> Value {
        n += 1;
        request["v"] = json!(1);
        request["id"] = json!(format!("m-{n}"));
        request["viewer"] = json!(viewer);
        let response: Value =
            serde_json::from_str(&server.handle_line(&request.to_string())).unwrap();
        assert_eq!(response["ok"], true, "{request}: {response}");
        response
    };
    call("dm", json!({ "cmd": "new_session" }));
    let first = cast.pack.adventure.scenes[0].id.clone();
    call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": first, "cast": cast.seats }),
    );
    let sheet = call("dm", json!({ "cmd": "get_sheet", "actor": seat }));
    let sheet = &sheet["result"]["sheet"];
    assert_eq!(sheet["name"], "Ann", "{sheet}");
    assert_eq!(sheet["level"], 2, "{sheet}");

    goes_on(&mut call, &first, &cast.seats, seat);

    sits_with_those_who_are_left(&repo, &cast);

    // A hero nobody saved.
    assert!(live::cast_hero(&repo, "the_silent_mill", "no_such_hero").is_err());

    // A book never names a hero after a companion's folder (Bren's build is `fighter_l2`)...
    assert_eq!(made_hero::hero_id("Bren"), "bren_2");
    // ...and a hero saved as `bren` all the same is read from the player's folder, not Bren's.
    let fighter = template::read("fighter").unwrap();
    let build = template::compose(&fighter, human, None, "bren", "Bram").unwrap();
    save(
        &build,
        "Bram",
        "he/him",
        "Human. A miller's son with flour in his beard.",
    );
    let cast = live::cast_hero(&repo, "the_silent_mill", "bren").expect("Bram's cast");
    let seat = made_hero::party_by_role("fighter").unwrap().left;
    assert_eq!(
        cast.seat_names().get(seat).map(String::as_str),
        Some("Bram")
    );
    assert!(cast.pack.text.contains("flour in his beard"), "Bram's look");

    // A characters folder named relative to where the server runs (Copilot on table #836).
    std::env::set_current_dir(dir.parent().unwrap()).unwrap();
    // SAFETY: as above.
    unsafe {
        std::env::set_var(
            nat20_api_server::paths::CHARACTERS_DIR_VAR,
            dir.file_name().unwrap(),
        )
    };
    let cast =
        live::cast_hero(&repo, "the_silent_mill", "ann").expect("Ann from a relative folder");
    assert!(cast.pack.text.contains("thin as a mast"));
    let _ = std::fs::remove_dir_all(&dir);
}
