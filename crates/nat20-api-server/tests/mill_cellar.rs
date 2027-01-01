//! What the fallen carry, in the Silent Mill's own cellar (API-116): the gold piece the party
//! paid a goblin boss is named by `search` and comes back with `loot`, coin for coin.

use nat20_api_server::Server;
use serde_json::{Value, json};

const PARTY: [&str; 4] = ["bren", "torva", "kit", "ilsa"];

/// A goblin boss of the test's own. Gritch himself is fought only by the cellar's written fight,
/// which writes its deed (MAP-94) and takes in no ogre.
const BOSS: &str = "paid_boss";

struct Cellar {
    server: Server,
    next_id: u64,
}

impl Cellar {
    fn new() -> Self {
        let pack = nat20_api_server::paths::studio_root().join("scenarios/the_silent_mill");
        let mut cellar = Self {
            server: Server::with_data_dir(pack),
            next_id: 0,
        };
        cellar.ok(json!({ "cmd": "new_session", "seed": 3 }));
        cellar.ok(json!({ "cmd": "load_scene", "scene_id": "s1_village_green" }));
        cellar.ok(json!({ "cmd": "load_scene", "scene_id": "s5_mill_cellar", "party": PARTY }));
        cellar.ok(
            json!({ "cmd": "place_creature", "monster": "goblin_boss", "handle": BOSS,
            "side": "hostile", "at": { "kind": "anchor", "anchor": "back_door" } }),
        );
        cellar
    }

    fn ok(&mut self, mut request: Value) -> Value {
        self.next_id += 1;
        request["v"] = json!(1);
        request["id"] = json!(format!("cellar-{}", self.next_id));
        request["viewer"] = json!("dm");
        let response: Value =
            serde_json::from_str(&self.server.handle_line(&request.to_string())).unwrap();
        assert_eq!(response["ok"], true, "{request}: {response}");
        response
    }

    fn step_up_to_the_boss(&mut self) {
        self.ok(json!({ "cmd": "move", "actor": "bren",
            "to": { "kind": "creature", "handle": BOSS } }));
    }

    /// Two ogres on the party's side make the boss's end certain; everyone else stands by
    fn the_boss_falls(&mut self) {
        for ogre in ["ogre_1", "ogre_2"] {
            self.ok(
                json!({ "cmd": "place_creature", "monster": "ogre", "handle": ogre,
                "side": "party", "at": { "kind": "anchor", "anchor": "millstone" } }),
            );
        }
        // Out of the boss's reach, or he goes for Bren first.
        self.ok(json!({ "cmd": "move", "actor": "bren",
            "to": { "kind": "anchor", "anchor": "cellar_stairs" } }));
        let mut last = self.ok(json!({ "cmd": "start_fight",
            "participants": ["ogre_1", "ogre_2", BOSS] }));
        for _ in 0..60 {
            let awaiting = last["awaiting"].clone();
            last = match awaiting["kind"].as_str() {
                Some("action") => self.ok(json!({ "cmd": "end_turn",
                    "actor": awaiting["actor"], "prompt_id": awaiting["prompt_id"] })),
                Some("reaction") => self.ok(json!({ "cmd": "react", "choice": null,
                    "actor": awaiting["actor"], "prompt_id": awaiting["prompt_id"] })),
                _ => return,
            };
        }
        panic!("the fight did not end: {last}");
    }

    fn searched(&mut self) -> Value {
        let response = self.ok(json!({ "cmd": "search", "actor": "bren", "from": BOSS }));
        let event = response["events"][0].clone();
        assert_eq!(event["kind"], "searched", "{response}");
        event
    }

    fn purse_cp(&mut self) -> u64 {
        let sheet = self.ok(json!({ "cmd": "get_sheet", "actor": "bren" }));
        sheet["result"]["sheet"]["purse"]["total_cp"]
            .as_u64()
            .unwrap()
    }
}

fn coins(gp: u32) -> Value {
    json!({ "cp": 0, "sp": 0, "ep": 0, "gp": gp, "pp": 0 })
}

#[test]
fn the_gold_piece_paid_to_the_boss_is_found_on_its_body_and_taken_back() {
    let gold = json!({ "kind": "coins", "coins": { "gp": 1 } });
    let mut cellar = Cellar::new();
    let before = cellar.purse_cp();
    cellar.step_up_to_the_boss();
    cellar.ok(json!({ "cmd": "give", "actor": "bren", "to": BOSS, "what": gold }));
    assert_eq!(cellar.purse_cp(), before - 100);

    cellar.the_boss_falls();
    cellar.step_up_to_the_boss();
    let found = cellar.searched();
    assert_eq!(found["coins"], coins(1), "{found}");

    let taken = cellar.ok(json!({ "cmd": "loot", "actor": "bren", "from": BOSS, "what": gold }));
    assert_eq!(taken["events"][0]["what"]["copper"], 100, "{taken}");
    assert_eq!(cellar.purse_cp(), before);

    let left = cellar.searched();
    assert_eq!(left["coins"], coins(0), "{left}");
    assert_eq!(left["items"], json!([]), "{left}");
}

/// A rope in the pack beside a weapon on the floor stopped the engine: the rope asked the weapon
/// which effects are on it (ENG-110).
#[test]
fn a_rope_beside_a_dropped_weapon_lists_moves() {
    let mut cellar = Cellar::new();
    cellar.ok(
        json!({ "cmd": "place_item", "item": "rope", "handle": "rope",
        "at": "back_door" }),
    );
    cellar.step_up_to_the_boss();
    cellar.ok(json!({ "cmd": "pick_up", "actor": "bren", "item": "rope" }));
    cellar.ok(json!({ "cmd": "drop", "actor": BOSS, "item": "scimitar" }));
    let listed = cellar.ok(json!({ "cmd": "legal_actions", "actor": "bren" }));
    let options = listed["result"]["options"].as_array().unwrap();
    assert!(!options.is_empty(), "{listed}");
}
