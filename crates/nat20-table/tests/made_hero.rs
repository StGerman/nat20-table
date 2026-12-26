//! CON-92, own-hero exit row 3 (design §7.1): for each of the four trades, a made hero saved in
//! the characters folder sits at the Mill's Scene 1 in the seat of the companion who shares the
//! trade, and the party is four, with the other three trades in it.
//!
//! One test in its own binary: it points `NAT20_CHARACTERS_DIR` at a temporary folder.

use std::collections::BTreeSet;

use nat20_api_server::{Server, template};
use nat20_table::made_hero::{self, Header};
use serde_json::{Value, json};

fn call(server: &mut Server, viewer: &str, mut request: Value) -> Value {
    request["v"] = json!(1);
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    request["id"] = json!(format!("m-{n}"));
    request["viewer"] = json!(viewer);
    let response: Value = serde_json::from_str(&server.handle_line(&request.to_string())).unwrap();
    assert_eq!(response["ok"], true, "{request}: {response}");
    response
}

#[test]
fn each_trade_sits_in_its_companions_seat_and_the_party_is_four_trades() {
    let species = template::read_species().unwrap();
    let human = species
        .species
        .iter()
        .find(|s| s.species == "nat20_core::species.human")
        .unwrap();
    let dir = std::env::temp_dir().join(format!("made-hero-{}", std::process::id()));
    // SAFETY: the only test in this binary, so no other thread reads the environment.
    unsafe { std::env::set_var(nat20_api_server::paths::CHARACTERS_DIR_VAR, &dir) };
    let mill = nat20_table::pack::studio().join("scenarios/the_silent_mill");

    for trade in template::present() {
        let id = format!("made_{trade}");
        let build =
            template::compose(&template::read(trade).unwrap(), human, None, &id, "Ann").unwrap();
        let saved = made_hero::save(
            &build,
            &Header {
                name: "Ann".into(),
                pronouns: "she/her".into(),
                look: "A woman with ink on her cuffs.".into(),
                oath: None,
            },
        )
        .unwrap();
        assert!(saved.join("build.json").is_file() && saved.join("character.md").is_file());

        let mut server = Server::with_data_dir(mill.clone());
        call(&mut server, "dm", json!({ "cmd": "new_session" }));
        let cast = made_hero::cast(trade, &id).unwrap();
        let state = call(
            &mut server,
            "dm",
            json!({ "cmd": "load_scene", "scene_id": "s1_village_green", "cast": cast }),
        );
        let party: Vec<String> = state["result"]["state"]["creatures"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["side"] == "party")
            .map(|c| c["handle"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(party.len(), 4, "{trade}: {party:?}");

        let left = made_hero::party_by_role(trade).unwrap().left;
        let mut trades = BTreeSet::new();
        for handle in &party {
            let sheet = call(
                &mut server,
                "dm",
                json!({ "cmd": "get_sheet", "actor": handle }),
            );
            let sheet = &sheet["result"]["sheet"];
            trades.insert(sheet["class"].as_str().unwrap().to_owned());
            if handle == left {
                assert_eq!(sheet["name"], "Ann", "{trade}: the hero sits as {left}");
                assert_eq!(sheet["level"], 1, "{trade}");
            } else {
                assert_ne!(sheet["name"], "Ann", "{trade}: {handle}");
            }
        }
        // The hero's own trade, and the three companions who stay.
        let company = [
            ("bren", "fighter"),
            ("torva", "barbarian"),
            ("kit", "paladin"),
            ("ilsa", "wizard"),
        ];
        let all: BTreeSet<String> = company
            .into_iter()
            .map(|(who, theirs)| if who == left { trade } else { theirs })
            .map(str::to_owned)
            .collect();
        assert_eq!(trades, all, "{trade}");
    }

    // One name in both files, and never a shipped pregen's id.
    let header = |name: &str| Header {
        name: name.into(),
        pronouns: "she/her".into(),
        look: String::new(),
        oath: None,
    };
    let fighter = template::read("fighter").unwrap();
    let ann = template::compose(&fighter, human, None, "made_ann", "Ann").unwrap();
    assert!(made_hero::save(&ann, &header("Beth")).is_err());
    assert!(!dir.join("made_ann").exists());
    let shadow = template::compose(&fighter, human, None, "fighter_l2", "Ann").unwrap();
    assert!(made_hero::save(&shadow, &header("Ann")).is_err());
    assert!(!dir.join("fighter_l2").exists());
    let _ = std::fs::remove_dir_all(&dir);
}
