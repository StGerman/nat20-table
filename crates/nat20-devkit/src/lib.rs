//! The developer's commands over the Rust table's runs (`nat20-dev`, CON-55): what `nat20-audit`,
//! `nat20-digest` and the npm scripts around them did for TS runs, for a run folder the table
//! wrote (`transcript.jsonl`, `session-log.jsonl`, `inputs.jsonl`, `engine-log.jsonl`, `run.json`).
//! Nothing here plays: the table plays, this reads what it wrote.

pub mod check;
pub mod play;
pub mod runs;
pub mod seat;

use std::fs;
use std::path::{Path, PathBuf};

use nat20_api_server::paths::pregens_dir;
use nat20_duel::{
    digest::{digest_run, pack_party},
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
/// Mac read elsewhere).
pub fn pack_of(run: &Path, pack: Option<&Path>, repo: &Path) -> Result<PathBuf, String> {
    if let Some(pack) = pack {
        return Ok(pack.to_path_buf());
    }
    let record: Value =
        serde_json::from_str(&read(run, "run.json")?).map_err(|e| format!("run.json: {e}"))?;
    let named = record["settings"]["pack"]["value"]
        .as_str()
        .ok_or("run.json names no pack: give --pack")?;
    let named = PathBuf::from(named);
    if named.is_dir() {
        return Ok(named);
    }
    let here = named
        .file_name()
        .map(|name| repo.join("scenarios").join(name))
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
/// not know, the seat wire included when the run had a window.
pub fn audit(pack: &Path, run: &Path) -> Result<Outcome, String> {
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
    let secrets = Secrets::of_pack(pack)?;
    let scan = scan_inputs(&read(run, "inputs.jsonl")?, &secrets)?;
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
    let mut passed = audit.passed() && scan.passed();
    // A run played with a window: everything the window was sent, scanned the same way.
    if run.join("seat-wire.jsonl").exists() {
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
    Ok(Outcome { lines, passed })
}

/// Dina's digest: replays the run's engine log on the pack and writes, for each Narrator line,
/// the engine's state when it was said, to [`DIGEST`]. Fails when the replay diverged (the digest
/// is written all the same, up to where it did).
pub fn digest(pack: &Path, run: &Path) -> Result<Outcome, String> {
    let transcript = read_transcript(&read(run, "transcript.jsonl")?)?;
    let party = pack_party(pack, &pregens_dir())?;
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
            Ok(repo().join("scenarios/the_silent_mill"))
        );
        assert_eq!(
            pack_of(&run, Some(Path::new("/elsewhere")), &repo()),
            Ok(PathBuf::from("/elsewhere"))
        );
        write(json!({"settings": {}}));
        assert!(pack_of(&run, None, &repo()).is_err());
        let _ = fs::remove_dir_all(&run);
    }
}
