//! Engine API behaviour that is clearer as code than as a fixture transcript, played with
//! unseeded (engine-picked) dice so it holds for any rolls (a test whose path depends on the rolls uses `Api::seeded`): prompts and rejections in a live fight, legal actions, scene validation, one log across
//! scenes, the viewer projection and the stdio binary.

use std::{
    collections::HashSet,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use nat20_api_server::{
    Server,
    adapter::{Registered, registered},
};
use serde_json::{Value, json};

struct Api {
    server: Server,
    next_id: u64,
}

impl Api {
    fn new(server: Server) -> Self {
        Self::start(server, json!({ "cmd": "new_session" }))
    }

    /// For a test whose path depends on the rolls: the same seed always plays the same fight.
    fn seeded(seed: u32) -> Self {
        Self::start(Server::new(), json!({ "cmd": "new_session", "seed": seed }))
    }

    fn start(server: Server, new_session: Value) -> Self {
        let mut api = Self { server, next_id: 0 };
        let started = api.call("dm", new_session);
        assert_eq!(started["ok"], true, "{started}");
        api
    }

    fn call(&mut self, viewer: &str, mut request: Value) -> Value {
        self.next_id += 1;
        request["v"] = json!(1);
        request["id"] = json!(format!("t-{}", self.next_id));
        request["viewer"] = json!(viewer);
        serde_json::from_str(&self.server.handle_line(&request.to_string())).unwrap()
    }

    /// Loads the duel scene and starts the fight; returns the `start_combat` response.
    fn start_duel(&mut self, viewer: &str) -> Value {
        let loaded = self.call(viewer, json!({ "cmd": "load_scene", "scene_id": "duel" }));
        assert_eq!(loaded["ok"], true, "{loaded}");
        let started = self.call(
            viewer,
            json!({ "cmd": "start_combat", "encounter_id": "duel" }),
        );
        assert_eq!(started["ok"], true, "{started}");
        started
    }
}

fn duel() -> Api {
    Api::new(Server::new())
}

/// A data folder with the given scene files. Stat blocks come from core's registry.
fn data_dir(name: &str, scenes: &[(&str, Value)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nat20_table_{name}_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("scenes")).unwrap();
    for (id, scene) in scenes {
        std::fs::write(dir.join(format!("scenes/{id}.json")), scene.to_string()).unwrap();
    }
    dir
}

fn creature(handle: &str, kind: (&str, &str), side: &str, x_ft: f32) -> Value {
    let mut c = json!({
        "handle": handle, "side": side,
        "control": if kind.0 == "pregen" { "client" } else { "scripted" },
        "at": { "kind": "point", "point": { "x_ft": x_ft, "y_ft": 0.0, "z_ft": 0.0 } }
    });
    c[kind.0] = json!(kind.1);
    c
}

/// The DM's log keeps the hidden numbers every audit needs (protocol §6): AC or DC on every
/// attack, save and check, and where a DC came from.
fn assert_hidden_numbers_logged(events: &[Value]) {
    let mut checked = 0;
    for event in events.iter().filter(|e| e["kind"] == "roll") {
        let roll = &event["roll"];
        assert_eq!(roll["view"], "full", "{event}");
        let kind = roll["kind"].as_str().unwrap();
        let against = &roll["against"];
        match kind {
            "attack" => assert_eq!(against["kind"], "AC", "{event}"),
            "saving_throw" | "ability_check" | "skill_check" | "death_save" => {
                assert_eq!(against["kind"], "DC", "{event}");
                assert!(roll["dc_source"].is_string(), "{event}");
            }
            _ => assert!(against.is_null(), "{event}"),
        }
        if !against.is_null() {
            assert!(against["value"].is_u64(), "{event}");
            checked += 1;
        }
    }
    assert!(checked > 0, "no roll with an AC or DC in the log");
}

/// Every damage or healing event points at an earlier roll of the matching kind in the same
/// scene: never a later roll, a roll of another kind or one from the scene before.
fn assert_sources_cited(events: &[Value]) {
    for event in events
        .iter()
        .filter(|e| e["kind"] == "damage_taken" || e["kind"] == "healed")
    {
        let source = event["source_roll"].as_str().unwrap();
        let roll = events
            .iter()
            .find(|e| e["roll"]["id"] == source)
            .unwrap_or_else(|| panic!("{source} is not in the log: {event}"));
        let wanted = if event["kind"] == "healed" {
            "healing"
        } else {
            "damage"
        };
        assert_eq!(roll["roll"]["kind"], wanted, "{event} cites {roll}");
        assert!(roll["seq"].as_u64() < event["seq"].as_u64(), "{event}");
        assert_eq!(roll["scene"], event["scene"], "{event}");
    }
}

#[test]
fn invalid_decisions_get_readable_rejections() {
    let mut api = duel();
    let started = api.start_duel("dm");
    // Scripted goblin turns run inside the engine, so after start_combat it waits on Bren, or
    // the fight is already over.
    if started["awaiting"]["kind"] != "action" {
        return;
    }
    assert_eq!(started["awaiting"]["actor"], "bren");
    let prompt = started["awaiting"]["prompt_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let head = started["log_head"].clone();

    let cases = [
        (
            json!({ "cmd": "submit", "actor": "goblin", "prompt_id": prompt, "option_id": "melee_attack/scimitar", "targets": ["bren"] }),
            "not_your_turn",
        ),
        (
            json!({ "cmd": "submit", "actor": "bren", "prompt_id": "p999", "option_id": "melee_attack/longsword", "targets": ["goblin"] }),
            "stale_prompt",
        ),
        (
            json!({ "cmd": "submit", "actor": "bren", "prompt_id": prompt, "option_id": "fireball", "targets": ["goblin"] }),
            "unknown_option",
        ),
        (
            json!({ "cmd": "submit", "actor": "bren", "prompt_id": prompt, "option_id": "melee_attack/longsword", "targets": ["dragon"] }),
            "unknown_creature",
        ),
        (
            json!({ "cmd": "submit", "actor": "bren", "prompt_id": prompt, "option_id": "melee_attack/longsword" }),
            "rejected",
        ),
        (
            // The prompt is Bren's action, not a reaction.
            json!({ "cmd": "react", "actor": "bren", "prompt_id": prompt, "choice": 0 }),
            "not_your_turn",
        ),
        (
            json!({ "cmd": "end_turn", "actor": "goblin", "prompt_id": prompt }),
            "not_your_turn",
        ),
        (
            json!({ "cmd": "start_combat", "encounter_id": "duel" }),
            "wrong_mode",
        ),
        (
            json!({ "cmd": "get_sheet", "actor": "ogre" }),
            "unknown_creature",
        ),
        (json!({ "cmd": "fly" }), "bad_request"),
    ];
    for (request, code) in cases {
        let response = api.call("dm", request.clone());
        assert_eq!(response["ok"], false, "{request} should fail: {response}");
        assert_eq!(response["error"]["code"], code, "{request}: {response}");
        let message = response["error"]["message"].as_str().unwrap();
        assert!(!message.is_empty() && !message.contains("::"), "{message}");
        // A rejection changes nothing.
        assert_eq!(response["events"], json!([]), "{request}");
        assert_eq!(response["log_head"], head, "{request}");
        if code != "bad_request" {
            assert_eq!(response["awaiting"]["prompt_id"], prompt, "{request}");
        }
        if code == "stale_prompt" {
            assert_eq!(
                response["error"]["hint"]["awaiting"]["prompt_id"], prompt,
                "{response}"
            );
        }
    }
}

#[test]
fn combat_commands_need_combat() {
    let mut api = duel();
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "duel" }));
    assert_eq!(loaded["result"]["state"]["mode"], "explore", "{loaded}");
    assert_eq!(loaded["awaiting"]["kind"], "none", "{loaded}");
    // Out of combat the options are those of a turn of Bren's own, with nothing pending.
    let legal = api.call("dm", json!({ "cmd": "legal_actions", "actor": "bren" }));
    assert_eq!(legal["result"]["prompt_id"], "", "{legal}");
    assert_eq!(legal["result"]["can_end_turn"], false, "{legal}");
    let unknown = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "brawl" }),
    );
    assert_eq!(unknown["error"]["code"], "unknown_encounter", "{unknown}");
    assert_eq!(
        unknown["error"]["hint"]["known_ids"],
        json!(["duel"]),
        "{unknown}"
    );
    let guessed = api.call(
        "bren",
        json!({ "cmd": "start_combat", "encounter_id": "brawl" }),
    );
    assert_eq!(guessed["error"]["code"], "unknown_encounter", "{guessed}");
    assert!(guessed["error"].get("hint").is_none(), "{guessed}");
    let end = api.call("dm", json!({ "cmd": "end_combat", "reason": "surrender" }));
    assert_eq!(end["error"]["code"], "wrong_mode", "{end}");
}

#[test]
fn unsupported_inputs_say_not_implemented() {
    // A seed used to be unsupported; it is served now (API-11) and stays here as the setup.
    let mut api = Api::new(Server::new());
    let seeded = api.call("dm", json!({ "cmd": "new_session", "seed": 7 }));
    assert_eq!(seeded["result"]["seed"], 7, "{seeded}");
    // Party carry-over used to be unsupported; it is served now (API-5). Carrying a creature
    // that no scene has placed names an unknown creature.
    let party = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "duel", "party": ["bren"] }),
    );
    assert_eq!(party["error"]["code"], "unknown_creature", "{party}");
}

#[test]
fn an_accepted_decision_issues_a_new_prompt_and_retires_the_old_one() {
    let mut api = duel();
    let started = api.start_duel("dm");
    if started["awaiting"]["kind"] != "action" {
        return;
    }
    let prompt = started["awaiting"]["prompt_id"].clone();
    let attack = json!({ "cmd": "submit", "actor": "bren", "prompt_id": prompt, "option_id": "melee_attack/longsword", "targets": ["goblin"] });
    let first = api.call("dm", attack.clone());
    assert_eq!(first["ok"], true, "{first}");
    assert_ne!(first["awaiting"]["prompt_id"], prompt, "{first}");
    let again = api.call("dm", attack);
    // A first blow that ends the fight leaves nothing pending: wrong_mode, not stale_prompt.
    let expected = if first["awaiting"]["kind"] == "combat_over" {
        "wrong_mode"
    } else {
        "stale_prompt"
    };
    assert_eq!(again["error"]["code"], expected, "{again}");
}

#[test]
fn legal_actions_list_the_longsword_attack_on_the_goblin() {
    let mut api = duel();
    let started = api.start_duel("dm");
    if started["awaiting"]["kind"] != "action" {
        return; // the goblin won before Bren's first turn
    }
    let legal = api.call("bren", json!({ "cmd": "legal_actions", "actor": "bren" }));
    assert_eq!(legal["ok"], true, "{legal}");
    assert_eq!(
        legal["result"]["prompt_id"], started["awaiting"]["prompt_id"],
        "{legal}"
    );
    let options = legal["result"]["options"].as_array().unwrap();
    let attack = options
        .iter()
        .find(|o| o["option_id"] == "melee_attack/longsword")
        .unwrap_or_else(|| panic!("no longsword attack in {legal}"));
    assert_eq!(attack["name"], "Longsword attack");
    assert_eq!(attack["targeting"], "single");
    assert_eq!(attack["max_targets"], 1);
    assert_eq!(attack["cost"]["action"], 1, "{attack}");
    assert_eq!(attack["targets"][0]["handle"], "goblin");
    assert_eq!(attack["targets"][0]["side"], "hostile");
    assert_eq!(attack["targets"][0]["in_range"], true);
    let second_wind = options
        .iter()
        .find(|o| o["option_id"] == "fighter/second_wind")
        .unwrap_or_else(|| panic!("no Second Wind in {legal}"));
    assert_eq!(second_wind["targeting"], "self");
    assert_eq!(second_wind["cost"]["bonus_action"], 1, "{second_wind}");
    assert!(
        options
            .iter()
            .any(|o| o["option_id"] == "fighter/action_surge"),
        "{legal}"
    );
}

#[test]
fn bad_scenes_are_rejected_and_change_nothing() {
    let bren = creature("bren", ("pregen", "fighter_l2"), "party", 0.0);
    let goblin =
        |handle: &str, side: &str| creature(handle, ("monster", "goblin_warrior"), side, 5.0);
    let scene = |id: &str, creatures: Value| json!({ "id": id, "creatures": creatures });
    let cases = [
        ("empty", scene("empty", json!([]))),
        // Goblins share a faction, so one on the party side could never be attacked.
        (
            "turncoat",
            scene(
                "turncoat",
                json!([goblin("a", "party"), goblin("b", "hostile")]),
            ),
        ),
        // Bren is hostile to the goblin, so they cannot be on one side.
        (
            "allies",
            scene("allies", json!([bren, goblin("goblin", "party")])),
        ),
        (
            "twins",
            scene(
                "twins",
                json!([goblin("a", "hostile"), goblin("a", "hostile")]),
            ),
        ),
        (
            "ghost",
            scene(
                "ghost",
                json!([creature("x", ("pregen", "wizard_l9"), "party", 0.0)]),
            ),
        ),
        ("misnamed", scene("other", json!([goblin("a", "hostile")]))),
        ("broken", json!({ "id": "broken", "creatures": "none" })),
    ];
    let dir = data_dir("bad_scenes", &cases);
    for (id, _) in &cases {
        let mut api = Api::new(Server::with_data_dir(dir.clone()));
        let response = api.call("dm", json!({ "cmd": "load_scene", "scene_id": id }));
        assert_eq!(response["ok"], false, "{id}: {response}");
        assert_eq!(response["error"]["code"], "bad_scene", "{id}: {response}");
        let state = api.call("dm", json!({ "cmd": "get_state" }));
        assert_eq!(state["error"]["code"], "no_scene", "{state}");
    }
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let missing = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "nowhere" }));
    assert_eq!(missing["error"]["code"], "bad_scene", "{missing}");
    let escape = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "../duel" }));
    assert_eq!(escape["error"]["code"], "bad_request", "{escape}");
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn a_monster_with_no_stat_block_is_rejected() {
    let dir = data_dir(
        "pb",
        &[(
            "pb",
            json!({ "id": "pb", "creatures": [
                creature("bren", ("pregen", "fighter_l2"), "party", 0.0),
                creature("goblin", ("monster", "goblin_king"), "hostile", 5.0)
            ] }),
        )],
    );

    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let response = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "pb" }));
    // A player's view of the same error carries no stat-block numbers.
    let player = api.call("bren", json!({ "cmd": "load_scene", "scene_id": "pb" }));
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(player["error"]["code"], "bad_scene", "{player}");
    let message = player["error"]["message"].as_str().unwrap();
    assert!(
        !message.contains("goblin_king") && !message.chars().any(|c| c.is_ascii_digit()),
        "{player}"
    );
    assert_eq!(response["error"]["code"], "bad_scene", "{response}");
    assert!(
        response["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Stat block goblin_king: there is no such stat block."),
        "{response}"
    );
}

#[test]
fn a_second_scene_continues_the_same_log() {
    let mut api = duel();
    let first = api.start_duel("dm");
    // A running fight has to end before another scene loads; the refusal changes nothing.
    let refused = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "duel" }));
    assert_eq!(refused["error"]["code"], "wrong_mode", "{refused}");
    assert_eq!(refused["awaiting"], first["awaiting"], "{refused}");
    let (over, _) = fight_to_the_end(&mut api, first);
    let head = over["log_head"].as_u64().unwrap();
    let reload = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "duel" }));
    let events = reload["events"].as_array().unwrap();
    // The reload goes on from the fight's last event. An effect the fight left running can end
    // first: when the goblin wins on its own turn, its Disengage outlasts the fight.
    assert_eq!(events[0]["seq"].as_u64().unwrap(), head + 1, "{reload}");
    assert!(
        events.iter().any(|e| e["kind"] == "scene_loaded"),
        "{reload}"
    );
    let second = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "duel" }),
    );
    let initiative = second["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["roll"]["kind"] == "initiative")
        .count();
    assert_eq!(initiative, 2, "{second}");

    let log = api.call("dm", json!({ "cmd": "events", "since": 0 }));
    let events = log["result"]["events"].as_array().unwrap();
    let seqs: Vec<u64> = events.iter().map(|e| e["seq"].as_u64().unwrap()).collect();
    assert_eq!(seqs.first(), Some(&1));
    assert!(seqs.windows(2).all(|w| w[1] == w[0] + 1), "{seqs:?}");
    assert_eq!(log["result"]["next"], json!(seqs.last()));
    let ids: Vec<&str> = events
        .iter()
        .filter_map(|e| e["roll"]["id"].as_str())
        .collect();
    let unique: HashSet<_> = ids.iter().collect();
    assert_eq!(unique.len(), ids.len(), "roll ids repeat: {ids:?}");
    assert_sources_cited(events);
}

/// One engine per session: a carried creature keeps what the fight did to it, and every other
/// creature of the old scene is gone.
#[test]
fn a_carried_creature_keeps_its_hit_points() {
    let mut api = duel();
    let started = api.start_duel("dm");
    let (over, _) = fight_to_the_end(&mut api, started);
    assert_eq!(over["awaiting"]["kind"], "combat_over", "{over}");
    let before = api.call("dm", json!({ "cmd": "get_state" }));
    let bren = |state: &Value| -> Value {
        state["result"]["state"]["creatures"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["handle"] == "bren")
            .cloned()
            .unwrap_or(Value::Null)
    };
    let sheet_before = api.call("bren", json!({ "cmd": "get_sheet", "actor": "bren" }));
    assert_eq!(sheet_before["ok"], true, "{sheet_before}");
    let road = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "m3_s2_road", "party": ["bren"] }),
    );
    assert_eq!(road["ok"], true, "{road}");
    // Everything the sheet shows comes along: HP, resources, slots, equipment, death saves.
    let sheet_after = api.call("bren", json!({ "cmd": "get_sheet", "actor": "bren" }));
    assert_eq!(
        sheet_after["result"], sheet_before["result"],
        "{sheet_after}"
    );
    let creatures = road["result"]["state"]["creatures"].as_array().unwrap();
    assert_eq!(creatures.len(), 1, "only the party is carried: {road}");
    for field in ["hp", "hp_max", "temp_hp", "life_state", "health"] {
        assert_eq!(bren(&road)[field], bren(&before)[field], "{field}: {road}");
    }
    assert_eq!(
        bren(&road)["position_ft"],
        json!({ "x_ft": 0.0, "y_ft": 0.0, "z_ft": 0.0 }),
        "placed at road_start: {road}"
    );
    // The goblin left with its scene, so it can't be carried any more.
    let gone = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "m3_s4_prisoner", "party": ["bren", "goblin"] }),
    );
    assert_eq!(gone["error"]["code"], "unknown_creature", "{gone}");
}

/// Asking for sheets rolls nothing: the same seed plays the same fight with or without them.
#[test]
fn a_sheet_leaves_the_dice_alone() {
    let fight = |ask_for_sheets: bool| -> Value {
        let mut api = Api::seeded(5);
        let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "duel" }));
        assert_eq!(loaded["ok"], true, "{loaded}");
        if ask_for_sheets {
            for (viewer, actor) in [("bren", "bren"), ("dm", "goblin")] {
                let sheet = api.call(viewer, json!({ "cmd": "get_sheet", "actor": actor }));
                assert_eq!(sheet["ok"], true, "{sheet}");
                assert_eq!(sheet["events"], json!([]), "a sheet logs nothing: {sheet}");
            }
        }
        let started = api.call(
            "dm",
            json!({ "cmd": "start_combat", "encounter_id": "duel" }),
        );
        assert_eq!(started["ok"], true, "{started}");
        fight_to_the_end(&mut api, started);
        api.call("dm", json!({ "cmd": "events", "since": 0 }))["result"].clone()
    };
    let plain = fight(false);
    assert!(plain.to_string().contains("\"roll\""), "{plain}");
    assert_eq!(fight(true), plain);
}

/// A sheet lists the features class levels grant as actions, not only feats and effects.
#[test]
fn a_sheet_lists_class_features_granted_as_actions() {
    let mut api = duel();
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "duel" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let sheet = api.call("bren", json!({ "cmd": "get_sheet", "actor": "bren" }));
    let ids: Vec<&str> = sheet["result"]["sheet"]["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["id"].as_str().unwrap())
        .collect();
    for id in [
        "savage_attacker",
        "fighting_style.defense",
        "fighter.second_wind",
        "fighter.action_surge",
        "fighter.tactical_mind",
    ] {
        assert!(ids.contains(&id), "{id} missing: {sheet}");
    }
    // Generic actions every creature has are not features.
    assert!(
        !ids.iter().any(|id| id.ends_with("_attack")
            || id.starts_with("help")
            || ["dash", "disengage", "dodge"].contains(id)),
        "{ids:?}"
    );
}

/// A sheet follows the fight: HP and life state match the state the DM sees.
#[test]
fn a_sheet_shows_the_hit_points_the_fight_left() {
    let mut api = Api::seeded(3);
    let started = api.start_duel("dm");
    fight_to_the_end(&mut api, started);
    let state = api.call("dm", json!({ "cmd": "get_state" }));
    for creature in state["result"]["state"]["creatures"].as_array().unwrap() {
        let handle = creature["handle"].as_str().unwrap();
        let sheet = api.call("dm", json!({ "cmd": "get_sheet", "actor": handle }));
        let sheet = &sheet["result"]["sheet"];
        for field in ["hp", "hp_max", "temp_hp", "ac", "life_state"] {
            assert_eq!(sheet[field], creature[field], "{handle} {field}: {sheet}");
        }
    }
}

/// A self-targeted option takes no targets; naming one is refused and spends nothing.
#[test]
fn a_self_targeted_option_refuses_targets() {
    let mut api = duel();
    let started = api.start_duel("dm");
    if started["awaiting"]["kind"] != "action" || started["awaiting"]["actor"] != "bren" {
        return;
    }
    let prompt = started["awaiting"]["prompt_id"].clone();
    let legal = api.call("dm", json!({ "cmd": "legal_actions", "actor": "bren" }));
    let options = legal["result"]["options"].as_array().unwrap();
    let own = options
        .iter()
        .find(|o| o["targeting"] == "self")
        .unwrap_or_else(|| panic!("no self-targeted option: {legal}"));
    assert_eq!(own["max_targets"], 0, "{own}");
    let head = legal["log_head"].clone();
    let refused = api.call(
        "dm",
        json!({ "cmd": "submit", "actor": "bren", "prompt_id": prompt, "option_id": own["option_id"], "targets": ["goblin"] }),
    );
    assert_eq!(refused["error"]["code"], "rejected", "{refused}");
    assert_eq!(refused["error"]["reason"], "invalid_target", "{refused}");
    assert_eq!(refused["log_head"], head, "{refused}");
    let again = api.call("dm", json!({ "cmd": "legal_actions", "actor": "bren" }));
    assert_eq!(
        again["result"]["options"], legal["result"]["options"],
        "{again}"
    );
}

/// A fight that ends by itself puts the scene back in explore mode: `combat_over` is reported
/// until the next scene command, `end_combat` has nothing to end, and `load_scene` reads `none`.
/// Plays the duel to its end from `last`, Bren attacking the goblin whenever he can.
/// Returns the last response and Bren's last prompt id.
fn fight_to_the_end(api: &mut Api, mut last: Value) -> (Value, Value) {
    let mut prompt = Value::Null;
    for _ in 0..200 {
        if last["awaiting"]["kind"] != "action" {
            break;
        }
        prompt = last["awaiting"]["prompt_id"].clone();
        let attack = api.call(
            "dm",
            json!({ "cmd": "submit", "actor": "bren", "prompt_id": prompt, "option_id": "melee_attack/longsword", "targets": ["goblin"] }),
        );
        last = if attack["ok"] == true {
            attack
        } else {
            api.call(
                "dm",
                json!({ "cmd": "end_turn", "actor": "bren", "prompt_id": prompt }),
            )
        };
    }
    (last, prompt)
}

#[test]
fn a_finished_fight_returns_the_scene_to_explore_mode() {
    let mut api = duel();
    let started = api.start_duel("dm");
    let (last, prompt) = fight_to_the_end(&mut api, started);
    assert_eq!(last["awaiting"]["kind"], "combat_over", "{last}");
    assert_eq!(last["awaiting"]["reason"], "side_down", "{last}");
    let over = last["events"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["kind"] == "combat_over");
    assert!(over, "{last}");
    let log = api.call("dm", json!({ "cmd": "events", "since": 0 }));
    let events = log["result"]["events"].as_array().unwrap();
    assert!(events.iter().any(|e| e["kind"] == "damage_taken"), "{log}");
    assert_sources_cited(events);
    assert_hidden_numbers_logged(events);

    // Combat commands after the fight answer wrong_mode, which is not retryable: nothing is
    // pending, so an agent must not loop on its last prompt.
    let late = api.call(
        "dm",
        json!({ "cmd": "end_turn", "actor": "bren", "prompt_id": prompt }),
    );
    assert_eq!(late["error"]["code"], "wrong_mode", "{late}");
    assert_eq!(late["error"]["retryable"], false, "{late}");
    let late_submit = api.call(
        "dm",
        json!({ "cmd": "submit", "actor": "bren", "prompt_id": prompt, "option_id": "melee_attack/longsword", "targets": ["goblin"] }),
    );
    assert_eq!(late_submit["error"]["code"], "wrong_mode", "{late_submit}");

    let state = api.call("dm", json!({ "cmd": "get_state" }));
    assert_eq!(state["result"]["state"]["mode"], "explore", "{state}");
    assert_eq!(state["awaiting"]["kind"], "combat_over", "{state}");
    let end = api.call("dm", json!({ "cmd": "end_combat", "reason": "surrender" }));
    assert_eq!(end["error"]["code"], "wrong_mode", "{end}");
    // Back in explore mode, legal_actions lists a turn of Bren's own; nothing is pending.
    let legal = api.call("dm", json!({ "cmd": "legal_actions", "actor": "bren" }));
    assert_eq!(legal["result"]["prompt_id"], "", "{legal}");
    assert_eq!(legal["awaiting"]["kind"], "combat_over", "{legal}");

    let reload = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "duel" }));
    assert_eq!(reload["ok"], true, "{reload}");
    assert_eq!(reload["result"]["state"]["mode"], "explore", "{reload}");
    assert_eq!(reload["awaiting"]["kind"], "none", "{reload}");
}

/// Plays the duel as Bren's own agent would: every request carries `viewer: "bren"`.
/// Nothing Bren's player may not know appears anywhere in what Bren receives.
#[test]
fn a_player_never_sees_hidden_numbers() {
    for _ in 0..10 {
        let mut api = duel();
        let mut seen = vec![api.start_duel("bren")];
        for _ in 0..60 {
            let last = seen.last().unwrap();
            if last["awaiting"]["kind"] != "action" {
                break;
            }
            let prompt = last["awaiting"]["prompt_id"].clone();
            let attack = api.call(
                "bren",
                json!({ "cmd": "submit", "actor": "bren", "prompt_id": prompt, "option_id": "melee_attack/longsword", "targets": ["goblin"] }),
            );
            let next = if attack["ok"] == true {
                attack
            } else {
                api.call(
                    "bren",
                    json!({ "cmd": "end_turn", "actor": "bren", "prompt_id": prompt }),
                )
            };
            seen.push(next);
        }
        seen.push(api.call("bren", json!({ "cmd": "get_state" })));
        seen.push(api.call("bren", json!({ "cmd": "events", "since": 0 })));

        for response in &seen {
            assert_eq!(response["ok"], true, "{response}");
            let state = &response["result"]["state"];
            if state.is_object() {
                assert_eq!(state["view"], "player", "{state}");
                assert_eq!(state["me"]["handle"], "bren", "{state}");
                for other in state["others"].as_array().unwrap() {
                    for hidden in ["hp", "hp_max", "temp_hp", "ac"] {
                        assert!(other.get(hidden).is_none(), "{other}");
                    }
                }
            }
            let events = response["events"]
                .as_array()
                .into_iter()
                .chain(response["result"]["events"].as_array())
                .flatten();
            for event in events {
                let text = event["text"].as_str().unwrap();
                assert!(
                    !text.contains(" vs AC ") && !text.contains(" vs DC "),
                    "{text}"
                );
                assert_ne!(event["visibility"]["scope"], "dm", "{event}");
                let roll = &event["roll"];
                if roll.is_object() {
                    assert_eq!(roll["view"], "player", "{event}");
                    for hidden in ["modifiers", "against", "dc_source"] {
                        assert!(roll.get(hidden).is_none(), "{event}");
                    }
                }
                if event["kind"] == "hit_points" {
                    assert_eq!(event["target"], "bren", "{event}");
                }
            }
        }
    }
}

#[test]
fn stdio_binary_speaks_json_lines() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_nat20-api-server"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        for line in [
            r#"{"v":1,"id":"a","viewer":"dm","cmd":"new_session"}"#,
            r#"{"v":1,"id":"b","viewer":"dm","cmd":"load_scene","scene_id":"duel"}"#,
            r#"{"v":1,"id":"c","viewer":"dm","cmd":"start_combat","encounter_id":"duel"}"#,
            r#"{"v":1,"id":"d","viewer":"dm","cmd":"events","since":0}"#,
        ] {
            writeln!(stdin, "{line}").unwrap();
        }
    }
    let output = child.wait_with_output().unwrap();
    let lines: Vec<Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 4);
    assert!(lines.iter().all(|l| l["ok"] == true), "{lines:?}");
    let events = lines[3]["result"]["events"].as_array().unwrap();
    assert!(events.iter().any(|e| e["roll"]["kind"] == "initiative"));
}

/// The binary reads scenes, pregens and maps from the directories its environment names, so the
/// game can spawn it outside the checkout with a scenario pack as its data directory (API-18).
#[test]
fn the_binary_reads_content_from_the_directories_its_environment_names() {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = std::env::temp_dir().join(format!("nat20-paths-{}", std::process::id()));
    let (data, pregens, maps) = (root.join("pack"), root.join("pregens"), root.join("maps"));
    for dir in [data.join("scenes"), pregens.join("bren"), maps.clone()] {
        std::fs::create_dir_all(dir).unwrap();
    }
    // The pack's own scene, under an id the checkout doesn't have.
    let mut scene: Value = serde_json::from_str(
        &std::fs::read_to_string(checkout.join("crates/nat20-api-server/data/scenes/duel.json"))
            .unwrap(),
    )
    .unwrap();
    scene["id"] = json!("pack_duel");
    std::fs::write(data.join("scenes/pack_duel.json"), scene.to_string()).unwrap();
    std::fs::copy(
        nat20_api_server::paths::studio_root().join("characters/bren/build.json"),
        pregens.join("bren/build.json"),
    )
    .unwrap();
    std::fs::copy(
        checkout.join("maps/flat_arena.obj"),
        maps.join("flat_arena.obj"),
    )
    .unwrap();

    let run = |lines: &[&str]| -> Vec<Value> {
        let mut child = Command::new(env!("CARGO_BIN_EXE_nat20-api-server"))
            .env("NAT20_DATA_DIR", &data)
            .env("NAT20_PREGENS_DIR", &pregens)
            .env("NAT20_CHARACTERS_DIR", root.join("characters"))
            .env("NAT20_MAPS_DIR", &maps)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        {
            let stdin = child.stdin.as_mut().unwrap();
            for line in lines {
                writeln!(stdin, "{line}").unwrap();
            }
        }
        let output = child.wait_with_output().unwrap();
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    };
    let lines = run(&[
        r#"{"v":1,"id":"a","viewer":"dm","cmd":"new_session"}"#,
        r#"{"v":1,"id":"b","viewer":"dm","cmd":"load_scene","scene_id":"pack_duel"}"#,
        r#"{"v":1,"id":"c","viewer":"dm","cmd":"load_scene","scene_id":"duel"}"#,
    ]);
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[1]["ok"], true, "the pack's scene loads: {}", lines[1]);
    // The checkout's own scenes are not visible once a data directory is named.
    assert_eq!(lines[2]["ok"], false, "{}", lines[2]);
    assert_eq!(lines[2]["error"]["code"], "bad_scene", "{}", lines[2]);
}

#[test]
fn an_explore_move_walks_the_route_for_free() {
    let mut api = duel();
    let loaded = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "m3_s1_green" }),
    );
    assert_eq!(loaded["ok"], true, "{loaded}");
    let to_porch = json!({ "cmd": "move", "actor": "bren",
        "to": { "kind": "anchor", "anchor": "reeve_porch" } });
    for _ in 0..3 {
        // No movement is spent outside combat, so the same walk works again and again.
        let moved = api.call("dm", to_porch.clone());
        assert_eq!(moved["ok"], true, "{moved}");
        let back = api.call(
            "dm",
            json!({ "cmd": "move", "actor": "bren",
            "to": { "kind": "anchor", "anchor": "green_well" } }),
        );
        assert_eq!(back["result"]["moved_ft"], 22.4, "{back}");
    }
    let moved = api.call("dm", to_porch);
    assert_eq!(moved["result"]["provoked"], json!([]), "{moved}");
    let state = api.call("bren", json!({ "cmd": "get_state" }));
    let state = &state["result"]["state"];
    assert_eq!(state["me"]["position_ft"]["x_ft"], 20.0, "{state}");
    assert_eq!(state["me"]["position_ft"]["y_ft"], 10.0, "{state}");
    let porch = &state["anchors"][1];
    assert_eq!(porch["id"], "reeve_porch", "{state}");
    assert_eq!(porch["distance_ft"], 0.0, "{state}");
    // The move is public: the player reads it in the log.
    let events = api.call("bren", json!({ "cmd": "events", "since": 0 }));
    let moved: Vec<&Value> = events["result"]["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "moved")
        .collect();
    assert_eq!(moved.len(), 7, "{events}");
    assert_eq!(moved[6]["anchor"], "reeve_porch", "{events}");
}

#[test]
fn a_combat_move_spends_movement_and_provokes() {
    // Seed 3 (as in explore.jsonl): Bren acts first and survives the opportunity attack.
    let mut api = Api::seeded(3);
    let started = api.start_duel("dm");
    let prompt = started["awaiting"]["prompt_id"].clone();
    assert_eq!(started["awaiting"]["actor"], "bren", "{started}");
    let away = |prompt: &Value| {
        json!({ "cmd": "move", "actor": "bren", "prompt_id": prompt,
            "to": { "kind": "point", "point": { "x_ft": -20.0, "y_ft": 0.0, "z_ft": 0.0 } } })
    };
    // Leaving the goblin's reach gives it an opportunity attack. The scripted goblin settles it
    // inside the move, and Bren walks on to where he was going (protocol §4.1).
    let moved = api.call("bren", away(&prompt));
    assert_eq!(moved["ok"], true, "{moved}");
    assert_eq!(moved["result"]["provoked"], json!(["goblin"]), "{moved}");
    let spent = moved["result"]["moved_ft"].as_f64().unwrap();
    assert!(spent > 5.0 && spent <= 30.0, "{moved}");
    let state = api.call("bren", json!({ "cmd": "get_state" }));
    assert_eq!(
        state["result"]["state"]["me"]["position_ft"]["x_ft"], -20.0,
        "{state}"
    );
    // A route longer than the movement left is refused and moves nobody.
    let prompt = moved["awaiting"]["prompt_id"].clone();
    let far = api.call(
        "bren",
        json!({ "cmd": "move", "actor": "bren", "prompt_id": prompt,
        "to": { "kind": "point", "point": { "x_ft": -60.0, "y_ft": 0.0, "z_ft": 0.0 } } }),
    );
    assert_eq!(far["error"]["reason"], "insufficient_resource", "{far}");
    // The rest of the movement still takes him on.
    let rest = api.call(
        "bren",
        json!({ "cmd": "move", "actor": "bren", "prompt_id": prompt,
        "to": { "kind": "point", "point": { "x_ft": -22.0, "y_ft": 0.0, "z_ft": 0.0 } } }),
    );
    assert_eq!(rest["ok"], true, "{rest}");
    assert_eq!(rest["result"]["provoked"], json!([]), "{rest}");
    assert!(
        spent + rest["result"]["moved_ft"].as_f64().unwrap() <= 30.0,
        "{rest}"
    );
}

#[test]
fn moves_after_a_finished_fight_stay_in_explore_mode() {
    let mut api = duel();
    let started = api.start_duel("dm");
    let (over, _) = fight_to_the_end(&mut api, started);
    assert_eq!(over["awaiting"]["kind"], "combat_over", "{over}");
    let standing = if over["awaiting"]["winner"] == "party" {
        "bren"
    } else {
        "goblin"
    };
    // The first move closes `combat_over`; neither it nor the next brings combat back.
    for x_ft in [-10.0, -20.0] {
        let moved = api.call(
            "dm",
            json!({ "cmd": "move", "actor": standing,
            "to": { "kind": "point", "point": { "x_ft": x_ft, "y_ft": 0.0, "z_ft": 0.0 } } }),
        );
        assert_eq!(moved["ok"], true, "{moved}");
        assert_eq!(moved["awaiting"]["kind"], "none", "{moved}");
        let state = api.call("dm", json!({ "cmd": "get_state" }));
        assert_eq!(state["result"]["state"]["mode"], "explore", "{state}");
    }
    let again = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "duel" }));
    assert_eq!(again["ok"], true, "{again}");
}

/// Loads the road scene with Bren carried in from the green.
fn road(api: &mut Api) {
    let green = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "m3_s1_green" }),
    );
    assert_eq!(green["ok"], true, "{green}");
    let road = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "m3_s2_road", "party": ["bren"] }),
    );
    assert_eq!(road["ok"], true, "{road}");
}

#[test]
fn explore_checks_log_their_dc_and_cite_their_rolls() {
    let mut api = duel();
    road(&mut api);
    for check in [
        json!({ "kind": "scenario", "check_id": "find_tracks" }),
        json!({ "kind": "scenario", "check_id": "spot_lookouts" }),
        json!({ "kind": "ladder", "ability": "strength", "skill": "athletics", "dc": 15 }),
    ] {
        let rolled = api.call(
            "dm",
            json!({ "cmd": "request_check", "actor": "bren", "check": check }),
        );
        assert_eq!(rolled["ok"], true, "{rolled}");
        let result = &rolled["result"];
        let events = rolled["events"].as_array().unwrap();
        let roll = events
            .iter()
            .find(|e| e["roll"]["id"] == result["roll_id"])
            .unwrap_or_else(|| panic!("the result's roll is not in its events: {rolled}"));
        assert_eq!(roll["roll"]["total"], result["total"], "{rolled}");
        let resolved = events
            .iter()
            .find(|e| e["kind"] == "check_resolved")
            .unwrap_or_else(|| panic!("no check_resolved: {rolled}"));
        assert_eq!(resolved["roll_id"], result["roll_id"], "{rolled}");
        assert_eq!(resolved["success"], result["success"], "{rolled}");
        assert_eq!(resolved["visibility"]["scope"], "dm", "{rolled}");
        let source = if check["kind"] == "ladder" {
            "ladder"
        } else {
            "scenario"
        };
        assert_eq!(roll["roll"]["dc_source"], source, "{rolled}");
    }
    let log = api.call("dm", json!({ "cmd": "events", "since": 0 }));
    let events = log["result"]["events"].as_array().unwrap();
    assert_hidden_numbers_logged(events);
    assert_sources_cited(events);
}

/// SRD 5.2.1 "D20 Tests" step 6: a check is decided by its total. A natural 20 or 1 decides
/// only attack rolls (and death saves), so it never beats or misses a check's DC on its own.
#[test]
fn a_natural_20_or_1_does_not_decide_a_check() {
    let mut api = Api::seeded(1);
    road(&mut api);
    for (natural, dc, success) in [(20, 30, false), (1, 5, true)] {
        let check =
            json!({ "kind": "ladder", "ability": "strength", "skill": "athletics", "dc": dc });
        let mut seen = false;
        for _ in 0..1000 {
            let rolled = api.call(
                "dm",
                json!({ "cmd": "request_check", "actor": "bren", "check": check }),
            );
            assert_eq!(rolled["ok"], true, "{rolled}");
            let roll = rolled["events"]
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["roll"]["id"] == rolled["result"]["roll_id"])
                .unwrap();
            if roll["roll"]["dice"][0]["kept"] == natural {
                assert_eq!(rolled["result"]["success"], success, "{rolled}");
                seen = true;
                break;
            }
        }
        assert!(seen, "no natural {natural} in 1000 checks");
    }
}

#[test]
fn a_refused_check_rolls_nothing() {
    let mut api = duel();
    road(&mut api);
    let first = api.call(
        "dm",
        json!({ "cmd": "request_check", "actor": "bren", "check": { "kind": "scenario", "check_id": "spot_lookouts" } }),
    );
    assert_eq!(first["ok"], true, "{first}");
    let head = first["log_head"].clone();
    for (check, code) in [
        (
            json!({ "kind": "scenario", "check_id": "spot_lookouts" }),
            "rejected",
        ),
        (
            json!({ "kind": "scenario", "check_id": "nothing_here" }),
            "unknown_check",
        ),
        (
            json!({ "kind": "ladder", "ability": "wisdom", "skill": "perception", "dc": 13 }),
            "bad_request",
        ),
    ] {
        let refused = api.call(
            "dm",
            json!({ "cmd": "request_check", "actor": "bren", "check": check }),
        );
        assert_eq!(refused["error"]["code"], code, "{refused}");
        assert_eq!(refused["log_head"], head, "{refused}");
    }
    let state = api.call("dm", json!({ "cmd": "get_state" }));
    let checks = state["result"]["state"]["checks"].as_array().unwrap();
    let rolled: Vec<&Value> = checks.iter().filter(|c| c["rolled"] == true).collect();
    assert_eq!(rolled.len(), 1, "{state}");
    assert_eq!(rolled[0]["id"], "spot_lookouts", "{state}");
}

#[test]
fn a_check_in_a_fight_takes_the_action_and_needs_a_conscious_creature() {
    let mut api = duel();
    api.start_duel("dm");
    let mut last;
    let ladder = json!({ "kind": "ladder", "ability": "strength", "skill": "athletics", "dc": 10 });
    let in_combat = api.call(
        "dm",
        json!({ "cmd": "request_check", "actor": "bren", "check": ladder }),
    );
    assert_eq!(in_combat["ok"], true, "{in_combat}");
    let again = api.call(
        "dm",
        json!({ "cmd": "request_check", "actor": "bren", "check": ladder }),
    );
    assert_eq!(again["error"]["reason"], "action_already_used", "{again}");
    last = again;
    // Bren never attacks, so the goblin wins.
    for _ in 0..200 {
        if last["awaiting"]["kind"] != "action" {
            break;
        }
        let prompt = last["awaiting"]["prompt_id"].clone();
        last = api.call(
            "dm",
            json!({ "cmd": "end_turn", "actor": "bren", "prompt_id": prompt }),
        );
    }
    assert_eq!(last["awaiting"]["winner"], "hostile", "{last}");
    let down = api.call(
        "dm",
        json!({ "cmd": "request_check", "actor": "bren", "check": ladder }),
    );
    assert_eq!(down["error"]["code"], "rejected", "{down}");
    assert_eq!(down["error"]["reason"], "condition_prevents", "{down}");
}

#[test]
fn a_check_after_a_fight_closes_its_combat_over() {
    let mut api = duel();
    let started = api.start_duel("dm");
    let (last, _) = fight_to_the_end(&mut api, started);
    assert_eq!(last["awaiting"]["kind"], "combat_over", "{last}");
    // The session is unseeded, so either side can win; the survivor makes the checks.
    let standing = if last["awaiting"]["winner"] == "party" {
        "bren"
    } else {
        "goblin"
    };
    let refused = api.call(
        "dm",
        json!({ "cmd": "request_check", "actor": standing, "check": { "kind": "ladder", "ability": "strength", "skill": "athletics", "dc": 12 } }),
    );
    assert_eq!(refused["error"]["code"], "bad_request", "{refused}");
    assert_eq!(refused["awaiting"]["kind"], "combat_over", "{refused}");
    let rolled = api.call(
        "dm",
        json!({ "cmd": "request_check", "actor": standing, "check": { "kind": "ladder", "ability": "strength", "skill": "athletics", "dc": 10 } }),
    );
    assert_eq!(rolled["ok"], true, "{rolled}");
    assert_eq!(rolled["awaiting"]["kind"], "none", "{rolled}");
    let state = api.call("dm", json!({ "cmd": "get_state" }));
    assert_eq!(state["result"]["state"]["mode"], "explore", "{state}");
    assert_eq!(state["awaiting"]["kind"], "none", "{state}");
}

/// Decision D5: the engine refuses an early end its encounter does not allow, and the refusal
/// changes nothing. The accepted surrender is in `contract/fixtures/encounter.jsonl`.
#[test]
fn a_refused_end_combat_changes_nothing() {
    let mut api = duel();
    let started = api.start_duel("dm");
    let before = api.call("dm", json!({ "cmd": "get_state" }));
    for (reason, code) in [
        ("surrender", "surrender_not_available"),
        ("scenario", "rejected"),
        ("fled", "rejected"),
    ] {
        let refused = api.call("dm", json!({ "cmd": "end_combat", "reason": reason }));
        assert_eq!(refused["error"]["code"], code, "{refused}");
        assert_eq!(refused["events"], json!([]), "{refused}");
        assert_eq!(refused["log_head"], started["log_head"], "{refused}");
        assert_eq!(refused["awaiting"], started["awaiting"], "{refused}");
    }
    let after = api.call("dm", json!({ "cmd": "get_state" }));
    assert_eq!(after["result"], before["result"], "{after}");
    assert_eq!(
        after["result"]["state"]["encounters"],
        json!([{ "id": "duel", "running": true, "surrender_available": false }]),
        "{after}"
    );
    // A player learns that the fight cannot end that way, not which encounter it is or why.
    for (reason, code) in [
        ("surrender", "surrender_not_available"),
        ("scenario", "rejected"),
    ] {
        let refused = api.call("bren", json!({ "cmd": "end_combat", "reason": reason }));
        assert_eq!(refused["error"]["code"], code, "{refused}");
        let message = refused["error"]["message"].as_str().unwrap();
        assert!(
            !message.contains("duel") && !message.contains("condition"),
            "{refused}"
        );
    }
}

fn anchor(id: &str, x_ft: f32) -> Value {
    json!({ "id": id, "name": id, "position_ft": { "x_ft": x_ft, "y_ft": 0.0, "z_ft": 0.0 } })
}

/// A goblin that waits for a client instead of attacking on its own, so no roll decides how a
/// test fight starts.
fn held_goblin() -> Value {
    let mut goblin = creature("goblin", ("monster", "goblin_warrior"), "hostile", 5.0);
    goblin["control"] = json!("client");
    goblin
}

/// Bren swings at a goblin 60 feet away. The longsword is offered for the goblin 20 feet behind
/// him, which he can reach, and his 30 feet of movement can't bring him into reach of the far one, so core walks him
/// toward it without the swing: the submit is accepted, and the log says the option was dropped
/// (protocol §4.4).
#[test]
fn a_submit_on_a_target_beyond_the_movement_left_walks_and_drops_the_option() {
    let mut far = creature("far_goblin", ("monster", "goblin_warrior"), "hostile", 60.0);
    far["control"] = json!("client");
    let dir = data_dir(
        "far_goblin",
        &[(
            "far",
            json!({ "id": "far",
                "creatures": [
                    creature("bren", ("pregen", "fighter_l2"), "party", 0.0),
                    held_goblin_at(-20.0),
                    far
                ],
                "encounters": [{ "id": "far", "participants": ["bren", "goblin", "far_goblin"] }] }),
        )],
    );
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "far" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let mut last = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "far" }),
    );
    while last["awaiting"]["actor"] != "bren" {
        let actor = last["awaiting"]["actor"].clone();
        let prompt = last["awaiting"]["prompt_id"].clone();
        last = api.call(
            "dm",
            json!({ "cmd": "end_turn", "actor": actor, "prompt_id": prompt }),
        );
        assert_eq!(last["ok"], true, "{last}");
    }
    let swung = api.call(
        "bren",
        json!({ "cmd": "submit", "actor": "bren", "prompt_id": last["awaiting"]["prompt_id"],
            "option_id": "melee_attack/longsword", "targets": ["far_goblin"] }),
    );
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(swung["ok"], true, "{swung}");
    let events = swung["events"].as_array().unwrap();
    let dropped = events
        .iter()
        .find(|e| e["kind"] == "action_dropped")
        .unwrap_or_else(|| panic!("no action_dropped: {swung}"));
    assert_eq!(dropped["actor"], "bren", "{swung}");
    assert_eq!(dropped["option_id"], "melee_attack/longsword", "{swung}");
    assert!(!events.iter().any(|e| e["kind"] == "action"), "{swung}");
    assert_eq!(swung["awaiting"]["actor"], "bren", "{swung}");
}

/// The dice seed for [`crowd`]. Unseeded, a goblin's critical Opportunity Attack could drop Bren
/// and end his walk before the reaction a test waits for: seeds 164, 225 and 855 of the first
/// 1,500 do, about one run in 500.
const CROWD_SEED: u32 = 1;

/// A goblin at 0 feet, Bren beside it at 4 and Torva at 7, so a walk east leaves the goblin's
/// reach inside Torva's space, and then Torva's reach; `far` adds a client-controlled goblin at 22 feet. The fight is
/// run to Bren's first turn. Returns the session, its data folder and Bren's prompt.
fn crowd(name: &str, goblin: &str, far: bool) -> (Api, PathBuf, Value) {
    let mut creatures = vec![
        creature("goblin", ("monster", "goblin_warrior"), "hostile", 0.0),
        creature("bren", ("pregen", "fighter_l2"), "party", 4.0),
        creature("torva", ("pregen", "barbarian_l2"), "party", 7.0),
    ];
    creatures[0]["control"] = json!(goblin);
    let mut participants = vec!["goblin", "bren", "torva"];
    if far {
        let mut far = creature("far_goblin", ("monster", "goblin_warrior"), "hostile", 22.0);
        far["control"] = json!("client");
        creatures.push(far);
        participants.push("far_goblin");
    }
    let dir = data_dir(
        name,
        &[(
            "crowd",
            json!({ "id": "crowd", "creatures": creatures,
                "anchors": [anchor("far_end", 20.0)],
                "encounters": [{ "id": "crowd", "participants": participants }] }),
        )],
    );
    // Seeded: each test assumes the goblin's attacks leave Bren standing.
    let mut api = Api::start(
        Server::with_data_dir(dir.clone()),
        json!({ "cmd": "new_session", "seed": CROWD_SEED }),
    );
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "crowd" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let mut last = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "crowd" }),
    );
    while last["awaiting"]["actor"] != "bren" {
        let actor = last["awaiting"]["actor"].clone();
        let prompt = last["awaiting"]["prompt_id"].clone();
        last = api.call(
            "dm",
            json!({ "cmd": "end_turn", "actor": actor, "prompt_id": prompt }),
        );
        assert_eq!(last["ok"], true, "{last}");
    }
    (api, dir, last)
}

/// Bren's `moved` entries in a response, as the x where each ends.
fn bren_moves(response: &Value) -> Vec<f64> {
    response["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "moved" && e["actor"] == "bren")
        .map(|e| e["to"]["x_ft"].as_f64().unwrap())
        .collect()
}

/// Where the first entry of `kind` by `actor` is in a response's events.
fn event_at(response: &Value, kind: &str, actor: &str) -> usize {
    response["events"]
        .as_array()
        .unwrap()
        .iter()
        .position(|e| e["kind"] == kind && e["actor"] == actor)
        .unwrap_or_else(|| panic!("no {kind} by {actor}: {response}"))
}

fn move_bren_to(api: &mut Api, last: &Value, x_ft: f32) -> Value {
    api.call(
        "bren",
        json!({ "cmd": "move", "actor": "bren", "prompt_id": last["awaiting"]["prompt_id"],
            "to": { "kind": "point", "point": { "x_ft": x_ft, "y_ft": 0.0, "z_ft": 0.0 } } }),
    )
}

/// Bren leaves the goblin's reach inside Torva's space and waits there while the goblin decides.
/// Then he walks on, logged as its own `moved`, until he leaves Torva's reach: an ally gets an
/// Opportunity Attack too (SRD 5.2.1). Once she declines he walks on to where he was going
/// (protocol §4.1, ENG-22).
#[test]
fn a_move_that_provokes_walks_on_after_each_reaction() {
    let (mut api, dir, last) = crowd("walk_on", "client", false);
    let moved = move_bren_to(&mut api, &last, 20.0);
    assert_eq!(moved["result"]["provoked"], json!(["goblin"]), "{moved}");
    let provoked_at = bren_moves(&moved);
    assert_eq!(provoked_at.len(), 1, "{moved}");
    assert!((provoked_at[0] - 7.0).abs() < 2.0, "{moved}");

    let declined = api.call(
        "goblin",
        json!({ "cmd": "react", "actor": "goblin", "prompt_id": moved["awaiting"]["prompt_id"],
            "choice": null }),
    );
    assert_eq!(declined["ok"], true, "{declined}");
    let walked_on = bren_moves(&declined);
    assert_eq!(walked_on.len(), 1, "{declined}");
    assert!(
        walked_on[0] > 9.0 && walked_on[0] < 20.0,
        "Bren should wait at the edge of Torva's reach: {declined}"
    );
    assert_eq!(declined["awaiting"]["actor"], "torva", "{declined}");
    assert_eq!(declined["awaiting"]["kind"], "reaction", "{declined}");

    let let_go = api.call(
        "torva",
        json!({ "cmd": "react", "actor": "torva", "prompt_id": declined["awaiting"]["prompt_id"],
            "choice": null }),
    );
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(let_go["ok"], true, "{let_go}");
    assert_eq!(bren_moves(&let_go), vec![20.0], "{let_go}");
    assert_eq!(let_go["awaiting"]["actor"], "bren", "{let_go}");
}

/// The goblin takes its Opportunity Attack on Bren in Torva's space. Bren walks on only after
/// it, so his walk on is logged after the attack (protocol §4.1), and it pauses again where he
/// leaves Torva's reach.
#[test]
fn a_walk_on_is_logged_after_the_opportunity_attack_it_waited_for() {
    let (mut api, dir, last) = crowd("walk_on_attacked", "client", false);
    let moved = move_bren_to(&mut api, &last, 20.0);
    assert_eq!(moved["result"]["provoked"], json!(["goblin"]), "{moved}");
    let attacked = api.call(
        "goblin",
        json!({ "cmd": "react", "actor": "goblin", "prompt_id": moved["awaiting"]["prompt_id"],
            "choice": 0 }),
    );
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(attacked["ok"], true, "{attacked}");
    assert_eq!(
        attacked["awaiting"]["actor"], "torva",
        "Bren is still up and walks on: {attacked}"
    );
    assert_eq!(bren_moves(&attacked).len(), 1, "{attacked}");
    assert!(
        event_at(&attacked, "action", "goblin") < event_at(&attacked, "moved", "bren"),
        "{attacked}"
    );
}

/// A scripted goblin settles the Opportunity Attack inside the `move` command, so Bren walks on
/// before it answers, up to where he leaves Torva's reach: `moved_ft` counts both stretches, and
/// `provoked` names both windows the move opened (protocol §4.1).
#[test]
fn a_move_counts_the_walk_on_a_scripted_reaction_lets_it_finish() {
    let (mut api, dir, last) = crowd("walk_on_scripted", "scripted", false);
    let moved = move_bren_to(&mut api, &last, 20.0);
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(moved["ok"], true, "{moved}");
    assert_eq!(
        moved["result"]["provoked"],
        json!(["goblin", "torva"]),
        "{moved}"
    );
    let stops = bren_moves(&moved);
    assert_eq!(stops.len(), 2, "{moved}");
    assert!(stops[1] > 9.0, "{moved}");
    let moved_ft = moved["result"]["moved_ft"].as_f64().unwrap();
    assert!(moved_ft >= stops[1] - 4.0 - 0.5, "{moved}");
    assert_eq!(moved["awaiting"]["actor"], "torva", "{moved}");
}

/// A move to an anchor that provokes on the way still names the anchor: on the `moved` that gets
/// there, after Torva lets Bren go (protocol §4.1).
#[test]
fn a_provoked_move_to_an_anchor_names_it_where_the_walk_arrives() {
    let (mut api, dir, last) = crowd("walk_on_anchor", "scripted", false);
    let moved = api.call(
        "bren",
        json!({ "cmd": "move", "actor": "bren", "prompt_id": last["awaiting"]["prompt_id"],
            "to": { "kind": "anchor", "anchor": "far_end" } }),
    );
    assert_eq!(moved["ok"], true, "{moved}");
    assert_eq!(moved["awaiting"]["actor"], "torva", "{moved}");
    let walking: Vec<&Value> = moved["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "moved")
        .collect();
    assert!(walking.iter().all(|e| e.get("anchor").is_none()), "{moved}");
    let let_go = api.call(
        "torva",
        json!({ "cmd": "react", "actor": "torva", "prompt_id": moved["awaiting"]["prompt_id"],
            "choice": null }),
    );
    std::fs::remove_dir_all(dir).ok();
    let arrived = &let_go["events"][event_at(&let_go, "moved", "bren")];
    assert_eq!(arrived["to"]["x_ft"], 20.0, "{let_go}");
    assert_eq!(arrived["anchor"], "far_end", "{let_go}");
}

/// Bren swings at a goblin across the room; core walks him toward it through Torva's space, where
/// he leaves the near goblin's reach. While the goblin decides, the walk so far is logged, and
/// the reaction names it as its trigger (protocol §3). Once the goblin declines he walks on, and
/// once Torva lets him leave her reach too, he gets to the far goblin and swings (protocol §4.1,
/// ENG-22).
#[test]
fn a_submit_that_provokes_logs_the_walk_the_reaction_answers_and_swings_after_it() {
    let (mut api, dir, last) = crowd("submit_walk_on", "client", true);
    let swung = api.call(
        "bren",
        json!({ "cmd": "submit", "actor": "bren", "prompt_id": last["awaiting"]["prompt_id"],
            "option_id": "melee_attack/longsword", "targets": ["far_goblin"] }),
    );
    assert_eq!(swung["ok"], true, "{swung}");
    assert_eq!(swung["awaiting"]["actor"], "goblin", "{swung}");
    let walk = &swung["events"][event_at(&swung, "moved", "bren")];
    assert_eq!(
        swung["awaiting"]["trigger"]["event_seq"], walk["seq"],
        "{swung}"
    );
    assert!(
        (walk["to"]["x_ft"].as_f64().unwrap() - 7.0).abs() < 2.0,
        "{swung}"
    );

    let declined = api.call(
        "goblin",
        json!({ "cmd": "react", "actor": "goblin", "prompt_id": swung["awaiting"]["prompt_id"],
            "choice": null }),
    );
    assert_eq!(declined["ok"], true, "{declined}");
    let walked_on = bren_moves(&declined);
    assert_eq!(walked_on.len(), 1, "{declined}");
    assert!(walked_on[0] > 9.0, "{declined}");
    assert_eq!(declined["awaiting"]["actor"], "torva", "{declined}");

    let let_go = api.call(
        "torva",
        json!({ "cmd": "react", "actor": "torva", "prompt_id": declined["awaiting"]["prompt_id"],
            "choice": null }),
    );
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(let_go["ok"], true, "{let_go}");
    assert!(
        event_at(&let_go, "moved", "bren") < event_at(&let_go, "action", "bren"),
        "{let_go}"
    );
    let events = let_go["events"].as_array().unwrap();
    assert!(
        !events.iter().any(|e| e["kind"] == "action_dropped"),
        "{let_go}"
    );
}

/// A yard with Bren in it and a person of our own stat block (MON-27) at the well, out of a fight.
fn caster_yard(test: &str, block: &str) -> (Api, PathBuf) {
    let yard = json!({ "id": "yard", "anchors": [anchor("well", 5.0)],
        "creatures": [creature("bren", ("pregen", "fighter_l2"), "party", 0.0)] });
    let dir = data_dir(&format!("{test}_{block}"), &[("yard", yard)]);
    let server = Server::with_data_dir(dir.clone());
    let mut api = Api::start(server, json!({ "cmd": "new_session", "seed": 1 }));
    for request in [
        json!({ "cmd": "load_scene", "scene_id": "yard" }),
        json!({ "cmd": "place_creature", "handle": "caster", "side": "neutral",
            "at": { "kind": "anchor", "anchor": "well" },
            "monster": format!("nat20_demo::monster.{block}") }),
    ] {
        let done = api.call("dm", request);
        assert_eq!(done["ok"], true, "{done}");
    }
    (api, dir)
}

/// Every spell a block of ours names is there for the Narrator to cast out of a fight, from the
/// listing any creature has. The two a hit sets off are never on it: the next test plays them.
#[test]
fn every_caster_of_ours_has_its_spells_to_cast() {
    let ours: Vec<String> = registered(Registered::Monsters)
        .into_iter()
        .filter(|id| id.starts_with("nat20_demo::"))
        .collect();
    assert!(ours.len() >= 8, "{ours:?}");
    for id in ours {
        let spells = registered(Registered::BlockSpells(&id));
        assert!((1..=3).contains(&spells.len()), "{id} casts {spells:?}");
        let (mut api, dir) = caster_yard("spells", id.rsplit('.').next().unwrap());
        let legal = json!({ "cmd": "legal_actions", "actor": "caster" });
        let legal = api.call("dm", legal).to_string();
        std::fs::remove_dir_all(dir).ok();
        let short = |spell: &String| spell.rsplit('.').next().unwrap().to_owned();
        for spell in spells.iter().map(short) {
            let after_a_hit = ["hellish_rebuke", "divine_smite"].contains(&spell.as_str());
            assert!(
                after_a_hit || legal.contains(&format!("cast/{spell}")),
                "{id} cannot cast {spell}: {legal}"
            );
        }
    }
}

/// Two people of Wend who cast (MON-27) hold a spell no turn lists: Hellish Rebuke answers a hit
/// and Divine Smite follows one. The engine plays the caster, who takes the reaction it is offered.
#[test]
fn a_caster_of_ours_casts_the_spell_a_hit_sets_off() {
    for (block, spell) in [
        ("clause_debtor", "cast/hellish_rebuke/1"),
        ("soup_sister", "cast/divine_smite/1"),
    ] {
        let (mut api, dir) = caster_yard("after_a_hit", block);
        let fight = json!({ "cmd": "start_fight", "participants": ["bren", "caster"] });
        let mut last = api.call("dm", fight);
        let mut cast = false;
        // Bren swings once a turn until a hit, his or hers, has set the spell off.
        for _ in 0..40 {
            assert_eq!(last["ok"], true, "{last}");
            cast |= last["events"].as_array().unwrap().iter().any(|e| {
                e["kind"] == "action" && e["actor"] == "caster" && e["option_id"] == spell
            });
            if cast || last["awaiting"]["kind"] != "action" {
                break;
            }
            let prompt = last["awaiting"]["prompt_id"].clone();
            let swing = json!({ "cmd": "submit", "actor": "bren", "prompt_id": prompt,
                "option_id": "melee_attack/longsword", "targets": ["caster"] });
            last = api.call("dm", swing);
            if last["ok"] != true {
                let done = json!({ "cmd": "end_turn", "actor": "bren", "prompt_id": prompt });
                last = api.call("dm", done);
            }
        }
        std::fs::remove_dir_all(dir).ok();
        assert!(cast, "{block} never cast {spell}: {last}");
    }
}

/// A reaction that harms somebody the reactor means to leave alive and is no melee attack is
/// refused with its prompt still open (API-119, protocol §4.4); without the word it goes.
#[test]
fn a_rebuke_cannot_be_held_back() {
    let block = ("monster", "nat20_demo::monster.clause_debtor");
    let mut debtor = creature("debtor", block, "party", 0.0);
    debtor["control"] = json!("client");
    let yard = json!({ "id": "yard", "creatures": [debtor, held_goblin()],
        "encounters": [{ "id": "yard", "participants": ["debtor", "goblin"] }] });
    let dir = data_dir("held_rebuke", &[("yard", yard)]);
    let server = Server::with_data_dir(dir.clone());
    let mut api = Api::start(server, json!({ "cmd": "new_session", "seed": 1 }));
    let mut last = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "yard" }));
    assert_eq!(last["ok"], true, "{last}");
    last = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "yard" }),
    );
    // The goblin swings once a turn until a hit opens the debtor's prompt.
    for _ in 0..40 {
        let awaiting = last["awaiting"].clone();
        if awaiting["kind"] == "reaction" {
            break;
        }
        let (actor, prompt) = (&awaiting["actor"], &awaiting["prompt_id"]);
        let swing = json!({ "cmd": "submit", "actor": actor, "prompt_id": prompt,
            "option_id": "melee_attack/scimitar", "targets": ["debtor"] });
        if actor == "goblin" {
            last = api.call("dm", swing);
        }
        if actor != "goblin" || last["ok"] != true {
            let done = json!({ "cmd": "end_turn", "actor": actor, "prompt_id": prompt });
            last = api.call("dm", done);
        }
    }
    let prompt = last["awaiting"]["prompt_id"].clone();
    let rebuke = json!({ "cmd": "react", "actor": "debtor", "prompt_id": prompt, "choice": 0 });
    let mut sparing = rebuke.clone();
    sparing["spare"] = json!(["goblin"]);
    let refused = api.call("dm", sparing);
    let cast = api.call("dm", rebuke);
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(
        refused["error"]["reason"], "cannot_spare",
        "{last} {refused}"
    );
    assert_eq!(refused["awaiting"]["prompt_id"], prompt, "{refused}");
    assert_eq!(cast["ok"], true, "{cast}");
}

#[test]
fn a_party_creature_that_surrenders_can_share_the_next_scene_with_its_captor() {
    let dir = data_dir(
        "captured",
        &[
            (
                "last_stand",
                json!({ "id": "last_stand",
                    "creatures": [
                        creature("bren", ("pregen", "fighter_l2"), "party", 0.0),
                        held_goblin()
                    ],
                    "encounters": [{ "id": "stand", "participants": ["bren", "goblin"],
                        "surrender": { "creatures": ["bren"],
                            "any_of": [{ "kind": "standing_at_most", "count": 1 }] } }] }),
            ),
            (
                "camp",
                json!({ "id": "camp", "anchors": [anchor("tent", 0.0), anchor("post", 10.0)],
                    "party_start": ["tent", "post"] }),
            ),
        ],
    );
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let loaded = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "last_stand" }),
    );
    assert_eq!(loaded["ok"], true, "{loaded}");
    let started = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "stand" }),
    );
    assert_eq!(started["ok"], true, "{started}");
    let ended = api.call("dm", json!({ "cmd": "end_combat", "reason": "surrender" }));
    assert_eq!(ended["ok"], true, "{ended}");
    let events = ended["events"].as_array().unwrap();
    let surrendered = events.iter().find(|e| e["kind"] == "surrendered").unwrap();
    assert_eq!(surrendered["handles"], json!(["bren"]), "{ended}");
    let over = events.iter().find(|e| e["kind"] == "combat_over").unwrap();
    assert_eq!(over["winner"], "hostile", "{ended}");
    // The goblin no longer counts Bren as an enemy, so both can be carried into one scene.
    let carried = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "camp", "party": ["goblin", "bren"] }),
    );
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(carried["ok"], true, "{carried}");
}

#[test]
fn surrender_needs_its_creatures_and_leader_in_the_scene() {
    // Mira is never carried in, so neither condition can hold: nobody of the first group is
    // here to give up, and a leader who is not here is not down.
    let encounter = |id: &str, surrender: Value| {
        json!({ "id": id, "participants": ["bren", "mira", "goblin"],
            "surrender": surrender, "end_reasons": ["scenario"] })
    };
    let dir = data_dir(
        "absent",
        &[
            (
                "camp",
                json!({ "id": "camp",
                    "creatures": [creature("bren", ("pregen", "fighter_l2"), "party", 0.0)] }),
            ),
            (
                "gate",
                json!({ "id": "gate", "anchors": [anchor("gate", 0.0)], "party_start": ["gate"],
                    "creatures": [held_goblin()],
                    "encounters": [
                        encounter("missing_group", json!({ "creatures": ["mira"],
                            "any_of": [{ "kind": "standing_at_most", "count": 0 }] })),
                        encounter("missing_leader", json!({ "creatures": ["goblin", "mira"],
                            "any_of": [{ "kind": "leader_down", "handle": "mira" }] }))
                    ] }),
            ),
        ],
    );
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let camp = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "camp" }));
    assert_eq!(camp["ok"], true, "{camp}");
    let gate = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "gate", "party": ["bren"] }),
    );
    assert_eq!(gate["ok"], true, "{gate}");
    for id in ["missing_group", "missing_leader"] {
        let started = api.call("dm", json!({ "cmd": "start_combat", "encounter_id": id }));
        assert_eq!(started["ok"], true, "{started}");
        let encounters = &started["result"]["state"]["encounters"];
        let running = encounters
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["id"] == id)
            .unwrap();
        assert_eq!(running["running"], true, "{started}");
        assert_eq!(running["surrender_available"], false, "{started}");
        let refused = api.call("dm", json!({ "cmd": "end_combat", "reason": "surrender" }));
        assert_eq!(
            refused["error"]["code"], "surrender_not_available",
            "{refused}"
        );
        let ended = api.call("dm", json!({ "cmd": "end_combat", "reason": "scenario" }));
        assert_eq!(ended["ok"], true, "{ended}");
    }
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn a_spent_hit_point_die_stays_spent_in_the_next_scene() {
    let mut api = duel();
    let loaded = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "m3_s1_green" }),
    );
    assert_eq!(loaded["ok"], true, "{loaded}");
    let rested = api.call(
        "dm",
        json!({ "cmd": "short_rest", "participants": ["bren"],
            "hit_dice": [{ "handle": "bren", "count": 1 }] }),
    );
    assert_eq!(rested["ok"], true, "{rested}");
    // Bren is unhurt, so the die is spent for nothing.
    assert_eq!(
        rested["result"]["healed"],
        json!([{ "handle": "bren", "amount": 0 }]),
        "{rested}"
    );
    let kinds: Vec<&str> = rested["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["roll", "healed", "hit_points", "rest"], "{rested}");
    let carried = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "m3_s2_road", "party": ["bren"] }),
    );
    assert_eq!(carried["ok"], true, "{carried}");
    let sheet = api.call("dm", json!({ "cmd": "get_sheet", "actor": "bren" }));
    assert_eq!(
        sheet["result"]["sheet"]["hit_dice"],
        json!([{ "die": 10, "remaining": 1, "max": 2 }]),
        "{sheet}"
    );
}

/// A submit reuses the option list the last `legal_actions` built (API-17), but never across a
/// command that changed the game: a short rest that gives Action Surge back makes it a legal
/// submit again, though the list kept from before the rest did not have it.
#[test]
fn a_submit_after_a_rest_sees_what_the_rest_gave_back() {
    let mut api = duel();
    let loaded = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "m3_s1_green" }),
    );
    assert_eq!(loaded["ok"], true, "{loaded}");
    let surge = json!({ "cmd": "submit", "actor": "bren", "option_id": "fighter/action_surge" });
    let first = api.call("dm", surge.clone());
    assert_eq!(first["ok"], true, "{first}");
    let legal = api.call("dm", json!({ "cmd": "legal_actions", "actor": "bren" }));
    let listed = |key: &str| {
        legal["result"][key]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["option_id"] == "fighter/action_surge")
    };
    assert!(!listed("options") && listed("unavailable"), "{legal}");
    let rested = api.call(
        "dm",
        json!({ "cmd": "short_rest", "participants": ["bren"] }),
    );
    assert_eq!(rested["ok"], true, "{rested}");
    let again = api.call("dm", surge);
    assert_eq!(again["ok"], true, "{again}");
}

/// Each initiative roll's roller and Advantage state, in initiative order.
fn initiative_rolls(started: &Value) -> Vec<(String, String)> {
    started["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "roll" && e["roll"]["kind"] == "initiative")
        .map(|e| {
            (
                e["roll"]["roller"].as_str().unwrap().to_owned(),
                e["roll"]["advantage"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn only_the_surprised_side_rolls_initiative_with_disadvantage() {
    for (seed, spot) in [(3, true), (4, false)] {
        let mut api = Api::seeded(seed);
        road(&mut api);
        if spot {
            let spotted = api.call(
                "dm",
                json!({ "cmd": "request_check", "actor": "bren",
                    "check": { "kind": "scenario", "check_id": "spot_lookouts" } }),
            );
            assert_eq!(spotted["result"]["success"], true, "{spotted}");
        }
        let yard = api.call(
            "dm",
            json!({ "cmd": "load_scene", "scene_id": "m3_s3_yard", "party": ["bren"] }),
        );
        assert_eq!(yard["ok"], true, "{yard}");
        let started = api.call(
            "dm",
            json!({ "cmd": "start_combat", "encounter_id": "yard_fight" }),
        );
        assert_eq!(started["ok"], true, "{started}");
        let rolls = initiative_rolls(&started);
        assert_eq!(rolls.len(), 3, "{started}");
        for (roller, advantage) in rolls {
            let surprised = spot && roller != "bren";
            let expected = if surprised { "disadvantage" } else { "normal" };
            assert_eq!(advantage, expected, "{roller}: {started}");
        }
    }
}

#[test]
fn a_flag_spawn_joins_the_fight_it_starts_once() {
    // Seed 2: Bren fails the interrogation, which sets boss_warned.
    let mut api = Api::seeded(2);
    let green = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "m3_s1_green" }),
    );
    assert_eq!(green["ok"], true, "{green}");
    let prisoner = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "m3_s4_prisoner", "party": ["bren"] }),
    );
    assert_eq!(prisoner["ok"], true, "{prisoner}");
    let asked = api.call(
        "dm",
        json!({ "cmd": "request_check", "actor": "bren",
            "check": { "kind": "scenario", "check_id": "interrogate" } }),
    );
    assert_eq!(asked["result"]["success"], false, "{asked}");
    let cellar = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "m3_s5_cellar", "party": ["bren"] }),
    );
    assert_eq!(cellar["ok"], true, "{cellar}");
    let refused = api.call("dm", json!({ "cmd": "spawn", "spawn_id": "extra_warrior" }));
    assert_eq!(refused["error"]["reason"], "automatic", "{refused}");
    assert_eq!(refused["events"], json!([]), "{refused}");
    let handles = |state: &Value| -> Vec<String> {
        state["creatures"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["handle"].as_str().unwrap().to_owned())
            .collect()
    };
    for fight in 0..2 {
        let started = api.call(
            "dm",
            json!({ "cmd": "start_combat", "encounter_id": "cellar_fight" }),
        );
        assert_eq!(started["ok"], true, "{started}");
        let state = &started["result"]["state"];
        assert_eq!(handles(state), ["bren", "boss", "goblin_3"], "{started}");
        let initiative = state["initiative"].as_array().unwrap();
        assert!(initiative.contains(&json!("goblin_3")), "{started}");
        let spawned = started["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "spawned")
            .count();
        assert_eq!(spawned, usize::from(fight == 0), "{started}");
        let ended = api.call("dm", json!({ "cmd": "end_combat", "reason": "scenario" }));
        assert_eq!(ended["ok"], true, "{ended}");
    }
}

#[test]
fn spawn_creatures_are_checked_when_their_scene_loads() {
    let spawn = |creature: Value| json!([{ "id": "later", "when": { "kind": "dm" }, "creatures": [creature] }]);
    let bren = creature("bren", ("pregen", "fighter_l2"), "party", 0.0);
    let goblin = |side: &str| creature("goblin", ("monster", "goblin_warrior"), side, 5.0);
    let dir = data_dir(
        "spawn_checks",
        &[
            (
                "start",
                json!({ "id": "start", "creatures": [bren.clone()] }),
            ),
            // Bren is carried in and also arrives by spawn.
            (
                "clash",
                json!({ "id": "clash", "anchors": [anchor("door", 0.0)], "party_start": ["door"],
                    "spawns": spawn(bren.clone()) }),
            ),
            (
                "bad_block",
                json!({ "id": "bad_block", "creatures": [bren.clone()],
                    "spawns": spawn(creature("goblin", ("monster", "goblin_king"), "hostile", 5.0)) }),
            ),
            // Bren is hostile to the goblin, so it cannot arrive on the party side.
            (
                "turncoat",
                json!({ "id": "turncoat", "creatures": [bren.clone()], "spawns": spawn(goblin("party")) }),
            ),
        ],
    );
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "start" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let refused = [
        ("clash", json!(["bren"]), "carried in"),
        ("bad_block", json!([]), "no such stat block"),
        ("turncoat", json!([]), "goblin"),
    ]
    .map(|(id, party, why)| {
        let response = api.call(
            "dm",
            json!({ "cmd": "load_scene", "scene_id": id, "party": party }),
        );
        (id, why, response)
    });
    let state = api.call("dm", json!({ "cmd": "get_state" }));
    std::fs::remove_dir_all(dir).ok();
    for (id, why, response) in refused {
        assert_eq!(response["error"]["code"], "bad_scene", "{id}: {response}");
        let message = response["error"]["message"].as_str().unwrap();
        assert!(message.contains(why), "{id}: {response}");
    }
    // Every refusal left the first scene as it was.
    assert_eq!(state["result"]["state"]["scene_id"], "start", "{state}");
    assert_eq!(
        state["result"]["state"]["creatures"]
            .as_array()
            .unwrap()
            .len(),
        1,
        "{state}"
    );
}

/// Ends Bren's turns until the cellar fight reaches round 3, then returns the session and the
/// DM state.
fn cellar_round_3(seed: u32) -> (Api, Value) {
    let mut api = Api::seeded(seed);
    for (scene, party) in [
        ("m3_s1_green", json!([])),
        ("m3_s5_cellar", json!(["bren"])),
    ] {
        let loaded = api.call(
            "dm",
            json!({ "cmd": "load_scene", "scene_id": scene, "party": party }),
        );
        assert_eq!(loaded["ok"], true, "{loaded}");
    }
    let state = fight_to_round_3(&mut api);
    (api, state)
}

/// Starts the cellar fight and ends Bren's turns until it reaches round 3; returns the DM state.
fn fight_to_round_3(api: &mut Api) -> Value {
    let mut last = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "cellar_fight" }),
    );
    for _ in 0..40 {
        let state = api.call("dm", json!({ "cmd": "get_state" }));
        if state["result"]["state"]["round"].as_u64() >= Some(3) {
            return state["result"]["state"].clone();
        }
        let awaiting = &last["awaiting"];
        assert_eq!(awaiting["kind"], "action", "{last}");
        last = api.call(
            "dm",
            json!({ "cmd": "end_turn", "actor": awaiting["actor"],
                "prompt_id": awaiting["prompt_id"] }),
        );
        assert_eq!(last["ok"], true, "{last}");
    }
    panic!("the cellar fight never reached round 3");
}

fn rats_placed(state: &Value) -> &Value {
    &state["spawns"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "rats")
        .unwrap()["placed"]
}

#[test]
fn round_spawns_join_at_their_round_unless_the_party_is_bloodied() {
    // Seed 1: Bren has 13 of 20 Hit Points at round 3, so the rats come and join.
    let (_, state) = cellar_round_3(1);
    let initiative = state["initiative"].as_array().unwrap();
    assert!(initiative.contains(&json!("goblin_4")), "{state}");
    assert!(initiative.contains(&json!("goblin_5")), "{state}");
    // Seed 6: Bren is down to 6, bloodied, so they stay away.
    let (_, state) = cellar_round_3(6);
    let initiative = state["initiative"].as_array().unwrap();
    assert!(!initiative.contains(&json!("goblin_4")), "{state}");
    assert_eq!(rats_placed(&state), false, "{state}");
}

#[test]
fn a_cancelled_round_spawn_stays_cancelled_in_a_later_fight() {
    let (mut api, state) = cellar_round_3(6);
    assert_eq!(rats_placed(&state), false, "{state}");
    let ended = api.call("dm", json!({ "cmd": "end_combat", "reason": "scenario" }));
    assert_eq!(ended["ok"], true, "{ended}");
    let rested = api.call(
        "dm",
        json!({ "cmd": "short_rest", "participants": ["bren"],
            "hit_dice": [{ "handle": "bren", "count": 2 }] }),
    );
    assert_eq!(rested["ok"], true, "{rested}");
    let rested = api.call("dm", json!({ "cmd": "get_state" }));
    let bren = &rested["result"]["state"]["creatures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["handle"] == "bren")
        .unwrap()["health"];
    assert_ne!(bren, "bloodied", "{rested}");

    // Bren is no longer Bloodied, but the rats were cancelled at round 3 of the first fight.
    let state = fight_to_round_3(&mut api);
    assert!(
        !state["initiative"]
            .as_array()
            .unwrap()
            .contains(&json!("goblin_4")),
        "{state}"
    );
    assert_eq!(rats_placed(&state), false, "{state}");
}

#[test]
fn a_spawn_leaves_a_pending_reaction_prompt_alone() {
    let mut reserve = creature("goblin_2", ("monster", "goblin_warrior"), "hostile", 40.0);
    reserve["control"] = json!("client");
    let dir = data_dir(
        "spawn_reaction",
        &[(
            "standoff",
            json!({ "id": "standoff",
                "creatures": [creature("bren", ("pregen", "fighter_l2"), "party", 0.0), held_goblin()],
                "encounters": [{ "id": "standoff", "participants": ["bren", "goblin"] }],
                "spawns": [{ "id": "reserve", "when": { "kind": "dm" }, "creatures": [reserve] }] }),
        )],
    );
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let started = api.call("dm", json!({ "cmd": "new_session", "seed": 3 }));
    assert_eq!(started["ok"], true, "{started}");
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "standoff" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let mut last = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "standoff" }),
    );
    if last["awaiting"]["actor"] == "goblin" {
        last = api.call(
            "dm",
            json!({ "cmd": "end_turn", "actor": "goblin",
                "prompt_id": last["awaiting"]["prompt_id"] }),
        );
    }
    assert_eq!(last["awaiting"]["actor"], "bren", "{last}");
    let moved = api.call(
        "dm",
        json!({ "cmd": "move", "actor": "bren", "prompt_id": last["awaiting"]["prompt_id"],
            "to": { "kind": "point", "point": { "x_ft": -20.0, "y_ft": 0.0, "z_ft": 0.0 } } }),
    );
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(moved["awaiting"]["kind"], "reaction", "{moved}");
    let spawned = api.call("dm", json!({ "cmd": "spawn", "spawn_id": "reserve" }));
    assert_eq!(spawned["ok"], true, "{spawned}");
    assert_eq!(spawned["awaiting"], moved["awaiting"], "{spawned}");
}

/// Bren and Ana side by side on a yard, a far corner, a fall that drops whoever fails it to 0
/// Hit Points (Bren has 20; 20 to 23 damage leaves less than that over, so nobody dies), a
/// quiet second scene, and a fight with a goblin, with or without Ana.
fn help_dir(name: &str) -> PathBuf {
    data_dir(
        name,
        &[
            (
                "yard",
                json!({ "id": "yard", "anchors": [anchor("corner", 30.0)],
                    "creatures": [
                        creature("bren", ("pregen", "fighter_l2"), "party", 0.0),
                        creature("ana", ("pregen", "fighter_l2"), "party", 5.0),
                        held_goblin_at(60.0)
                    ],
                    "checks": [{ "id": "fall", "test": { "kind": "save", "ability": "dexterity" },
                        "dc": 30,
                        "on_failure": [{ "kind": "damage", "dice": "1d4+19", "damage_type": "bludgeoning" }] }],
                    "encounters": [
                        { "id": "brawl", "participants": ["bren", "ana", "goblin"] },
                        { "id": "duel", "participants": ["bren", "goblin"], "end_reasons": ["scenario"] }
                    ] }),
            ),
            (
                "lane",
                json!({ "id": "lane", "anchors": [anchor("a", 0.0), anchor("b", 5.0)],
                    "party_start": ["a", "b"] }),
            ),
        ],
    )
}

fn held_goblin_at(x_ft: f32) -> Value {
    let mut goblin = held_goblin();
    goblin["at"]["point"]["x_ft"] = json!(x_ft);
    goblin
}

fn help(api: &mut Api, actor: &str, help: Value) -> Value {
    api.call("dm", json!({ "cmd": "help", "actor": actor, "help": help }))
}

fn athletics(api: &mut Api, actor: &str) -> Value {
    let checked = api.call(
        "dm",
        json!({ "cmd": "request_check", "actor": actor,
            "check": { "kind": "ladder", "ability": "strength", "skill": "athletics", "dc": 10 } }),
    );
    assert_eq!(checked["ok"], true, "{checked}");
    checked["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "roll")
        .cloned()
        .unwrap()["roll"]
        .clone()
}

#[test]
fn help_gives_an_ally_advantage_on_their_next_check_with_the_skill() {
    let dir = help_dir("help_assist");
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "yard" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let assist = json!({ "kind": "assist_check", "ally": "ana", "skill": "athletics" });

    let helped = help(&mut api, "bren", assist.clone());
    assert_eq!(helped["ok"], true, "{helped}");
    assert_eq!(helped["result"], json!({ "cmd": "help" }), "{helped}");
    let events = helped["events"].as_array().unwrap();
    let action = events.iter().find(|e| e["kind"] == "action").unwrap();
    assert_eq!(action["visibility"]["scope"], "public", "{helped}");
    assert_eq!(action["actor"], "bren", "{helped}");
    assert_eq!(action["targets"], json!(["ana"]), "{helped}");
    assert!(!events.iter().any(|e| e["kind"] == "roll"), "{helped}");

    // A check with another skill leaves the Help alone; the next Athletics check spends it.
    let perception = api.call(
        "dm",
        json!({ "cmd": "request_check", "actor": "ana",
            "check": { "kind": "ladder", "ability": "wisdom", "skill": "perception", "dc": 10 } }),
    );
    assert_eq!(perception["ok"], true, "{perception}");
    let roll = athletics(&mut api, "ana");
    assert_eq!(roll["advantage"], "advantage", "{roll}");
    assert_eq!(roll["dice"][0]["dice"], "2d20", "{roll}");
    let sources = roll["advantage_sources"].as_array().unwrap();
    assert!(
        sources.iter().any(|s| s.as_str().unwrap().contains("help")),
        "{roll}"
    );
    let roll = athletics(&mut api, "ana");
    assert_eq!(roll["advantage"], "normal", "{roll}");

    // Out of combat a helper can help again; Bren's own checks are not helped.
    let again = help(&mut api, "bren", assist.clone());
    assert_eq!(again["ok"], true, "{again}");
    assert_eq!(athletics(&mut api, "bren")["advantage"], "normal");

    // A Help left unused does not last into the next scene.
    let carried = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "lane", "party": ["bren", "ana"] }),
    );
    assert_eq!(carried["ok"], true, "{carried}");
    let roll = athletics(&mut api, "ana");
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(roll["advantage"], "normal", "{roll}");
}

#[test]
fn a_helpers_next_turn_ends_what_it_gave_before() {
    let dir = help_dir("help_expiry");
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "yard" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let assist = |skill: &str| json!({ "kind": "assist_check", "ally": "ana", "skill": skill });

    // Bren's second help starts his next turn, so the first one ends even though Ana kept it.
    assert_eq!(help(&mut api, "bren", assist("athletics"))["ok"], true);
    assert_eq!(help(&mut api, "bren", assist("perception"))["ok"], true);
    assert_eq!(athletics(&mut api, "ana")["advantage"], "normal");

    // A help Bren is refused moves nothing on, so the one he gave still stands.
    assert_eq!(help(&mut api, "bren", assist("athletics"))["ok"], true);
    let refused = help(&mut api, "bren", assist("arcana"));
    assert_eq!(refused["error"]["reason"], "not_proficient", "{refused}");
    let moved = api.call(
        "dm",
        json!({ "cmd": "move", "actor": "ana", "to": { "kind": "anchor", "anchor": "corner" } }),
    );
    assert_eq!(moved["ok"], true, "{moved}");
    let refused = help(&mut api, "bren", assist("perception"));
    assert_eq!(refused["error"]["reason"], "out_of_range", "{refused}");
    assert_eq!(athletics(&mut api, "ana")["advantage"], "advantage");

    // Other creatures' actions take no time off it: only Bren's next turn ends it.
    let moved = api.call(
        "dm",
        json!({ "cmd": "move", "actor": "ana", "to": { "kind": "creature", "handle": "bren" } }),
    );
    assert_eq!(moved["ok"], true, "{moved}");
    assert_eq!(help(&mut api, "bren", assist("athletics"))["ok"], true);
    for _ in 0..10 {
        let helped = help(
            &mut api,
            "ana",
            json!({ "kind": "assist_check", "ally": "bren", "skill": "perception" }),
        );
        assert_eq!(helped["ok"], true, "{helped}");
    }
    assert_eq!(athletics(&mut api, "ana")["advantage"], "advantage");

    // A helper the next scene leaves behind still ends the Help it gave.
    assert_eq!(help(&mut api, "bren", assist("athletics"))["ok"], true);
    let carried = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "lane", "party": ["ana"] }),
    );
    assert_eq!(carried["ok"], true, "{carried}");
    let roll = athletics(&mut api, "ana");
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(roll["advantage"], "normal", "{roll}");
}

#[test]
fn a_help_ends_at_the_helpers_first_turn_of_a_fight_its_ally_is_not_in() {
    let dir = help_dir("help_fight_without_ally");
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "yard" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let assist = json!({ "kind": "assist_check", "ally": "ana", "skill": "athletics" });
    assert_eq!(help(&mut api, "bren", assist)["ok"], true);

    let mut last = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "duel" }),
    );
    assert_eq!(last["ok"], true, "{last}");
    if last["awaiting"]["actor"] == "goblin" {
        last = api.call(
            "dm",
            json!({ "cmd": "end_turn", "actor": "goblin", "prompt_id": last["awaiting"]["prompt_id"] }),
        );
        assert_eq!(last["ok"], true, "{last}");
    }
    assert_eq!(last["awaiting"]["actor"], "bren", "{last}");
    let ended = api.call("dm", json!({ "cmd": "end_combat", "reason": "scenario" }));
    assert_eq!(ended["ok"], true, "{ended}");
    let roll = athletics(&mut api, "ana");
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(roll["advantage"], "normal", "{roll}");
}

#[test]
fn a_refused_help_rolls_and_logs_nothing() {
    let dir = help_dir("help_refused");
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "yard" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let refused = |api: &mut Api, actor: &str, help_spec: Value, reason: &str| {
        let answer = help(api, actor, help_spec);
        assert_eq!(answer["ok"], false, "{answer}");
        assert_eq!(answer["error"]["code"], "rejected", "{answer}");
        assert_eq!(answer["error"]["reason"], reason, "{answer}");
        assert_eq!(answer["events"], json!([]), "{answer}");
    };
    // Bren has no Arcana proficiency, cannot help himself, and Ana is not dying.
    refused(
        &mut api,
        "bren",
        json!({ "kind": "assist_check", "ally": "ana", "skill": "arcana" }),
        "not_proficient",
    );
    refused(
        &mut api,
        "bren",
        json!({ "kind": "assist_check", "ally": "bren", "skill": "athletics" }),
        "invalid_target",
    );
    refused(
        &mut api,
        "bren",
        json!({ "kind": "stabilize", "target": "ana" }),
        "invalid_target",
    );
    let moved = api.call(
        "dm",
        json!({ "cmd": "move", "actor": "ana", "to": { "kind": "anchor", "anchor": "corner" } }),
    );
    assert_eq!(moved["ok"], true, "{moved}");
    refused(
        &mut api,
        "bren",
        json!({ "kind": "assist_check", "ally": "ana", "skill": "athletics" }),
        "out_of_range",
    );

    let started = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "brawl" }),
    );
    assert_eq!(started["ok"], true, "{started}");
    let in_combat = help(
        &mut api,
        "bren",
        json!({ "kind": "assist_check", "ally": "ana", "skill": "athletics" }),
    );
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(in_combat["error"]["code"], "wrong_mode", "{in_combat}");
}

#[test]
fn help_stabilizes_a_creature_at_0_hit_points_on_a_dc_10_medicine_check() {
    let dir = help_dir("help_stabilize");
    // With seed 5 the first two checks fail and the third succeeds.
    let mut api = Api::start(
        Server::with_data_dir(dir.clone()),
        json!({ "cmd": "new_session", "seed": 5 }),
    );
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "yard" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let fell = api.call(
        "dm",
        json!({ "cmd": "request_check", "actor": "bren",
            "check": { "kind": "scenario", "check_id": "fall" } }),
    );
    let fall_events = fell["events"].as_array().unwrap();
    let down = fall_events
        .iter()
        .find(|e| e["kind"] == "life_state")
        .unwrap();
    assert_eq!(down["state"], "unconscious", "{fell}");

    // Each try is one DC 10 Medicine check; a failure leaves Bren dying, a success makes him
    // Stable. Out of combat Ana can keep trying.
    let mut stable = false;
    for _ in 0..40 {
        let tried = help(
            &mut api,
            "ana",
            json!({ "kind": "stabilize", "target": "bren" }),
        );
        assert_eq!(tried["ok"], true, "{tried}");
        let events = tried["events"].as_array().unwrap();
        let rolls: Vec<&Value> = events.iter().filter(|e| e["kind"] == "roll").collect();
        assert_eq!(rolls.len(), 1, "{tried}");
        let roll = &rolls[0]["roll"];
        assert_eq!(roll["kind"], "skill_check", "{roll}");
        assert_eq!(roll["roller"], "ana", "{roll}");
        assert_eq!(
            roll["against"],
            json!({ "kind": "DC", "value": 10 }),
            "{roll}"
        );
        assert_eq!(roll["dc_source"], "rule", "{roll}");
        let changed = events.iter().find(|e| e["kind"] == "life_state");
        if roll["outcome"] == "success" {
            assert_eq!(changed.unwrap()["state"], "stable", "{tried}");
            stable = true;
            break;
        }
        assert!(changed.is_none(), "{tried}");
    }
    assert!(stable, "forty DC 10 Medicine checks all failed");
    let again = help(
        &mut api,
        "ana",
        json!({ "kind": "stabilize", "target": "bren" }),
    );
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(again["error"]["reason"], "invalid_target", "{again}");
}

/// Ends turns until `actor`'s action prompt comes up, failing after a few rounds.
fn until_turn_of(api: &mut Api, mut last: Value, actor: &str) -> Value {
    for _ in 0..12 {
        if last["awaiting"]["kind"] == "action" && last["awaiting"]["actor"] == actor {
            return last;
        }
        assert_eq!(last["awaiting"]["kind"], "action", "{last}");
        let current = last["awaiting"]["actor"].clone();
        last = api.call(
            "dm",
            json!({ "cmd": "end_turn", "actor": current, "prompt_id": last["awaiting"]["prompt_id"] }),
        );
        assert_eq!(last["ok"], true, "{last}");
    }
    panic!("{actor} never got a turn: {last}");
}

#[test]
fn in_combat_help_is_an_option_with_a_variant_per_skill() {
    let dir = help_dir("help_combat");
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "yard" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let started = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "brawl" }),
    );
    assert_eq!(started["ok"], true, "{started}");
    let turn = until_turn_of(&mut api, started, "bren");
    let prompt_id = turn["awaiting"]["prompt_id"].clone();

    let listed = api.call("dm", json!({ "cmd": "legal_actions", "actor": "bren" }));
    let options = listed["result"]["options"].as_array().unwrap();
    let assist = options
        .iter()
        .find(|o| o["option_id"] == "help/assist_ability_check")
        .unwrap_or_else(|| panic!("{listed}"));
    // Bren's skills: Acrobatics and Perception from the class, Athletics and Intimidation from
    // Soldier, Insight from Skillful, Medicine, Persuasion and Survival from Skilled.
    let variants: Vec<&str> = assist["variants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["variant"].as_str().unwrap())
        .collect();
    assert_eq!(
        variants,
        [
            "help/acrobatics",
            "help/athletics",
            "help/insight",
            "help/intimidation",
            "help/medicine",
            "help/perception",
            "help/persuasion",
            "help/survival"
        ],
        "{assist}"
    );
    assert_eq!(assist["variants"][0]["name"], "Acrobatics", "{assist}");
    let targets: Vec<&str> = assist["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["handle"].as_str().unwrap())
        .collect();
    assert_eq!(targets, ["ana"], "{assist}");
    // Nobody is dying, so there is nobody to stabilize.
    assert!(
        !options.iter().any(|o| o["option_id"] == "help/stabilize"),
        "{listed}"
    );

    let submit = |api: &mut Api, variant: Option<&str>| {
        let mut request = json!({ "cmd": "submit", "actor": "bren", "prompt_id": prompt_id,
            "option_id": "help/assist_ability_check", "targets": ["ana"] });
        if let Some(variant) = variant {
            request["variant"] = json!(variant);
        }
        api.call("dm", request)
    };
    let bare = submit(&mut api, None);
    assert_eq!(bare["error"]["reason"], "needs_variant", "{bare}");
    let unknown = submit(&mut api, Some("help/arcana"));
    assert_eq!(unknown["error"]["code"], "unknown_option", "{unknown}");
    let other = api.call(
        "dm",
        json!({ "cmd": "submit", "actor": "bren", "prompt_id": prompt_id,
            "option_id": "dash", "variant": "help/athletics" }),
    );
    assert_eq!(other["error"]["code"], "bad_request", "{other}");

    let helped = submit(&mut api, Some("help/athletics"));
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(helped["ok"], true, "{helped}");
    let action = helped["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "action")
        .unwrap();
    assert_eq!(action["option_id"], "help/assist_ability_check", "{helped}");
    assert_eq!(action["targets"], json!(["ana"]), "{helped}");
}

/// A session on `help_dir`'s yard, seed 1, with Bren at 0 Hit Points from the fall.
fn bren_down_in_a_brawl(dir: &Path) -> Api {
    let mut api = Api::start(
        Server::with_data_dir(dir.to_path_buf()),
        json!({ "cmd": "new_session", "seed": 1 }),
    );
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "yard" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let fell = api.call(
        "dm",
        json!({ "cmd": "request_check", "actor": "bren",
            "check": { "kind": "scenario", "check_id": "fall" } }),
    );
    assert_eq!(fell["ok"], true, "{fell}");
    api
}

/// Ana uses Help to stabilize Bren on each of her turns, declining Tactical Mind, until he is
/// Stable or she can't. Returns the last response, her Medicine checks and whether he is Stable.
fn ana_stabilizes_bren(api: &mut Api, mut last: Value) -> (Value, usize, bool) {
    let mut stabilize_rolls = 0;
    let mut stable = false;
    for _ in 0..8 {
        last = until_turn_of(api, last, "ana");
        let listed = api.call("dm", json!({ "cmd": "legal_actions", "actor": "ana" }));
        let options = listed["result"]["options"].as_array().unwrap();
        let Some(stabilize) = options.iter().find(|o| o["option_id"] == "help/stabilize") else {
            break;
        };
        assert_eq!(stabilize["targets"][0]["handle"], "bren", "{stabilize}");
        last = api.call(
            "dm",
            json!({ "cmd": "submit", "actor": "ana", "prompt_id": last["awaiting"]["prompt_id"],
                "option_id": "help/stabilize", "targets": ["bren"] }),
        );
        assert_eq!(last["ok"], true, "{last}");
        // Tactical Mind can be offered after a failed check; decline it.
        while last["awaiting"]["kind"] == "reaction" {
            last = api.call(
                "dm",
                json!({ "cmd": "react", "actor": last["awaiting"]["actor"],
                    "prompt_id": last["awaiting"]["prompt_id"] }),
            );
            assert_eq!(last["ok"], true, "{last}");
        }
        stabilize_rolls += 1;
        let read = api.call("dm", json!({ "cmd": "events", "since": 0 }));
        if read["result"]["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["kind"] == "life_state" && e["target"] == "bren" && e["state"] == "stable")
        {
            stable = true;
            break;
        }
        last = api.call(
            "dm",
            json!({ "cmd": "end_turn", "actor": "ana", "prompt_id": last["awaiting"]["prompt_id"] }),
        );
        assert_eq!(last["ok"], true, "{last}");
    }
    (last, stabilize_rolls, stable)
}

#[test]
fn a_dying_creature_makes_death_saves_and_an_ally_can_stabilize_it_in_a_fight() {
    // Seed 1: Bren fails a death save and Ana fails her first Medicine check before she succeeds.
    let dir = help_dir("help_dying");
    let mut api = bren_down_in_a_brawl(&dir);
    let started = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "brawl" }),
    );
    assert_eq!(started["ok"], true, "{started}");
    let (_, stabilize_rolls, stable) = ana_stabilizes_bren(&mut api, started);
    let read = api.call("dm", json!({ "cmd": "events", "since": 0 }));
    let events = read["result"]["events"].as_array().unwrap();
    let rolls = |kind: &str| {
        events
            .iter()
            .filter(|e| e["kind"] == "roll" && e["roll"]["kind"] == kind)
            .map(|e| e["roll"].clone())
            .collect::<Vec<_>>()
    };
    let death_saves = rolls("death_save");
    for save in &death_saves {
        assert_eq!(save["roller"], "bren", "{save}");
        assert_eq!(
            save["against"],
            json!({ "kind": "DC", "value": 10 }),
            "{save}"
        );
        assert_eq!(save["dc_source"], "rule", "{save}");
    }
    let medicine: Vec<Value> = rolls("skill_check")
        .into_iter()
        .filter(|r| r["roller"] == "ana")
        .collect();
    assert_eq!(medicine.len(), stabilize_rolls, "{read}");
    for roll in &medicine {
        assert_eq!(roll["label"], "a Wisdom (Medicine) check", "{roll}");
        assert_eq!(
            roll["against"],
            json!({ "kind": "DC", "value": 10 }),
            "{roll}"
        );
        assert_eq!(roll["dc_source"], "rule", "{roll}");
    }
    std::fs::remove_dir_all(dir).ok();
    // Bren acts first each round at seed 1, so one death save comes before each
    // of Ana's tries
    assert_eq!(death_saves.len(), stabilize_rolls, "{read}");
    assert!(stabilize_rolls >= 2, "{read}");
    assert!(stable, "{read}");
}

/// Ana walks 15 feet to Bren to stabilize him, fails the Medicine check (seed 1) and is offered
/// Tactical Mind, so her action waits on a reaction when the response is written. The walk is
/// still logged as `moved` before her `action` (protocol §4.1).
#[test]
fn a_walk_to_an_option_is_logged_before_an_action_a_reaction_pauses() {
    let dir = data_dir(
        "help_walk",
        &[(
            "yard",
            json!({ "id": "yard",
                "creatures": [
                    creature("bren", ("pregen", "fighter_l2"), "party", 0.0),
                    creature("ana", ("pregen", "fighter_l2"), "party", 20.0),
                    held_goblin_at(60.0)
                ],
                "checks": [{ "id": "fall", "test": { "kind": "save", "ability": "dexterity" },
                    "dc": 30,
                    "on_failure": [{ "kind": "damage", "dice": "1d4+19", "damage_type": "bludgeoning" }] }],
                "encounters": [{ "id": "brawl", "participants": ["bren", "ana", "goblin"] }] }),
        )],
    );
    let mut api = bren_down_in_a_brawl(&dir);
    let started = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "brawl" }),
    );
    assert_eq!(started["ok"], true, "{started}");
    let last = until_turn_of(&mut api, started, "ana");
    let helped = api.call(
        "dm",
        json!({ "cmd": "submit", "actor": "ana", "prompt_id": last["awaiting"]["prompt_id"],
            "option_id": "help/stabilize", "targets": ["bren"] }),
    );
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(helped["ok"], true, "{helped}");
    assert_eq!(helped["awaiting"]["kind"], "reaction", "{helped}");
    assert_eq!(helped["awaiting"]["actor"], "ana", "{helped}");
    let mine: Vec<&str> = helped["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["actor"] == "ana")
        .map(|e| e["kind"].as_str().unwrap())
        .collect();
    assert_eq!(mine, ["moved", "action"], "{helped}");
}

#[test]
fn scripted_monsters_take_no_opportunity_attack_on_an_ally() {
    let mut held = held_goblin();
    held["handle"] = json!("goblin_a");
    held["at"]["point"]["x_ft"] = json!(0.0);
    let dir = data_dir(
        "ally_reach",
        &[(
            "camp",
            json!({ "id": "camp",
                "creatures": [
                    held,
                    creature("goblin_b", ("monster", "goblin_warrior"), "hostile", 5.0),
                    creature("bren", ("pregen", "fighter_l2"), "party", 200.0)
                ],
                "encounters": [{ "id": "camp", "participants": ["goblin_a", "goblin_b", "bren"] }] }),
        )],
    );
    let mut api = Api::start(
        Server::with_data_dir(dir.clone()),
        json!({ "cmd": "new_session", "seed": 1 }),
    );
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "camp" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    let started = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "camp" }),
    );
    assert_eq!(started["ok"], true, "{started}");
    let turn = until_turn_of(&mut api, started, "goblin_a");

    // Goblin A walks out of Goblin B's reach. The engine offers B an opportunity attack, which
    // a scripted monster declines against its own side.
    let moved = api.call(
        "dm",
        json!({ "cmd": "move", "actor": "goblin_a", "prompt_id": turn["awaiting"]["prompt_id"],
            "to": { "kind": "point", "point": { "x_ft": -25.0, "y_ft": 0.0, "z_ft": 0.0 } } }),
    );
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(moved["ok"], true, "{moved}");
    assert_eq!(moved["awaiting"]["actor"], "goblin_a", "{moved}");
    let attacks: Vec<&Value> = moved["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "roll" && e["roll"]["kind"] == "attack")
        .collect();
    assert!(attacks.is_empty(), "{moved}");
    // The reaction was offered and declined, and the walk went on past it (protocol §4.1).
    assert_eq!(moved["result"]["provoked"], json!(["goblin_b"]), "{moved}");
}

#[test]
fn a_hit_on_a_stabilized_creature_is_a_failed_death_save() {
    // Seed 1: Ana stabilizes Bren, then strikes him with unarmed attacks on her next turns until
    // one hits. SRD 5.2.1: damage at 0 Hit Points is a failed death save, two on a Critical Hit,
    // and a Stable creature that takes damage starts making death saves again.
    let dir = help_dir("help_stable_hit");
    let mut api = bren_down_in_a_brawl(&dir);
    let started = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "brawl" }),
    );
    assert_eq!(started["ok"], true, "{started}");
    let (mut last, _, stable) = ana_stabilizes_bren(&mut api, started);
    assert!(stable, "{last}");
    let mut hit = None;
    for _ in 0..8 {
        last = api.call(
            "dm",
            json!({ "cmd": "end_turn", "actor": "ana", "prompt_id": last["awaiting"]["prompt_id"] }),
        );
        assert_eq!(last["ok"], true, "{last}");
        last = until_turn_of(&mut api, last, "ana");
        last = api.call(
            "dm",
            json!({ "cmd": "submit", "actor": "ana", "prompt_id": last["awaiting"]["prompt_id"],
                "option_id": "unarmed_attack", "targets": ["bren"] }),
        );
        assert_eq!(last["ok"], true, "{last}");
        let attack = last["events"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["kind"] == "roll" && e["roll"]["kind"] == "attack")
            .unwrap()["roll"]
            .clone();
        if attack["outcome"] != "miss" {
            hit = Some(attack);
            break;
        }
    }
    let sheet = api.call("dm", json!({ "cmd": "get_sheet", "actor": "bren" }));
    std::fs::remove_dir_all(dir).ok();
    let hit = hit.expect("eight unarmed attacks all missed");
    // Every attacker stands within 5 feet, and a hit on an Unconscious creature
    // from within 5 feet is a Critical Hit (SRD 5.2.1, Unconscious: "Automatic
    // Critical Hits"), so the hit costs two failed death saves
    let failures = 2;
    let sheet = &sheet["result"]["sheet"];
    assert_eq!(sheet["life_state"], "unconscious", "{hit} {sheet}");
    assert_eq!(
        sheet["death_saves"],
        json!({ "successes": 0, "failures": failures }),
        "{hit} {sheet}"
    );
}

#[test]
fn bless_runs_out_in_a_fight_after_one_minute() {
    let mut api = Api::new(Server::new());
    let loaded = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "cleric_camp" }),
    );
    assert_eq!(loaded["ok"], true, "{loaded}");
    let mut last = api.call(
        "dm",
        json!({ "cmd": "start_combat", "encounter_id": "camp_fight" }),
    );
    let mut events: Vec<Value> = last["events"].as_array().unwrap().clone();
    let mut cast_round = None;
    for _ in 0..100 {
        assert_eq!(last["ok"], true, "{last}");
        let awaiting = &last["awaiting"];
        if awaiting["kind"] != "action" || events.iter().any(|e| e["kind"] == "concentration_ended")
        {
            break;
        }
        let actor = awaiting["actor"].as_str().unwrap().to_owned();
        let prompt = awaiting["prompt_id"].clone();
        let request = if actor == "maren" && cast_round.is_none() {
            cast_round = events.iter().rev().find_map(|e| e["round"].as_u64());
            json!({ "cmd": "submit", "actor": "maren", "prompt_id": prompt, "option_id": "cast/bless/1", "targets": ["maren", "bren"] })
        } else {
            json!({ "cmd": "end_turn", "actor": actor, "prompt_id": prompt })
        };
        last = api.call("dm", request);
        events.extend(last["events"].as_array().unwrap().iter().cloned());
    }
    let cast_round = cast_round.expect("Maren gets a turn");
    let ended = events
        .iter()
        .position(|e| e["kind"] == "concentration_ended")
        .expect("Bless runs out");
    let entry = &events[ended];
    assert_eq!(entry["actor"], "maren", "{entry}");
    assert_eq!(entry["spell"], "bless", "{entry}");
    assert_eq!(entry["reason"], "expired", "{entry}");
    // One minute is ten rounds: it ends as Maren's turn starts, ten rounds after she cast it.
    assert_eq!(entry["round"], cast_round + 10, "{entry}");
    let before = &events[ended - 1];
    assert_eq!(before["kind"], "turn_start", "{before}");
    assert_eq!(before["actor"], "maren", "{before}");
    // Her sheet no longer shows it.
    let sheet = api.call("maren", json!({ "cmd": "get_sheet", "actor": "maren" }));
    assert!(
        sheet["result"]["sheet"].get("concentration").is_none(),
        "{sheet}"
    );
}

/// Kinds of the events in `response`, in order.
fn kinds(response: &Value) -> Vec<String> {
    response["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn bless_cast_again_as_it_runs_out_logs_the_end_first() {
    let mut api = Api::new(Server::new());
    let loaded = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "cleric_camp" }),
    );
    assert_eq!(loaded["ok"], true, "{loaded}");
    let bless = json!({ "cmd": "submit", "actor": "maren", "option_id": "cast/bless/1", "targets": ["maren", "bren"] });
    let cast = api.call("dm", bless.clone());
    assert_eq!(cast["ok"], true, "{cast}");
    // Out of combat each action is a turn of Maren's; one minute is ten of them.
    for _ in 0..9 {
        let dash = api.call(
            "dm",
            json!({ "cmd": "submit", "actor": "maren", "option_id": "dash" }),
        );
        assert_eq!(dash["ok"], true, "{dash}");
        assert!(
            !kinds(&dash).contains(&"concentration_ended".into()),
            "{dash}"
        );
    }
    let again = api.call("dm", bless);
    assert_eq!(again["ok"], true, "{again}");
    let kinds = kinds(&again);
    let ended = kinds.iter().position(|k| k == "concentration_ended");
    let started = kinds.iter().position(|k| k == "concentration_started");
    assert!(ended.is_some() && ended < started, "{again}");
    let entry = &again["events"][ended.unwrap()];
    assert_eq!(entry["reason"], "expired", "{entry}");
}

/// `(kind, target)` of the effect events in `response`, in order.
fn effect_events(response: &Value) -> Vec<(String, String)> {
    response["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "effect_ended" || e["kind"] == "effect_started")
        .map(|e| {
            (
                e["kind"].as_str().unwrap().to_owned(),
                e["target"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn bless_cast_again_early_ends_its_effects_before_the_new_ones_start() {
    let mut api = Api::new(Server::new());
    let loaded = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "cleric_camp" }),
    );
    assert_eq!(loaded["ok"], true, "{loaded}");
    let bless = json!({ "cmd": "submit", "actor": "maren", "option_id": "cast/bless/1", "targets": ["maren", "bren"] });
    let cast = api.call("dm", bless.clone());
    assert_eq!(cast["ok"], true, "{cast}");
    // The same spell on the same targets, well before it runs out: each effect line looks the
    // same as the old one, but the old effects end and new ones start.
    let again = api.call("dm", bless);
    assert_eq!(again["ok"], true, "{again}");
    let effects = effect_events(&again);
    let pair = |kind: &str, target: &str| (kind.to_owned(), target.to_owned());
    for target in ["maren", "bren"] {
        let ended = effects
            .iter()
            .position(|e| *e == pair("effect_ended", target));
        let started = effects
            .iter()
            .position(|e| *e == pair("effect_started", target));
        assert!(
            ended.is_some() && started.is_some() && ended < started,
            "{target}: {again}"
        );
    }
}

#[test]
fn a_spell_held_by_a_creature_left_behind_ends_between_scenes() {
    let mut api = Api::new(Server::new());
    let loaded = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "cleric_camp" }),
    );
    assert_eq!(loaded["ok"], true, "{loaded}");
    let cast = api.call(
        "dm",
        json!({ "cmd": "submit", "actor": "maren", "option_id": "cast/bless/1", "targets": ["bren"] }),
    );
    assert_eq!(cast["ok"], true, "{cast}");
    // Only Bren goes on; Maren stays behind, and her Bless on him runs out on the way.
    let next = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "m3_s2_road", "party": ["bren"] }),
    );
    assert_eq!(next["ok"], true, "{next}");
    assert_eq!(
        kinds(&next),
        ["concentration_ended", "effect_ended", "scene_loaded"],
        "{next}"
    );
    assert_eq!(next["events"][0]["actor"], "maren", "{next}");
    assert_eq!(next["events"][1]["target"], "bren", "{next}");
    assert_eq!(next["events"][0]["reason"], "expired", "{next}");
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// The leg that settles the escort contract draws no road card (API-43): the journey is over,
/// and a card on the table then would never be shown or resolved. The test deck gets a tower
/// trail card that is in play once the Old Tower is known, so the settling leg would draw it.
#[test]
fn the_leg_that_ends_the_contract_draws_its_road_card_before_the_pay() {
    let dir = std::env::temp_dir().join(format!("nat20_table_last_leg_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), &dir);
    let deck_path = dir.join("worlds/test_vale/deck/vale.json");
    let mut deck: Value =
        serde_json::from_str(&std::fs::read_to_string(&deck_path).unwrap()).unwrap();
    deck["cards"].as_array_mut().unwrap().push(json!({
        "id": "tower_ravens", "zone": "vale_hills", "target": "caravan", "requires": "old_tower",
        "text": "Ravens circle the Old Tower and scold the wagon.",
        "choices": [
            { "id": "press_on", "text": "Press on.", "effects": [{ "do": "delay", "minutes": 10 }] },
            { "id": "wait", "text": "Wait for them to settle.", "effects": [{ "do": "delay", "minutes": 30 }] }
        ]
    }));
    std::fs::write(&deck_path, deck.to_string()).unwrap();
    let mut api = Api::start(
        Server::with_data_dir(dir.clone()),
        json!({ "cmd": "new_session", "seed": 1 }),
    );
    let ok = |r: &Value| assert_eq!(r["ok"], true, "{r}");
    ok(&api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
    ));
    let card = |api: &mut Api, choice: &str| {
        for who in ["bren", "maren"] {
            let said = api.call(
                who,
                json!({ "cmd": "choose_card", "actor": who, "choice": choice }),
            );
            assert_eq!(said["ok"], true, "{said}");
        }
    };
    let first = api.call(
        "bren",
        json!({ "cmd": "travel", "actor": "bren", "to": "crossing_inn", "pace": "fast" }),
    );
    assert!(
        kinds(&first).iter().any(|k| k == "card_drawn"),
        "an ordinary leg draws: {first}"
    );
    card(&mut api, "clear");
    ok(&api.call(
        "bren",
        json!({ "cmd": "rest_night", "actor": "bren", "where": "camp" }),
    ));
    card(&mut api, "watch");
    let last = api.call(
        "bren",
        json!({ "cmd": "travel", "actor": "bren", "to": "old_tower", "pace": "normal" }),
    );
    ok(&last);
    // The last leg's road card comes first, on the road; the pay waits for it (ENG-35).
    let seen = kinds(&last);
    assert!(seen.iter().any(|k| k == "card_drawn"), "{last}");
    assert!(!seen.iter().any(|k| k == "escort_settled"), "{last}");
    let choice = last["result"]["state"]["world"]["card"]["choices"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let mut settled = Vec::new();
    for who in ["bren", "maren"] {
        let said = api.call(
            who,
            json!({ "cmd": "choose_card", "actor": who, "choice": choice }),
        );
        assert_eq!(said["ok"], true, "{said}");
        settled.extend(kinds(&said));
    }
    assert!(
        settled.iter().any(|k| k == "escort_settled"),
        "the pay once the card is decided: {settled:?}"
    );
    // After the contract, the caravan goes nowhere: no card follows the pay.
    let after = settled.iter().position(|k| k == "escort_settled").unwrap();
    assert!(
        !settled[after..].iter().any(|k| k == "card_drawn"),
        "{settled:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A deed written by one card's choice changes what a later card offers (ENG-33): the test
/// deck's tree card remembers `cleared_tree` when the Blades drag it aside, and the inn's
/// night card offers a third choice only then.
#[test]
fn a_deed_written_on_the_road_opens_a_choice_at_night() {
    let dir = std::env::temp_dir().join(format!("nat20_table_deeds_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), &dir);
    let deck_path = dir.join("worlds/test_vale/deck/vale.json");
    let mut deck: Value =
        serde_json::from_str(&std::fs::read_to_string(&deck_path).unwrap()).unwrap();
    // Without the stray dog's wagon fight (ENG-48), which needs the shipped fire.
    deck["cards"][1]["choices"]
        .as_array_mut()
        .unwrap()
        .truncate(3);
    deck["cards"][0]["choices"][0]["effects"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "do": "remember", "deed": "cleared_tree" }));
    // In place of the shipped deck's own third choice, which reads the shipped deed.
    deck["cards"][1]["choices"][2] = json!({
        "id": "thank", "text": "Ask the farmer to sit the watch with you.", "if": "cleared_tree",
        "effects": [{ "do": "remember", "deed": "watched_with_the_farmer" }]
    });
    std::fs::write(&deck_path, deck.to_string()).unwrap();
    let mut api = Api::start(
        Server::with_data_dir(dir.clone()),
        json!({ "cmd": "new_session", "seed": 1 }),
    );
    let ok = |r: &Value| assert_eq!(r["ok"], true, "{r}");
    ok(&api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
    ));
    let drawn_choices = |r: &Value| -> Vec<String> {
        r["events"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["kind"] == "card_drawn")
            .unwrap_or_else(|| panic!("no card drawn: {r}"))["choices"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap().to_owned())
            .collect()
    };
    let first = api.call(
        "bren",
        json!({ "cmd": "travel", "actor": "bren", "to": "crossing_inn", "pace": "fast" }),
    );
    assert_eq!(drawn_choices(&first), ["clear", "around"]);
    for who in ["bren", "maren"] {
        ok(&api.call(
            who,
            json!({ "cmd": "choose_card", "actor": who, "choice": "clear" }),
        ));
    }
    let night = api.call(
        "bren",
        json!({ "cmd": "rest_night", "actor": "bren", "where": "camp" }),
    );
    ok(&night);
    assert_eq!(drawn_choices(&night), ["watch", "drive_off", "thank"]);
    let dm = api.call("dm", json!({ "cmd": "get_state" }));
    assert_eq!(
        dm["result"]["state"]["world"]["card"]["choices"]
            .as_array()
            .unwrap()
            .len(),
        3,
        "{dm}"
    );
    // The DM's record names the card and the deed it reads (AGT-91).
    let log = api.call("dm", json!({ "cmd": "events", "since": 0 }));
    let shown: Vec<&Value> = log["result"]["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "card_shown")
        .collect();
    assert_eq!(shown.len(), 2, "{log}");
    assert_eq!(shown[0]["card"], "fallen_tree");
    assert!(shown[0].get("reads").is_none(), "{log}");
    assert_eq!(shown[1]["card"], "yard_wolves");
    assert_eq!(shown[1]["when"], "night");
    assert_eq!(shown[1]["reads"][0]["deed"], "cleared_tree");
    assert_eq!(shown[1]["reads"][0]["contract"], 1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The destination's arrival card comes before the pay (ENG-35): the escort settles only once
/// the card is decided, so a roster saved while it waits keeps the contract under way.
#[test]
fn the_destination_s_arrival_card_is_decided_before_the_pay() {
    let dir = std::env::temp_dir().join(format!("nat20_table_arrival_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), &dir);
    let deck_path = dir.join("worlds/test_vale/deck/vale.json");
    let mut deck: Value =
        serde_json::from_str(&std::fs::read_to_string(&deck_path).unwrap()).unwrap();
    deck["cards"].as_array_mut().unwrap().push(json!({
        "id": "tower_gate", "zone": "old_tower", "when": "arrival", "target": "blades",
        "text": "A crow sits on the tower gate.",
        "choices": [{ "id": "shoo", "text": "Shoo it.", "effects": [{ "do": "remember", "deed": "chose_shoo" }] }, { "id": "leave", "text": "Leave it.", "effects": [{ "do": "remember", "deed": "chose_leave" }] }]
    }));
    std::fs::write(&deck_path, deck.to_string()).unwrap();
    let mut api = Api::start(
        Server::with_data_dir(dir.clone()),
        json!({ "cmd": "new_session", "seed": 1 }),
    );
    let ok = |r: &Value| assert_eq!(r["ok"], true, "{r}");
    ok(&api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
    ));
    let card = |api: &mut Api, choice: &str| -> Value {
        let mut last = Value::Null;
        for who in ["bren", "maren"] {
            last = api.call(
                who,
                json!({ "cmd": "choose_card", "actor": who, "choice": choice }),
            );
            assert_eq!(last["ok"], true, "{last}");
        }
        last
    };
    ok(&api.call(
        "bren",
        json!({ "cmd": "travel", "actor": "bren", "to": "crossing_inn", "pace": "fast" }),
    ));
    card(&mut api, "clear");
    ok(&api.call(
        "bren",
        json!({ "cmd": "rest_night", "actor": "bren", "where": "camp" }),
    ));
    card(&mut api, "watch");
    let last = api.call(
        "bren",
        json!({ "cmd": "travel", "actor": "bren", "to": "old_tower", "pace": "normal" }),
    );
    ok(&last);
    let seen = kinds(&last);
    assert!(seen.iter().any(|k| k == "card_drawn"), "{last}");
    assert!(!seen.iter().any(|k| k == "escort_settled"), "{last}");
    let saved = api.call("dm", json!({ "cmd": "save_roster" }));
    let state = &saved["result"]["roster"]["world"]["state"];
    assert_eq!(state["contract"]["escort"]["done"], false, "{saved}");
    assert_eq!(
        state["contract"]["deck"]["pending"]["card"], "tower_gate",
        "{saved}"
    );
    let decided = card(&mut api, "shoo");
    let dm = api.call("dm", json!({ "cmd": "events", "since": 0 }));
    let all = kinds(&json!({ "events": dm["result"]["events"] }));
    let resolved = all.iter().rposition(|k| k == "card_resolved").unwrap();
    let paid = all
        .iter()
        .position(|k| k == "escort_settled")
        .expect("paid after the card");
    assert!(resolved < paid, "{decided}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A pack's own deck joins the world's while its contract runs, and a roster whose contract
/// is under way in one pack is refused by another on the same map (ENG-38).
#[test]
fn a_pack_brings_its_own_cards_and_keeps_its_contract() {
    let base = std::env::temp_dir().join(format!("nat20_table_pack_deck_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (one, two) = (base.join("one"), base.join("two"));
    for (dir, id) in [(&one, "pack_one"), (&two, "pack_two")] {
        copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), dir);
        // This deck is its own: the stray dog of the test world has no reader in it (rule A9).
        std::fs::remove_file(dir.join("worlds/test_vale/company.json")).unwrap();
        let file = dir.join("campaign.json");
        let mut campaign: Value =
            serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        campaign["id"] = json!(id);
        std::fs::write(&file, campaign.to_string()).unwrap();
    }
    // Pack one's merchant has a card of his own on the Vale road, in place of the world's.
    let world_deck = one.join("worlds/test_vale/deck/vale.json");
    let mut deck: Value =
        serde_json::from_str(&std::fs::read_to_string(&world_deck).unwrap()).unwrap();
    deck["cards"].as_array_mut().unwrap().remove(0);
    std::fs::write(&world_deck, deck.to_string()).unwrap();
    std::fs::create_dir_all(one.join("deck")).unwrap();
    std::fs::write(
        one.join("deck/merchant.json"),
        json!({ "cards": [{
            "id": "tobin_sings", "zone": "vale_fields", "target": "blades",
            "text": "Old Tobin starts a song about the river.",
            "choices": [
                { "id": "join", "text": "Sing along.", "effects": [{ "do": "remember", "deed": "chose_join" }] },
                { "id": "hush", "text": "Ask him to hush.", "effects": [{ "do": "delay", "minutes": 10 }] }
            ]
        }] })
        .to_string(),
    )
    .unwrap();
    let mut api = Api::start(
        Server::with_data_dir(one.clone()),
        json!({ "cmd": "new_session", "seed": 1 }),
    );
    let ok = |r: &Value| assert_eq!(r["ok"], true, "{r}");
    ok(&api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
    ));
    let first = api.call(
        "bren",
        json!({ "cmd": "travel", "actor": "bren", "to": "crossing_inn", "pace": "fast" }),
    );
    let drawn = first["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "card_drawn")
        .unwrap_or_else(|| panic!("no card: {first}"))
        .clone();
    assert_eq!(
        drawn["card_text"],
        "Old Tobin starts a song about the river."
    );
    let saved = api.call("dm", json!({ "cmd": "save_roster" }));
    ok(&saved);
    // The same party in pack two: the contract under way is pack one's.
    let mut other = Api::start(
        Server::with_data_dir(two.clone()),
        json!({ "cmd": "new_session", "seed": 1, "roster": saved["result"]["roster"] }),
    );
    ok(&other.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    ));
    let refused = other.call(
        "dm",
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
    );
    assert_eq!(refused["ok"], false, "{refused}");
    assert_eq!(refused["error"]["code"], "bad_roster", "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("still on the road in pack_one"),
        "{refused}"
    );
    let _ = std::fs::remove_dir_all(&base);
}

/// A person the DM placed (API-65) who yields and is carried into the next scene is still that
/// person there: their death writes `killed_<npc>` (Copilot on table #603).
#[test]
fn a_placed_person_carried_into_the_next_scene_still_dies_as_themselves() {
    let mut api = Api::seeded(4);
    let ok = |r: &Value| assert_eq!(r["ok"], true, "{r}");
    ok(&api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "terms_yard", "party": ["bren", "maren"] }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "place_creature", "handle": "goblin_1", "monster": "goblin_warrior",
                "side": "hostile", "npc": "grak", "at": { "kind": "anchor", "anchor": "woodpile" } }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "start_fight", "participants": ["bren", "maren", "goblin_1"],
                "surrender": { "creatures": ["goblin_1"],
                    "any_of": [{ "kind": "standing_at_most", "count": 1 }] } }),
    ));
    ok(&api.call("dm", json!({ "cmd": "end_combat", "reason": "surrender" })));
    ok(&api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "terms_yard", "party": ["bren", "maren", "goblin_1"] }),
    ));
    let mut last = api.call(
        "dm",
        json!({ "cmd": "start_fight", "participants": ["bren", "maren", "goblin_1"] }),
    );
    ok(&last);
    // Each turn: walk up to the goblin, strike it, end the turn.
    let mut deeds: Vec<String> = Vec::new();
    let mut step = 0;
    for _ in 0..300 {
        let prompt = last["awaiting"]["prompt_id"].clone();
        let actor = last["awaiting"]["actor"].clone();
        last = match last["awaiting"]["kind"].as_str() {
            Some("reaction") => api.call(
                "dm",
                json!({ "cmd": "react", "actor": actor, "prompt_id": prompt, "choice": null }),
            ),
            Some("action") => {
                step += 1;
                let weapon = if actor == "bren" { "longsword" } else { "mace" };
                let tried = match step {
                    1 => api.call(
                        "dm",
                        json!({ "cmd": "move", "actor": actor, "prompt_id": prompt, "partial": true,
                                "to": { "kind": "creature", "handle": "goblin_1" } }),
                    ),
                    2 => api.call(
                        "dm",
                        json!({ "cmd": "submit", "actor": actor, "prompt_id": prompt,
                                "option_id": format!("melee_attack/{weapon}"), "targets": ["goblin_1"] }),
                    ),
                    _ => json!({ "ok": false }),
                };
                if tried["ok"] == true {
                    tried
                } else if step < 3 {
                    // Already beside it, or the strike is not on offer: the next step of the turn.
                    continue;
                } else {
                    step = 0;
                    api.call(
                        "dm",
                        json!({ "cmd": "end_turn", "actor": actor, "prompt_id": prompt }),
                    )
                }
            }
            _ => break,
        };
        ok(&last);
        deeds.extend(
            last["events"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|e| e["kind"] == "deed_remembered")
                .map(|e| e["deed"].as_str().unwrap().to_owned()),
        );
    }
    assert_eq!(deeds, ["killed_grak"], "{last}");
}

/// A card fight's named NPC who dies writes `killed_<npc>`, by whoever dealt the last blow
/// (ENG-36). The deed is DM-only; the saved roster's world shows it. A roster person killed
/// so is dead to the world too (API-58).
#[test]
fn a_named_npc_killed_in_a_card_fight_writes_the_death_deed() {
    let dir = std::env::temp_dir().join(format!("nat20_table_death_deed_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), &dir);
    let deck_path = dir.join("worlds/test_vale/deck/vale.json");
    let mut deck: Value =
        serde_json::from_str(&std::fs::read_to_string(&deck_path).unwrap()).unwrap();
    deck["cards"][1]["choices"][1]["effects"][0]["monsters"] =
        json!([{ "stat": "wolf", "npc": "old_tobin" }]);
    std::fs::write(&deck_path, deck.to_string()).unwrap();
    let mut api = Api::start(
        Server::with_data_dir(dir.clone()),
        json!({ "cmd": "new_session", "seed": 1 }),
    );
    let ok = |r: &Value| assert_eq!(r["ok"], true, "{r}");
    ok(&api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
    ));
    let both = |api: &mut Api, choice: &str| -> Value {
        let mut last = Value::Null;
        for who in ["bren", "maren"] {
            last = api.call(
                who,
                json!({ "cmd": "choose_card", "actor": who, "choice": choice }),
            );
            assert_eq!(last["ok"], true, "{last}");
        }
        last
    };
    ok(&api.call(
        "bren",
        json!({ "cmd": "travel", "actor": "bren", "to": "crossing_inn", "pace": "fast" }),
    ));
    both(&mut api, "clear");
    ok(&api.call(
        "bren",
        json!({ "cmd": "rest_night", "actor": "bren", "where": "camp" }),
    ));
    let mut last = both(&mut api, "drive_off");
    let weapon = |who: &str| if who == "bren" { "longsword" } else { "mace" };
    for _ in 0..300 {
        if last["awaiting"]["kind"] != "action" {
            break;
        }
        let who = last["awaiting"]["actor"].as_str().unwrap().to_owned();
        let prompt = last["awaiting"]["prompt_id"].clone();
        let attack = api.call(
            "dm",
            json!({ "cmd": "submit", "actor": who, "prompt_id": prompt,
                    "option_id": format!("melee_attack/{}", weapon(&who)), "targets": ["wolf_1"] }),
        );
        last = if attack["ok"] == true {
            attack
        } else {
            api.call(
                "dm",
                json!({ "cmd": "end_turn", "actor": who, "prompt_id": prompt }),
            )
        };
    }
    let saved = api.call("dm", json!({ "cmd": "save_roster" }));
    ok(&saved);
    let deed = &saved["result"]["roster"]["world"]["state"]["memory"]["deeds"]["killed_old_tobin"];
    let by = deed["by"]
        .as_array()
        .unwrap_or_else(|| panic!("no deed: {saved}"));
    assert_eq!(by.len(), 1, "{deed}");
    assert!(
        ["bren", "maren"].contains(&by[0].as_str().unwrap()),
        "{deed}"
    );
    assert_eq!(deed["contract"], 1, "{deed}");
    let tobin = &saved["result"]["roster"]["world"]["state"]["memory"]["npcs"]["old_tobin"];
    assert_eq!(tobin["alive"], false, "{tobin}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A roster person who lives on no place has their carries checked at campaign load all the
/// same, not first when a mention places them (API-58).
#[test]
fn a_no_place_person_s_carries_are_checked_at_campaign_load() {
    let dir = std::env::temp_dir().join(format!(
        "nat20_table_no_place_carries_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), &dir);
    let npcs_path = dir.join("worlds/test_vale/npcs.json");
    let mut npcs: Value =
        serde_json::from_str(&std::fs::read_to_string(&npcs_path).unwrap()).unwrap();
    let tobin = npcs["npcs"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|n| n["id"] == "old_tobin")
        .unwrap();
    assert!(tobin.get("place").is_none(), "{tobin}");
    tobin["carries"]["items"] = json!([{ "item": "no_such_item", "quantity": 1 }]);
    std::fs::write(&npcs_path, npcs.to_string()).unwrap();
    let mut api = Api::start(
        Server::with_data_dir(dir.clone()),
        json!({ "cmd": "new_session", "seed": 1 }),
    );
    let loaded = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    );
    assert_eq!(loaded["ok"], true, "{loaded}");
    let refused = api.call(
        "dm",
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
    );
    assert_eq!(refused["ok"], false, "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("old_tobin's carries"),
        "{refused}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A company animal whose id is already a creature's handle in a scene is refused at campaign
/// load, so a wagon fight never turns that creature into the ally (ENG-48).
#[test]
fn a_company_id_that_is_a_scene_handle_is_refused() {
    let dir =
        std::env::temp_dir().join(format!("nat20_table_company_handle_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), &dir);
    let path = dir.join("worlds/test_vale/company.json");
    let mut company: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    company["company"][0]["id"] = json!("maren");
    std::fs::write(&path, company.to_string()).unwrap();
    let mut api = Api::start(
        Server::with_data_dir(dir.clone()),
        json!({ "cmd": "new_session", "seed": 1 }),
    );
    let loaded = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    );
    assert_eq!(loaded["ok"], true, "{loaded}");
    let refused = api.call(
        "dm",
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
    );
    assert_eq!(refused["ok"], false, "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("company entry maren"),
        "{refused}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A card's fight with `surprise` (ENG-47): its monsters roll Initiative with Disadvantage and
/// the party does not; the same fight without it rolls every Initiative straight.
#[test]
fn a_surprised_card_fight_gives_its_monsters_disadvantage_on_initiative() {
    for surprise in [true, false] {
        let dir = std::env::temp_dir().join(format!(
            "nat20_table_card_surprise_{surprise}_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), &dir);
        let deck_path = dir.join("worlds/test_vale/deck/vale.json");
        let mut deck: Value =
            serde_json::from_str(&std::fs::read_to_string(&deck_path).unwrap()).unwrap();
        deck["cards"][1]["choices"][1]["effects"][0]["surprise"] = json!(surprise);
        std::fs::write(&deck_path, deck.to_string()).unwrap();
        let mut api = Api::start(
            Server::with_data_dir(dir.clone()),
            json!({ "cmd": "new_session", "seed": 1 }),
        );
        let ok = |r: &Value| assert_eq!(r["ok"], true, "{r}");
        ok(&api.call(
            "dm",
            json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
        ));
        ok(&api.call(
            "dm",
            json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
        ));
        let both = |api: &mut Api, choice: &str| -> Value {
            let mut last = Value::Null;
            for who in ["bren", "maren"] {
                last = api.call(
                    who,
                    json!({ "cmd": "choose_card", "actor": who, "choice": choice }),
                );
                assert_eq!(last["ok"], true, "{last}");
            }
            last
        };
        ok(&api.call(
            "bren",
            json!({ "cmd": "travel", "actor": "bren", "to": "crossing_inn", "pace": "fast" }),
        ));
        both(&mut api, "clear");
        ok(&api.call(
            "bren",
            json!({ "cmd": "rest_night", "actor": "bren", "where": "camp" }),
        ));
        let fight = both(&mut api, "drive_off");
        let initiative: Vec<(String, String)> = fight["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "roll" && e["roll"]["kind"] == "initiative")
            .map(|e| {
                (
                    e["roll"]["roller"].as_str().unwrap().to_owned(),
                    e["roll"]["advantage"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        assert_eq!(initiative.len(), 3, "{fight}");
        for (roller, advantage) in &initiative {
            let expected = if surprise && roller.starts_with("wolf_") {
                "disadvantage"
            } else {
                "normal"
            };
            assert_eq!(advantage, expected, "{roller}: {fight}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Cards nobody can speak on are settled at once (ENG-35), and a leg that ends at a place
/// still meets both: its road card first, on the road, then the place's arrival card.
#[test]
fn unattended_cards_on_an_arriving_leg_come_road_first_then_arrival() {
    let dir = std::env::temp_dir().join(format!(
        "nat20_table_unattended_arrival_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), &dir);
    let deck_path = dir.join("worlds/test_vale/deck/vale.json");
    let mut deck: Value =
        serde_json::from_str(&std::fs::read_to_string(&deck_path).unwrap()).unwrap();
    let cards = deck["cards"].as_array_mut().unwrap();
    cards.push(json!({
        "id": "tower_gate", "zone": "old_tower", "when": "arrival", "target": "blades",
        "text": "A crow sits on the tower gate.",
        "choices": [{ "id": "shoo", "text": "Shoo it.", "effects": [{ "do": "remember", "deed": "chose_shoo" }] }, { "id": "leave", "text": "Leave it.", "effects": [{ "do": "remember", "deed": "chose_leave" }] }]
    }));
    cards.push(json!({
        "id": "hill_crows", "zone": "vale_hills", "target": "blades",
        "text": "Goats watch from the rocks.",
        "choices": [{ "id": "wave", "text": "Wave.", "effects": [{ "do": "remember", "deed": "chose_wave" }] }, { "id": "pass", "text": "Pass by.", "effects": [{ "do": "remember", "deed": "chose_pass" }] }]
    }));
    // The goats are the hills' only road card, so the draw puts it on the table without a pick.
    deck["cards"]
        .as_array_mut()
        .unwrap()
        .retain(|c| c["zone"] != "vale_hills" || c["id"] == "hill_crows");
    std::fs::write(&deck_path, deck.to_string()).unwrap();
    // The human owns the caravan, with no escort, and travels alone: no Blade can speak on a
    // Blade card.
    let campaign_path = dir.join("campaign.json");
    let mut campaign: Value =
        serde_json::from_str(&std::fs::read_to_string(&campaign_path).unwrap()).unwrap();
    campaign["world"]["caravan"]["owner"] = json!("bren");
    campaign["world"].as_object_mut().unwrap().remove("escort");
    std::fs::write(&campaign_path, campaign.to_string()).unwrap();
    let mut api = Api::start(
        Server::with_data_dir(dir.clone()),
        json!({ "cmd": "new_session", "seed": 1 }),
    );
    let ok = |r: &Value| assert_eq!(r["ok"], true, "{r}");
    ok(&api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    ));
    ok(&api.call("dm", json!({ "cmd": "start_campaign", "party": ["bren"] })));
    ok(&api.call(
        "bren",
        json!({ "cmd": "travel", "actor": "bren", "to": "crossing_inn", "pace": "fast" }),
    ));
    ok(&api.call(
        "bren",
        json!({ "cmd": "choose_card", "actor": "bren", "choice": "around" }),
    ));
    ok(&api.call(
        "bren",
        json!({ "cmd": "rest_night", "actor": "bren", "where": "camp" }),
    ));
    let last = api.call(
        "bren",
        json!({ "cmd": "travel", "actor": "bren", "to": "old_tower", "pace": "normal" }),
    );
    ok(&last);
    let seen = kinds(&last);
    assert_eq!(
        seen.iter().filter(|k| *k == "card_resolved").count(),
        2,
        "both settled at once: {last}"
    );
    let text: Vec<&str> = last["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "card_drawn")
        .map(|e| e["card_text"].as_str().unwrap())
        .collect();
    assert_eq!(
        text,
        [
            "Goats watch from the rocks.",
            "A crow sits on the tower gate."
        ],
        "the road card first, then the arrival card"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_mention_in_a_fight_places_nobody_who_would_stand_in_the_scene_outside_one() {
    // Rule N4 (API-58): the caravan's owner is placed by a mention in exploration, but not in
    // a fight.
    let mut api = Api::seeded(1);
    let ok = |r: &Value| assert_eq!(r["ok"], true, "{r}");
    ok(&api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "place_creature", "handle": "wolf", "monster": "wolf", "side": "hostile",
                "at": { "kind": "point", "point": { "x_ft": -20.0, "y_ft": 0.0, "z_ft": 0.0 } } }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "start_fight", "participants": ["bren", "maren", "wolf"] }),
    ));
    let named = api.call("dm", json!({ "cmd": "mention", "npcs": ["old_tobin"] }));
    ok(&named);
    assert_eq!(kinds(&named), vec!["npc_named"], "{named}");
    let state = api.call("dm", json!({ "cmd": "get_state" }));
    let handles: Vec<&str> = state["result"]["state"]["creatures"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["handle"].as_str())
        .collect();
    assert!(!handles.contains(&"old_tobin"), "{handles:?}");
}

/// The test world with one card of its own on the road: Old Tobin sings of Ned the drover.
fn seen_world() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nat20_table_seen_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), &dir);
    // This deck is its own: the stray dog of the test world has no reader in it (rule A9).
    std::fs::remove_file(dir.join("worlds/test_vale/company.json")).unwrap();
    let world_deck = dir.join("worlds/test_vale/deck/vale.json");
    let mut deck: Value =
        serde_json::from_str(&std::fs::read_to_string(&world_deck).unwrap()).unwrap();
    deck["cards"].as_array_mut().unwrap().remove(0);
    std::fs::write(&world_deck, deck.to_string()).unwrap();
    // A drover nobody has met, known only from the song.
    let npcs_path = dir.join("worlds/test_vale/npcs.json");
    let mut npcs: Value =
        serde_json::from_str(&std::fs::read_to_string(&npcs_path).unwrap()).unwrap();
    // Old Tobin remembers the song this deck's card writes.
    let tobin_def = npcs["npcs"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|n| n["id"] == "old_tobin")
        .unwrap();
    tobin_def["remembers"] = json!([{
        "deed": "chose_join",
        "you": "You sang along with him.", "company": "Your company sang along with him.",
        "you_ru": "Вы сами пели вместе с ним.", "company_ru": "Ваш отряд пел вместе с ним."
    }]);
    npcs["npcs"].as_array_mut().unwrap().push(json!({
        "id": "ned", "name": "Ned", "monster": "commoner",
        "heard": "They say Ned drives cattle to the coast.", "look": "A drover."
    }));
    std::fs::write(&npcs_path, npcs.to_string()).unwrap();
    std::fs::create_dir_all(dir.join("deck")).unwrap();
    std::fs::write(
        dir.join("deck/merchant.json"),
        json!({ "cards": [{
            "id": "tobin_sings", "zone": "vale_fields", "target": "blades",
            "text": "Old Tobin starts a song about Ned the drover.",
            "cast": ["owner"], "tells": ["ned"],
            "choices": [
                { "id": "join", "text": "Sing along.", "effects": [{ "do": "remember", "deed": "chose_join" }] },
                { "id": "hush", "text": "Ask him to hush.", "effects": [{ "do": "delay", "minutes": 10 }] }
            ]
        }] })
        .to_string(),
    )
    .unwrap();
    dir
}

#[test]
fn a_card_shows_its_cast_and_tells_and_its_deed_is_remembered_by_whom_it_saw() {
    // API-59: a card's cast is seen, its `tells` only heard of; the deed its choice writes is
    // seen by its cast, and the person remembers it in the "you" form for those who did it.
    let dir = seen_world();
    let mut api = Api::start(
        Server::with_data_dir(dir.clone()),
        json!({ "cmd": "new_session", "seed": 1 }),
    );
    let ok = |r: &Value| assert_eq!(r["ok"], true, "{r}");
    ok(&api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
    ));
    let world = |api: &mut Api, who: &str| {
        let state = api.call(who, json!({ "cmd": "get_state" }));
        state["result"]["state"]["world"].clone()
    };
    assert_eq!(world(&mut api, "bren")["heard"], Value::Null);
    ok(&api.call(
        "bren",
        json!({ "cmd": "travel", "actor": "bren", "to": "crossing_inn", "pace": "fast" }),
    ));
    let bren = world(&mut api, "bren");
    let tobin = |w: &Value| {
        w["npcs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["id"] == "old_tobin")
            .cloned()
            .unwrap_or_else(|| panic!("Tobin is not seen: {w}"))
    };
    // Tobin, on the card, is seen where the card came; Ned is only heard of: a name and a
    // rumour, never a look.
    assert_eq!(tobin(&bren)["last_seen"], "crossing_inn", "{bren}");
    assert_eq!(tobin(&bren).get("remembers"), None, "{bren}");
    assert_eq!(bren["heard"].as_array().map(Vec::len), Some(1), "{bren}");
    assert_eq!(bren["heard"][0]["id"], "ned", "{bren}");
    assert_eq!(bren["heard"][0].get("look"), None, "{bren}");
    for who in ["bren", "maren"] {
        ok(&api.call(
            who,
            json!({ "cmd": "choose_card", "actor": who, "choice": "join" }),
        ));
    }
    let dm = world(&mut api, "dm");
    let deed = dm["deeds"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["deed"] == "chose_join")
        .unwrap_or_else(|| panic!("no deed: {dm}"));
    assert_eq!(deed["saw"], json!(["old_tobin"]));
    let bren = world(&mut api, "bren");
    assert_eq!(
        tobin(&bren)["remembers"],
        json!(["You sang along with him."]),
        "{bren}"
    );
    // No player view holds a deed id, `by`, day or contract (decision 0077).
    let text = bren.to_string();
    assert!(
        !text.contains("chose_join") && !text.contains("\"by\""),
        "{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_mastiff_and_the_draft_horse_stand_in_a_scene() {
    // MON-12: the pinned core has both SRD 5.2.1 stat blocks the allies need.
    let mut api = Api::seeded(1);
    let loaded = api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    );
    assert_eq!(loaded["ok"], true, "{loaded}");
    for (handle, monster, x_ft) in [("dog", "mastiff", 10.0), ("horse", "draft_horse", -10.0)] {
        let placed = api.call(
            "dm",
            json!({ "cmd": "place_creature", "handle": handle, "monster": monster, "side": "party",
                    "at": { "kind": "point", "point": { "x_ft": x_ft, "y_ft": 10.0, "z_ft": 0.0 } } }),
        );
        assert_eq!(placed["ok"], true, "{placed}");
    }
}

/// Rule A10 (ENG-48): a roster person a mention placed and the ally a wagon fight takes are one
/// creature. The owner, named while the night card waits, stands in the fight as he stood, now on
/// the party's side; the team's last horse stays out, the dog the fire brought joins.
#[test]
fn a_mentioned_owner_joins_the_wagon_fight_as_one_creature() {
    let mut api = Api::start(Server::new(), json!({ "cmd": "new_session", "seed": 17 }));
    let ok = |r: &Value| assert_eq!(r["ok"], true, "{r}");
    let both = |api: &mut Api, choice: &str| -> Value {
        let mut last = Value::Null;
        for who in ["bren", "maren"] {
            last = api.call(
                who,
                json!({ "cmd": "choose_card", "actor": who, "choice": choice }),
            );
            assert_eq!(last["ok"], true, "{last}");
        }
        last
    };
    ok(&api.call(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "vale_town" }),
    ));
    ok(&api.call(
        "dm",
        json!({ "cmd": "start_campaign", "party": ["bren", "maren"] }),
    ));
    ok(&api.call(
        "bren",
        json!({ "cmd": "travel", "actor": "bren", "to": "crossing_inn", "pace": "fast" }),
    ));
    both(&mut api, "clear");
    for choice in ["tree_fire", "stand_with_the_dog"] {
        ok(&api.call(
            "bren",
            json!({ "cmd": "rest_night", "actor": "bren", "where": "camp" }),
        ));
        if choice == "stand_with_the_dog" {
            let named = api.call("dm", json!({ "cmd": "mention", "npcs": ["old_tobin"] }));
            ok(&named);
            let placed = named["events"]
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["kind"] == "npc_named")
                .unwrap_or_else(|| panic!("{named}"));
            assert_eq!(placed["placed"], json!(["old_tobin"]), "{named}");
        }
        let last = both(&mut api, choice);
        if choice == "stand_with_the_dog" {
            let started = last["events"]
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["kind"] == "combat_started")
                .unwrap_or_else(|| panic!("{last}"));
            let participants: Vec<&str> = started["participants"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p.as_str().unwrap())
                .collect();
            for ally in ["old_tobin", "dog", "draft_horse_1_1"] {
                assert_eq!(
                    participants.iter().filter(|p| **p == ally).count(),
                    1,
                    "{ally}: {participants:?}"
                );
            }
            assert!(
                !participants.contains(&"draft_horse_1_2"),
                "{participants:?}"
            );
        }
    }
    let state = api.call("dm", json!({ "cmd": "get_state" }));
    let tobins: Vec<&Value> = state["result"]["state"]["creatures"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["handle"].as_str().unwrap().starts_with("old_tobin"))
        .collect();
    assert_eq!(tobins.len(), 1, "{state}");
    assert_eq!(tobins[0]["side"], "party", "{state}");
}

/// Bren of the Wizard pregen at 0 ft with a Scroll of Misty Step in hand, and the scroll's option.
fn leaper(name: &str, others: Vec<Value>) -> (Api, Value) {
    const SCROLL: &str = "spell_scroll_misty_step";
    let mut creatures = vec![creature("bren", ("pregen", "wizard_l2"), "party", 0.0)];
    creatures.extend(others);
    let scene = json!({ "id": "leap", "creatures": creatures, "anchors": [anchor("start", 0.0)] });
    let dir = data_dir(name, &[("leap", scene)]);
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    for request in [
        json!({ "cmd": "load_scene", "scene_id": "leap" }),
        json!({ "cmd": "place_item", "at": "start", "handle": "found", "item": SCROLL }),
        json!({ "cmd": "pick_up", "actor": "bren", "item": "found" }),
    ] {
        let done = api.call("dm", request);
        assert_eq!(done["ok"], true, "{done}");
    }
    std::fs::remove_dir_all(dir).unwrap();
    let legal = api.call("dm", json!({ "cmd": "legal_actions", "actor": "bren" }));
    let option = legal["result"]["options"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["option_id"] == format!("use/{SCROLL}"))
        .unwrap_or_else(|| panic!("{legal}"));
    (api, option.clone())
}

/// "Beside a creature" means one square from it: a creature whose nearest reachable space is two
/// squares off is not offered (protocol §4.4).
#[test]
fn a_leap_beside_a_creature_lands_next_to_it() {
    let goblin = |handle: &str, x_ft| {
        let mut goblin = creature(handle, ("monster", "goblin_warrior"), "hostile", x_ft);
        goblin["control"] = json!("client");
        goblin
    };
    let (_, option) = leaper(
        "leap_beside",
        vec![goblin("in_reach", 20.0), goblin("too_far", 39.5)],
    );
    let beside: Vec<(&str, f64)> = option["spots"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|spot| spot["aim"]["kind"] == "creature")
        .map(|spot| {
            let handle = spot["aim"]["handle"].as_str().unwrap();
            (handle, spot["point"]["x_ft"].as_f64().unwrap())
        })
        .collect();
    assert_eq!(beside, [("in_reach", 15.0)], "{option}");
}

/// Alone at the only anchor there is no space worth naming, and a point still works (protocol §4.4).
#[test]
fn a_leap_with_no_space_to_name_still_takes_a_point() {
    let (mut api, option) = leaper("leap_alone", Vec::new());
    assert_eq!(option["targeting"], "point", "{option}");
    assert!(option["spots"].is_null(), "{option}");
    let gone = api.call(
        "dm",
        json!({ "cmd": "submit", "actor": "bren", "option_id": option["option_id"],
            "aim": { "kind": "point", "point": { "x_ft": 20.0, "y_ft": 0.0, "z_ft": 0.0 } } }),
    );
    assert_eq!(gone["ok"], true, "{gone}");
    // Whether the scroll works is a roll here, a level 2 spell for a level 2 Wizard.
    assert_eq!(gone["events"][0]["kind"], "action", "{gone}");
}

/// Out of a fight every deed is a turn of its own, so the second blow of an exploration can be
/// held back as the first was (API-119).
#[test]
fn a_second_blow_out_of_a_fight_can_be_held_back_too() {
    let creatures = vec![
        creature("bren", ("pregen", "fighter_l2"), "party", 0.0),
        creature("maren", ("pregen", "cleric_l2"), "party", 5.0),
    ];
    let scene = json!({ "id": "sparring", "creatures": creatures });
    let dir = data_dir("sparring", &[("sparring", scene)]);
    let mut api = Api::new(Server::with_data_dir(dir.clone()));
    let loaded = api.call("dm", json!({ "cmd": "load_scene", "scene_id": "sparring" }));
    assert_eq!(loaded["ok"], true, "{loaded}");
    std::fs::remove_dir_all(dir).unwrap();
    for _ in 0..2 {
        let hit = api.call("dm", held_back());
        assert_eq!(hit["ok"], true, "{hit}");
    }
    // Knocked out, she is so in the state and on her own sheet alike.
    let maren = json!({ "cmd": "get_sheet", "actor": "maren" });
    for _ in 0..40 {
        if api.call("maren", maren.clone())["result"]["sheet"]["life_state"] == "knocked_out" {
            break;
        }
        api.call("dm", held_back());
    }
    let state = api.call("dm", json!({ "cmd": "get_state" }));
    let seen = state["result"]["state"]["creatures"].as_array().unwrap();
    let seen = seen.iter().find(|c| c["handle"] == "maren").unwrap();
    assert_eq!(seen["life_state"], "knocked_out", "{seen}");
    let sheet = api.call("maren", maren);
    assert_eq!(sheet["result"]["sheet"]["life_state"], "knocked_out");
}

/// Bren's blow at Maren, held back.
fn held_back() -> Value {
    json!({ "cmd": "submit", "actor": "bren", "option_id": "melee_attack/longsword",
        "targets": ["maren"], "spare": true })
}

/// A person hurt in a wagon fight is as hurt the next time they are met (API-125): their
/// `<id>_hurt` is a deed for the cards, and the wound itself is the Hit Points the world keeps.
#[test]
fn a_person_hurt_in_a_wagon_fight_comes_back_hurt() {
    let dir = std::env::temp_dir().join(format!("nat20_table_wagon_hurt_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), &dir);
    // A tougher carter, so that a wolf can hurt him and leave him alive.
    let path = dir.join("worlds/test_vale/npcs.json");
    let mut npcs: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    npcs["npcs"][1]["monster"] = json!("guard");
    std::fs::write(&path, npcs.to_string()).unwrap();
    let hp = |api: &mut Api| -> Option<(u64, u64)> {
        let state = api.call("dm", json!({ "cmd": "get_state" }));
        let creatures = state["result"]["state"]["creatures"].as_array().unwrap();
        let tobin = creatures.iter().find(|c| c["handle"] == "old_tobin")?;
        Some((tobin["hp"].as_u64()?, tobin["hp_max"].as_u64()?))
    };
    let met_again = (1..=40).find_map(|seed| {
        let mut api = Api::start(
            Server::with_data_dir(dir.clone()),
            json!({ "cmd": "new_session", "seed": seed }),
        );
        let (now, max) = tobin_after_the_wolves(&mut api).then(|| hp(&mut api))??;
        if now == 0 || now == max {
            return None;
        }
        let travel =
            json!({ "cmd": "travel", "actor": "bren", "to": "old_tower", "pace": "normal" });
        if api.call("bren", travel)["ok"] != true {
            return None;
        }
        assert_eq!(
            hp(&mut api),
            None,
            "the new scene has him only when he is named"
        );
        let named = api.call("dm", json!({ "cmd": "mention", "npcs": ["old_tobin"] }));
        assert_eq!(named["ok"], true, "{named}");
        Some(((now, max), hp(&mut api).expect("he stands by his wagon")))
    });
    let (left, back) = met_again.expect("one seed in forty hurts him and spares him");
    assert_eq!(back, left);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Plays the test world up to the wolves at the wagon, and the fight with every turn passed;
/// whether the party is still on its feet.
fn tobin_after_the_wolves(api: &mut Api) -> bool {
    let ok = |r: &Value| assert_eq!(r["ok"], true, "{r}");
    let town = json!({ "cmd": "load_scene", "scene_id": "vale_town" });
    ok(&api.call("dm", town));
    let start = json!({ "cmd": "start_campaign", "party": ["bren", "maren"] });
    ok(&api.call("dm", start));
    let travel = json!({ "cmd": "travel", "actor": "bren", "to": "crossing_inn", "pace": "fast" });
    ok(&api.call("bren", travel));
    for choice in ["clear", "tree_fire", "stand_with_the_dog"] {
        if choice != "clear" {
            let night = json!({ "cmd": "rest_night", "actor": "bren", "where": "camp" });
            ok(&api.call("bren", night));
        }
        for who in ["bren", "maren"] {
            let vote = json!({ "cmd": "choose_card", "actor": who, "choice": choice });
            ok(&api.call(who, vote));
        }
    }
    fight_the_nearest(api)
}

/// The fight under way, the party striking whoever it reaches; whether the party won it.
fn fight_the_nearest(api: &mut Api) -> bool {
    for _ in 0..200 {
        let state = api.call("dm", json!({ "cmd": "get_state" }));
        let awaiting = &state["awaiting"];
        let (actor, prompt) = (&awaiting["actor"], &awaiting["prompt_id"]);
        let ask = match awaiting["kind"].as_str().unwrap() {
            "action" => strike(api, actor, prompt).unwrap_or_else(
                || json!({ "cmd": "end_turn", "actor": actor, "prompt_id": prompt }),
            ),
            "reaction" => {
                json!({ "cmd": "react", "actor": actor, "prompt_id": prompt, "choice": null })
            }
            _ => return awaiting["winner"] == "party",
        };
        let answered = api.call("dm", ask);
        assert_eq!(answered["ok"], true, "{answered}");
    }
    false
}

/// The first attack `actor` has on a foe in reach, as a `submit`; none when it has none left.
fn strike(api: &mut Api, actor: &Value, prompt: &Value) -> Option<Value> {
    let legal = api.call("dm", json!({ "cmd": "legal_actions", "actor": actor }));
    let options = legal["result"]["options"].as_array()?;
    options.iter().find_map(|o| {
        let id = o["option_id"].as_str()?;
        let foe = o["targets"]
            .as_array()?
            .iter()
            .find(|t| t["side"] == "hostile" && t["in_range"] == true)?;
        (id.starts_with("melee_attack/") || id.starts_with("ranged_attack/")).then(|| {
            json!({ "cmd": "submit", "actor": actor, "prompt_id": prompt, "option_id": id,
                    "targets": [foe["handle"]] })
        })
    })
}

/// Nobody aims at somebody tied up who is no part of the fight (API-126), so only the party can
/// hurt them, and the knot holds through it.
#[test]
fn foes_leave_the_one_they_tied_up_alone() {
    for seed in 1..=5 {
        let mut api = Api::start(Server::new(), json!({ "cmd": "new_session", "seed": seed }));
        let scene = api.call(
            "dm",
            json!({ "cmd": "load_scene", "scene_id": "tied_cellar" }),
        );
        assert_eq!(scene["ok"], true, "{scene}");
        let fight = json!({ "cmd": "start_combat", "encounter_id": "cellar" });
        let mut last = api.call("dm", fight);
        assert_eq!(last["ok"], true, "{last}");
        for _ in 0..200 {
            if last["awaiting"]["kind"] != "action" {
                break;
            }
            let (actor, prompt) = (&last["awaiting"]["actor"], &last["awaiting"]["prompt_id"]);
            let pass = json!({ "cmd": "end_turn", "actor": actor, "prompt_id": prompt });
            last = api.call("dm", pass);
            assert_eq!(last["ok"], true, "{last}");
        }
        let log = api.call("dm", json!({ "cmd": "events", "since": 0 }));
        let events = log["result"]["events"].as_array().unwrap();
        assert!(events.iter().any(|e| e["kind"] == "combat_over"), "{seed}");
        let hit = |e: &&Value| e["kind"] == "damage_taken" && e["target"] == "apprentice";
        assert_eq!(events.iter().find(hit), None, "seed {seed}");
        let state = api.call("bren", json!({ "cmd": "get_state" }));
        let others = state["result"]["state"]["others"].as_array().unwrap();
        let tied = others.iter().find(|c| c["handle"] == "apprentice").unwrap();
        assert_eq!(tied["health"], "unhurt");
        assert_eq!(tied["in_plain_sight"][0]["by"], "boss");
    }
}

/// The state's Hit Points of `handle`, as the DM sees them.
fn hp_of(api: &mut Api, handle: &str) -> Option<u64> {
    let state = api.call("dm", json!({ "cmd": "get_state" }));
    let creatures = state["result"]["state"]["creatures"].as_array().unwrap();
    creatures.iter().find(|c| c["handle"] == handle)?["hp"].as_u64()
}

/// A person a spawn brings back has the Hit Points they were left with too (API-126).
#[test]
fn a_spawn_brings_a_person_back_as_wounded_as_they_were() {
    let person = |x_ft: f32| {
        let mut c = creature("jon", ("monster", "commoner"), "neutral", x_ft);
        c["npc"] = json!("jon_reed");
        c["control"] = json!("scripted");
        c
    };
    let mut hurt = person(5.0);
    hurt["hurt"] = json!({ "hp": 2, "injury": "broken_leg" });
    let bren = creature("bren", ("pregen", "fighter_l2"), "party", 0.0);
    let first = json!({ "id": "first", "creatures": [bren, hurt] });
    let second = json!({
        "id": "second",
        "anchors": [anchor("way_in", 0.0)],
        "party_start": ["way_in"],
        "spawns": [{ "id": "jon_comes", "when": { "kind": "dm" }, "creatures": [person(20.0)] }],
    });
    let dir = data_dir("wounded_spawn", &[("first", first), ("second", second)]);
    let mut api = Api::new(Server::with_data_dir(dir));
    for cmd in [
        json!({ "cmd": "load_scene", "scene_id": "first" }),
        json!({ "cmd": "load_scene", "scene_id": "second", "party": ["bren"] }),
        json!({ "cmd": "spawn", "spawn_id": "jon_comes" }),
    ] {
        let done = api.call("dm", cmd);
        assert_eq!(done["ok"], true, "{done}");
    }
    assert_eq!(hp_of(&mut api, "jon"), Some(2));
}

/// A night heals a wounded person who is with the party, so no later scene has the old wound
/// (API-126).
#[test]
fn a_night_heals_the_people_who_are_there() {
    let slept = (1..=20).find_map(|seed| {
        let mut api = Api::start(Server::new(), json!({ "cmd": "new_session", "seed": seed }));
        let at = json!({ "kind": "point", "point": { "x_ft": 5.0, "y_ft": 5.0, "z_ft": 0.0 } });
        let hit = json!({ "cmd": "submit", "actor": "maren", "option_id": "unarmed_attack", "targets": ["jon"] });
        for (who, cmd) in [
            ("dm", json!({ "cmd": "load_scene", "scene_id": "vale_town" })),
            ("dm", json!({ "cmd": "start_campaign", "party": ["bren", "maren"] })),
            ("dm", json!({ "cmd": "place_creature", "handle": "jon", "monster": "commoner", "side": "neutral", "at": at, "npc": "jon_reed" })),
            ("maren", hit),
        ] {
            let done = api.call(who, cmd);
            assert_eq!(done["ok"], true, "{done}");
        }
        if hp_of(&mut api, "jon") != Some(1) {
            return None;
        }
        let night = json!({ "cmd": "rest_night", "actor": "bren", "where": "camp" });
        let night = api.call("bren", night);
        assert_eq!(night["ok"], true, "{night}");
        Some(hp_of(&mut api, "jon"))
    });
    assert_eq!(slept, Some(Some(4)), "one seed in twenty hits him");
}
