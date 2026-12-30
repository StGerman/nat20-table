//! The caravan's owner is not searched, whatever handle stands for them (API-116, protocol §4.9):
//! that purse is the road card's to tell.

use nat20_api_server::Server;
use serde_json::{Value, json};

fn answer(server: &mut Server, mut request: Value, id: usize) -> Value {
    request["v"] = json!(1);
    request["id"] = json!(format!("owner-{id}"));
    request["viewer"] = json!("dm");
    serde_json::from_str(&server.handle_line(&request.to_string())).unwrap()
}

#[test]
fn an_owner_placed_under_another_handle_is_not_searched() {
    let mut server = Server::new();
    let setup = [
        json!({ "cmd": "new_session", "seed": 1 }),
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
        json!({ "cmd": "place_creature", "monster": "commoner", "handle": "man_in_a_cloak",
            "npc": "old_tobin", "side": "neutral",
            "at": { "kind": "anchor", "anchor": "square" } }),
    ];
    for (id, request) in setup.into_iter().enumerate() {
        let response = answer(&mut server, request, id);
        assert_eq!(response["ok"], true, "{response}");
    }
    let refused = answer(
        &mut server,
        json!({ "cmd": "search", "actor": "bren", "from": "man_in_a_cloak" }),
        9,
    );
    assert_eq!(refused["error"]["reason"], "invalid_target", "{refused}");
    let words = refused["error"]["message"].as_str().unwrap();
    assert!(words.contains("owns the caravan"), "{refused}");
}
