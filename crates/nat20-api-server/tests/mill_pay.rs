//! The Silent Mill's reeve pays a real sum (MAP-37), on the pack's own scene files: the bargain
//! on the green sets the flag its check names on a success and nothing on a failure, the flag
//! is still in the DM's state when Scene 6 loads, and the reeve's common chest pays 20, 30 or
//! 40 GP with `give` and refuses 41.

use nat20_api_server::Server;
use serde_json::{Value, json};

const PARTY: [&str; 4] = ["bren", "torva", "maren", "ilsa"];

struct Mill {
    server: Server,
    next_id: u64,
}

impl Mill {
    fn new(seed: u32) -> Self {
        let pack = nat20_api_server::paths::studio_root().join("scenarios/the_silent_mill");
        let mut mill = Self {
            server: Server::with_data_dir(pack),
            next_id: 0,
        };
        mill.ok(json!({ "cmd": "new_session", "seed": seed }));
        mill.ok(json!({ "cmd": "load_scene", "scene_id": "s1_village_green" }));
        mill
    }

    fn call(&mut self, mut request: Value) -> Value {
        self.next_id += 1;
        request["v"] = json!(1);
        request["id"] = json!(format!("mill-{}", self.next_id));
        request["viewer"] = json!("dm");
        serde_json::from_str(&self.server.handle_line(&request.to_string())).unwrap()
    }

    fn ok(&mut self, request: Value) -> Value {
        let response = self.call(request);
        assert_eq!(response["ok"], true, "{response}");
        response
    }

    fn flags(&mut self) -> Vec<String> {
        let state = self.ok(json!({ "cmd": "get_state" }));
        serde_json::from_value(state["result"]["state"]["flags"].clone()).unwrap()
    }

    fn purse_cp(&mut self, handle: &str) -> u64 {
        let sheet = self.ok(json!({ "cmd": "get_sheet", "actor": handle }));
        sheet["result"]["sheet"]["purse"]["total_cp"]
            .as_u64()
            .unwrap()
    }

    /// Scene 6 with the party carried in, and the reeve beside `to`.
    fn back_on_the_green(&mut self, to: &str) {
        self.ok(json!({ "cmd": "load_scene", "scene_id": "s6_wrap_up", "party": PARTY }));
        self.ok(json!({ "cmd": "move", "actor": "osric_hale",
            "to": { "kind": "creature", "handle": to } }));
    }

    fn pay(&mut self, to: &str, gp: u32) -> Value {
        self.call(json!({ "cmd": "give", "actor": "osric_hale", "to": to,
            "what": { "kind": "coins", "coins": { "gp": gp } } }))
    }
}

#[test]
fn a_bargain_sets_its_flag_only_on_a_success_and_scene_6_still_reads_it() {
    for (check, flag) in [
        ("reeve_bargain", "pay_thirty"),
        ("reeve_bargain_chest", "pay_forty"),
    ] {
        let (mut won, mut lost) = (false, false);
        for seed in 0..40 {
            let mut mill = Mill::new(seed);
            let rolled = mill.ok(json!({ "cmd": "request_check", "actor": "bren",
                "check": { "kind": "scenario", "check_id": check } }));
            let success = rolled["result"]["success"].as_bool().unwrap();
            let expected: Vec<String> = if success { vec![flag.into()] } else { vec![] };
            assert_eq!(mill.flags(), expected, "{check}, seed {seed}");
            mill.ok(json!({ "cmd": "load_scene", "scene_id": "s6_wrap_up", "party": PARTY }));
            assert_eq!(
                mill.flags(),
                expected,
                "{check}, seed {seed}: Scene 6 lost the flag"
            );
            won |= success;
            lost |= !success;
        }
        assert!(
            won && lost,
            "{check}: 40 seeds should both win and lose the bargain"
        );
    }
}

#[test]
fn the_reeve_pays_twenty_thirty_or_forty_and_no_more() {
    for gp in [20, 30, 40] {
        let mut mill = Mill::new(1);
        mill.back_on_the_green("bren");
        let before = mill.purse_cp("bren");
        let paid = mill.pay("bren", gp);
        assert_eq!(paid["ok"], true, "{gp} GP: {paid}");
        let ledger = &paid["events"][0];
        assert_eq!(ledger["kind"], "ledger", "{paid}");
        assert_eq!(ledger["visibility"]["scope"], "public", "{paid}");
        assert_eq!(
            mill.purse_cp("bren"),
            before + u64::from(gp) * 100,
            "{gp} GP"
        );
    }
    let mut mill = Mill::new(1);
    mill.back_on_the_green("maren");
    let refused = mill.pay("maren", 41);
    assert_eq!(
        refused["error"]["reason"], "insufficient_funds",
        "{refused}"
    );
}

#[test]
fn snitts_answer_or_warning_reaches_the_cellar_from_either_room() {
    for room in ["s3_mill_yard", "s4_captured_goblin"] {
        for check in [
            "interrogate_persuasion",
            "interrogate_intimidation",
            "interrogate_release",
        ] {
            let mut outcomes = [false; 2];
            for seed in 0..40 {
                let mut mill = Mill::new(seed);
                mill.ok(json!({"cmd":"load_scene","scene_id":room,"party":PARTY}));
                let roll = mill.ok(json!({"cmd":"request_check","actor":"bren",
                    "check":{"kind":"scenario","check_id":check}}));
                let success = roll["result"]["success"].as_bool().unwrap();
                let flag = if success {
                    "knows_cellar_layout"
                } else {
                    "boss_warned"
                };
                if room == "s3_mill_yard" {
                    mill.ok(
                        json!({"cmd":"load_scene","scene_id":"s4_captured_goblin","party":PARTY}),
                    );
                    assert_eq!(mill.flags(), [flag]);
                }
                mill.ok(json!({"cmd":"load_scene","scene_id":"s5_mill_cellar","party":PARTY}));
                assert_eq!(mill.flags(), [flag]);
                outcomes[usize::from(success)] = true;
                if outcomes == [true, true] {
                    break;
                }
            }
            assert_eq!(outcomes, [true, true], "{room} {check}");
        }
    }
}

#[test]
fn a_failed_improvised_deception_on_the_green_does_not_settle_pay_or_reveal_clues() {
    for seed in 0..40 {
        let mut mill = Mill::new(seed);
        let roll = mill.ok(json!({"cmd":"request_check","actor":"bren",
            "check":{"kind":"ladder","skill":"deception","ability":"charisma","dc":15}}));
        if !roll["result"]["success"].as_bool().unwrap() {
            assert!(mill.flags().is_empty());
            let before = mill.purse_cp("bren");
            mill.back_on_the_green("bren");
            assert_eq!(mill.purse_cp("bren"), before);
            return;
        }
    }
    panic!("expected a failed deception");
}
