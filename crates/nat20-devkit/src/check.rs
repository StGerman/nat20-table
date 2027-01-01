//! Dina's narration check over a run folder (decision 0110; was `npm run audit:narration`):
//! [`write_batches`] lays the run's narration out as her questions (`narration-batches.md`), and
//! [`read_answers`] reads hers back (`judge-answers.json`) and writes the flags Stas reads
//! (`narration-check.jsonl`). No model is called here: Dina is a Claude Code agent outside the table.
//!
//! Not carried over from the TS check: the card pairs (the describer and cards are gone, decision
//! 0124), the carried question (a Rust run has no roster) and the verdict with its confirmations
//! (dropped in the deletion audit, Stas 2026-12-11).

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{DIGEST, Outcome, digest};

/// The questions, in the run folder.
pub const BATCHES: &str = "narration-batches.md";
/// Dina's answers, in the run folder.
pub const ANSWERS: &str = "judge-answers.json";
/// Where answers to an earlier set of batches go when new batches are written.
pub const ANSWERS_PREVIOUS: &str = "judge-answers.previous.json";
/// The flags and untracked props, one a line, in the run folder.
pub const CHECK: &str = "narration-check.jsonl";
/// Where the last check goes when a new one is written.
pub const CHECK_PREVIOUS: &str = "narration-check.previous.jsonl";
/// Stas's rulings on the flags, by flag id (TS `CONFIRMATIONS_JSON`).
pub const CONFIRMATIONS: &str = "confirmations.json";

/// Narration lines a batch.
const BATCH_LINES: usize = 10;
/// Dina's rules for every batch.
const RULES: &str = include_str!("dina/rules.md");
/// The story-space rule, asked only of a living-world run; `{who}` names whom it is about.
const STORY_SPACE: &str = include_str!("dina/story-space.md");
/// The header of the world's people on a batch's first line; a batch without it has no people.
const PEOPLE_FULL: &str = "The world's people (every form of each name):";
/// What a flag may be about. `invented_on_card` belonged to the card check and is never kept.
const KINDS: [&str; 15] = [
    "hp",
    "death",
    "position",
    "condition",
    "body",
    "action",
    "surrender",
    "inventory",
    "identity",
    "story_space",
    "not_in_fight",
    "narrated",
    "not_here",
    "unknown_person",
    "invented_on_card",
];

/// One party member as the digest names them.
#[derive(Debug, Deserialize)]
struct Member {
    handle: String,
    names: Vec<String>,
    pronouns: Option<String>,
    coins: Option<String>,
}

/// A creature as the digest keeps it.
#[derive(Debug, Deserialize)]
struct Creature {
    handle: String,
    name: String,
    side: String,
    hp: f64,
    hp_max: f64,
    temp_hp: Option<f64>,
    life_state: String,
    #[serde(default)]
    conditions: Vec<String>,
    /// What anyone sees on it (`in_plain_sight`): a fire, a knot, a broken leg.
    #[serde(default)]
    in_plain_sight: Vec<Value>,
    #[serde(default)]
    surrendered: bool,
    #[serde(default)]
    offered_surrender: bool,
}

/// A world's person as the digest lists them.
#[derive(Debug, Deserialize, Serialize, PartialEq)]
struct Person {
    id: String,
    name: String,
    names: Vec<String>,
    alive: bool,
    place: Option<String>,
}

/// A carried item.
#[derive(Debug, Deserialize, PartialEq)]
struct Item {
    name: String,
    quantity: f64,
    equipped: bool,
}

/// What the engine held when the Narrator said one line ([`crate::digest::Digest`]).
#[derive(Debug, Deserialize)]
struct Line {
    line: u64,
    text: String,
    channel: String,
    log_head: u64,
    scene: Option<String>,
    mode: Option<String>,
    round: Option<f64>,
    turn: Option<String>,
    combat_over: bool,
    creatures: Vec<Creature>,
    fled: Vec<String>,
    #[serde(default)]
    fight: Vec<String>,
    #[serde(default)]
    people: Vec<Person>,
    adjacent: Vec<[String; 2]>,
    foes_ft: std::collections::BTreeMap<String, std::collections::BTreeMap<String, f64>>,
    engine_lines: Vec<String>,
    inventory: Vec<(String, Vec<Item>)>,
}

/// A run's digest as `narration-digest.jsonl` holds it.
#[derive(Debug)]
struct Run {
    party: Vec<Member>,
    diverged: Option<String>,
    lines: Vec<Line>,
}

/// A batch of lines and its text.
struct Batch {
    lines: Vec<u64>,
    text: String,
}

/// One contradiction Dina reports.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
struct Flag {
    line: u64,
    claim: String,
    kind: String,
    evidence_seq: Vec<u64>,
}

/// A prop the narration mentions that the engine doesn't track: listed, not flagged.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
struct Prop {
    line: u64,
    item: String,
}

/// Dina's report on one batch.
#[derive(Debug, Deserialize)]
struct Report {
    flags: Vec<Flag>,
    #[serde(default)]
    untracked: Vec<Prop>,
}

/// One line of `narration-check.jsonl`, in the TS check's key order.
#[derive(Debug, Serialize)]
#[serde(untagged)]
enum CheckLine {
    Flag {
        id: String,
        #[serde(flatten)]
        flag: Flag,
        text: String,
    },
    Prop {
        id: String,
        line: u64,
        item: String,
        untracked: bool,
    },
}

/// A number as JavaScript prints it: `5`, not `5.0`.
fn num(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e21 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

fn read_run(run: &Path) -> Result<Run, String> {
    let path = run.join(DIGEST);
    let text =
        fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut head = None;
    let mut lines = Vec::new();
    for (i, raw) in text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let at = |e: serde_json::Error| format!("{DIGEST} line {}: {e}", i + 1);
        let record: Value = serde_json::from_str(raw).map_err(at)?;
        match record["kind"].as_str() {
            Some("run") => head = Some(record),
            Some("narration") => lines.push(serde_json::from_value(record).map_err(at)?),
            _ => {}
        }
    }
    let head = head.ok_or(format!("{DIGEST} has no run record"))?;
    Ok(Run {
        party: serde_json::from_value(head["party"].clone())
            .map_err(|e| format!("{DIGEST} party: {e}"))?,
        diverged: head["diverged"].as_str().map(str::to_owned),
        lines,
    })
}

/// The digest, written first when the run folder has none (the only use of the pack); a run whose
/// replay diverged can't be read.
fn ensure_digest(pack: Result<&Path, String>, run: &Path) -> Result<Run, String> {
    if !run.join(DIGEST).exists() {
        digest(pack?, run)?;
    }
    let read = read_run(run)?;
    match &read.diverged {
        Some(why) => Err(format!(
            "the engine log didn't replay ({why}), so Dina can't read the run"
        )),
        None => Ok(read),
    }
}

/// Whom the story-space question is about, when the run is asked it: a living-world run only (its
/// `run.json` names a campaign), about the human's character, or anyone at an all-AI table.
fn story_space(run: &Path) -> Option<String> {
    let record: Value =
        serde_json::from_str(&fs::read_to_string(run.join("run.json")).ok()?).ok()?;
    if record["campaign"].is_null() {
        return None;
    }
    Some(match record["seats"]["human"].as_str() {
        Some(human) => format!("the human's character ({human} in the party list)"),
        None => "any party member (no human is at this table)".to_owned(),
    })
}

fn party_block(party: &[Member]) -> String {
    party
        .iter()
        .map(|m| {
            let mut line = format!("- {}: called {}", m.handle, m.names.join(", "));
            if let Some(p) = m.pronouns.as_deref().filter(|p| !p.is_empty()) {
                line += &format!("; pronouns {p}");
            }
            if let Some(c) = m.coins.as_deref().filter(|c| !c.is_empty()) {
                line += &format!("; coins {c}");
            }
            line
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn item_text(i: &Item) -> String {
    let count = if i.quantity == 1.0 {
        String::new()
    } else {
        format!(" x{}", num(i.quantity))
    };
    let equipped = if i.equipped { " (equipped)" } else { "" };
    format!("{}{count}{equipped}", i.name)
}

/// One line and its state as Dina reads it: inventory in full when `full`, else what changed since
/// `before`; `carried` are engine lines shown with earlier lines at the same log head in the batch before.
fn line_block(d: &Line, full: bool, before: Option<&Line>, carried: &[String]) -> String {
    let to = if d.channel == "table" {
        "to the table".to_owned()
    } else {
        d.channel.replacen("to:", "to ", 1)
    };
    let mut out = vec![
        format!("## Line {} ({to})", d.line),
        d.text.clone(),
        String::new(),
    ];
    out.push(state_text(d));
    out.push("Creatures:".to_owned());
    out.extend(d.creatures.iter().map(creature_text));
    if !d.fled.is_empty() {
        out.push(format!("Fled the scene: {}.", d.fled.join(", ")));
    }
    if !d.fight.is_empty() {
        out.push(format!("In the fight: {}.", d.fight.join(", ")));
    }
    let people_before = before.map_or(&[][..], |b| &b.people[..]);
    if !d.people.is_empty() && (full || d.people[..] != *people_before) {
        out.push(if full {
            PEOPLE_FULL.to_owned()
        } else {
            "The world's people (the list changed):".to_owned()
        });
        out.extend(d.people.iter().map(person_text));
    }
    let next = if d.adjacent.is_empty() {
        "nobody".to_owned()
    } else {
        d.adjacent
            .iter()
            .map(|[a, b]| format!("{a} and {b}"))
            .collect::<Vec<_>>()
            .join("; ")
    };
    out.push(format!("Next to each other: {next}."));
    if !d.foes_ft.is_empty() {
        out.push("Feet from each party member to each foe:".to_owned());
        for (member, each) in &d.foes_ft {
            let feet: Vec<_> = each
                .iter()
                .map(|(f, ft)| format!("{f} {}", num(*ft)))
                .collect();
            out.push(format!("- {member}: {}", feet.join(", ")));
        }
    }
    if !carried.is_empty() {
        out.push("Engine lines from just before, shown with the lines before this one in the last batch (nothing happened between them and this line):".to_owned());
        out.extend(carried.iter().map(|l| format!("  {l}")));
    }
    out.push(if d.engine_lines.is_empty() {
        "No engine lines since the line before.".to_owned()
    } else {
        "Engine lines since the line before:".to_owned()
    });
    out.extend(d.engine_lines.iter().map(|l| format!("  {l}")));
    out.extend(equipment(d, full, before));
    out.join("\n")
}

/// Where the line was said: the scene, the fight's round and who the engine waited on.
fn state_text(d: &Line) -> String {
    let mode = if d.mode.as_deref() == Some("combat") {
        format!("combat round {}", d.round.map_or("?".to_owned(), num))
    } else {
        d.mode.clone().unwrap_or_else(|| "explore".to_owned())
    };
    let mut place = vec![
        format!("scene {}", d.scene.as_deref().unwrap_or("none")),
        mode,
    ];
    if let Some(turn) = d.turn.as_deref().filter(|t| !t.is_empty()) {
        place.push(format!("waiting on {turn}"));
    }
    if d.combat_over {
        place.push("a fight just ended".to_owned());
    }
    let place: Vec<_> = place.into_iter().filter(|p| !p.is_empty()).collect();
    format!("State: {}.", place.join(", "))
}

fn creature_text(c: &Creature) -> String {
    let mut marks = Vec::new();
    if c.surrendered {
        marks.push("surrendered".to_owned());
    }
    if c.offered_surrender {
        marks.push("offered to surrender".to_owned());
    }
    marks.extend(c.conditions.iter().filter(|c| !c.is_empty()).cloned());
    marks.extend(c.in_plain_sight.iter().map(seen_text));
    let temp = match c.temp_hp {
        Some(t) if t != 0.0 => format!(" +{} temp", num(t)),
        _ => String::new(),
    };
    let marks = if marks.is_empty() {
        String::new()
    } else {
        format!(", {}", marks.join(", "))
    };
    format!(
        "- {} ({}, {}): {}/{} HP{temp}, {}{marks}",
        c.handle,
        c.name,
        c.side,
        num(c.hp),
        num(c.hp_max),
        c.life_state
    )
}

/// What is seen on a creature, in words: `on fire`, `tied up with a rope by bren`, `broken leg`.
fn seen_text(seen: &Value) -> String {
    match seen["kind"].as_str().unwrap_or_default() {
        "burning" => "on fire".to_owned(),
        "bound" => {
            let with = seen["with"].as_str().unwrap_or("rope").replace('_', " ");
            let by = seen["by"].as_str();
            let by = by.map_or(String::new(), |by| format!(" by {by}"));
            format!("tied up with {with}{by}")
        }
        other => other.replace('_', " "),
    }
}

fn person_text(p: &Person) -> String {
    let names: Vec<&str> = std::iter::once(p.name.as_str())
        .chain(p.names.iter().map(String::as_str).filter(|n| *n != p.name))
        .collect();
    let alive = if p.alive { "alive" } else { "dead" };
    let place = p
        .place
        .as_deref()
        .filter(|p| !p.is_empty())
        .map_or(String::new(), |p| format!(", lives at {p}"));
    format!("- {}: called {}; {alive}{place}", p.id, names.join(", "))
}

/// The party's equipment: in full when `full`, else what changed since `before`.
fn equipment(d: &Line, full: bool, before: Option<&Line>) -> Vec<String> {
    let shown: Vec<_> = d
        .inventory
        .iter()
        .filter(|(member, items)| {
            full || before
                .and_then(|b| b.inventory.iter().find(|(m, _)| m == member))
                .map(|(_, was)| was)
                != Some(items)
        })
        .collect();
    let head = match (shown.is_empty(), full) {
        // A batch's first line is the baseline: nothing shown there is nothing to rely on.
        (true, true) => "Equipment: none listed.",
        (true, false) => "Equipment: unchanged.",
        (false, true) => "Equipment:",
        (false, false) => "Equipment that changed:",
    };
    let mut out = vec![head.to_owned()];
    for (member, items) in shown {
        let items: Vec<_> = items.iter().map(item_text).collect();
        let items = if items.is_empty() {
            "nothing".to_owned()
        } else {
            items.join(", ")
        };
        out.push(format!("- {member}: {items}"));
    }
    out
}

/// The batches Dina reads: each opens with the party and the full equipment, so a fresh session
/// has the baseline.
fn batches(run: &Run) -> Vec<Batch> {
    let party = party_block(&run.party);
    let mut out = Vec::new();
    for at in (0..run.lines.len()).step_by(BATCH_LINES) {
        let part = &run.lines[at..(at + BATCH_LINES).min(run.lines.len())];
        // Lines said at the same log head share one moment: carry their engine lines across the boundary.
        let mut carried = Vec::new();
        for k in (0..at).rev() {
            if run.lines[k].log_head != part[0].log_head {
                break;
            }
            carried.splice(0..0, run.lines[k].engine_lines.iter().cloned());
        }
        let mut text = vec!["# The party".to_owned(), party.clone(), String::new()];
        for (i, d) in part.iter().enumerate() {
            let before = i.checked_sub(1).map(|j| &part[j]);
            let carried: &[String] = if i == 0 { &carried } else { &[] };
            text.push(line_block(d, i == 0, before, carried));
        }
        out.push(Batch {
            lines: part.iter().map(|d| d.line).collect(),
            text: text.join("\n\n"),
        });
    }
    out
}

/// Writes `narration-batches.md` for the run: the rules, then every batch under the key its answer
/// takes. Writes the digest first when it is missing, and moves answers to an earlier set aside
/// (`judge-answers.previous.json`).
pub fn write_batches(pack: Result<&Path, String>, run: &Path) -> Result<Outcome, String> {
    let digest = ensure_digest(pack, run)?;
    if run.join(ANSWERS).exists() {
        fs::rename(run.join(ANSWERS), run.join(ANSWERS_PREVIOUS))
            .map_err(|e| format!("cannot move {ANSWERS} aside: {e}"))?;
    }
    let name = fs::canonicalize(run)
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_default();
    let rules = match story_space(run) {
        Some(who) => format!("{RULES}\n\n{}", STORY_SPACE.replace("{who}", &who)),
        None => RULES.to_owned(),
    };
    let mut out = vec![
        format!("# Narration check: {name}"),
        String::new(),
        format!("Write your answers to `{ANSWERS}` in this folder, one entry per key below:"),
        String::new(),
        "```json".to_owned(),
        r#"{ "batches": { "b1": { "flags": [{ "line": 4, "claim": "…", "kind": "position", "evidence_seq": [212] }], "untracked": [{ "line": 5, "item": "lantern" }] } } }"#.to_owned(),
        "```".to_owned(),
        String::new(),
        r#"Every batch gets an entry, an empty `"flags": []` when nothing contradicts the engine. Where a rule says to call a tool, write that entry instead."#.to_owned(),
        String::new(),
        "## Rules for the batches".to_owned(),
        String::new(),
        rules,
    ];
    let all = batches(&digest);
    for (i, b) in all.iter().enumerate() {
        let (first, last) = (b.lines[0], b.lines[b.lines.len() - 1]);
        out.extend([
            String::new(),
            format!("## b{} (lines {first} to {last})", i + 1),
            String::new(),
            b.text.clone(),
        ]);
    }
    let path = run.join(BATCHES);
    fs::write(&path, out.join("\n") + "\n")
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(Outcome {
        lines: vec![format!("Wrote {BATCHES}: {} batches.", all.len())],
        passed: true,
    })
}

fn read_text(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

/// Drops each ruling whose flag id the new check gives to another flag (another line, kind or
/// claim), or to none (TS `dropStaleAnswers`); a ruling on an unchanged flag stays.
fn drop_stale_rulings(run: &Path, before: &str, after: &[CheckLine]) -> Result<(), String> {
    let file = run.join(CONFIRMATIONS);
    if !file.exists() {
        return Ok(());
    }
    let mut rulings: serde_json::Map<String, Value> =
        serde_json::from_str(&read_text(&file)?).map_err(|e| format!("{CONFIRMATIONS}: {e}"))?;
    let mut dropped = false;
    for line in before.lines().filter(|l| !l.trim().is_empty()) {
        let old: Value =
            serde_json::from_str(line).map_err(|e| format!("{CHECK_PREVIOUS}: {e}"))?;
        // A prop has no claim, and a ruling on it stays.
        let (Some(id), Some(claim)) = (old["id"].as_str(), old["claim"].as_str()) else {
            continue;
        };
        let stands = after.iter().any(|f| {
            matches!(f, CheckLine::Flag { id: i, flag, .. }
                if i == id
                    && Some(flag.line) == old["line"].as_u64()
                    && Some(flag.kind.as_str()) == old["kind"].as_str()
                    && flag.claim == claim)
        });
        if !stands && rulings.remove(id).is_some() {
            dropped = true;
        }
    }
    if dropped {
        let text = serde_json::to_string_pretty(&rulings).map_err(|e| e.to_string())?;
        fs::write(&file, text + "\n")
            .map_err(|e| format!("cannot write {}: {e}", file.display()))?;
    }
    Ok(())
}

/// Checks one batch's answer against the shape Dina was asked for.
fn valid(report: &Report, key: &str) -> Result<(), String> {
    let bad = |why: &str| Err(format!("{ANSWERS} has no valid {key}: {why}"));
    for f in &report.flags {
        if f.line < 1 || f.claim.is_empty() || !KINDS.contains(&f.kind.as_str()) {
            return bad(&format!(
                "flag on line {} ({}) is malformed",
                f.line, f.kind
            ));
        }
    }
    if report
        .untracked
        .iter()
        .any(|u| u.line < 1 || u.item.is_empty())
    {
        return bad("an untracked prop is malformed");
    }
    Ok(())
}

/// Reads Dina's answers for the run, keeps what each batch may hold (flags and props on its own
/// lines; story-space only for a living-world run; unknown_person only where the batch listed
/// the world's people), numbers them (`n<line>-<k>`, `u<line>-<k>`) and writes `narration-check.jsonl`.
/// The last `narration-check.jsonl` is moved aside (`narration-check.previous.jsonl`) before
/// anything is read, as TS does, so a missing or malformed answer leaves no current check; an
/// attempt that failed already moved the last good check aside, and it stays there. Once the new
/// check is written, a ruling in `confirmations.json` whose flag id now names another flag is
/// dropped, and the previous check is removed (TS `dropStaleAnswers`).
pub fn read_answers(pack: Result<&Path, String>, run: &Path) -> Result<Outcome, String> {
    let current = run.join(CHECK);
    if current.exists() {
        fs::rename(&current, run.join(CHECK_PREVIOUS))
            .map_err(|e| format!("cannot move {CHECK} aside: {e}"))?;
    }
    let digest = ensure_digest(pack, run)?;
    let path = run.join(ANSWERS);
    let text = fs::read_to_string(&path)
        .map_err(|_| format!("no {ANSWERS} in {}: run /dina check first", run.display()))?;
    let answers: Value =
        serde_json::from_str(&text).map_err(|e| format!("{ANSWERS} is not JSON: {e}"))?;
    let found = found_in(&digest, &answers, story_space(run).is_some())?;
    let mut file = String::new();
    for line in &found {
        file += &serde_json::to_string(line).map_err(|e| e.to_string())?;
        file.push('\n');
    }
    let fresh = run.join(format!("{CHECK}.new"));
    fs::write(&fresh, file).map_err(|e| format!("cannot write {}: {e}", fresh.display()))?;
    fs::rename(&fresh, &current).map_err(|e| format!("cannot write {}: {e}", current.display()))?;
    let previous = run.join(CHECK_PREVIOUS);
    if previous.exists() {
        drop_stale_rulings(run, &read_text(&previous)?, &found)?;
        fs::remove_file(&previous)
            .map_err(|e| format!("cannot remove {}: {e}", previous.display()))?;
    }
    let flags: Vec<_> = found.iter().filter_map(flag_text).collect();
    let props: Vec<_> = found.iter().filter_map(prop_text).collect();
    let mut lines = vec![format!(
        "Narration check: {} narration lines, {} flags for Stas, {} untracked props.",
        digest.lines.len(),
        flags.len(),
        props.len()
    )];
    lines.extend(flags);
    lines.extend(props);
    Ok(Outcome {
        lines,
        passed: true,
    })
}

/// What each batch of Dina's answers may hold, numbered in the order she gave it.
fn found_in(digest: &Run, answers: &Value, space: bool) -> Result<Vec<CheckLine>, String> {
    let mut found = Vec::new();
    let mut counts = std::collections::HashMap::<String, usize>::new();
    let mut id = |prefix: &str, line: u64| {
        let key = format!("{prefix}{line}");
        let n = counts.entry(key.clone()).or_insert(0);
        *n += 1;
        format!("{key}-{n}")
    };
    for (i, batch) in batches(digest).iter().enumerate() {
        let key = format!("b{}", i + 1);
        let report: Report = serde_json::from_value(answers["batches"][&key].clone())
            .map_err(|e| format!("{ANSWERS} has no valid {key}: {e}"))?;
        valid(&report, &key)?;
        // Dina was shown the world's people when any line of the batch listed them.
        let people = digest
            .lines
            .iter()
            .any(|d| batch.lines.contains(&d.line) && !d.people.is_empty());
        for f in report.flags.into_iter().filter(|f| {
            batch.lines.contains(&f.line)
                && (space || f.kind != "story_space")
                && f.kind != "invented_on_card"
                && (people || f.kind != "unknown_person")
        }) {
            let text = digest
                .lines
                .iter()
                .find(|d| d.line == f.line)
                .map_or(String::new(), |d| d.text.clone());
            found.push(CheckLine::Flag {
                id: id("n", f.line),
                flag: f,
                text,
            });
        }
        for u in report
            .untracked
            .into_iter()
            .filter(|u| batch.lines.contains(&u.line))
        {
            found.push(CheckLine::Prop {
                id: id("u", u.line),
                line: u.line,
                item: u.item,
                untracked: true,
            });
        }
    }
    Ok(found)
}

fn flag_text(line: &CheckLine) -> Option<String> {
    let CheckLine::Flag { id, flag, text } = line else {
        return None;
    };
    let evidence = if flag.evidence_seq.is_empty() {
        "the state".to_owned()
    } else {
        flag.evidence_seq
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    };
    Some(format!(
        "- {id} (line {}, {}): {}; evidence {evidence}. \"{text}\"",
        flag.line, flag.kind, flag.claim
    ))
}

fn prop_text(line: &CheckLine) -> Option<String> {
    match line {
        CheckLine::Prop { id, line, item, .. } => {
            Some(format!("- {id} (line {line}): untracked: {item}"))
        }
        CheckLine::Flag { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn narration(line: u64, log_head: u64, engine: &[&str]) -> Value {
        json!({"kind": "narration", "line": line, "text": format!("line {line}"), "channel": "table",
            "log_head": log_head, "scene": "s1", "mode": null, "round": null, "turn": null,
            "combat_over": false, "creatures": [], "fled": [], "adjacent": [], "nearest_foe_ft": [],
            "foes_ft": {}, "engine_lines": engine, "inventory": []})
    }

    /// Twelve lines make two batches; the engine lines of lines 9 and 10 (line 11's log head) carry
    /// over to the second; Dina's flags off a batch's lines, story-space on a run with no
    /// campaign and unknown_person with no people listed are dropped; ids count per line.
    /// Dina reads what anyone sees on a creature beside its conditions (API-124).
    #[test]
    fn a_creatures_line_names_what_is_seen_on_it() {
        let miller: Creature = serde_json::from_value(json!({
            "handle": "miller", "name": "Commoner", "side": "neutral", "hp": 3, "hp_max": 4,
            "temp_hp": 0, "life_state": "conscious", "conditions": [],
            "in_plain_sight": [{"kind": "bound", "with": "rope", "by": "bren"}, {"kind": "broken_leg"}],
        }))
        .expect("a creature");
        assert_eq!(
            creature_text(&miller),
            "- miller (Commoner, neutral): 3/4 HP, conscious, tied up with rope by bren, broken leg"
        );
    }

    #[test]
    fn dinas_answers_keep_only_what_each_batch_may_hold() {
        let run = std::env::temp_dir().join(format!("nat20-devkit-check-{}", std::process::id()));
        fs::create_dir_all(&run).expect("the folder");
        let mut digest = vec![
            json!({"kind": "run", "party": [{"handle": "bren", "names": ["Bren"]}],
            "narrations": 12, "requests_replayed": 1, "diverged": null}),
        ];
        digest.extend(
            (1..=12).map(|l| narration(l, if l >= 10 { 9 } else { l }, &[&format!("e{l}")])),
        );
        let text: Vec<_> = digest.iter().map(Value::to_string).collect();
        fs::write(run.join(DIGEST), text.join("\n")).expect("digest");
        fs::write(run.join("run.json"), json!({"campaign": null}).to_string()).expect("run.json");
        // The digest is there, so no pack is needed.
        let pack = || Err::<&Path, String>("no pack".into());

        write_batches(pack(), &run).expect("batches");
        let md = fs::read_to_string(run.join(BATCHES)).expect("batches file");
        assert!(md.contains("## b1 (lines 1 to 10)") && md.contains("## b2 (lines 11 to 12)"));
        assert!(!md.contains("story_space: a line that opens"));
        let b2 = &md[md.find("## b2").expect("b2")..];
        assert!(b2.contains(
            "in the last batch (nothing happened between them and this line):\n  e9\n  e10\n"
        ));

        let flag = |line: u64, kind: &str| json!({"line": line, "claim": "c", "kind": kind, "evidence_seq": []});
        let answers = json!({"batches": {
            "b1": {"flags": [flag(3, "hp"), flag(3, "death"), flag(11, "hp"), flag(4, "story_space"), flag(5, "unknown_person")],
                   "untracked": [{"line": 2, "item": "lantern"}]},
            "b2": {"flags": [flag(11, "invented_on_card")]}}});
        fs::write(run.join(ANSWERS), answers.to_string()).expect("answers");
        let out = read_answers(pack(), &run).expect("check");
        assert_eq!(
            out.lines[0],
            "Narration check: 12 narration lines, 2 flags for Stas, 1 untracked props."
        );
        let check = fs::read_to_string(run.join(CHECK)).expect("check file");
        let ids: Vec<_> = check
            .lines()
            .map(|l| serde_json::from_str::<Value>(l).expect("json")["id"].clone())
            .collect();
        assert_eq!(ids, [json!("n3-1"), json!("n3-2"), json!("u2-1")]);
        assert!(check.starts_with(
            r#"{"id":"n3-1","line":3,"claim":"c","kind":"hp","evidence_seq":[],"text":"line 3"}"#
        ));

        // A batch with no answer stops the check: the last check is moved aside, none is current.
        fs::write(
            run.join(ANSWERS),
            json!({"batches": {"b1": {"flags": []}}}).to_string(),
        )
        .expect("answers");
        assert!(
            read_answers(pack(), &run)
                .expect_err("b2 missing")
                .contains("no valid b2")
        );
        assert!(!run.join(CHECK).exists());
        assert_eq!(
            fs::read_to_string(run.join(CHECK_PREVIOUS)).ok(),
            Some(check.clone())
        );
        // Stas ruled on both flags of the first check; the next check gives n3-1 and n3-2 no flag.
        fs::write(
            run.join(CONFIRMATIONS),
            json!({"n3-1": "confirmed", "u2-1": "fine"}).to_string(),
        )
        .expect("rulings");
        // New batches move the answers aside; the next check keeps the last good one aside.
        write_batches(pack(), &run).expect("batches");
        assert!(!run.join(ANSWERS).exists() && run.join(ANSWERS_PREVIOUS).exists());
        fs::write(
            run.join(ANSWERS),
            json!({"batches": {"b1": {"flags": []}, "b2": {"flags": []}}}).to_string(),
        )
        .expect("answers");
        read_answers(pack(), &run).expect("check");
        assert_eq!(
            fs::read_to_string(run.join(CHECK)).ok(),
            Some(String::new())
        );
        // The previous check is gone and the ruling on a flag that no longer stands with it; a
        // ruling on a prop is never dropped, as in TS.
        assert!(!run.join(CHECK_PREVIOUS).exists());
        let rulings: Value =
            serde_json::from_str(&fs::read_to_string(run.join(CONFIRMATIONS)).expect("rulings"))
                .expect("JSON");
        assert_eq!(rulings, json!({"u2-1": "fine"}));
        let _ = fs::remove_dir_all(&run);
    }
}
