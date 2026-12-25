//! CHR-16, own-hero exit row 1 (design §7.1): every trade's template builds at level 1 with
//! every species and every set of arms, and levels to 3 on its `recommended` picks alone.
//!
//! One test in its own binary: it points `NAT20_PREGENS_DIR` at a temporary directory, writes
//! each composed hero there as `hero/build.json`, and plays it through the engine's own commands.

use std::path::Path;

use nat20_api_server::{
    Server,
    template::{self, TRADES},
};
use serde_json::{Value, json};

const SCENE: &str = r#"{
    "id": "hero_yard",
    "description": "A yard where a made hero stands alone (CHR-16): two written endings carry it to level 3.",
    "anchors": [
        { "id": "yard", "name": "The yard", "position_ft": { "x_ft": 0.0, "y_ft": 0.0, "z_ft": 0.0 } }
    ],
    "creatures": [
        { "handle": "hero", "pregen": "hero", "side": "party", "control": "client",
          "at": { "kind": "anchor", "anchor": "yard" } }
    ],
    "endings": [
        { "id": "to_two", "xp": 300 },
        { "id": "to_three", "xp": 600 }
    ]
}"#;

struct Api {
    server: Server,
    next_id: u64,
}

impl Api {
    fn call(&mut self, viewer: &str, mut request: Value) -> Value {
        self.next_id += 1;
        request["v"] = json!(1);
        request["id"] = json!(format!("h-{}", self.next_id));
        request["viewer"] = json!(viewer);
        serde_json::from_str(&self.server.handle_line(&request.to_string())).unwrap()
    }

    fn ok(&mut self, viewer: &str, request: Value, what: &str) -> Value {
        let response = self.call(viewer, request);
        assert_eq!(response["ok"], true, "{what}: {response}");
        response
    }
}

/// Levels `hero` up once, answering every choice with its recommended picks.
fn level_up(api: &mut Api, what: &str) {
    let mut response = api.ok("hero", json!({ "cmd": "level_up", "actor": "hero" }), what);
    while let Some(choice) = response["result"]["choice"].as_object().cloned() {
        response = api.ok(
            "hero",
            json!({
                "cmd": "answer_level_up",
                "actor": "hero",
                "prompt_id": choice["prompt_id"],
                "picks": [],
            }),
            what,
        );
    }
}

#[test]
#[expect(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    reason = "older than the limit, decision 0160"
)]
fn every_template_builds_with_every_species_and_levels_to_three_on_its_recommended_picks() {
    let species = template::read_species().expect("species defaults");
    let templates: Vec<_> = TRADES
        .iter()
        .map(|t| template::read(t).unwrap_or_else(|e| panic!("{e}")))
        .collect();
    // Read before the test points the characters folder elsewhere.
    let backgrounds = template::read_backgrounds().expect("backgrounds");

    let dir = std::env::temp_dir().join(format!("hero-templates-{}", std::process::id()));
    let pregens = dir.join("pregens");
    let scenes = dir.join("data/scenes");
    std::fs::create_dir_all(&pregens).unwrap();
    std::fs::create_dir_all(&scenes).unwrap();
    std::fs::write(scenes.join("hero_yard.json"), SCENE).unwrap();
    // SAFETY: the only test in this binary, so no other thread reads the environment.
    unsafe { std::env::set_var(nat20_api_server::paths::PREGENS_DIR_VAR, &pregens) };
    // A hero saved on this machine as `hero` would come before the build written here.
    let characters = dir.join("characters");
    std::fs::create_dir_all(&characters).unwrap();
    // SAFETY: as above.
    unsafe { std::env::set_var(nat20_api_server::paths::CHARACTERS_DIR_VAR, &characters) };
    let data = dir.join("data");

    for t in &templates {
        for s in &species.species {
            for (i, arms) in t.arms.iter().enumerate() {
                let what = format!("{} / {} / {}", t.trade, s.species, arms.id);
                let hero = template::compose(t, s, Some(&arms.id), "hero", "Hero")
                    .unwrap_or_else(|e| panic!("{what}: {e}"));
                write(&pregens, &hero);
                let mut api = Api {
                    server: Server::with_data_dir(data.clone()),
                    next_id: 0,
                };
                api.ok("dm", json!({ "cmd": "new_session" }), &what);
                api.ok(
                    "dm",
                    json!({ "cmd": "load_scene", "scene_id": "hero_yard" }),
                    &what,
                );
                if i > 0 {
                    // The other sets of arms only need to stand at level 1.
                    continue;
                }
                api.ok(
                    "dm",
                    json!({ "cmd": "end_scene", "ending": "to_two" }),
                    &what,
                );
                level_up(&mut api, &format!("{what}, level 2"));
                api.ok(
                    "dm",
                    json!({ "cmd": "end_scene", "ending": "to_three" }),
                    &what,
                );
                level_up(&mut api, &format!("{what}, level 3"));

                let sheet = api.ok(
                    "hero",
                    json!({ "cmd": "get_sheet", "actor": "hero" }),
                    &what,
                );
                assert_eq!(sheet["result"]["sheet"]["level"], 3, "{what}: {sheet}");
                if s.species == "nat20_demo::species.goblin" {
                    // Our overlay's goblin (CHR-17) has the Goblin Warrior's Nimble Escape.
                    let text = sheet.to_string();
                    assert!(text.contains("Nimble Escape"), "{what}: {sheet}");
                }
                let saved = api.ok("dm", json!({ "cmd": "save_roster" }), &what);
                let chosen = saved["result"]["roster"]["characters"][0]["choices"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                for c in chosen {
                    let level = c["level"].as_u64().unwrap();
                    let prompt = c["prompt_id"].as_str().unwrap();
                    let picks: Vec<String> = serde_json::from_value(c["picks"].clone()).unwrap();
                    assert!(
                        t.hero
                            .recommended
                            .iter()
                            .any(|r| u64::from(r.level) == level
                                && r.prompt_id == prompt
                                && r.picks == picks),
                        "{what}: level {level} asked {prompt} and the template recommends \
                         nothing for it, so the first options were taken: {picks:?}"
                    );
                }
            }
        }
    }
    // AGT-183: every pick the clerk may make is one core builds, at level 1.
    let human = species
        .species
        .iter()
        .find(|s| s.species == "nat20_core::species.human")
        .expect("human");
    // Each trade on each background: another background changes the class skills left open.
    let on_each: Vec<_> = templates
        .iter()
        .flat_map(|t| {
            backgrounds
                .backgrounds
                .iter()
                .map(|b| template::with_background(t, &backgrounds, &b.id).unwrap())
        })
        .collect();
    for t in &on_each {
        let mut tries: Vec<template::Picks> = Vec::new();
        for (prompt, list) in &t.open.choices {
            for start in 0..list.from.len() {
                let chosen = (0..list.count)
                    .map(|i| list.from[(start + i) % list.from.len()].clone())
                    .collect();
                tries.push(template::Picks {
                    choices: [(prompt.clone(), chosen)].into_iter().collect(),
                    ..template::Picks::default()
                });
            }
        }
        let skills = &t.open.skills;
        for start in 0..skills.from.len() {
            let chosen: Vec<_> = (0..skills.count)
                .map(|i| skills.from[(start + i) % skills.from.len()])
                .collect();
            // Human's Skillful takes Survival: that pick is the fit's to refuse, not core's.
            if chosen.contains(&nat20_api_contract::Skill::Survival) {
                continue;
            }
            tries.push(template::Picks {
                skills: Some(chosen),
                ..template::Picks::default()
            });
        }
        for picks in tries {
            let what = format!("{} on {} {picks:?}", t.trade, t.hero.background);
            let fitted = template::fit(t, human, &picks, "hero", "Hero").unwrap();
            assert!(fitted.refused.is_empty(), "{what}: {:?}", fitted.refused);
            write(&pregens, &fitted.hero);
            let mut api = Api {
                server: Server::with_data_dir(data.clone()),
                next_id: 0,
            };
            api.ok("dm", json!({ "cmd": "new_session" }), &what);
            api.ok(
                "dm",
                json!({ "cmd": "load_scene", "scene_id": "hero_yard" }),
                &what,
            );
        }
    }
    // CON-92: a made hero taken to level 2 for the Mill builds, also when the clerk's level 1
    // picks already hold the template's level 2 one (a cleric who prepared Shield of Faith).
    for t in &templates {
        let mut tries = vec![template::Picks::default()];
        if let Some(list) = t.open.choices.get("choice.spells") {
            tries.push(template::Picks {
                choices: [(
                    "choice.spells".to_string(),
                    list.from.iter().rev().take(list.count).cloned().collect(),
                )]
                .into_iter()
                .collect(),
                ..template::Picks::default()
            });
        }
        for picks in tries {
            let what = format!("{} at level 2, {picks:?}", t.trade);
            let fitted = template::fit(t, human, &picks, "hero", "Hero").unwrap();
            assert!(fitted.refused.is_empty(), "{what}: {:?}", fitted.refused);
            let two = template::at_level_two(t, &fitted.hero);
            assert_eq!(two.level, 2);
            write(&pregens, &two);
            let mut api = Api {
                server: Server::with_data_dir(data.clone()),
                next_id: 0,
            };
            api.ok("dm", json!({ "cmd": "new_session" }), &what);
            api.ok(
                "dm",
                json!({ "cmd": "load_scene", "scene_id": "hero_yard" }),
                &what,
            );
            let sheet = api.ok(
                "hero",
                json!({ "cmd": "get_sheet", "actor": "hero" }),
                &what,
            );
            assert_eq!(sheet["result"]["sheet"]["level"], 2, "{what}: {sheet}");
        }
    }
    // AGT-183, design §4.8: every trade on every background a written origin can carry builds
    // at level 1 with its defaults, keeps the two limits, and stands at level 2.
    for t in &templates {
        for b in &backgrounds.backgrounds {
            let what = format!("{} on {}", t.trade, b.id);
            let on = template::with_background(t, &backgrounds, &b.id)
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            assert_eq!(on.hero.background, b.background, "{what}");
            assert_eq!(
                template::limits(&on.hero.ability_scores, on.open.ability),
                None,
                "{what}"
            );
            for s in &on.hero.skills {
                assert!(!b.skills.contains(s), "{what}: {s:?} twice");
                assert!(
                    on.open.skills.from.contains(s),
                    "{what}: {s:?} off the list"
                );
            }
            assert_eq!(on.open.background_skills, b.skills, "{what}");
            // The old background's Magic Initiate spells of the trade's class are open again;
            // the new one's are on no list, and no spell is given twice.
            let given: Vec<&String> = b.choices.iter().flat_map(|c| &c.picks).collect();
            for (prompt, list) in &on.open.choices {
                for p in &list.from {
                    assert!(!given.contains(&p), "{what}: {prompt} offers {p}");
                }
                assert!(list.from.len() >= list.count, "{what}: {prompt} too short");
            }
            let own = backgrounds
                .backgrounds
                .iter()
                .find(|o| o.background == t.hero.background)
                .unwrap();
            let class = t.hero.class.rsplit('.').next().unwrap();
            for c in &own.choices {
                let list = match c
                    .prompt_id
                    .strip_prefix(&format!("choice.magic_initiate.{class}."))
                {
                    Some("cantrips") => "choice.cantrips",
                    Some("spell") => "choice.spells",
                    _ => continue,
                };
                for p in c.picks.iter().filter(|p| !given.contains(p)) {
                    assert!(
                        on.open.choices[list].from.contains(p),
                        "{what}: {p} not open again on {list}"
                    );
                }
            }
            let spells: Vec<&String> = on.hero.choices.iter().flat_map(|c| &c.picks).collect();
            for (i, p) in spells.iter().enumerate() {
                assert!(!spells[..i].contains(p), "{what}: {p} given twice");
            }
            // Copilot on table #835: every species' skill picks keep clear of the background's
            // and the class's, so each proficiency counts once.
            for s in &species.species {
                let hero = template::compose(&on, s, None, "hero", "Hero")
                    .unwrap_or_else(|e| panic!("{what} / {}: {e}", s.species));
                let all: Vec<_> = hero
                    .skills
                    .iter()
                    .chain(&b.skills)
                    .chain(hero.skill_choices.iter().flat_map(|c| &c.skills))
                    .collect();
                for (i, k) in all.iter().enumerate() {
                    assert!(!all[..i].contains(k), "{what} / {}: {k:?} twice", s.species);
                }
            }
            let fitted =
                template::fit(&on, human, &template::Picks::default(), "hero", "Hero").unwrap();
            assert!(fitted.refused.is_empty(), "{what}: {:?}", fitted.refused);
            for hero in [
                fitted.hero.clone(),
                template::at_level_two(&on, &fitted.hero),
            ] {
                let what = format!("{what} at level {}", hero.level);
                write(&pregens, &hero);
                let mut api = Api {
                    server: Server::with_data_dir(data.clone()),
                    next_id: 0,
                };
                api.ok("dm", json!({ "cmd": "new_session" }), &what);
                api.ok(
                    "dm",
                    json!({ "cmd": "load_scene", "scene_id": "hero_yard" }),
                    &what,
                );
                let sheet = api.ok(
                    "hero",
                    json!({ "cmd": "get_sheet", "actor": "hero" }),
                    &what,
                );
                assert_eq!(
                    sheet["result"]["sheet"]["level"], hero.level,
                    "{what}: {sheet}"
                );
                holds_the_books_things(&sheet["result"]["sheet"], &t.trade, b, &what);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// CHR-30: a made hero carries the class's SRD pack, unpacked, and every thing of the background
/// it stands on, whatever background the template itself names.
fn holds_the_books_things(sheet: &Value, trade: &str, b: &template::Background, what: &str) {
    // What tells each pack from the others, by SRD 5.2.1: Explorer's, Priest's, Dungeoneer's and
    // Scholar's.
    let pack: &[(&str, u64)] = match trade {
        "barbarian" => &[("bedroll", 1), ("rope", 1), ("rations", 10), ("torch", 10)],
        "cleric" => &[
            ("blanket", 1),
            ("holy_water", 1),
            ("lamp", 1),
            ("rations", 7),
        ],
        "fighter" => &[("caltrops", 1), ("crowbar", 1), ("rope", 1), ("torch", 10)],
        "wizard" => &[("ink", 1), ("ink_pen", 1), ("lamp", 1), ("parchment", 10)],
        other => panic!("{other}: which pack does the SRD give it?"),
    };
    let word = |id: &str| id.rsplit(['.', ':']).next().unwrap_or(id).to_owned();
    let carried = |item: &str| -> u64 {
        sheet["equipment"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|i| i["id"].as_str().is_some_and(|id| word(id) == item))
            .filter_map(|i| i["quantity"].as_u64())
            .sum()
    };
    let things = pack
        .iter()
        .map(|(item, n)| ((*item).to_owned(), *n))
        .chain([("backpack".to_owned(), 1)])
        .chain(
            b.equipment
                .iter()
                .map(|i| (word(&i.item), u64::from(i.quantity))),
        );
    for (item, n) in things {
        assert!(carried(&item) >= n, "{what}: {n} {item} missing: {sheet}");
    }
    assert!(!b.equipment.is_empty() && b.gold > 0, "{what}: no gear");
}

fn write(dir: &Path, hero: &nat20_api_contract::PregenFile) {
    let folder = dir.join("hero");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("build.json"),
        serde_json::to_string_pretty(hero).unwrap(),
    )
    .unwrap();
}
