//! The developer's commands over the Rust table's runs (`nat20-dev`, CON-55): the roll audit and
//! leak scan, Dina's digest and check, for a run folder the table wrote (`transcript.jsonl`,
//! `session-log.jsonl`, `inputs.jsonl`, `engine-log.jsonl`, `run.json`).
//! Nothing here plays: the table plays, this reads what it wrote, and `seat` sits at a live table
//! in the terminal (it can send moves and stop the table).

pub mod check;
pub mod clerk;
pub mod digest;
pub mod pack;
pub mod play;
pub mod prompts;
pub mod runs;
pub mod seat;

use std::fs;
use std::path::{Path, PathBuf};

use digest::{digest_run, pack_party};
use nat20_duel::{
    game_audit::{audit_game, read_session_log, read_transcript},
    leak_scan::{Secrets, scan_inputs, scan_seat_wire},
};
use serde_json::{Value, json};

/// The file the digest writes in the run folder, which Dina's check reads.
pub const DIGEST: &str = "narration-digest.jsonl";

/// A check's lines and whether it passed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// What it found, a line each.
    pub lines: Vec<String>,
    /// Whether it passed.
    pub passed: bool,
}

fn read(run: &Path, name: &str) -> Result<String, String> {
    let path = run.join(name);
    fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

/// The pack a run played: `pack` when given, else the one its `run.json` names when that path is
/// on this machine, else the checkout's `scenarios/<adventure>` of the same name (a run from the
/// Mac read elsewhere). A TS card-bench run played a cut of its pack in a folder that is gone and
/// whose name is the whole pack's: it needs `--pack`, since the whole pack replays differently.
pub fn pack_of(run: &Path, pack: Option<&Path>, repo: &Path) -> Result<PathBuf, String> {
    if let Some(pack) = pack {
        return Ok(pack.to_path_buf());
    }
    let record: Value =
        serde_json::from_str(&read(run, "run.json").map_err(|e| format!("{e}: give --pack"))?)
            .map_err(|e| format!("run.json: {e}"))?;
    if !record["bench"].is_null() {
        return Err("a card-bench run played a cut of its pack: give --pack".into());
    }
    let named = record["settings"]["pack"]["value"]
        .as_str()
        .ok_or("run.json names no pack: give --pack")?;
    let named = PathBuf::from(named);
    if named.is_dir() {
        return Ok(named);
    }
    let here = named
        .file_name()
        .map(|name| {
            nat20_table::pack::studio_of(repo)
                .join("scenarios")
                .join(name)
        })
        .filter(|p| p.is_dir());
    here.ok_or_else(|| {
        format!(
            "the pack {} is not on this machine: give --pack",
            named.display()
        )
    })
}

/// The roll audit and the leak scan (decision 0033): every roll in the engine's log cited, every
/// channel true to the log as its listener hears it, and nothing a player was given that they may
/// not know, the seat wire included when the run had a window. The roll audit needs no pack: a
/// pack that can't be found, or a leak scan that can't read its input, fails the check with the
/// roll audit's lines kept.
pub fn audit(pack: Result<&Path, String>, run: &Path) -> Result<Outcome, String> {
    let transcript = read_transcript(&read(run, "transcript.jsonl")?)?;
    let log = read_session_log(&read(run, "session-log.jsonl")?)?;
    let audit = audit_game(&transcript, &log, true);
    let mut lines = vec![format!(
        "Audit: {} transcript lines, {} engine rolls, {} cited, {} problems.",
        transcript.len(),
        audit.rolls_in_log,
        audit.rolls_cited,
        audit.problems.len()
    )];
    lines.extend(audit.problems.iter().map(|p| format!("  audit: {p}")));
    match pack.and_then(|pack| leak_scan(pack, run, &mut lines)) {
        Ok(scanned) => Ok(Outcome {
            lines,
            passed: audit.passed() && scanned,
        }),
        Err(e) => {
            lines.push(format!("Leak scan not run: {e}"));
            Ok(Outcome {
                lines,
                passed: false,
            })
        }
    }
}

/// The leak scan's lines; whether nothing leaked.
fn leak_scan(pack: &Path, run: &Path, lines: &mut Vec<String>) -> Result<bool, String> {
    let secrets = Secrets::of_pack(pack)?;
    // The table makes inputs.jsonl as the run starts: a folder without it is incomplete, and
    // passing it would pass a scan of nothing.
    let inputs = read(run, "inputs.jsonl")?;
    let scan = scan_inputs(&inputs, &secrets)?;
    lines.push(format!(
        "Leak scan: {} inputs to {}, {} typed by the human and skipped, {} DM-only ids, {} leaks.",
        scan.inputs,
        scan.seats.iter().cloned().collect::<Vec<_>>().join(", "),
        scan.human_lines,
        secrets.ids.len(),
        scan.leaks.len()
    ));
    if !secrets.not_scanned.is_empty() {
        let words: Vec<_> = secrets.not_scanned.iter().cloned().collect();
        lines.push(format!("  not scanned (plain words): {}", words.join(", ")));
    }
    lines.extend(scan.leaks.iter().map(|l| format!("  leak: {l}")));
    let mut passed = scan.passed();
    // A run played with a window: everything the window was sent, scanned the same way. A run
    // with a human whose tape is missing says so: its window was not scanned.
    if !run.join("seat-wire.jsonl").exists() {
        let human = read(run, "run.json")
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .is_some_and(|record| record["seats"]["human"].is_string());
        if human {
            lines.push("Seat-wire scan: no seat-wire.jsonl, the window was not scanned.".into());
        }
    } else {
        let wire = scan_seat_wire(&read(run, "seat-wire.jsonl")?, &secrets)?;
        lines.push(format!(
            "Seat-wire scan: {} lines to {}, {} echoes of the human's input skipped, {} leaks.",
            wire.inputs,
            wire.seats.iter().cloned().collect::<Vec<_>>().join(", "),
            wire.human_lines,
            wire.leaks.len()
        ));
        lines.extend(wire.leaks.iter().map(|l| format!("  leak: {l}")));
        passed &= wire.passed();
    }
    Ok(passed)
}

/// Dina's digest: replays the run's engine log on the pack and writes, for each Narrator line,
/// the engine's state when it was said, to [`DIGEST`]. Fails when the replay diverged (the digest
/// is written all the same, up to where it did).
pub fn digest(pack: &Path, run: &Path) -> Result<Outcome, String> {
    let transcript = read_transcript(&read(run, "transcript.jsonl")?)?;
    let party = pack_party(pack)?;
    let digest = digest_run(pack, party, &read(run, "engine-log.jsonl")?, &transcript)?;
    let mut out = vec![
        json!({
            "kind": "run",
            "party": digest.party,
            "narrations": digest.narrations,
            "requests_replayed": digest.requests_replayed,
            "diverged": digest.diverged,
        })
        .to_string(),
    ];
    for d in &digest.digests {
        let mut record = serde_json::to_value(d).map_err(|e| e.to_string())?;
        record["kind"] = json!("narration");
        out.push(record.to_string());
    }
    let path = run.join(DIGEST);
    fs::write(&path, out.join("\n") + "\n")
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let mut lines = vec![format!(
        "Digest: {} of {} narrations, {} requests replayed. Written to {}.",
        digest.digests.len(),
        digest.narrations,
        digest.requests_replayed,
        path.display()
    )];
    if let Some(why) = &digest.diverged {
        lines.push(format!("  the replay diverged: {why}"));
    }
    Ok(Outcome {
        lines,
        passed: digest.diverged.is_none(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// A run read on another machine names a pack path this one doesn't have: the checkout's
    /// pack of the same name stands in; `--pack` wins; a run.json with no pack asks for one.
    #[test]
    fn the_pack_comes_from_the_run_record() {
        let run = std::env::temp_dir().join(format!("nat20-devkit-{}", std::process::id()));
        fs::create_dir_all(&run).expect("the folder");
        let write = |record: Value| {
            fs::write(run.join("run.json"), record.to_string()).expect("run.json");
        };
        write(
            json!({"settings": {"pack": {"value": "/Users/someone/Code/nat20-table/scenarios/the_silent_mill", "from": "flag"}}}),
        );
        assert_eq!(
            pack_of(&run, None, &repo()),
            Ok(nat20_table::pack::studio_of(&repo()).join("scenarios/the_silent_mill"))
        );
        assert_eq!(
            pack_of(&run, Some(Path::new("/elsewhere")), &repo()),
            Ok(PathBuf::from("/elsewhere"))
        );
        let here = nat20_table::pack::studio_of(&repo()).join("scenarios/fair_in_wend");
        write(json!({"settings": {"pack": {"value": here.display().to_string()}}}));
        assert_eq!(pack_of(&run, None, Path::new("/nowhere")), Ok(here));
        write(json!({"settings": {}}));
        assert!(pack_of(&run, None, &repo()).is_err());
        write(
            json!({"bench": {"card": "x"}, "settings": {"pack": {"value": "/tmp/card-bench-1/fair_in_wend"}}}),
        );
        let bench = pack_of(&run, None, &repo()).expect_err("a bench run needs --pack");
        assert!(bench.contains("--pack"), "{bench}");
        fs::remove_file(run.join("run.json")).expect("removed");
        let none = pack_of(&run, None, &repo()).expect_err("no run.json");
        assert!(none.ends_with("give --pack"), "{none}");
        let _ = fs::remove_dir_all(&run);
    }

    /// The roll audit runs without a pack: a pack that can't be found fails the check with a
    /// line. A folder without its input tape fails the leak scan; an empty tape (a run that ended
    /// before any input) passes it.
    #[test]
    fn the_roll_audit_needs_no_pack() {
        let run = std::env::temp_dir().join(format!("nat20-devkit-audit-{}", std::process::id()));
        fs::create_dir_all(&run).expect("the folder");
        fs::write(run.join("transcript.jsonl"), "").expect("transcript");
        fs::write(run.join("session-log.jsonl"), "").expect("session log");
        fs::write(
            run.join("run.json"),
            json!({"seats": {"human": "bren"}}).to_string(),
        )
        .expect("run.json");
        let pack = nat20_table::pack::studio_of(&repo()).join("scenarios/the_silent_mill");
        let untaped = audit(Ok(&pack), &run).expect("the audit");
        assert!(!untaped.passed);
        assert!(
            untaped
                .lines
                .last()
                .is_some_and(|l| l.starts_with("Leak scan not run: cannot read")
                    && l.contains("inputs.jsonl")),
            "{:?}",
            untaped.lines
        );
        fs::write(run.join("inputs.jsonl"), "").expect("inputs");
        let scanned = audit(Ok(&pack), &run).expect("the audit");
        assert!(scanned.passed, "{:?}", scanned.lines);
        assert!(scanned.lines[0].starts_with("Audit: 0 transcript lines"));
        assert!(
            scanned
                .lines
                .iter()
                .any(|l| l.contains("the window was not scanned"))
        );
        let unscanned = audit(Err("no pack".into()), &run).expect("the audit");
        assert!(!unscanned.passed);
        assert_eq!(
            unscanned.lines.last().map(String::as_str),
            Some("Leak scan not run: no pack")
        );
        let _ = fs::remove_dir_all(&run);
    }
}
