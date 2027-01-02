//! CON-154: a made hero the arrivals book saved is cast into a pack seated by role (rules S3 to
//! S5 of `docs/design/prologue-party-and-handoff-design.md`). The cast carries the seating for
//! the hero's trade and no `load_scene.cast`; each companion's class is their own build's; the
//! engine stands the hero alone in the first scene and the company as the headers add it; and
//! such a pack starts only with a hero. The words of the route come with the cast (rules S7,
//! S9 and O1): each companion's prompt holds this route's notes, the Narrator's pack names the
//! one who left, and his line says who is who. No model.
//!
//! One test in its own binary: it points `NAT20_STUDIO` and `NAT20_CHARACTERS_DIR` at temporary
//! folders.

use std::collections::HashMap;
use std::path::Path;

use nat20_api_contract::{Command, Handle};
use nat20_api_server::{Server, paths, template};
use nat20_seat_contract::Language;
use nat20_table::engine::GameEngine;
use nat20_table::floor::{NamingLine, named_in};
use nat20_table::live::{self, HeroAt};
use nat20_table::made_hero::{self, Header};
use nat20_table::pack::places::{scene_places, write_pack_places};
use nat20_table::pack::read::{pack_world, read_skeleton, read_text_scenes};
use nat20_table::roster::{Party, PartyChoice};
use nat20_table::state::TableEngine;
use nat20_table::table_loop::NoNext;
use serde_json::{Value, json};

/// The build's characters folder with each of the four companions' cards given both notes for
/// each other route; everything else in it is the build's own.
fn companions_with_notes(studio: &Path, root: &Path) {
    let (from, to) = (studio.join("characters"), root.join("characters"));
    std::fs::create_dir_all(&to).unwrap();
    let company = made_hero::COMPANY.map(|c| c.handle);
    for entry in std::fs::read_dir(&from).unwrap() {
        let name = entry.unwrap().file_name();
        let who = name.to_string_lossy();
        if !company.contains(&&*who) {
            std::os::unix::fs::symlink(from.join(&name), to.join(&name)).unwrap();
            continue;
        }
        std::fs::create_dir_all(to.join(&name)).unwrap();
        let build = Path::new(&name).join("build.json");
        std::fs::copy(from.join(&build), to.join(&build)).unwrap();
        let card = Path::new(&name).join("character.md");
        // The test's own notes stand in place of the card's (a real card keeps the notes of
        // the pack that is played).
        let written = std::fs::read_to_string(from.join(&card)).unwrap();
        let mut text = nat20_table::pack::company::without_route_notes(&written);
        for left in company.iter().filter(|left| **left != who) {
            text.push_str(&format!(
                "\n## Route {left}: until the green\n\n{left} left this autumn.\n\n## Route {left}: after\n\nThe new hand has {left}'s place.\n"
            ));
        }
        std::fs::write(to.join(&card), text).unwrap();
    }
}

/// A studio with one small pack seated by role; the world, the lore and the Mill are the
/// build's own, and the companions are the build's with their route notes written.
fn small_studio(root: &Path) {
    let studio = nat20_table::pack::studio();
    let dir = root.join("scenarios/the_first_hour");
    std::fs::create_dir_all(dir.join("scenes")).unwrap();
    std::fs::create_dir_all(dir.join("prose/npcs")).unwrap();
    for folder in ["lore", "worlds", "scenarios/the_silent_mill"] {
        std::os::unix::fs::symlink(studio.join(folder), root.join(folder)).unwrap();
    }
    companions_with_notes(&studio, root);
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

    words_of_the_route(&cast, route.left);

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
    // At the Mill a companion's prompt holds what is true after the green alone, and at a
    // table with no made hero no note at all (rule S7).
    assert!(mill.route_line.is_none());
    for (who, card, _) in &mill.ai {
        assert!(card.contains("## The company now"), "{}: {card}", who.0);
        assert!(card.contains("The new hand has ilsa's place."), "{card}");
        assert!(!card.contains("left this autumn"), "{}: {card}", who.0);
    }
    let pregens = live::cast(&repo, "the_silent_mill", true).expect("the Mill's own cast");
    for (who, card, _) in &pregens.ai {
        assert!(!card.contains("## The company now"), "{}: {card}", who.0);
        assert!(!card.contains("The new hand has"), "{}: {card}", who.0);
    }
    the_mill_takes_the_party(&repo, &root, &cast);
    an_ai_player_plays_the_hero(&repo, route.left);
    let _ = std::fs::remove_dir_all(&root);
}

/// Rule H3's last step (CON-155): before the seat hears that the Mill follows, the table checks
/// that the Mill takes the party as the first hour's engine holds it, with the hero in the seat
/// of the one who left, and only then writes the party's file; a party the Mill does not take
/// leaves the file as it was, and a party file the Mill's engine refuses is not taken.
fn the_mill_takes_the_party(repo: &Path, root: &Path, cast: &live::Cast) {
    let seating = cast.seating.clone().expect("the seating");
    let site = serde_json::to_value(cast.pack.adventure.site.as_ref().expect("a site")).unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async {
        let rosters = root.join("party");
        let party = Party::open(&rosters, "party", PartyChoice::New).expect("the party");
        let engine =
            GameEngine::start_with_roster("hour", &cast.dir, Some(1), Some(site), None, None);
        let engine = engine.await.expect("the engine");
        let mut present: Vec<String> = Vec::new();
        for scene in ["p1_quay", "p2_gate", "p3_yard"] {
            let join = seating.join(scene, &present);
            let load = Command::LoadScene {
                scene_id: scene.into(),
                party: present.iter().cloned().map(Handle).collect(),
                cast: Vec::new(),
                join: join.clone(),
                released: Vec::new(),
            };
            let loaded = engine.request("dm", load).await.expect("answered");
            assert!(loaded.ok, "{scene}: {:?}", loaded.error);
            present.extend(join.into_iter().map(|seat| seat.handle.0));
        }
        // A hero the Mill has no seat for: it does not take the party, and no file is written.
        let file = rosters.join("party.json");
        let nobody = ("the_silent_mill", "nobody_made_this", HeroAt::Phone);
        let refused = live::hands_on(repo, nobody, &party, &engine, "hour", Language::En).await;
        assert!(matches!(refused, Err(NoNext::NotTaken(_))), "{refused:?}");
        assert!(!file.exists(), "the party's file stays as it was: none");

        // The Mill takes the party as the hour's engine holds it, and then the file is written.
        let ann = ("the_silent_mill", "ann", HeroAt::Phone);
        let handed = live::hands_on(repo, ann, &party, &engine, "hour", Language::En).await;
        let sha = handed.expect("the Mill takes the party");
        let saved = party.as_saved().expect("the party file");
        assert_eq!(saved.loaded.as_ref().expect("a roster").sha256, sha);

        // The file names a build nobody has: the Mill's engine refuses it, so nothing follows.
        let text = std::fs::read_to_string(&file).expect("the party file");
        assert!(text.contains("\"ann\""), "{text}");
        std::fs::write(&file, text.replace("\"ann\"", "\"nobody_made_this\"")).unwrap();
        let changed = party.as_saved().expect("the changed file");
        let refused = live::takes(repo, ann, &changed, Language::En).await;
        let refused = refused.expect_err("a party the Mill does not take");
        assert!(refused.contains("party"), "{refused}");
    });
}

/// CON-92's last part: at an all-AI table the hero's seat is an AI player's, with the book's
/// entry for a card and the hero's trade for a class, and the company is seated as for a hero at
/// a phone. The seat's handle is the name of the one who left, so talk about her calls on nobody:
/// the hero's player answers to the hero's own name.
fn an_ai_player_plays_the_hero(repo: &Path, left: &str) {
    let nobody_dead: (&[String], Language) = (&[], Language::En);
    let ann = ("ann", HeroAt::AiSeat);
    let cast = live::cast_hero_without(repo, "the_first_hour", ann, nobody_dead).expect("the cast");
    assert!(cast.human.is_none(), "nobody sits at a phone");
    assert_eq!(cast.hero_seat.as_ref().map(|h| h.0.as_str()), Some(left));
    assert!(cast.seating.is_some() && cast.route_line.is_some());
    assert_eq!(cast.ai.len(), 4, "the hero and the three companions");
    let (_, card, class) = cast
        .ai
        .iter()
        .find(|(h, _, _)| h.0 == left)
        .expect("a player");
    assert_eq!(class, "wizard");
    assert!(card.starts_with("# Ann\n"), "{card}");
    assert!(card.contains("Tall, and thin as a mast."), "{card}");
    assert!(!card.contains("## The company now"), "{card}");
    assert_eq!(cast.seat_names().get(left).map(String::as_str), Some("Ann"));
    // The Narrator is told whose story it is: the adventure's "the human" is Ann.
    assert_eq!(cast.heros_story(), Some(("Ann".into(), left.to_owned())));
    // The other players hear her by her name, not by the seat's (AGT-227).
    let called = HashMap::from([(Handle(left.to_owned()), "Ann".to_string())]);
    assert_eq!(cast.called(), called);
    let phone = ("ann", HeroAt::Phone);
    let phone =
        live::cast_hero_without(repo, "the_first_hour", phone, nobody_dead).expect("the cast");
    assert_eq!(phone.heros_story(), None, "a person plays her");
    assert_eq!(phone.called(), called, "whoever plays her");

    let players: Vec<Handle> = cast.ai.iter().map(|(h, _, _)| h.clone()).collect();
    let said = |text: &str| {
        let line = NamingLine {
            text: text.to_owned(),
            address_only: false,
        };
        named_in(&[line], &players, &cast.names)
    };
    assert_eq!(said("Ilsa went home this autumn."), Vec::<Handle>::new());
    assert_eq!(
        said("Ann, what do you make of it?"),
        vec![Handle(left.to_owned())]
    );

    // The Mill takes the same hero at an AI player's seat, recast at each load.
    let mill = live::cast_hero_without(repo, "the_silent_mill", ann, nobody_dead);
    let mill = mill.expect("the Mill's cast");
    assert!(mill.human.is_none() && mill.seating.is_none());
    assert_eq!((mill.ai.len(), mill.seats.len()), (4, 1));
    // A hero who died has no seat, whoever plays them.
    let dead = vec![left.to_owned()];
    let refused = live::cast_hero_without(repo, "the_silent_mill", ann, (&dead, Language::En));
    let refused = refused.err().expect("a dead hero is refused");
    assert!(refused.contains("Ann"), "{refused}");
}

/// Rules S7, S9 and O1 on the wizard's route, where Ilsa left: each companion's prompt holds
/// both notes of that route and no other, the pack's person with `role: left` is Ilsa by name,
/// forms, pronoun and look, and the Narrator's line says who is who.
fn words_of_the_route(cast: &live::Cast, left: &str) {
    assert_eq!(left, "ilsa");
    for (who, card, _) in &cast.ai {
        assert!(card.contains("## The company now"), "{}: {card}", who.0);
        assert!(card.contains("ilsa left this autumn."), "{card}");
        assert!(card.contains("The new hand has ilsa's place."), "{card}");
        assert!(!card.contains("## Route"), "{}: {card}", who.0);
        assert!(!card.contains("torva left"), "{}: {card}", who.0);
        assert!(!card.contains("kit left"), "{}: {card}", who.0);
    }
    let owner = &cast.pack.adventure.npcs[0];
    assert_eq!(owner.id, "show_owner");
    assert_eq!(owner.name.as_deref(), Some("Ilsa"));
    assert_eq!(owner.name_ru.as_deref(), Some("Ильза"));
    let forms = owner.names.as_ref().expect("the name's forms");
    assert!(forms.iter().any(|f| f == "Ильзу"), "{forms:?}");
    let text = &cast.pack.text;
    let told = "### Ilsa (show_owner)\n\nIlsa (she/her), who left the company this autumn.";
    assert!(text.contains(told), "{text}");
    assert!(text.contains("Owns the show."), "{text}");
    let line = cast.route_line.as_deref().expect("the route's line");
    let who = "Ilsa is the one who left, and the hero Ann is a wizard in that seat. The headers' `saltmouth` is Kit; `halfway` is Bren and Torva.";
    assert!(line.contains(who), "{line}");
}
