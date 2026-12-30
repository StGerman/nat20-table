//! CON-154: a made hero the arrivals book saved is cast into a pack seated by role (rules S3 to
//! S5 of `docs/design/prologue-party-and-handoff-design.md`). The cast carries the seating for
//! the hero's trade and no `load_scene.cast`; each companion's class is their own build's; the
//! engine stands the hero alone in the first scene and the company as the headers add it; and
//! such a pack starts only with a hero. No model.
//!
//! One test in its own binary: it points `NAT20_STUDIO` and `NAT20_CHARACTERS_DIR` at temporary
//! folders.

use std::path::Path;

use nat20_api_server::{Server, paths, template};
use nat20_table::live;
use nat20_table::made_hero::{self, Header};
use nat20_table::pack::places::{scene_places, write_pack_places};
use nat20_table::pack::read::{pack_world, read_skeleton, read_text_scenes};
use serde_json::{Value, json};

/// A studio with one small pack seated by role; the world, the lore, the characters and the
/// Mill are the build's own.
fn small_studio(root: &Path) {
    let studio = nat20_table::pack::studio();
    let dir = root.join("scenarios/the_first_hour");
    std::fs::create_dir_all(dir.join("scenes")).unwrap();
    std::fs::create_dir_all(dir.join("prose/npcs")).unwrap();
    for folder in ["lore", "worlds", "characters", "scenarios/the_silent_mill"] {
        std::os::unix::fs::symlink(studio.join(folder), root.join(folder)).unwrap();
    }
    let skeleton = json!({
        "format_version": 2, "id": "the_first_hour", "title": "The first hour",
        "licence": "CC-BY-NC-4.0", "credit": "nat20-table contributors",
        "prose": ["prose/adventure.md"],
        "site": {"map": "wend", "place": "midwend"},
        "then": "the_silent_mill",
        "npcs": [{"id": "show_owner", "role": "left", "prose": "prose/npcs/show_owner.md",
                  "stat_block": "knight_of_the_show"}],
        "stat_blocks": [{"id": "knight_of_the_show", "monster": "commoner", "side": "neutral"}],
        "scenes": [{"id": "p1_quay"}, {"id": "p2_gate"}, {"id": "p3_yard"}],
    });
    let write = |file: &str, text: &str| std::fs::write(dir.join(file), text).unwrap();
    write("adventure.json", &skeleton.to_string());
    write("prose/adventure.md", "The hero's first hour.\n");
    write("prose/npcs/show_owner.md", "Owns the show.\n");
    write(
        "scenes/p1_quay.md",
        "---\nplace: cork_outer_quay\ntitle: The outer quay\ncompany: []\n---\n\nThe quay.\n",
    );
    write(
        "scenes/p2_gate.md",
        "---\nplace: wendmouth_quay_gate\ntitle: The gate\ncompany: [saltmouth]\n---\n\nThe gate.\n",
    );
    write(
        "scenes/p3_yard.md",
        "---\nplace: halfway_yard\ntitle: The yard\ncompany: [saltmouth, halfway]\nhere: [show_owner]\n---\n\nThe yard.\n",
    );
    // The scene files, as `pack places` writes them: they place no party.
    let adventure = read_skeleton(&dir).expect("the skeleton");
    let world = pack_world(&dir, &adventure).expect("the pack's world");
    let text = read_text_scenes(&dir).expect("the scenes");
    write_pack_places(&dir, &world, &scene_places(&adventure, &text)).expect("the scene files");
}

#[test]
fn a_saved_hero_is_cast_into_a_company_seated_by_role() {
    let root = std::env::temp_dir().join(format!("hero-in-a-company-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let heroes = root.join("heroes");
    small_studio(&root.join("studio"));
    // SAFETY: the only test in this binary, so no other thread reads the environment.
    unsafe {
        std::env::set_var(paths::STUDIO_VAR, root.join("studio"));
        std::env::set_var(paths::CHARACTERS_DIR_VAR, &heroes);
    }
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

    let species = template::read_species().unwrap();
    let human = &species.species[0];
    let wizard = template::read("wizard").unwrap();
    let build = template::compose(&wizard, human, None, "ann", "Ann").unwrap();
    let build = template::at_level_two(&wizard, &build);
    let header = Header {
        name: "Ann".into(),
        pronouns: "she/her".into(),
        look: "Tall, and thin as a mast.".into(),
        oath: None,
    };
    made_hero::save(&build, &header).unwrap();

    let cast = live::cast_hero(&repo, "the_first_hour", "ann").expect("the cast");
    let route = made_hero::party_by_role("wizard").unwrap();
    let seating = cast.seating.clone().expect("the seating");
    assert_eq!(seating.route, route);
    assert_eq!(seating.hero, "ann");
    assert!(
        cast.seats.is_empty(),
        "the hero joins, and no file's seat is recast"
    );
    assert_eq!(cast.human.as_ref().map(|h| h.0.as_str()), Some(route.left));
    assert_eq!(
        cast.seat_names().get(route.left).map(String::as_str),
        Some("Ann")
    );
    // The three companions are the AI players, each with the class of their own build.
    let mut ai: Vec<&str> = cast.ai.iter().map(|(h, _, _)| h.0.as_str()).collect();
    ai.sort_unstable();
    let mut companions = seating.companions().to_vec();
    companions.sort_unstable();
    assert_eq!(ai, companions);
    assert!(cast.ai.iter().all(|(_, _, class)| !class.is_empty()));

    // The engine stands whoever the seating says, scene by scene.
    let mut server = Server::with_data_dir(cast.dir.clone());
    let mut n = 0;
    let mut call = |mut request: Value| -> Value {
        n += 1;
        request["v"] = json!(1);
        request["id"] = json!(format!("c-{n}"));
        request["viewer"] = json!("dm");
        let response: Value =
            serde_json::from_str(&server.handle_line(&request.to_string())).unwrap();
        assert_eq!(response["ok"], true, "{request}: {response}");
        response
    };
    call(json!({ "cmd": "new_session" }));
    let mut present: Vec<String> = Vec::new();
    for (scene, size) in [("p1_quay", 1), ("p2_gate", 2), ("p3_yard", 4)] {
        let join = seating.join(scene, &present);
        call(json!({ "cmd": "load_scene", "scene_id": scene, "party": present, "join": join }));
        present.extend(join.into_iter().map(|seat| seat.handle.0));
        assert_eq!(present.len(), size, "{scene}");
    }
    let sheet = call(json!({ "cmd": "get_sheet", "actor": route.left }));
    let sheet = &sheet["result"]["sheet"];
    assert_eq!(sheet["name"], "Ann", "{sheet}");
    assert_eq!(sheet["level"], 2, "{sheet}");

    // Who stands turns on the hero's trade, so such a pack starts only with a hero.
    let no_hero = live::cast(&repo, "the_first_hour", true).err();
    let no_hero = no_hero.expect("refused with no hero");
    assert!(no_hero.contains("only with a made hero"), "{no_hero}");
    // The Mill is seated as before: the hero's seat is recast at each load.
    let mill = live::cast_hero(&repo, "the_silent_mill", "ann").expect("the Mill's cast");
    assert!(mill.seating.is_none());
    assert_eq!(mill.seats.len(), 1);
    let _ = std::fs::remove_dir_all(&root);
}
