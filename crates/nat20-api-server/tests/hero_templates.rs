//! CHR-16, own-hero exit row 1 (design §7.1): every trade's template builds at level 1 with
//! every species and every set of arms, and levels to 4 on its `recommended` picks alone
//! (API-84, new-trades design rule T7).
//!
//! One test in its own binary: it points `NAT20_PREGENS_DIR` at a temporary directory, writes
//! each composed hero there as `hero/build.json`, and plays it through the engine's own commands.

use std::path::{Path, PathBuf};

use nat20_api_contract::{PregenChoice, PregenFile, PregenRecommendation};
use nat20_api_server::{
    Server,
    template::{self, Background, BackgroundsFile, HeroTemplate, SpeciesDefaults, SpeciesFile},
};
use serde_json::{Value, json};

const SCENE: &str = r#"{
    "id": "hero_yard",
    "description": "A yard where a made hero stands alone (CHR-16): three written endings carry it to level 4.",
    "anchors": [
        { "id": "yard", "name": "The yard", "position_ft": { "x_ft": 0.0, "y_ft": 0.0, "z_ft": 0.0 } }
    ],
    "creatures": [
        { "handle": "hero", "pregen": "hero", "side": "party", "control": "client",
          "at": { "kind": "anchor", "anchor": "yard" } }
    ],
    "endings": [
        { "id": "to_two", "xp": 300 },
        { "id": "to_three", "xp": 600 },
        { "id": "to_four", "xp": 900 },
        { "id": "and_on", "xp": 900 }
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

/// Where a composed hero stands: its build is written to `pregens`, the scene is in `data`.
struct Yard {
    pregens: PathBuf,
    data: PathBuf,
}

impl Yard {
    /// A new game with `hero` in the yard.
    fn stand(&self, hero: &PregenFile, what: &str) -> Api {
        write(&self.pregens, hero);
        let mut api = Api {
            server: Server::with_data_dir(self.data.clone()),
            next_id: 0,
        };
        api.ok("dm", json!({ "cmd": "new_session" }), what);
        api.ok(
            "dm",
            json!({ "cmd": "load_scene", "scene_id": "hero_yard" }),
            what,
        );
        api
    }
}

fn every_set_of_arms_stands_and_the_first_levels(
    yard: &Yard,
    t: &HeroTemplate,
    s: &SpeciesDefaults,
) {
    for (i, arms) in t.arms.iter().enumerate() {
        let what = format!("{} / {} / {}", t.trade, s.species, arms.id);
        let hero = template::compose(t, s, Some(&arms.id), "hero", "Hero")
            .unwrap_or_else(|e| panic!("{what}: {e}"));
        let mut api = yard.stand(&hero, &what);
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
        for ending in ["to_four", "and_on"] {
            api.ok("dm", json!({ "cmd": "end_scene", "ending": ending }), &what);
        }
        level_up(&mut api, &format!("{what}, level 4"));

        let sheet = api.ok(
            "hero",
            json!({ "cmd": "get_sheet", "actor": "hero" }),
            &what,
        );
        assert_eq!(sheet["result"]["sheet"]["level"], 4, "{what}: {sheet}");
        if s.species == "nat20_demo::species.goblin" {
            // Our overlay's goblin (CHR-17) has the Goblin Warrior's Nimble Escape.
            let text = sheet.to_string();
            assert!(text.contains("Nimble Escape"), "{what}: {sheet}");
        }
        picked_what_the_template_recommends(&mut api, t, &what);
    }
}

/// Every choice the hero answered on the way is one the template recommends an answer to, but for
/// the feat of level 4 and its two points, and the spell a new level may swap, which the engine
/// recommends by its own rule.
fn picked_what_the_template_recommends(api: &mut Api, t: &HeroTemplate, what: &str) {
    let saved = api.ok("dm", json!({ "cmd": "save_roster" }), what);
    let chosen = saved["result"]["roster"]["characters"][0]["choices"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for c in chosen {
        let level = c["level"].as_u64().unwrap();
        let prompt = c["prompt_id"].as_str().unwrap();
        if [
            "choice.feat",
            "choice.ability_first",
            "choice.ability_second",
        ]
        .contains(&prompt)
            || prompt.starts_with("choice.spell_swap")
            || prompt.starts_with("choice.cantrip_swap")
            || prompt.ends_with("_swap")
        {
            continue;
        }
        // A template of before the spellbook leaves the engine to fill it (API-110, rule S1).
        let names_a_book = |r: &PregenRecommendation| r.prompt_id == "choice.spellbook";
        let of_the_book = ["choice.spellbook", "choice.evocation_savant"].contains(&prompt);
        if of_the_book && !t.hero.recommended.iter().any(names_a_book) {
            continue;
        }
        let picks: Vec<String> = serde_json::from_value(c["picks"].clone()).unwrap();
        // A template of before the oath recommends a spell the oath of level 3 now always
        // prepares (ENG-76), so the engine offers the first of the others instead.
        let of_the_oath = |r: &PregenRecommendation| {
            u64::from(r.level) == level
                && level > 3
                && r.prompt_id == prompt
                && r.picks == ["protection_from_evil_and_good"]
        };
        if t.trade == "paladin" && t.hero.recommended.iter().any(of_the_oath) {
            assert_eq!(picks, ["command"], "{what}: level {level}, {prompt}");
            continue;
        }
        assert!(
            t.hero
                .recommended
                .iter()
                .any(|r| u64::from(r.level) == level && r.prompt_id == prompt && r.picks == picks),
            "{what}: level {level} asked {prompt} and the template recommends \
             nothing for it, so the first options were taken: {picks:?}"
        );
    }
}

/// AGT-183: every pick the clerk may make is one core builds, at level 1.
fn every_open_pick_builds(yard: &Yard, t: &HeroTemplate, human: &SpeciesDefaults) {
    for picks in open_picks(t, human) {
        let what = format!("{} on {} {picks:?}", t.trade, t.hero.background);
        let fitted = template::fit(t, human, &picks, "hero", "Hero").unwrap();
        assert!(fitted.refused.is_empty(), "{what}: {:?}", fitted.refused);
        yard.stand(&fitted.hero, &what);
    }
}

/// Every option of every open list, in turn.
fn open_picks(t: &HeroTemplate, human: &SpeciesDefaults) -> Vec<template::Picks> {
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
    let hero = template::compose(t, human, None, "hero", "Hero").unwrap();
    // The Rogue's Expertise doubles a skill of the class: that one stays the clerk's to pick.
    let of_the_species: Vec<_> = hero
        .skill_choices
        .iter()
        .filter(|c| !t.level_one_skills.contains_key(&c.source))
        .flat_map(|c| &c.skills)
        .collect();
    for start in 0..skills.from.len() {
        let chosen: Vec<_> = (0..skills.count)
            .map(|i| skills.from[(start + i) % skills.from.len()])
            .collect();
        // What Human's Skillful and Skilled take is the fit's to refuse, not core's.
        if chosen.iter().any(|s| of_the_species.contains(&s)) {
            continue;
        }
        tries.push(template::Picks {
            skills: Some(chosen),
            ..template::Picks::default()
        });
    }
    tries
}

/// CON-92: a made hero taken to level 2 for the Mill builds, also when the clerk's level 1
/// picks already hold the template's level 2 one (a cleric who prepared Shield of Faith).
fn stands_at_level_two(yard: &Yard, t: &HeroTemplate, human: &SpeciesDefaults) {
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
        let mut api = yard.stand(&two, &what);
        let sheet = api.ok(
            "hero",
            json!({ "cmd": "get_sheet", "actor": "hero" }),
            &what,
        );
        assert_eq!(sheet["result"]["sheet"]["level"], 2, "{what}: {sheet}");
    }
}

/// AGT-183, design §4.8: every trade on every background a written origin can carry keeps the two
/// limits, and no skill or spell is given twice.
fn keeps_the_limits(on: &HeroTemplate, b: &Background, what: &str) {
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
    // What a Wizard has ready is written in the book too, and nowhere else.
    let ready = |c: &&PregenChoice| c.prompt_id == "choice.spells";
    let book = on.hero.choices.iter();
    let book = book.filter(|c| c.prompt_id == "choice.spellbook");
    let book: Vec<&String> = book.flat_map(|c| &c.picks).collect();
    let spells: Vec<&String> = on
        .hero
        .choices
        .iter()
        .filter(|c| book.is_empty() || !ready(c))
        .flat_map(|c| &c.picks)
        .collect();
    for c in on.hero.choices.iter().filter(ready) {
        let written = book.is_empty() || c.picks.iter().all(|p| book.contains(&p));
        assert!(written, "{what}: {:?} not all in {book:?}", c.picks);
    }
    for (i, p) in spells.iter().enumerate() {
        assert!(!spells[..i].contains(p), "{what}: {p} given twice");
    }
}

/// The old background's Magic Initiate spells of the trade's class are open again; the new one's
/// are on no list, and no spell is given twice.
fn offers_the_old_backgrounds_spells(
    t: &HeroTemplate,
    on: &HeroTemplate,
    backgrounds: &BackgroundsFile,
    b: &Background,
    what: &str,
) {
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
}

/// Copilot on table #835: every species' skill picks keep clear of the background's and the
/// class's, so each proficiency counts once.
fn counts_each_skill_once(on: &HeroTemplate, b: &Background, species: &SpeciesFile, what: &str) {
    for s in &species.species {
        let hero = template::compose(on, s, None, "hero", "Hero")
            .unwrap_or_else(|e| panic!("{what} / {}: {e}", s.species));
        let all: Vec<_> = hero
            .skills
            .iter()
            .chain(&b.skills)
            .chain(
                // What doubles a skill (the Rogue's Expertise) names one already counted.
                hero.skill_choices
                    .iter()
                    .filter(|c| !on.level_one_skills.contains_key(&c.source))
                    .flat_map(|c| &c.skills),
            )
            .collect();
        for (i, k) in all.iter().enumerate() {
            assert!(!all[..i].contains(k), "{what} / {}: {k:?} twice", s.species);
        }
    }
}

/// Builds at level 1 with its defaults, and stands at level 2, with the background's things.
fn stands_on_its_background(
    yard: &Yard,
    on: &HeroTemplate,
    b: &Background,
    human: &SpeciesDefaults,
    what: &str,
) {
    let fitted = template::fit(on, human, &template::Picks::default(), "hero", "Hero").unwrap();
    assert!(fitted.refused.is_empty(), "{what}: {:?}", fitted.refused);
    for hero in [
        fitted.hero.clone(),
        template::at_level_two(on, &fitted.hero),
    ] {
        let what = format!("{what} at level {}", hero.level);
        let mut api = yard.stand(&hero, &what);
        let sheet = api.ok(
            "hero",
            json!({ "cmd": "get_sheet", "actor": "hero" }),
            &what,
        );
        assert_eq!(
            sheet["result"]["sheet"]["level"], hero.level,
            "{what}: {sheet}"
        );
        holds_the_books_things(&sheet["result"]["sheet"], &on.trade, b, &what);
    }
}

#[test]
fn every_template_builds_with_every_species_and_levels_to_four_on_its_recommended_picks() {
    let species = template::read_species().expect("species defaults");
    let templates: Vec<_> = template::present()
        .into_iter()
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
    let yard = Yard {
        pregens,
        data: dir.join("data"),
    };

    let human = species
        .species
        .iter()
        .find(|s| s.species == "nat20_core::species.human")
        .expect("human");
    for t in &templates {
        for s in &species.species {
            every_set_of_arms_stands_and_the_first_levels(&yard, t, s);
        }
        stands_at_level_two(&yard, t, human);
        // Each trade on each background: another background changes the class skills left open.
        for b in &backgrounds.backgrounds {
            let what = format!("{} on {}", t.trade, b.id);
            let on = template::with_background(t, &backgrounds, &b.id)
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            every_open_pick_builds(&yard, &on, human);
            keeps_the_limits(&on, b, &what);
            offers_the_old_backgrounds_spells(t, &on, &backgrounds, b, &what);
            counts_each_skill_once(&on, b, &species, &what);
            stands_on_its_background(&yard, &on, b, human, &what);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// CHR-30: a made hero carries the class's SRD pack, unpacked, and every thing of the background
/// it stands on, whatever background the template itself names.
fn holds_the_books_things(sheet: &Value, trade: &str, b: &Background, what: &str) {
    // What tells each pack from the others, by SRD 5.2.1: Explorer's, Entertainer's, Priest's,
    // Dungeoneer's, Burglar's and Scholar's.
    let pack: &[(&str, u64)] = match trade {
        "barbarian" | "druid" | "monk" | "ranger" => {
            &[("bedroll", 1), ("rope", 1), ("rations", 10), ("torch", 10)]
        }
        "bard" => &[("costume", 3), ("mirror", 1), ("oil", 8), ("rations", 9)],
        "cleric" | "paladin" => &[
            ("blanket", 1),
            ("holy_water", 1),
            ("lamp", 1),
            ("rations", 7),
        ],
        "fighter" | "sorcerer" => &[("caltrops", 1), ("crowbar", 1), ("rope", 1), ("torch", 10)],
        "rogue" => &[
            ("ball_bearings", 1),
            ("crowbar", 1),
            ("hooded_lantern", 1),
            ("rations", 5),
        ],
        "wizard" | "warlock" => &[("ink", 1), ("ink_pen", 1), ("lamp", 1), ("parchment", 10)],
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

fn write(dir: &Path, hero: &PregenFile) {
    let folder = dir.join("hero");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("build.json"),
        serde_json::to_string_pretty(hero).unwrap(),
    )
    .unwrap();
}
