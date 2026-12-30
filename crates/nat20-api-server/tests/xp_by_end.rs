//! Experience Points by how the fight ended for each foe (API-117, rules X1 to X3): what the
//! recorded fixtures (`fled.jsonl`, `truce.jsonl`) don't reach, a person who comes back in
//! another scene and a fight the scene cuts short.

use nat20_api_server::Server;
use serde_json::{Value, json};

struct Yard {
    server: Server,
    next_id: u64,
}

impl Yard {
    fn new() -> Self {
        let mut yard = Self {
            server: Server::new(),
            next_id: 0,
        };
        yard.ok(json!({ "cmd": "new_session", "seed": 1 }));
        yard.ok(json!({ "cmd": "load_scene", "scene_id": "fled_yard" }));
        yard
    }

    fn ok(&mut self, mut request: Value) -> Value {
        self.next_id += 1;
        request["v"] = json!(1);
        request["id"] = json!(format!("yard-{}", self.next_id));
        request["viewer"] = json!("dm");
        let response: Value =
            serde_json::from_str(&self.server.handle_line(&request.to_string())).unwrap();
        assert_eq!(response["ok"], true, "{request}: {response}");
        response
    }

    fn place(&mut self, handle: &str, monster: &str, side: &str, x_ft: f32, npc: Option<&str>) {
        self.ok(
            json!({ "cmd": "place_creature", "handle": handle, "monster": monster,
            "side": side, "npc": npc,
            "at": { "kind": "point", "point": { "x_ft": x_ft, "y_ft": 0.0, "z_ft": 0.0 } } }),
        );
    }

    /// Everybody the client plays ends their turn until `done` holds for an answer, which is
    /// given back.
    fn play_until(&mut self, mut last: Value, done: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..60 {
            if done(&last) {
                return last;
            }
            let awaiting = last["awaiting"].clone();
            last = if awaiting["kind"] == "reaction" {
                self.ok(json!({ "cmd": "react", "choice": null,
                    "actor": awaiting["actor"], "prompt_id": awaiting["prompt_id"] }))
            } else {
                self.ok(json!({ "cmd": "end_turn",
                    "actor": awaiting["actor"], "prompt_id": awaiting["prompt_id"] }))
            };
        }
        panic!("the fight went on: {last}");
    }
}

fn event<'a>(response: &'a Value, kind: &str) -> Option<&'a Value> {
    response["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == kind)
}

#[test]
fn a_person_who_fled_pays_the_rest_when_they_fall_in_another_scene() {
    let mut yard = Yard::new();
    yard.place("grak", "goblin_warrior", "hostile", 40.0, Some("grak"));
    yard.ok(
        json!({ "cmd": "start_fight", "participants": ["bren", "grak"],
        "end_reasons": ["fled"] }),
    );
    let fled = yard.ok(json!({ "cmd": "end_combat", "reason": "fled" }));
    let half = event(&fled, "xp_awarded").expect("he pays half");
    assert_eq!(half["xp"], 25, "{half}");
    assert_eq!(half["half_for"], json!(["grak"]), "{half}");

    // The same person under another handle, with an ogre to make his end certain
    yard.ok(json!({ "cmd": "load_scene", "scene_id": "truce_yard" }));
    yard.place("chief", "goblin_warrior", "hostile", 15.0, Some("grak"));
    yard.place("ogre", "ogre", "party", 10.0, None);
    let begun = yard.ok(json!({ "cmd": "start_fight", "participants": ["bren", "ogre", "chief"] }));
    let over = yard.play_until(begun, |r| event(r, "combat_over").is_some());
    let rest = event(&over, "xp_awarded").expect("he pays the rest");
    assert_eq!(rest["xp"], 25, "{rest}");
    assert_eq!(rest["rest_for"], json!(["chief"]), "{rest}");
    assert_eq!(rest.get("half_for"), None, "{rest}");
}

#[test]
fn a_fight_the_scene_cuts_short_pays_for_the_fallen_only() {
    let mut yard = Yard::new();
    yard.place("ogre", "ogre", "party", 25.0, None);
    let begun = yard.ok(json!({ "cmd": "start_fight",
        "participants": ["bren", "ogre", "goblin_a", "goblin_b"], "end_reasons": ["scenario"] }));
    yard.play_until(begun, |r| {
        r["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["kind"] == "life_state" && e["state"] == "dead")
    });
    let over = yard.ok(json!({ "cmd": "end_combat", "reason": "scenario" }));
    let paid = event(&over, "xp_awarded").expect("the fallen goblin pays");
    assert_eq!(paid["xp"], 50, "{paid}");
    assert_eq!(paid.get("half_for"), None, "{paid}");
}
