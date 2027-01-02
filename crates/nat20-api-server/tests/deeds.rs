//! Every deed a card reads is written somewhere a party can reach (design `m13-system-design.md`
//! §4.2 rule 8, API-57): for each world, a deed that a card or a choice of the world's deck joined
//! with its packs' decks reads is written by a deck effect, a card fight's `npc`, or a scene of a
//! pack on that world (a check's `remember`, an encounter's `on_end`, an ending's `remember`, a
//! creature's `npc`, or a person a text scene's header says is `here`). A pack is on a world by
//! `campaign.json`'s `world.map` or `adventure.json`'s `site.map`. The engine's own deeds count
//! as written too: a company entry's, `rides:<id>`, and the NPC owner's (ENG-48).
//!
//! The test lives here, not in the world crate, because only the server reads both the deck and
//! the scene formats.

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use nat20_api_contract::{Consequence, SceneFile};
use nat20_world::{CompanyFile, Deck, DeckFile, killed_deed, lost_a_horse_deed, owner_dead_deed};
use serde_json::Value;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The writers' content root: packs and worlds (CON-60).
fn studio() -> PathBuf {
    nat20_api_server::paths::studio_root()
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> T {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn files(dir: &Path) -> Vec<PathBuf> {
    files_of(dir, "json")
}

/// The files of `dir` with the extension `kind`, in order.
fn files_of(dir: &Path, kind: &str) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == kind))
        .collect();
    paths.sort();
    paths
}

fn dirs(root: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs
}

/// The world map a pack plays on: its campaign's or its site's.
fn pack_map(pack: &Path) -> Option<String> {
    let campaign = pack.join("campaign.json");
    if campaign.exists() {
        return read::<Value>(&campaign)["world"]["map"]
            .as_str()
            .map(str::to_owned);
    }
    let adventure = pack.join("adventure.json");
    if adventure.exists() {
        return read::<Value>(&adventure)["site"]["map"]
            .as_str()
            .map(str::to_owned);
    }
    None
}

/// Every pack: the shipped ones and the server's test pack.
fn packs() -> Vec<PathBuf> {
    let mut packs = dirs(&studio().join("scenarios"));
    packs.push(repo().join("crates/nat20-api-server/data"));
    packs
}

fn deck(dir: &Path) -> Deck {
    Deck::from_files(files(&dir.join("deck")).iter().map(|p| read::<DeckFile>(p)))
}

/// The people a text scene's header says are `here`, a one-line list.
fn people_of(scene: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(scene).unwrap();
    text.lines()
        .skip(1)
        .take_while(|line| *line != "---")
        .filter_map(|line| line.strip_prefix("here: ["))
        .flat_map(|list| list.trim_end_matches(']').split(','))
        .map(|id| id.trim().to_owned())
        .collect()
}

/// The deeds a pack's scenes write, with the deaths of the people its text scenes stand.
fn scene_deeds(pack: &Path) -> BTreeSet<String> {
    let mut written = BTreeSet::new();
    for path in files(&pack.join("scenes")) {
        let scene: SceneFile = read(&path);
        for check in &scene.checks {
            for consequence in check.on_success.iter().chain(&check.on_failure) {
                if let Consequence::Remember { deed } = consequence {
                    written.insert(deed.clone());
                }
            }
        }
        for encounter in &scene.encounters {
            written.extend(encounter.on_end.iter().map(|r| r.remember.clone()));
        }
        let creatures = scene
            .creatures
            .iter()
            .chain(scene.spawns.iter().flat_map(|s| s.creatures.iter()));
        written.extend(creatures.filter_map(|c| c.npc.as_deref().map(killed_deed)));
        written.extend(scene.on_load.iter().cloned());
        written.extend(scene.endings.iter().filter_map(|e| e.remember.clone()));
    }
    for text in files_of(&pack.join("scenes"), "md") {
        written.extend(people_of(&text).iter().map(|p| killed_deed(p)));
    }
    written
}

/// Every world: the shipped ones and the server's test world.
fn worlds() -> Vec<PathBuf> {
    let mut worlds = dirs(&studio().join("worlds"));
    worlds.extend(dirs(&repo().join("crates/nat20-api-server/data/worlds")));
    assert!(worlds.iter().any(|w| w.ends_with("wend")));
    worlds
}

/// A world's deck joined with its packs' decks, and the deeds written outside a deck: by the
/// packs' scenes, and by the engine for a company entry (`rides:<id>` too), the NPC owner
/// (ENG-48) and the death of a roster person (API-107).
fn on_world(world: &Path) -> (Deck, BTreeSet<String>) {
    let id = world.file_name().unwrap().to_str().unwrap().to_owned();
    let mut all = deck(world);
    let mut elsewhere = BTreeSet::new();
    let company = world.join("company.json");
    if company.exists() {
        elsewhere.extend(read::<CompanyFile>(&company).written());
    }
    let people = world.join("npcs.json");
    if people.exists() {
        let roster: Value = read(&people);
        let ids = roster["npcs"].as_array().into_iter().flatten();
        elsewhere.extend(ids.filter_map(|p| p["id"].as_str()).map(killed_deed));
    }
    for pack in packs()
        .iter()
        .filter(|p| pack_map(p).as_deref() == Some(&id))
    {
        all = all.join(deck(pack));
        elsewhere.extend(scene_deeds(pack));
        let campaign = pack.join("campaign.json");
        if let Some(owner) = campaign
            .exists()
            .then(|| read::<Value>(&campaign))
            .and_then(|c| c["world"]["caravan"]["owner"].as_str().map(str::to_owned))
            .and_then(|o| o.strip_prefix("npc:").map(str::to_owned))
        {
            elsewhere.insert(owner_dead_deed(&owner));
            elsewhere.insert(lost_a_horse_deed(&owner));
        }
    }
    (all, elsewhere)
}

#[test]
fn every_deed_a_card_reads_is_written_on_its_world() {
    for world in worlds() {
        let (all, elsewhere) = on_world(&world);
        all.check_deeds_written(&elsewhere)
            .unwrap_or_else(|e| panic!("{} and its packs: {e}", world.display()));
    }
}

/// Rules N2 and N3 of the allies-in-fights design (§6.1, MAP-24) on every roster: a `remembers`
/// line reads a deed something on its world writes, and no `look`, `heard` or `remembers` line
/// holds a digit.
#[test]
fn every_roster_line_reads_a_written_deed_and_holds_no_digit() {
    for world in worlds() {
        let file = world.join("npcs.json");
        if !file.exists() {
            continue;
        }
        let (all, elsewhere) = on_world(&world);
        let mut written = all.deeds_written();
        written.extend(elsewhere);
        let roster: Value = read(&file);
        for person in roster["npcs"].as_array().unwrap() {
            let id = person["id"].as_str().unwrap();
            let mut lines: Vec<&str> = ["look", "look_ru", "heard", "heard_ru"]
                .iter()
                .filter_map(|k| person[*k].as_str())
                .collect();
            for line in person["remembers"].as_array().into_iter().flatten() {
                let deed = line["deed"].as_str().unwrap();
                assert!(
                    written.contains(deed),
                    "{}: {id} remembers {deed}, which nothing writes",
                    world.display()
                );
                lines.extend(
                    ["you", "company", "you_ru", "company_ru"]
                        .iter()
                        .filter_map(|k| line[*k].as_str()),
                );
            }
            for line in lines {
                assert!(
                    !line.chars().any(|c| c.is_ascii_digit()),
                    "{}: {id}'s line holds a digit: {line}",
                    world.display()
                );
            }
        }
    }
}

/// The test pack's yard writes its deeds from scenes alone, so the rule above has scene deeds to
/// count.
#[test]
fn the_test_pack_scenes_write_deeds() {
    let deeds = scene_deeds(&repo().join("crates/nat20-api-server/data"));
    for deed in [
        "tracks_counted",
        "tracks_lost",
        "yard_yielded",
        "yard_to_the_end",
        "killed_grak",
    ] {
        assert!(deeds.contains(deed), "{deed}");
    }
}

/// The Mill's scenes write the deeds the Wendford cards read, and nothing else of the yard
/// (design §4.1): the yard's two outcomes, the cellar's marker, the boss's death. The green's
/// and the wrap-up's people stand in their scenes as creatures, so each one's death is a deed
/// too (ENG-36): the reeve, the miller and Wenna. What the party chose is written too (MAP-94):
/// Gritch fought or paid and what became of him, the goblin who gave up, and the purse; and for
/// the quest that follows (MAP-115), a yard nobody fought and an ask turned down. A fight may end
/// in terms or with somebody gone, and a party may come home without Wenna (MAP-106).
#[test]
fn the_mill_writes_its_deeds_into_the_wend_world() {
    let mill = studio().join("scenarios/the_silent_mill");
    assert_eq!(pack_map(&mill).as_deref(), Some("wend"));
    assert_eq!(
        scene_deeds(&mill),
        BTreeSet::from(
            [
                "snitt_yielded",
                "yard_to_the_end",
                "wenna_saved",
                "promised_snitt_his_freedom",
                "made_terms_with_gritch",
                "gritch_got_away",
                "yard_goblin_got_away",
                "left_wenna_at_the_mill",
                "promised_gritch_his_freedom",
                "left_gritch_bound",
                "let_gritch_go",
                "left_the_yard_unfought",
                "turned_the_mill_down",
                "killed_gritch",
                "killed_osric_hale",
                "killed_bertil_pell",
                "killed_wenna_thorne",
                "fought_gritch_for_wenna",
                "bought_wenna_from_gritch",
                "killed_snitt_after_he_yielded",
                "left_snitt_to_wendford",
                "let_snitt_go",
                "settled_snitt_their_own_way",
                "gave_coin_to_bertil",
                "took_wendfords_pay",
                "left_the_pay_with_osric",
            ]
            .map(String::from)
        )
    );
}

/// Wenna is saved when the party brings her home, on every route (decision 0138): the wrap-up
/// writes `wenna_saved` as it loads, and no fight of the Mill does, so a cellar won by the race
/// and a yard lost after it, or a ransom with no fight, each come out right.
#[test]
fn the_mill_writes_wenna_saved_on_the_walk_home_only() {
    let scenes = studio().join("scenarios/the_silent_mill/scenes");
    let home: SceneFile = read(&scenes.join("s6_wrap_up.json"));
    assert_eq!(home.on_load, vec!["wenna_saved".to_owned()]);
    for path in files(&scenes) {
        let scene: SceneFile = read(&path);
        for encounter in &scene.encounters {
            assert!(
                encounter.on_end.iter().all(|r| r.remember != "wenna_saved"),
                "{}'s {} still writes wenna_saved",
                scene.id,
                encounter.id
            );
        }
        if scene.id != "s6_wrap_up" {
            assert!(scene.on_load.is_empty(), "{} writes on load", scene.id);
        }
    }
}

/// Design §4.2 rule 7 on the shipped packs: with only the Mill's deeds remembered, *Fair in
/// Wend*'s arrival pile at Wendford holds exactly the card for how the yard ended, and with no
/// rescue, none. A pile of one goes on the table with no draw-three and no pick (M11).
#[test]
fn wendford_meets_the_party_with_the_card_its_yard_wrote() {
    use nat20_world::{DeckState, Deed, DeedBook, When};
    let wend = studio().join("worlds/wend");
    let deck = deck(&wend).join(deck(&studio().join("scenarios/fair_in_wend")));
    let map: Value = read(&wend.join("map.json"));
    let discovered: BTreeSet<String> = map["places"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap().to_owned())
        .collect();
    let remembered = |deeds: &[&str]| -> DeedBook {
        deeds
            .iter()
            .map(|d| {
                let deed = Deed {
                    by: vec!["bren".into()],
                    day: 1,
                    contract: 1,
                    saw: vec![],
                };
                (d.to_string(), deed)
            })
            .collect()
    };
    let pile = |deeds: &[&str]| -> Vec<String> {
        deck.pile(
            "wendford",
            When::Arrival,
            &discovered,
            &remembered(deeds),
            &DeckState::default(),
        )
        .into_iter()
        .map(|c| c.id.clone())
        .collect()
    };
    let reads = |id: &str, deed: &str| {
        deck.card(id)
            .and_then(|c| c.if_deeds.as_ref())
            .is_some_and(|d| d.ids().iter().any(|i| i == deed))
    };
    for (yard, other) in [
        ("snitt_yielded", "yard_to_the_end"),
        ("yard_to_the_end", "snitt_yielded"),
    ] {
        let cards = pile(&["wenna_saved", yard, "killed_gritch"]);
        assert_eq!(cards.len(), 1, "{yard}: {cards:?}");
        assert!(reads(&cards[0], yard), "{yard}: {cards:?}");
        assert!(!reads(&cards[0], other), "{yard}: {cards:?}");
    }
    assert!(pile(&["snitt_yielded"]).is_empty());
    assert!(pile(&["yard_to_the_end"]).is_empty());
    assert!(pile(&[]).is_empty());
}

/// The deed sets one way through a card choice's effects can write: a branch (`success`,
/// `failure`, any list of effects under an effect) is one way or the other, never both.
fn paths(effects: &Value) -> Vec<BTreeSet<String>> {
    let mut out = vec![BTreeSet::new()];
    for effect in effects.as_array().into_iter().flatten() {
        let mut own = BTreeSet::new();
        if effect["do"] == "remember"
            && let Some(deed) = effect["deed"].as_str()
        {
            own.insert(deed.to_owned());
        }
        let branches: Vec<Vec<BTreeSet<String>>> = effect
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(_, v)| v.is_array())
            .map(|(_, v)| paths(v))
            .collect();
        let ways: Vec<BTreeSet<String>> = if branches.is_empty() {
            vec![own]
        } else {
            branches
                .into_iter()
                .flatten()
                .map(|p| p.union(&own).cloned().collect())
                .collect()
        };
        out = out
            .iter()
            .flat_map(|done| ways.iter().map(move |w| done.union(w).cloned().collect()))
            .collect();
    }
    out
}

/// What writes deeds one at a time on a world: each writer is the ways through one card, one scene
/// encounter's `on_end` (the first rule that holds writes, no other) or one scenario check (success
/// or failure).
fn writers(world: &PathBuf, packs_here: &[PathBuf]) -> Vec<Vec<BTreeSet<String>>> {
    let mut writers: Vec<Vec<BTreeSet<String>>> = std::iter::once(world)
        .chain(packs_here)
        .flat_map(|dir| files(&dir.join("deck")))
        .flat_map(|p| {
            read::<Value>(&p)["cards"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        })
        .map(|card| {
            card["choices"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|c| paths(&c["effects"]))
                .collect()
        })
        .collect();
    for path in packs_here.iter().flat_map(|p| files(&p.join("scenes"))) {
        let scene: SceneFile = read(&path);
        for encounter in &scene.encounters {
            writers.push(
                encounter
                    .on_end
                    .iter()
                    .map(|r| BTreeSet::from([r.remember.clone()]))
                    .collect(),
            );
        }
        for check in &scene.checks {
            let deeds = |list: &[Consequence]| -> BTreeSet<String> {
                list.iter()
                    .filter_map(|c| match c {
                        Consequence::Remember { deed } => Some(deed.clone()),
                        _ => None,
                    })
                    .collect()
            };
            writers.push(vec![deeds(&check.on_success), deeds(&check.on_failure)]);
        }
    }
    writers
}

/// What the DM can check a note against: a place on the map, a card or a scene of the world's packs
/// (0104's pack check).
fn checkable(world: &PathBuf, packs_here: &[PathBuf]) -> BTreeSet<String> {
    let mut checkable: BTreeSet<String> = read::<Value>(&world.join("map.json"))["places"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| p["id"].as_str().map(str::to_string))
        .collect();
    for dir in std::iter::once(world).chain(packs_here) {
        for p in files(&dir.join("deck")) {
            checkable.extend(
                read::<Value>(&p)["cards"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|c| c["id"].as_str().map(str::to_string)),
            );
        }
    }
    for path in packs_here.iter().flat_map(|p| files(&p.join("scenes"))) {
        checkable.insert(read::<SceneFile>(&path).id);
    }
    checkable
}

/// Decision 0104's `pack check` rules that need the packs: every company line's deed is written
/// on its world, and the company lines over one note wait on deeds one card's choices, one
/// encounter's end or one check writes one at a time, so at most one of them can stand.
#[test]
fn every_margin_line_waits_on_a_deed_one_choice_writes() {
    // The shipped worlds: the test world `test_notes` borrows the test pack's yard for its fixture.
    for world in dirs(&studio().join("worlds")) {
        let file = world.join("margin-notes.json");
        if !file.exists() {
            continue;
        }
        let margin: nat20_world::MarginFile = read(&file);
        margin
            .validate(&read(&world.join("map.json")))
            .unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let (all, elsewhere) = on_world(&world);
        let mut written = all.deeds_written();
        written.extend(elsewhere);
        let mut siblings: std::collections::BTreeMap<&str, BTreeSet<&str>> = Default::default();
        for note in &margin.notes {
            let Some(deed) = &note.when else { continue };
            assert!(
                written.contains(deed),
                "{}: {} waits on {deed}, which nothing writes",
                world.display(),
                note.id
            );
            if let Some(over) = &note.over {
                assert!(
                    siblings.entry(over).or_default().insert(deed),
                    "{}: two lines over {over} wait on {deed}, so both would stand",
                    world.display()
                );
            }
        }
        let packs_here: Vec<PathBuf> = packs()
            .into_iter()
            .filter(|p| pack_map(p).as_deref() == world.file_name().unwrap().to_str())
            .collect();
        let writers = writers(&world, &packs_here);
        let checkable = checkable(&world, &packs_here);
        for note in &margin.notes {
            if let Some(check) = &note.check {
                assert!(
                    checkable.contains(check),
                    "{}: {} is checked against {check}, which is no place, card or scene",
                    world.display(),
                    note.id
                );
            }
        }
        for (over, deeds) in siblings.iter().filter(|(_, d)| d.len() > 1) {
            let one_card = writers.iter().any(|ways| {
                deeds.iter().all(|d| ways.iter().any(|w| w.contains(*d)))
                    && ways
                        .iter()
                        .all(|w| deeds.iter().filter(|d| w.contains(**d)).count() <= 1)
            });
            assert!(
                one_card,
                "{}: the lines over {over} wait on {deeds:?}, which no one card or scene writes one at a time",
                world.display()
            );
        }
    }
}

#[test]
fn only_an_explicit_release_bargain_writes_the_promise_even_when_snitt_refuses() {
    for room in ["s3_mill_yard", "s4_captured_goblin"] {
        let scene: SceneFile =
            read(&studio().join(format!("scenarios/the_silent_mill/scenes/{room}.json")));
        for check in scene.checks {
            for effects in [&check.on_success, &check.on_failure] {
                let promised = effects.iter().any(|effect| {
                    matches!(effect,
                    Consequence::Remember { deed } if deed == "promised_snitt_his_freedom")
                });
                assert_eq!(
                    promised,
                    check.id == "interrogate_release",
                    "{room} {}",
                    check.id
                );
            }
        }
    }
}
