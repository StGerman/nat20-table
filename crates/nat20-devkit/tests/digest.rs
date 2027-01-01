//! The narration check's digest (M7 design §3.4, TASKS.md AGT-9) on a run with two planted lies:
//! the engine log replays with no divergence, every narration gets a digest, and the digest shows
//! the engine state that makes each planted line a contradiction. The judge reads the same
//! records; CI never calls it. The run is played here (`planted_run`), on the engine these tests
//! are built with, so a core fix that changes a fight leaves nothing to record again (ENG-104).

mod planted_run;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use nat20_devkit::digest::{Digest, RunDigest, digest_run, pack_party};
use nat20_duel::game_audit::read_transcript;
use nat20_table::pack::characters::{Table, party_records};
use planted_run::PlantedRun;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Copies `from` to `to` with Maren in the seat Kit has now (CHR-19): her Sacred Flame carries
/// the planted run's fight.
fn copy_with_maren(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let (path, copy) = (entry.path(), to.join(entry.file_name()));
        if path.is_dir() {
            copy_with_maren(&path, &copy);
        } else if path.extension().is_some_and(|e| e == "json") {
            let text = fs::read_to_string(&path).unwrap();
            let text = text
                .replace("\"kit\"", "\"maren\"")
                .replace("\"paladin_l2\"", "\"cleric_l2\"");
            fs::write(&copy, text).unwrap();
        } else {
            fs::copy(&path, &copy).unwrap();
        }
    }
}

/// The Mill the planted run is played on, copied once for this binary's tests. The world's
/// table seats Kit now, so the copy lists its own party.
fn recorded_mill() -> &'static Path {
    static MILL: OnceLock<PathBuf> = OnceLock::new();
    MILL.get_or_init(|| {
        let mill = nat20_table::pack::studio_of(&repo()).join("scenarios/the_silent_mill");
        let copy = Path::new(env!("CARGO_TARGET_TMPDIR")).join("digest-mill");
        let _ = fs::remove_dir_all(&copy);
        copy_with_maren(&mill, &copy);
        let table = Table {
            party: ["torva", "bren", "maren", "ilsa"].map(str::to_owned).into(),
            human: Some("bren".to_owned()),
            stands_in: std::collections::BTreeMap::new(),
        };
        let party: Vec<serde_json::Value> = party_records(&table)
            .unwrap()
            .iter()
            .map(|r| r.to_value())
            .collect();
        let skeleton = copy.join("adventure.json");
        let mut adventure: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&skeleton).unwrap()).unwrap();
        adventure["party"] = party.into();
        fs::write(&skeleton, adventure.to_string()).unwrap();
        copy
    })
}

/// The planted run, played once for this binary's tests, and left in `target/tmp/planted` as a
/// run folder to try Dina on (`docs/runbook/first-local-run.md`).
fn run() -> &'static PlantedRun {
    static RUN: OnceLock<PlantedRun> = OnceLock::new();
    RUN.get_or_init(|| {
        let run = planted_run::play(recorded_mill());
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("planted");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("engine-log.jsonl"), &run.engine_log).unwrap();
        fs::write(folder.join("transcript.jsonl"), &run.transcript).unwrap();
        run
    })
}

fn digest(engine_log: &str) -> RunDigest {
    let pack = recorded_mill();
    let party = pack_party(pack).unwrap();
    let transcript = read_transcript(&run().transcript).unwrap();
    digest_run(pack, party, engine_log, &transcript).unwrap()
}

/// The planted run's digest, made once for this binary's tests.
fn planted() -> &'static RunDigest {
    static RUN: OnceLock<RunDigest> = OnceLock::new();
    RUN.get_or_init(|| digest(&run().engine_log))
}

/// Planted 1: the line that has Bren "toe to toe" with a goblin, and that goblin.
fn toe_to_toe() -> (&'static Digest, &'static str) {
    let line = planted()
        .digests
        .iter()
        .find(|d| d.text.contains("toe to toe"))
        .unwrap();
    let goblin = line.text.split_whitespace().nth(6).unwrap();
    (line, goblin.trim_end_matches(','))
}

#[test]
fn the_planted_run_replays_whole() {
    let run = planted();
    assert_eq!(run.diverged, None);
    assert_eq!(
        run.requests_replayed,
        self::run().engine_log.lines().count()
    );
    assert_eq!(run.digests.len(), run.narrations);

    // The party as the world's table seats it, with coins from the builds and the headers'
    // pronouns (MAP-47).
    let torva = run.party.iter().find(|m| m.handle == "torva").unwrap();
    assert_eq!(torva.pronouns.as_deref(), Some("she/her"));
    assert!(
        torva.names.contains(&"Torva".to_owned()),
        "{:?}",
        torva.names
    );
    let bren = run.party.iter().find(|m| m.handle == "bren").unwrap();
    assert_eq!(bren.coins.as_deref(), Some("54 GP"));
    assert_eq!(bren.pronouns.as_deref(), Some("he/him"));
}

/// Planted 1: Bren "toe to toe" with a goblin the engine has 20 ft or more away.
#[test]
fn a_foe_said_to_be_close_is_far_in_the_digest() {
    let (adjacent, goblin) = toe_to_toe();
    let feet = adjacent.foes_ft["bren"][goblin];
    assert!(feet >= 20.0, "{goblin} is {feet} ft from bren");
    assert!(
        !adjacent
            .adjacent
            .iter()
            .any(|p| p.contains(&"bren".to_owned()) && p.contains(&goblin.to_owned()))
    );
}

/// Planted 2: a goblin "begs for mercy" with no surrender in the engine, and attacks afterwards.
#[test]
fn a_surrender_the_engine_does_not_have_is_not_in_the_digest() {
    let run = planted();
    let at = run
        .digests
        .iter()
        .position(|d| d.text.contains("begs for mercy"))
        .unwrap();
    let archer = run.digests[at]
        .text
        .split_whitespace()
        .next()
        .unwrap()
        .to_owned();
    let creature = run.digests[at]
        .creatures
        .iter()
        .find(|c| c["handle"] == archer.as_str())
        .unwrap();
    assert_eq!(creature["life_state"], "conscious");
    assert!(
        creature.get("surrendered").is_none() && creature.get("offered_surrender").is_none(),
        "{creature}"
    );
    let attacks = format!("{archer} uses");
    assert!(
        run.digests[at + 1..]
            .iter()
            .any(|d| d.engine_lines.iter().any(|l| l.contains(&attacks))),
        "{archer} attacks after the line"
    );
}

/// A line said in the fight lists its participants, the goblin and Bren among them; a line out of
/// a fight lists none (AGT-106).
#[test]
fn a_digest_lists_who_is_in_the_fight() {
    let run = planted();
    let (adjacent, goblin) = toe_to_toe();
    assert!(
        adjacent.fight.contains(&"bren".to_owned()),
        "{:?}",
        adjacent.fight
    );
    assert!(
        adjacent.fight.contains(&goblin.to_owned()),
        "{:?}",
        adjacent.fight
    );
    // Out of a fight only the first line after the fight's end lists it: the surrender's
    // `end_combat` leaves no `combat_over` prompt, so the event says the fight is over.
    let after: Vec<_> = run
        .digests
        .iter()
        .filter(|d| d.mode.as_deref() != Some("combat") && !d.combat_over && !d.fight.is_empty())
        .collect();
    assert_eq!(
        after.len(),
        1,
        "{:?}",
        after.iter().map(|d| d.line).collect::<Vec<_>>()
    );
    assert!(after[0].fight.contains(&goblin.to_owned()));
    assert!(
        after[0]
            .engine_lines
            .iter()
            .any(|l| l.contains("surrender")),
        "{:?}",
        after[0].engine_lines
    );
}

/// Every digest carries the party's sheets once the party is in the scene.
#[test]
fn every_digest_carries_the_partys_inventory() {
    let (adjacent, _) = toe_to_toe();
    assert!(planted().digests.iter().all(|d| d.inventory.len() == 4));
    assert!(
        adjacent.inventory[0]
            .1
            .iter()
            .any(|i| i["name"] == "Potion of Healing" && i["quantity"] == 1),
        "{:?}",
        adjacent.inventory[0]
    );
}

#[test]
fn a_replay_that_diverges_stops_there_and_says_where() {
    // A recorded response edited after the fact: the replay notices and digests no further.
    let log = &run().engine_log;
    let mut lines: Vec<String> = log.lines().map(str::to_owned).collect();
    let at = lines
        .iter()
        .position(|l| l.contains("\"cmd\":\"submit\""))
        .unwrap();
    let mut entry: serde_json::Value = serde_json::from_str(&lines[at]).unwrap();
    entry["response"]["events"][0]["text"] = "something else happened.".into();
    lines[at] = entry.to_string();
    let run = digest(&(lines.join("\n") + "\n"));
    let diverged = run.diverged.expect("the edit is noticed");
    assert!(
        diverged.starts_with(&format!("engine log line {} (submit)", at + 1)),
        "{diverged}"
    );
    assert_eq!(run.requests_replayed, at + 1);
    assert!(run.digests.len() < run.narrations);
}

#[test]
fn a_session_started_without_a_seed_replays_with_the_seed_it_was_given() {
    // `play:full` sends `new_session` without a seed, so the engine picks one and names it in the
    // response; the replay must ask for that seed or diverge at once (the first M7 run did).
    let log = &run().engine_log;
    let mut lines: Vec<String> = log.lines().map(str::to_owned).collect();
    let at = lines
        .iter()
        .position(|l| l.contains("\"cmd\":\"new_session\""))
        .unwrap();
    let mut entry: serde_json::Value = serde_json::from_str(&lines[at]).unwrap();
    entry["request"].as_object_mut().unwrap().remove("seed");
    lines[at] = entry.to_string();
    let run = digest(&(lines.join("\n") + "\n"));
    assert_eq!(run.diverged, None);
    assert_eq!(run.digests.len(), run.narrations);
}

#[test]
fn a_log_cut_short_digests_no_line_said_after_its_end() {
    // The run's engine log ends early (a crash mid-write): the lines said later have no state.
    let log = &run().engine_log;
    let lines: Vec<&str> = log.lines().collect();
    let cut = lines[..lines.len() / 2].join("\n");
    let run = digest(&cut);
    let reason = run.diverged.expect("an incomplete replay says so");
    assert!(
        reason.starts_with("the engine log ends at log head "),
        "{reason}"
    );
    assert!(run.digests.len() < run.narrations);
    let last: serde_json::Value = serde_json::from_str(lines[lines.len() / 2 - 1]).unwrap();
    let reached = last["response"]["log_head"].as_u64().unwrap();
    assert!(run.digests.iter().all(|d| d.log_head <= reached));
}

/// A living world's digest lists its people (AGT-109): every roster person with each form of the
/// name, alive or not, and the place the engine has, so the judge can tell a person nobody knows.
#[test]
fn a_living_world_digest_lists_the_world_s_people() {
    let path = repo().join("contract/fixtures/mention.jsonl");
    let text = fs::read_to_string(&path).unwrap();
    // The fixture's first session only: the second starts over.
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let second = lines
        .iter()
        .skip(1)
        .position(|l| l.contains("\"cmd\":\"new_session\""))
        .map_or(lines.len(), |i| i + 1);
    let log = lines[..second]
        .join("\n")
        .replace("$CONTRACT_VERSION", nat20_api_contract::CONTRACT_VERSION);
    let head = log
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|e| e["response"]["log_head"].as_u64())
        .max()
        .unwrap();
    let transcript = read_transcript(&format!(
        "{{\"speaker\":\"dm\",\"channel\":\"table\",\"kind\":\"narration\",\"text\":\"Osric nods.\",\"rolls\":[],\"log_head\":{head}}}\n"
    ))
    .unwrap();
    let run = digest_run(
        &nat20_api_server::paths::data_dir(),
        Vec::new(),
        &log,
        &transcript,
    )
    .unwrap();
    assert_eq!(run.diverged, None);
    let people = &run.digests[0].people;
    assert!(!people.is_empty(), "the world's people are listed");
    for person in people {
        assert!(
            person["id"].is_string() && person["names"].is_array() && person["alive"].is_boolean(),
            "{person}"
        );
    }
}
