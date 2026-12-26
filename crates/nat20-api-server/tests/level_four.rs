//! API-84, rule T6 (new-trades design §5): every hero we ship reaches level 4 on its recommended
//! picks alone, and whatever feat it takes there.
//!
//! One test in its own binary, since it points `NAT20_PREGENS_DIR` at one folder after the other.

use std::path::{Path, PathBuf};

use nat20_api_server::{Server, paths};
use serde_json::{Value, json};

/// The hero's yard, whose three endings carry it to 2,700 XP.
fn scene(pregen: &str) -> String {
    json!({
        "id": "four_yard",
        "description": "A yard where a hero stands alone (API-84).",
        "anchors": [
            { "id": "yard", "name": "The yard", "position_ft": { "x_ft": 0.0, "y_ft": 0.0, "z_ft": 0.0 } }
        ],
        "creatures": [
            { "handle": "hero", "pregen": pregen, "side": "party", "control": "client",
              "at": { "kind": "anchor", "anchor": "yard" } }
        ],
        "endings": [
            { "id": "first", "xp": 1000 },
            { "id": "second", "xp": 1000 },
            { "id": "third", "xp": 700 }
        ]
    })
    .to_string()
}

struct Yard {
    server: Server,
    what: String,
    next_id: u64,
}

impl Yard {
    fn ok(&mut self, viewer: &str, mut request: Value) -> Value {
        self.next_id += 1;
        request["v"] = json!(1);
        request["id"] = json!(format!("f-{}", self.next_id));
        request["viewer"] = json!(viewer);
        let line = self.server.handle_line(&request.to_string());
        let response: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(response["ok"], true, "{}: {response}", self.what);
        response["result"].clone()
    }

    fn sheet(&mut self) -> Value {
        self.ok("hero", json!({ "cmd": "get_sheet", "actor": "hero" }))["sheet"].clone()
    }

    /// The hero's six scores, in the sheet's order.
    fn scores(&mut self) -> Vec<i64> {
        let sheet = self.sheet();
        let abilities = sheet["abilities"].as_array().unwrap().iter();
        abilities.map(|a| a["score"].as_i64().unwrap()).collect()
    }
}

/// `pregen` at level 4 on its recommended picks, but for `feat` where one is given. The game, and
/// the feats it was offered.
fn at_level_four(data: &Path, pregen: &str, feat: Option<&str>) -> (Yard, Vec<String>) {
    let mut yard = Yard {
        server: Server::with_data_dir(data.to_owned()),
        what: format!("{pregen} with {feat:?}"),
        next_id: 0,
    };
    yard.ok("dm", json!({ "cmd": "new_session" }));
    yard.ok(
        "dm",
        json!({ "cmd": "load_scene", "scene_id": "four_yard" }),
    );
    for ending in ["first", "second", "third"] {
        yard.ok("dm", json!({ "cmd": "end_scene", "ending": ending }));
    }
    let mut feats = Vec::new();
    while yard.sheet()["level"].as_u64().unwrap() < 4 {
        let mut result = yard.ok("hero", json!({ "cmd": "level_up", "actor": "hero" }));
        while let Some(choice) = result["choice"].as_object().cloned() {
            let mut picks = json!([]);
            if choice["label"] == "Feat" && choice["level"] == 4 {
                let options = choice["options"].as_array().unwrap().iter();
                feats = options
                    .map(|o| o["id"].as_str().unwrap().to_owned())
                    .collect();
                assert_eq!(
                    choice["recommended"],
                    json!(["ability_score_improvement"]),
                    "{}",
                    yard.what
                );
                picks = feat.map_or(picks, |f| json!([f]));
            }
            result = yard.ok(
                "hero",
                json!({
                    "cmd": "answer_level_up",
                    "actor": "hero",
                    "prompt_id": choice["prompt_id"],
                    "picks": picks,
                }),
            );
        }
    }
    (yard, feats)
}

#[test]
fn every_shipped_hero_reaches_level_four_on_recommended_picks_and_with_every_feat() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = std::env::temp_dir().join(format!("level-four-{}", std::process::id()));
    let data = dir.join("data");
    std::fs::create_dir_all(data.join("scenes")).unwrap();
    let empty = dir.join("characters");
    std::fs::create_dir_all(&empty).unwrap();
    // SAFETY: the only test in this binary, so no other thread reads the environment.
    unsafe { std::env::set_var(paths::CHARACTERS_DIR_VAR, &empty) };

    let shipped = paths::studio_root().join("characters");
    let mut heroes = 0;
    for folder in [root.join("contract/fixtures/characters"), shipped] {
        // SAFETY: as above.
        unsafe { std::env::set_var(paths::PREGENS_DIR_VAR, &folder) };
        for (pregen, _) in paths::builds() {
            std::fs::write(data.join("scenes/four_yard.json"), scene(&pregen)).unwrap();
            let (mut yard, feats) = at_level_four(&data, &pregen, None);
            let points: i64 = yard.scores().iter().sum();
            assert!(feats.len() > 1, "{pregen}: {feats:?}");
            for feat in feats.iter().filter(|f| *f != "ability_score_improvement") {
                let (mut other, _) = at_level_four(&data, &pregen, Some(feat));
                let without: i64 = other.scores().iter().sum();
                assert_eq!(points, without + 2, "{pregen}: {feat} raises no score");
            }
            heroes += 1;
        }
    }
    assert!(heroes >= 11, "only {heroes} heroes read");
    let _ = std::fs::remove_dir_all(&dir);
}
