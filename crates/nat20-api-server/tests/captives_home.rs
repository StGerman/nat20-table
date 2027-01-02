//! Captives walk home with the party (API-127): a goblin that gave up, or a boss led in tied,
//! stands on the Silent Mill's green among its people, whom its faction calls enemies. Somebody
//! the party left tied in the cellar is not on the green (API-128).

use nat20_api_server::Server;
use serde_json::{Value, json};

/// Sends `request` as the DM and returns the answer.
fn ask(server: &mut Server, id: &str, mut request: Value) -> Value {
    request["v"] = json!(1);
    request["id"] = json!(id);
    request["viewer"] = json!("dm");
    serde_json::from_str(&server.handle_line(&request.to_string())).unwrap()
}

#[test]
fn captives_come_to_the_green_with_the_party() {
    let pack = nat20_api_server::paths::studio_root().join("scenarios/the_silent_mill");
    let mut server = Server::with_data_dir(pack);
    let party = ["bren", "torva", "kit", "ilsa"];
    let steps = [
        json!({ "cmd": "new_session", "seed": 3 }),
        json!({ "cmd": "load_scene", "scene_id": "s1_village_green" }),
        json!({ "cmd": "load_scene", "scene_id": "s5_mill_cellar", "party": party }),
        // As a goblin that surrendered stands: on nobody's side.
        json!({ "cmd": "place_creature", "monster": "goblin_warrior", "handle": "yielded",
            "side": "neutral", "at": { "kind": "anchor", "anchor": "millstone" } }),
        // As one knocked out and tied stands: still on the other side.
        json!({ "cmd": "place_creature", "monster": "goblin_boss", "handle": "tied",
            "side": "hostile", "at": { "kind": "anchor", "anchor": "back_door" } }),
        json!({ "cmd": "load_scene", "scene_id": "s6_wrap_up",
            "party": ["bren", "torva", "kit", "ilsa", "yielded", "tied"] }),
    ];
    let mut last = Value::Null;
    for (i, step) in steps.into_iter().enumerate() {
        last = ask(&mut server, &format!("home-{i}"), step);
        assert_eq!(last["ok"], true, "step {i}: {last}");
    }
    let sides: Vec<(&str, &str)> = last["result"]["state"]["creatures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["handle"].as_str().unwrap(), c["side"].as_str().unwrap()))
        .filter(|(handle, _)| !party.contains(handle))
        .collect();
    assert_eq!(
        sides,
        [
            ("yielded", "neutral"),
            ("tied", "hostile"),
            ("osric_hale", "neutral"),
            ("bertil_pell", "neutral"),
        ],
        "{last}"
    );
}

/// Only a captive led in goes by its side: a scene file that writes two enemies with no fight
/// between them, here a villager and a goblin its spawn brings, is refused as before.
#[test]
fn a_scene_that_writes_the_pair_itself_is_refused() {
    let dir = std::env::temp_dir().join(format!("nat20-captives-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("scenes")).unwrap();
    let who = |handle: &str, monster: &str, x_ft: f64| {
        json!({ "handle": handle, "monster": monster, "side": "neutral", "control": "client",
            "at": { "kind": "point", "point": { "x_ft": x_ft, "y_ft": 0.0, "z_ft": 0.0 } } })
    };
    let scene = json!({
        "id": "bad_green", "description": "A villager, and a goblin who comes later.",
        "creatures": [who("miller", "commoner", 0.0)],
        "spawns": [{ "id": "comes", "when": { "kind": "dm" },
            "creatures": [who("tame", "goblin_warrior", 20.0)] }],
    });
    std::fs::write(dir.join("scenes/bad_green.json"), scene.to_string()).unwrap();
    let mut server = Server::with_data_dir(dir.clone());
    ask(
        &mut server,
        "bad-1",
        json!({ "cmd": "new_session", "seed": 1 }),
    );
    let load = json!({ "cmd": "load_scene", "scene_id": "bad_green" });
    let refused = ask(&mut server, "bad-2", load);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(refused["error"]["code"], "bad_scene", "{refused}");
    let why = refused["error"]["message"].as_str().unwrap();
    assert!(why.contains("not on opposing sides"), "{why}");
}
