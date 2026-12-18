//! CON-92: a made hero the arrivals book saved sits at the Mill (own-hero design §6.2). The cast
//! puts the hero at the human's seat in the seat of the companion who shares the hero's trade,
//! with the hero's name, and the Narrator's party text reads the hero's look there; the engine
//! builds that seat from the hero's build at the first scene. No model.
//!
//! One test in its own binary: it points `NAT20_CHARACTERS_DIR` at a temporary folder.

use std::path::Path;

use nat20_api_contract::Handle;
use nat20_api_server::{Server, template};
use nat20_table::live;
use nat20_table::made_hero::{self, Header};
use serde_json::{Value, json};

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
    made_hero::save(
        &build,
        &Header {
            name: "Ann".into(),
            pronouns: "she/her".into(),
            look: "Human. Tall, and thin as a mast. A burn on the left hand.".into(),
        },
    )
    .unwrap();

    let cast = live::cast_hero(&repo, "the_silent_mill", "ann").expect("the cast");
    let seat = made_hero::party_by_role("wizard").unwrap().left;
    assert_eq!(cast.human, Some(Handle(seat.to_owned())));
    assert_eq!(cast.seat_names().get(seat).map(String::as_str), Some("Ann"));
    assert!(cast.ai.iter().all(|(h, _, _)| h.0 != seat));
    assert_eq!(cast.ai.len(), 3);
    assert!(
        cast.pack.text.contains("thin as a mast"),
        "the Narrator reads the hero's look"
    );
    assert_eq!(cast.seats.len(), 1);
    assert_eq!(cast.seats[0].pregen, "ann");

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

    // A hero nobody saved.
    assert!(live::cast_hero(&repo, "the_silent_mill", "no_such_hero").is_err());
    let _ = std::fs::remove_dir_all(&dir);
}
