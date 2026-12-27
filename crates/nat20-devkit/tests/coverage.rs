//! The tier 1 coverage check (DAT-14): rules K1 to K3 and what counts as placed (design
//! `docs/design/tier-one-in-the-world-design.md` §4.2) on a small tree of writers' content, and
//! the shipped lists' shape. CI runs the check itself on core's pin and `content.lock`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use nat20_devkit::coverage::{
    Entry, HOLD_LIST, Held, Kind, Placed, Registry, TIER_LIST, placed, problems, read_hold_list,
    read_tier_list,
};
use serde_json::{Value, json};

const WIZARD: &str = "nat20_core::class.wizard";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A content root of its own in the temp folder, gone with the test.
struct Tree(PathBuf);

impl Tree {
    fn new() -> Tree {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        Tree(std::env::temp_dir().join(format!("nat20-coverage-{}-{n}", std::process::id())))
    }

    fn text(&self, file: &str, text: &str) -> &Tree {
        let path = self.0.join(file);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("the folder");
        std::fs::write(path, text).expect("the file");
        self
    }

    fn json(&self, file: &str, value: &Value) -> &Tree {
        self.text(file, &value.to_string())
    }

    fn placed(&self) -> Placed {
        placed(&self.0).expect("the tree reads")
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn ids(placed: &Placed, kind: Kind) -> Vec<&str> {
    placed
        .ids
        .get(&kind)
        .map(|ids| {
            ids.iter()
                .map(|id| id.rsplit('.').next().unwrap())
                .collect()
        })
        .unwrap_or_default()
}

/// A world with one person of each way in and out, and a pack with a text scene and one by hand.
fn valley() -> Tree {
    let tree = Tree::new();
    let person = |id: &str, monster: &str| json!({"id": id, "monster": monster});
    let mut miller = person("miller", "commoner");
    miller["place"] = json!("ford");
    miller["carries"] =
        json!({"coins": {"cp": 3}, "items": [{"item": "bag_of_holding", "quantity": 1}]});
    let mut talked_of = person("baron", "knight");
    talked_of["heard"] = json!("They say a mummy walks with him.");
    let mut dealer = person("dealer", "tough");
    dealer["carries"] = json!({"items": [{"item": "dust_of_dryness", "quantity": 1}]});
    let people = [
        miller,
        talked_of,
        person("cutpurse", "spy"),
        person("boy", "noble"),
        person("reeve", "scout"),
        dealer,
    ];
    tree.json("worlds/vale/npcs.json", &json!({"npcs": people}))
        .json(
            "worlds/vale/company.json",
            &json!({"company": [
                {"id": "dog", "monster": "mastiff", "if": "fed_dog"},
                {"id": "boy", "npc": "boy", "if": "took_boy"},
            ]}),
        )
        .json(
            "worlds/vale/deck/road.json",
            &json!({"cards": [{"id": "c", "note": "An ogre is only talked of.", "cast": ["cutpurse"],
                "choices": [{"id": "go", "effects": [{"do": "check",
                    "success": [],
                    "failure": [{"do": "fight", "monsters": ["wolf", {"stat": "bandit", "npc": "x"}]}],
                }]}]}]}),
        )
        .json("worlds/vale/world.json", &json!({"table": {"party": ["ilsa"]}}))
        .json(
            "characters/ilsa/build.json",
            &json!({"choices": [{"prompt": "p", "picks": ["nat20_core::spell.shield"]}]}),
        )
        .json(
            "characters/templates/wizard.json",
            &json!({"trade": "wizard", "hero": {"class": WIZARD}}),
        )
        .json("characters/templates/species.json", &json!({"species": []}))
        .json(
            "scenarios/tale/campaign.json",
            &json!({
                "scenes": [{"id": "yard"}, {"id": "cellar", "title": "The cellar"}],
                "npcs": [
                    {"id": "sarge", "stat_block": "yard_boss"},
                    {"id": "reeve", "person": "reeve"},
                ],
                "stat_blocks": [
                    {"id": "yard_boss", "monster": "goblin_boss",
                     "carries": {"items": [{"item": "wand_of_secrets", "quantity": 1}]}},
                    {"id": "yard_bear", "monster": "brown_bear"},
                    {"id": "yard_boar", "monster": "boar"},
                    {"id": "unused", "monster": "ogre"},
                ],
                "world": {"map": "vale", "caravan": {"owner": "npc:dealer", "wagons": [{"team": [{"animal": "mule"}]}]}},
            }),
        )
        .text(
            "scenarios/tale/scenes/yard.md",
            "---\nplace: yard\ntitle: The yard\nhere: [reeve]\nlater: [sarge]\nfinds: [{ item: hat_of_disguise, at: kennel }]\nstands:\n  bear: [yard_bear]\n  boar: [yard_boar]\n---\n\nAn `unused` ogre, in prose.\n\n**Who is here: bear**\n\nA bear.\n\n**Who is here: boar**\n\nA boar.\n",
        )
        .json(
            "scenarios/tale/scenes/cellar.json",
            &json!({
                "creatures": [{"handle": "a", "monster": "goblin_warrior"}, {"handle": "ilsa", "pregen": "ilsa"}],
                "spawns": [{"id": "s", "creatures": [{"handle": "r", "monster": "giant_rat"}]}],
            }),
        )
        // Beside the scene that is played, and not played: the Mill's yard has one.
        .text(
            "scenarios/tale/scenes/cellar.md",
            "---\nplace: cellar\ntitle: The cellar\nlater: [unused]\n---\n\nAn ogre.\n",
        )
        .json("scenarios/tale/scenes/old.json", &json!({"creatures": [{"monster": "lich"}]}));
    tree
}

#[test]
fn placed_is_what_a_party_can_be_put_in_front_of() {
    let placed = valley().placed();
    assert_eq!(
        ids(&placed, Kind::Monster),
        [
            "bandit",
            "boar",
            "brown_bear",
            "commoner",
            "giant_rat",
            "goblin_boss",
            "goblin_warrior",
            "mastiff",
            "mule",
            "noble",
            "scout",
            "spy",
            "tough",
            "wolf",
        ]
    );
    assert_eq!(
        ids(&placed, Kind::Item),
        [
            "bag_of_holding",
            "dust_of_dryness",
            "hat_of_disguise",
            "wand_of_secrets"
        ]
    );
    assert_eq!(ids(&placed, Kind::Spell), ["shield"]);
    assert_eq!(placed.classes, BTreeSet::from([WIZARD.to_string()]));
}

#[test]
fn a_file_that_does_not_read_stops_the_check() {
    let tree = valley();
    tree.text("scenarios/tale/scenes/yard.md", "no header");
    let error = placed(&tree.0).expect_err("a bad scene");
    assert!(error.contains("scenes/yard.md has no header"), "{error}");
}

fn entry(kind: Kind, words: &[&str], waits_on: &str) -> Entry {
    Entry {
        kind,
        ids: words
            .iter()
            .map(|w| format!("nat20_core::{}.{w}", kind.word()))
            .collect(),
        name: words[0].to_string(),
        needs_caster: false,
        waits_on: waits_on.to_string(),
    }
}

fn held(entry: &Entry) -> Held {
    Held {
        kind: entry.kind,
        ids: entry.ids.clone(),
        name: entry.name.clone(),
    }
}

/// Core with every id of `entries`, and the wizard's list of `spells`.
fn core_with(entries: &[&Entry], spells: &[&str]) -> Registry {
    let mut ids: BTreeMap<Kind, BTreeSet<String>> = BTreeMap::new();
    for e in entries {
        ids.entry(e.kind).or_default().extend(e.ids.clone());
    }
    let spells = spells
        .iter()
        .map(|s| format!("nat20_core::spell.{s}"))
        .collect();
    Registry {
        ids,
        class_spells: BTreeMap::from([(WIZARD.to_string(), spells)]),
        block_spells: BTreeMap::new(),
    }
}

#[test]
fn k1_a_row_that_waits_on_nothing_is_registered_and_placed_or_held() {
    let placed = valley().placed();
    let wolf = entry(Kind::Monster, &["wolf"], "");
    let ogre = entry(Kind::Monster, &["ogre"], "");
    let core = core_with(&[&wolf, &ogre], &[]);
    assert_eq!(
        problems(&[wolf.clone(), ogre.clone()], &[], &core, &placed, false),
        ["K1: monster ogre waits on nothing and is neither placed nor held"]
    );
    assert!(
        problems(
            std::slice::from_ref(&ogre),
            &[held(&ogre)],
            &core,
            &placed,
            false
        )
        .is_empty()
    );
    let unregistered = core_with(&[&ogre], &[]);
    assert_eq!(
        problems(
            std::slice::from_ref(&wolf),
            &[],
            &unregistered,
            &placed,
            false
        ),
        ["K1: monster wolf waits on nothing and core has no nat20_core::monster.wolf"]
    );
}

#[test]
fn k2_a_held_row_and_a_waiting_row_are_not_placed() {
    let placed = valley().placed();
    let wolf = entry(Kind::Monster, &["wolf"], "MAP-69");
    let bandit = entry(Kind::Monster, &["bandit"], "");
    let ogre = entry(Kind::Monster, &["ogre"], "MAP-69");
    let core = core_with(&[&wolf, &bandit], &[]);
    assert_eq!(
        problems(
            &[wolf, bandit.clone(), ogre.clone()],
            &[held(&bandit), held(&ogre)],
            &core,
            &placed,
            false
        ),
        [
            "K2: monster wolf is placed: clear its waits_on (MAP-69)",
            "K2: monster bandit is held and placed",
        ]
    );
}

#[test]
fn k3_the_exit_lets_nothing_wait() {
    let placed = valley().placed();
    let ogre = entry(Kind::Monster, &["ogre"], "MAP-69");
    let core = core_with(&[&ogre], &[]);
    let rows = [ogre];
    assert!(problems(&rows, &[], &core, &placed, false).is_empty());
    assert_eq!(
        problems(&rows, &[], &core, &placed, true),
        ["K3: monster ogre still waits on MAP-69"]
    );
}

#[test]
fn a_held_row_off_the_tier_list_is_a_problem() {
    let ogre = entry(Kind::Monster, &["ogre"], "");
    assert_eq!(
        problems(
            &[],
            &[held(&ogre)],
            &core_with(&[], &[]),
            &Placed::default(),
            false
        ),
        ["held: monster ogre is not on the tier list"]
    );
}

/// "Weapon +1" is a file a weapon: core has them all, the world needs one.
#[test]
fn an_entry_of_many_ids_is_placed_by_any_and_registered_by_all() {
    let placed = valley().placed();
    let row = entry(Kind::Item, &["wand_of_secrets", "wand_of_more"], "");
    let whole = core_with(&[&row], &[]);
    let rows = [row];
    assert!(problems(&rows, &[], &whole, &placed, false).is_empty());
    let half = core_with(&[&entry(Kind::Item, &["wand_of_secrets"], "")], &[]);
    assert_eq!(
        problems(&rows, &[], &half, &placed, false),
        ["K1: item wand_of_secrets waits on nothing and core has no nat20_core::item.wand_of_more"]
    );
}

#[test]
fn a_spell_is_on_an_offered_list_and_a_scene_shaping_one_has_a_caster() {
    let placed = valley().placed();
    let mut rows = ["alarm", "shield", "sleep", "hex"].map(|s| entry(Kind::Spell, &[s], ""));
    rows[1].needs_caster = true;
    rows[2].needs_caster = true;
    let core = core_with(
        &rows.iter().collect::<Vec<_>>(),
        &["alarm", "shield", "sleep"],
    );
    assert_eq!(
        problems(&rows, &[], &core, &placed, false),
        [
            "K1: spell sleep waits on nothing and is neither placed nor held",
            "K1: spell hex waits on nothing and is neither placed nor held",
        ]
    );
}

/// A spell that needs a caster has one when a stat block the world stands casts it (MON-27).
#[test]
fn a_person_whose_block_casts_a_spell_is_its_caster() {
    let placed = valley().placed();
    let mut sleep = entry(Kind::Spell, &["sleep"], "");
    sleep.needs_caster = true;
    let mut core = core_with(&[&sleep], &["sleep"]);
    let casts = |block: &str| {
        BTreeMap::from([(
            format!("nat20_core::monster.{block}"),
            BTreeSet::from(["nat20_core::spell.sleep".to_string()]),
        )])
    };
    core.block_spells = casts("lich");
    let rows = std::slice::from_ref(&sleep);
    assert_eq!(problems(rows, &[], &core, &placed, false).len(), 1);
    core.block_spells = casts("commoner");
    assert!(problems(rows, &[], &core, &placed, false).is_empty());
}

#[test]
fn a_bad_list_says_which_line() {
    let tier = |row: &str| {
        read_tier_list(&format!("kind,id,name,needs_caster,waits_on\n{row}\n")).unwrap_err()
    };
    let wolf = "monster,nat20_core::monster.wolf,Wolf,,";
    assert_eq!(
        tier(&format!("{wolf}\n{wolf}")),
        "line 3: nat20_core::monster.wolf is listed twice"
    );
    assert_eq!(tier("beast,x,X,,"), "line 2: no kind beast");
    assert_eq!(
        tier("spell,nat20_core::monster.wolf,Wolf,,"),
        "line 2: nat20_core::monster.wolf is no spell registry id"
    );
    assert_eq!(
        tier("monster,nat20_core::monster.wolf,Wolf,yes,"),
        "line 2: needs_caster is yes on a spell, or empty"
    );
    assert_eq!(tier("monster,x"), "line 2 has 2 fields, not 5");
    assert_eq!(
        read_hold_list(
            "kind,id,name,reason,word\nmonster,nat20_core::monster.wolf,Wolf,\"a, b\",\n"
        )
        .unwrap_err(),
        "line 2: a held entry needs a reason and a word"
    );
}

/// The shipped lists read: 217 monsters, 141 spells, 79 magic items, and every `waits_on` an open
/// task of this repository.
#[test]
fn the_shipped_lists_are_whole() {
    let read = |file: &str| std::fs::read_to_string(repo().join(file)).expect(file);
    let tier = read_tier_list(&read(TIER_LIST)).expect("the tier list");
    let count = |kind| tier.iter().filter(|e| e.kind == kind).count();
    assert_eq!(Kind::ALL.map(count), [217, 141, 79]);
    let held = read_hold_list(&read(HOLD_LIST)).expect("the hold list");
    assert!(!held.is_empty());
    let waits: BTreeSet<&str> = tier
        .iter()
        .map(|e| e.waits_on.as_str())
        .filter(|w| !w.is_empty())
        .collect();
    let folders: Vec<PathBuf> = std::fs::read_dir(repo().join("tasks"))
        .expect("tasks/")
        .map(|e| e.expect("a folder").path())
        .collect();
    for task in waits {
        let file = folders
            .iter()
            .map(|f| f.join(format!("{task}.md")))
            .find(|f| f.is_file())
            .unwrap_or_else(|| panic!("no task {task}"));
        let text = std::fs::read_to_string(file).expect(task);
        assert!(
            text.lines()
                .any(|l| l == "state: todo" || l == "state: partial"),
            "{task} is closed, and tier 1 entries still wait on it"
        );
    }
}
