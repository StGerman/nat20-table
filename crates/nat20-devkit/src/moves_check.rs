//! Dina's reading of the suggester, scene by scene (AGT-181, decision 0165): [`write_scenes`] lays
//! the finished scenes she has not read yet out as her questions (`suggestion-scenes.md`), and
//! [`read_answers`] takes hers (`suggestion-answers.json`) and writes one line a scene
//! (`suggestion-check.jsonl`). No model is called here: Dina is a Claude Code agent outside the
//! table, and it only reads the run folder, so a scene can be read while the next one is played.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use nat20_table::suggest::{Parts, REMEMBERED, ROWS, parts};
use nat20_table::transcript::TranscriptRecord;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Outcome;
use crate::suggestions::{Asked, Question, Sent, offered_lines, read, sent, sent_line};

/// The scenes to read, in the run folder.
pub const SCENES: &str = "suggestion-scenes.md";
/// Dina's answers, in the run folder: she adds each scene to those she read before.
pub const ANSWERS: &str = "suggestion-answers.json";
/// What she found, one line a scene, in the run folder.
pub const CHECK: &str = "suggestion-check.jsonl";

/// Dina's rules for every scene.
const RULES: &str = include_str!("dina/moves.md");
/// What a flag on a row may be about.
const ROW_KINDS: [&str; 7] = [
    "absent", "unheard", "past", "repeat", "decides", "unasked", "rules",
];
/// What a flag on a whole question may be about.
const QUESTION_KINDS: [&str; 2] = ["missed", "silence"];

/// One thing wrong with what was offered.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Flag {
    /// The question.
    pub ask: String,
    /// The row, from 1; none when the flag is on the whole question.
    pub row: Option<u32>,
    /// What about.
    pub kind: String,
    /// Dina's words for it.
    pub claim: String,
}

/// What the player did in words of their own, against the rows of that question.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Own {
    /// The question.
    pub ask: String,
    /// The row that offered the same move, from 1; none when no row did, or none was offered.
    pub row: Option<u32>,
    /// The move they made, in a few words of Dina's.
    pub went_for: String,
}

/// Dina's answer on one scene.
#[derive(Debug, Clone, Deserialize)]
struct Report {
    flags: Vec<Flag>,
    own: Vec<Own>,
    note: String,
}

/// A line of [`CHECK`]: one scene as Dina read it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct SceneCheck {
    /// The scene and its first question, `s1@a1`.
    pub scene: String,
    /// Which text of the prompt wrote its rows.
    pub prompt: String,
    /// The model that wrote them.
    pub model: String,
    /// How hard it thought.
    pub effort: String,
    /// How many questions it had.
    pub questions: usize,
    /// How many of them were offered rows.
    pub offered: usize,
    /// How many were answered with a row, as it was offered or changed.
    pub taken: usize,
    /// How many were answered in the player's own words.
    pub own_words: usize,
    /// How many of those had no rows to compare with.
    pub own_unoffered: usize,
    /// Each answer in the player's own words, against the rows.
    pub own: Vec<Own>,
    /// What she flagged.
    pub flags: Vec<Flag>,
    /// What the scene says about how the suggester works.
    pub note: String,
}

/// The questions of one scene, from the first to the last before another scene.
struct Scene<'a> {
    key: String,
    /// Where it begins among the run's questions.
    from: usize,
    questions: &'a [Question],
}

/// The scenes that are over: each stretch of questions in one scene, the last one only once the
/// table has moved on to another scene or the run has ended.
fn finished<'a>(run: &Path, asked: &'a Asked) -> Vec<Scene<'a>> {
    let mut scenes = Vec::new();
    let mut from = 0;
    for questions in asked
        .questions
        .chunk_by(|a, b| a.record.scene == b.record.scene)
    {
        let first = &questions[0].record;
        let name = first.scene.as_deref().unwrap_or("no scene");
        scenes.push(Scene {
            key: format!("{name}@{}", first.ask),
            from,
            questions,
        });
        from += questions.len();
    }
    let last = asked.questions.last().map(|q| q.record.scene.as_deref());
    if last.is_some_and(|last| !ended(run) && !left(run, last)) {
        scenes.pop();
    }
    scenes
}

/// Whether the table is in another scene than `scene` by now. A fight asks the suggester nothing,
/// so the transcript says it and not the next question. Its last line may be half written.
fn left(run: &Path, scene: Option<&str>) -> bool {
    let transcript = crate::read(run, "transcript.jsonl").unwrap_or_default();
    let records = transcript
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<TranscriptRecord>(line).ok());
    let mut entered = records.filter_map(|record| record.enters().map(String::from));
    entered.next().is_some_and(|now| Some(&*now) != scene)
}

/// Whether the run is over. One with no record of itself is a folder nobody plays in.
fn ended(run: &Path) -> bool {
    crate::read(run, "run.json")
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .is_none_or(|record| !record["ended_at"].is_null())
}

/// The answers Dina has given so far, by scene.
fn answers(run: &Path) -> Result<BTreeMap<String, Value>, String> {
    if !run.join(ANSWERS).exists() {
        return Ok(BTreeMap::new());
    }
    let mut answers: Value = serde_json::from_str(&crate::read(run, ANSWERS)?)
        .map_err(|e| format!("{ANSWERS} is not JSON: {e}"))?;
    serde_json::from_value(answers["scenes"].take())
        .map_err(|e| format!("{ANSWERS} has no \"scenes\": {e}"))
}

/// Writes [`SCENES`]: the rules, then every finished scene with no answer yet, under the key its
/// answer takes.
pub fn write_scenes(run: &Path) -> Result<Outcome, String> {
    let asked = read(run)?;
    let answered = answers(run)?;
    let mut scenes = finished(run, &asked);
    let finished = scenes.len();
    scenes.retain(|scene| !answered.contains_key(&scene.key));
    let mut out = vec![
        format!("# What the suggester offered: {}", asked.run),
        String::new(),
        format!("Write your answers to `{ANSWERS}` in this folder, one entry per scene below, and keep the entries that are there already:"),
        String::new(),
        "```json".into(),
        r#"{ "scenes": { "s1@a1": { "flags": [{ "ask": "a3", "row": 2, "kind": "absent", "claim": "…" }, { "ask": "a4", "row": null, "kind": "missed", "claim": "…" }], "own": [{ "ask": "a3", "row": null, "went_for": "…" }], "note": "…" } } }"#.into(),
        "```".into(),
        String::new(),
        r#"Every scene gets an entry with a note, an empty `"flags": []` when nothing is wrong, and one line in `"own"` for each question the player answered in own words, in their order."#.into(),
        String::new(),
        "## Rules".into(),
        String::new(),
        RULES.trim().into(),
    ];
    for scene in &scenes {
        out.push(String::new());
        out.extend(scene_lines(&asked, scene));
    }
    let path = run.join(SCENES);
    fs::write(&path, out.join("\n") + "\n")
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(Outcome {
        lines: vec![format!(
            "Wrote {SCENES}: {} scenes to read, {} read before.",
            scenes.len(),
            finished - scenes.len()
        )],
        passed: true,
    })
}

/// A scene as Dina reads it. What the suggester read again at each question is printed once.
fn scene_lines(asked: &Asked, scene: &Scene) -> Vec<String> {
    let mut lines = vec![format!("## {}", scene.key), String::new()];
    let before = new_rows_before(&asked.questions[..scene.from]);
    let mut last: Option<Parts> = None;
    for question in scene.questions {
        let now = question.message.as_deref().and_then(parts);
        if last.is_none()
            && let Some(now) = &now
        {
            lines.extend([now.who.trim().into(), String::new()]);
            if !before.is_empty() {
                lines.push("Rows offered at the last questions before this scene:".into());
                lines.extend(before.iter().map(|row| format!("- {row}")));
                lines.push(String::new());
            }
        }
        lines.push(format!("### {}", question.record.ask));
        match &now {
            Some(now) => lines.extend(moment_lines(now, last.as_ref())),
            None => lines.push(
                "(The same moment as before, or the run kept no copy of what was read.)".into(),
            ),
        }
        lines.extend(offered_lines(&question.record));
        lines.push(format!("Sent, {}", sent_line(&question.record)));
        lines.push(String::new());
        last = now.or(last);
    }
    lines
}

/// The rows of the last questions that got new ones, the oldest first. Rows shown again are left
/// out: nobody wrote them twice.
fn new_rows_before(questions: &[Question]) -> Vec<&String> {
    let new = questions.iter().filter(|q| q.record.rows_from.is_none());
    let rows: Vec<&Vec<String>> = new.filter_map(|q| q.record.rows.as_ref()).collect();
    let last = &rows[rows.len().saturating_sub(REMEMBERED)..];
    last.iter().copied().flatten().collect()
}

/// The sheet, what the character sees and the story lines, less what stood at the question before.
fn moment_lines(now: &Parts, before: Option<&Parts>) -> Vec<String> {
    let mut lines = Vec::new();
    if before.is_none_or(|before| before.sheet != now.sheet) {
        lines.push(format!("The character sheet:\n{}\n", now.sheet.trim()));
    }
    if before.is_none_or(|before| before.sees != now.sees) {
        lines.push(format!("The character sees:\n{}", now.sees.trim()));
    } else {
        lines.push("The character sees the same as before.".into());
    }
    let heard: Vec<&str> = now.story.lines().filter(|l| !l.trim().is_empty()).collect();
    let known: Vec<&str> = before.map_or(Vec::new(), |b| {
        b.story.lines().filter(|l| !l.trim().is_empty()).collect()
    });
    // The story is a window on the last lines: what it shares with the one before is its beginning.
    let shared = (0..=heard.len().min(known.len()))
        .rev()
        .find(|n| known.ends_with(&heard[..*n]))
        .unwrap_or(0);
    lines.push("The story since the question before:".into());
    lines.extend(heard[shared..].iter().map(|line| format!("> {line}")));
    if shared == heard.len() {
        lines.push("(nothing new)".into());
    }
    lines
}

/// Reads Dina's answers for every finished scene and writes [`CHECK`]. A scene without a valid
/// answer is named and nothing is written.
pub fn read_answers(run: &Path) -> Result<Outcome, String> {
    let asked = read(run)?;
    let mut answered = answers(run)?;
    let mut checks = Vec::new();
    for scene in finished(run, &asked) {
        let key = &scene.key;
        let answer = answered
            .remove(key)
            .ok_or_else(|| format!("{ANSWERS} has no {key}: run /dina moves first"))?;
        let report: Report = serde_json::from_value(answer)
            .map_err(|e| format!("{ANSWERS} has no valid {key}: {e}"))?;
        valid(&report, &scene)
            .and_then(|()| valid_own(&report, &scene))
            .map_err(|why| format!("{ANSWERS}, {key}: {why}"))?;
        let first = &scene.questions[0].record;
        checks.push(SceneCheck {
            scene: scene.key.clone(),
            prompt: first.prompt.clone(),
            model: first.model.clone(),
            effort: first.effort.clone(),
            questions: scene.questions.len(),
            offered: count(&scene, |q| q.record.rows.is_some()),
            taken: count(&scene, |q| {
                matches!(sent(&q.record), Sent::Offered(_) | Sent::Changed(_))
            }),
            own_words: count(&scene, |q| sent(&q.record) == Sent::Own),
            own_unoffered: count(&scene, |q| {
                sent(&q.record) == Sent::Own && q.record.rows.is_none()
            }),
            own: report.own,
            flags: report.flags,
            note: report.note,
        });
    }
    let mut file = String::new();
    for check in &checks {
        file += &serde_json::to_string(check).map_err(|e| e.to_string())?;
        file.push('\n');
    }
    let path = run.join(CHECK);
    fs::write(&path, file).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let mut lines = vec![format!("{}: {} scenes read.", asked.run, checks.len())];
    lines.extend(checks.iter().flat_map(|check| check_lines(check, &asked)));
    Ok(Outcome {
        lines,
        passed: true,
    })
}

fn count(scene: &Scene, holds: impl Fn(&&Question) -> bool) -> usize {
    scene.questions.iter().filter(holds).count()
}

/// A flag stands on a question of its scene, and one on a row on a row that was offered there.
/// A question that kept an earlier one's rows or silence takes none: the suggester wasn't asked.
fn valid(report: &Report, scene: &Scene) -> Result<(), String> {
    if report.note.trim().is_empty() {
        return Err("it has no note".into());
    }
    for flag in &report.flags {
        let at = format!("the flag at {} ({})", flag.ask, flag.kind);
        let question = scene.questions.iter().find(|q| q.record.ask == flag.ask);
        let question = question.ok_or_else(|| format!("{at} is on no question of the scene"))?;
        if let Some(from) = &question.record.rows_from {
            return Err(format!(
                "{at} is on what {from} was answered, not written again: flag it at {from}"
            ));
        }
        let offered = question.record.rows.is_some();
        let fits = match flag.row {
            Some(row) => {
                offered
                    && (1..=ROWS).contains(&(row as usize))
                    && ROW_KINDS.contains(&flag.kind.as_str())
            }
            None => QUESTION_KINDS.contains(&flag.kind.as_str()),
        };
        if !fits || flag.claim.trim().is_empty() {
            return Err(format!(
                "{at} is malformed: a row that was offered takes {}; a question, with \"row\": null, takes {}",
                ROW_KINDS.join(", "),
                QUESTION_KINDS.join(", ")
            ));
        }
    }
    Ok(())
}

/// Every answer in the player's own words is compared once, in order, with a row that was offered.
fn valid_own(report: &Report, scene: &Scene) -> Result<(), String> {
    let own = scene.questions.iter().map(|q| &q.record);
    let own: Vec<_> = own.filter(|r| sent(r) == Sent::Own).collect();
    let asks: Vec<&String> = own.iter().map(|r| &r.ask).collect();
    if !report.own.iter().map(|o| &o.ask).eq(asks.iter().copied()) {
        return Err(format!(
            "\"own\" takes one line for each answer in own words, in their order: {asks:?}"
        ));
    }
    for (line, record) in report.own.iter().zip(own) {
        let offered = record.rows.is_some();
        let fits = line
            .row
            .is_none_or(|row| offered && (1..=ROWS).contains(&(row as usize)));
        if !fits || line.went_for.trim().is_empty() {
            return Err(format!(
                "\"own\" at {} is malformed: it takes \"went_for\", and the row that offered the same or null",
                line.ask
            ));
        }
    }
    Ok(())
}

/// One scene's check as a person reads it, each flag with the row it is on.
fn check_lines(check: &SceneCheck, asked: &Asked) -> Vec<String> {
    let mut lines = vec![
        String::new(),
        format!(
            "{}: {} questions, rows at {}, a row sent {}, own words {}; {} flags. {}",
            check.scene,
            check.questions,
            check.offered,
            check.taken,
            check.own_words,
            check.flags.len(),
            check.note.trim()
        ),
    ];
    for flag in &check.flags {
        let row = flag.row.and_then(|row| {
            let question = asked.questions.iter().find(|q| q.record.ask == flag.ask)?;
            question.record.rows.as_ref()?.get(row as usize - 1)
        });
        let row = row.map_or(String::new(), |row| format!(" \"{row}\""));
        lines.push(format!("  {} {}:{row} {}", flag.ask, flag.kind, flag.claim));
    }
    for own in &check.own {
        let question = asked.questions.iter().find(|q| q.record.ask == own.ask);
        let offered = question.is_some_and(|q| q.record.rows.is_some());
        let against = match own.row {
            Some(row) => format!("row {row} offered it"),
            None if offered => "no row offered it".into(),
            None => "no rows came".into(),
        };
        lines.push(format!(
            "  {} the player's own move ({against}): {}",
            own.ask, own.went_for
        ));
    }
    lines
}

/// What Dina found in a run so far; none where she has not read it.
pub fn checked(run: &Path) -> Result<Vec<SceneCheck>, String> {
    if !run.join(CHECK).exists() {
        return Ok(Vec::new());
    }
    crate::read(run, CHECK)?
        .lines()
        .map(|line| serde_json::from_str(line).map_err(|e| format!("{CHECK}: {e}")))
        .collect()
}

/// The moves the player made in own words against the rows offered there, in one line.
pub fn own_totals(checks: &[&SceneCheck]) -> String {
    let same = |check: &&SceneCheck| check.own.iter().filter(|own| own.row.is_some()).count();
    let all: usize = checks.iter().map(|check| check.own.len()).sum();
    let unoffered: usize = checks.iter().map(|check| check.own_unoffered).sum();
    let same: usize = checks.iter().map(same).sum();
    format!(
        "a row had offered the same {same}, no row had {}, no rows came {unoffered}",
        all - unoffered - same
    )
}

/// The flags of `checks` by kind, in one line for the counts.
pub fn totals(checks: &[&SceneCheck]) -> String {
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for flag in checks.iter().flat_map(|check| &check.flags) {
        *kinds.entry(&flag.kind).or_default() += 1;
    }
    let kinds: Vec<String> = kinds
        .iter()
        .map(|(kind, n)| format!("{kind} {n}"))
        .collect();
    let questions: usize = checks.iter().map(|check| check.questions).sum();
    let found = if kinds.is_empty() {
        "nothing flagged".into()
    } else {
        kinds.join(", ")
    };
    format!("{questions} questions in {} scenes: {found}", checks.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    use crate::suggestions::read_checked;
    use nat20_table::suggest::LOG_FILE;
    use nat20_table::transcript::scene_line;
    use serde_json::json;

    /// A run at two scenes, `ended` or still played, whose suggester read a growing story.
    fn run_of(name: &str, ended: bool) -> PathBuf {
        let run = std::env::temp_dir().join(format!("moves-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&run);
        fs::create_dir_all(&run).expect("the run folder");
        let story = [
            "dm: The wheel has stopped.",
            "bren: I look.",
            "dm: The reeve is gone.",
        ];
        let asks = [("a1", "s1", 1), ("a2", "s1", 2), ("a3", "s2", 3)];
        let (mut records, mut inputs) = (String::new(), String::new());
        for (ask, scene, heard) in asks {
            records += &json!({
                "at": "2026-12-27T18:04:11Z", "ask": ask, "scene": scene, "hero": "bren",
                "lang": "en", "model": "m", "effort": "low", "prompt": "0123456789abcdef",
                "rows": [format!("Look {ask}"), "Ask the reeve", "Walk on"], "none": null,
                "rows_ms": 3120, "seen": true, "tapped": [],
                "sent": {"kind": "text", "text": "I sit down"}, "answer_ms": 21400,
            })
            .to_string();
            records.push('\n');
            let text = format!(
                "Bren, a farrier's son.\n\nThe character sheet:\nHit Points 20\n\nWhere the character is, and what they see (\"You\" is the character):\nThe green.\n\nWhat happened at the table lately, the last line last (\"to you\" is to the character):\n{}\n\nThe table waits for the player's words.",
                story[..heard].join("\n")
            );
            inputs += &json!({"seat": "suggest:bren", "ask": ask, "text": text}).to_string();
            inputs.push('\n');
        }
        fs::write(run.join(LOG_FILE), records).expect("the record");
        fs::write(run.join("inputs.jsonl"), inputs).expect("the inputs");
        let at = if ended {
            json!("2026-12-27T19:00:00Z")
        } else {
            Value::Null
        };
        fs::write(run.join("run.json"), json!({"ended_at": at}).to_string()).expect("run.json");
        run
    }

    /// Dina's answer on a scene whose `own` questions the player answered by sitting down.
    fn scene_answer(own: &[&str], flags: Value) -> Value {
        let own = own
            .iter()
            .map(|ask| json!({"ask": ask, "row": null, "went_for": "sits down"}));
        json!({"flags": flags, "own": own.collect::<Vec<_>>(), "note": "Sat down."})
    }

    fn answer(run: &Path, scenes: Value) {
        fs::write(run.join(ANSWERS), json!({"scenes": scenes}).to_string()).expect("the answers");
    }

    /// While the game is played, the scene it is in waits; a scene that was read is not asked again.
    #[test]
    fn a_scene_is_read_once_it_is_over() {
        let run = run_of("live", false);
        write_scenes(&run).expect("the scenes");
        let asked = fs::read_to_string(run.join(SCENES)).expect("the file");
        assert!(asked.contains("## s1@a1") && !asked.contains("## s2@a3"));
        // What was read again is printed once, and a question brings only the story's new lines.
        assert_eq!(asked.matches("Hit Points 20").count(), 1);
        assert_eq!(asked.matches("> dm: The wheel has stopped.").count(), 1);
        assert!(asked.contains("The character sees the same as before."));

        answer(
            &run,
            json!({"s1@a1": scene_answer(&["a1", "a2"], json!([]))}),
        );
        fs::write(
            run.join("run.json"),
            r#"{"ended_at": "2026-12-27T19:00:00Z"}"#,
        )
        .expect("ended");
        let wrote = write_scenes(&run).expect("the scenes");
        let asked = fs::read_to_string(run.join(SCENES)).expect("the file");
        assert_eq!(
            wrote.lines,
            ["Wrote suggestion-scenes.md: 1 scenes to read, 1 read before."]
        );
        assert!(!asked.contains("## s1@a1") && asked.contains("## s2@a3"));
        assert!(asked.contains("Rows offered at the last questions before this scene:\n- Look a1"));
        fs::remove_dir_all(&run).expect("cleaned");
    }

    /// A fight asks the suggester nothing, and the scene before it is read while it is fought.
    #[test]
    fn a_scene_is_over_once_the_table_is_in_the_next() {
        let run = run_of("fight", false);
        let line = |text: &str| {
            json!({"at": "T", "speaker": "table", "channel": "run", "kind": "system",
                "text": text, "rolls": [], "log_head": 7})
        };
        let in_s2 = format!("{}\n", line(&scene_line("s2")));
        let held = line("scene s3 opens after the road card met on the way");
        let read_so_far = |transcript: String| {
            fs::write(run.join("transcript.jsonl"), transcript).expect("the transcript");
            write_scenes(&run).expect("the scenes").lines
        };
        let waits = ["Wrote suggestion-scenes.md: 1 scenes to read, 0 read before."];
        assert_eq!(read_so_far(in_s2.clone()), waits);
        assert_eq!(read_so_far(format!("{in_s2}{held}\n")), waits);
        assert_eq!(
            read_so_far(format!("{in_s2}{}\n{{\"at\": \"T", line(&scene_line("s3")))),
            ["Wrote suggestion-scenes.md: 2 scenes to read, 0 read before."]
        );
        fs::remove_dir_all(&run).expect("cleaned");
    }

    #[test]
    fn what_dina_found_joins_the_counts() {
        let run = run_of("read", true);
        let flag = json!({"ask": "a3", "row": 2, "kind": "absent", "claim": "the reeve is gone"});
        let missed = json!({"ask": "a2", "row": null, "kind": "missed", "claim": "nobody answers"});
        let mut second = scene_answer(&["a3"], json!([flag]));
        second["own"][0]["row"] = json!(3);
        answer(
            &run,
            json!({"s1@a1": scene_answer(&["a1", "a2"], json!([missed])), "s2@a3": second}),
        );
        // An older check is written over, whatever is in it.
        fs::write(run.join(CHECK), "{}\n").expect("an old check");
        let found = read_answers(&run).expect("the check");
        assert_eq!(
            found.lines[5..],
            [
                "  a2 the player's own move (no row offered it): sits down",
                "",
                "s2@a3: 1 questions, rows at 1, a row sent 0, own words 1; 1 flags. Sat down.",
                "  a3 absent: \"Ask the reeve\" the reeve is gone",
                "  a3 the player's own move (row 3 offered it): sits down",
            ]
        );
        let counts = crate::suggestions::counts(&[read_checked(&run).expect("the run")]);
        assert_eq!(
            counts[counts.len() - 2..],
            [
                "  Dina read 3 questions in 2 scenes: absent 1, missed 1",
                "  the player's own moves: a row had offered the same 1, no row had 2, no rows came 0",
            ]
        );
        fs::remove_dir_all(&run).expect("cleaned");
    }

    /// Rewrites the fields of the run's records that `with` gives by question.
    fn record_with(run: &Path, with: &[(&str, Value)]) {
        let log = fs::read_to_string(run.join(LOG_FILE)).expect("the record");
        let mut out = String::new();
        for line in log.lines() {
            let mut record: Value = serde_json::from_str(line).expect("a line");
            let ask = record["ask"].clone();
            for (_, fields) in with.iter().filter(|(on, _)| ask == *on) {
                for (name, value) in fields.as_object().expect("fields") {
                    record[name] = value.clone();
                }
            }
            out += &format!("{record}\n");
        }
        fs::write(run.join(LOG_FILE), out).expect("the record");
    }

    /// The suggester reads the sheet as it stands at each question, so Dina gets it again once it
    /// has changed.
    #[test]
    fn a_sheet_that_changed_is_printed_again() {
        let run = run_of("sheet", true);
        let inputs = fs::read_to_string(run.join("inputs.jsonl")).expect("the inputs");
        let (first, rest) = inputs.split_once('\n').expect("two inputs");
        let rest = rest.replace("Hit Points 20", "Hit Points 7");
        fs::write(run.join("inputs.jsonl"), format!("{first}\n{rest}")).expect("the inputs");
        write_scenes(&run).expect("the scenes");
        let asked = fs::read_to_string(run.join(SCENES)).expect("the file");
        let second = asked.split("### a2").nth(1).expect("the second question");
        assert!(second.starts_with("\nThe character sheet:\nHit Points 7"));
        fs::remove_dir_all(&run).expect("cleaned");
    }

    /// The table shows the same rows again at an unchanged question: that is no repeat of the
    /// suggester's, and a flag on them belongs where they were written.
    #[test]
    fn rows_shown_again_are_judged_once() {
        let run = run_of("again", true);
        let again = json!({"rows": ["Look a1", "Ask the reeve", "Walk on"], "rows_from": "a1"});
        record_with(&run, &[("a2", again)]);
        write_scenes(&run).expect("the scenes");
        let asked = fs::read_to_string(run.join(SCENES)).expect("the file");
        assert!(asked.contains(", as at a1, not written again"));
        let before = asked.split("before this scene:\n").nth(1).expect("rows");
        assert_eq!(before.matches("- Look a1").count(), 1);

        let on = |ask: &str| {
            let flag = json!({"ask": ask, "row": 2, "kind": "repeat", "claim": "again"});
            json!({
                "s1@a1": scene_answer(&["a1", "a2"], json!([flag])),
                "s2@a3": scene_answer(&["a3"], json!([])),
            })
        };
        answer(&run, on("a2"));
        assert!(read_answers(&run).is_err_and(|e| e.contains("flag it at a1")));
        answer(&run, on("a1"));
        assert!(read_answers(&run).is_ok());
        fs::remove_dir_all(&run).expect("cleaned");
    }

    /// One prompt on two models is two versions, and each keeps what Dina found in its own scenes.
    #[test]
    fn a_finding_counts_for_the_model_it_was_made_on() {
        let run = run_of("models", true);
        record_with(&run, &[("a3", json!({"model": "other"}))]);
        let flag = json!({"ask": "a3", "row": 2, "kind": "absent", "claim": "the reeve is gone"});
        answer(
            &run,
            json!({
                "s1@a1": scene_answer(&["a1", "a2"], json!([])),
                "s2@a3": scene_answer(&["a3"], json!([flag])),
            }),
        );
        read_answers(&run).expect("the check");
        let counts = crate::suggestions::counts(&[read_checked(&run).expect("the run")]);
        let found: Vec<&String> = counts.iter().filter(|l| l.contains("Dina read")).collect();
        assert_eq!(
            found,
            [
                "  Dina read 2 questions in 1 scenes: nothing flagged",
                "  Dina read 1 questions in 1 scenes: absent 1",
            ]
        );
        fs::remove_dir_all(&run).expect("cleaned");
    }

    #[test]
    fn an_answer_out_of_shape_is_refused() {
        let run = run_of("bad", true);
        let own = ["a1", "a2"];
        let on = |ask: &str, row: Value, kind: &str| {
            let flag = json!({"ask": ask, "row": row, "kind": kind, "claim": "c"});
            scene_answer(&own, json!([flag]))
        };
        let with = |field: &str, value: Value| {
            let mut answer = scene_answer(&own, json!([]));
            answer[field] = value;
            answer
        };
        let compared = |ask: &str, row: Value| json!({"ask": ask, "row": row, "went_for": "sits"});
        for bad in [
            Value::Null,
            with("note", json!(" ")),
            // An answer of the player's left out, and a row that is not there.
            scene_answer(&["a1"], json!([])),
            with(
                "own",
                json!([compared("a1", json!(4)), compared("a2", Value::Null)]),
            ),
            on("a3", json!(1), "absent"),
            on("a1", json!(4), "absent"),
            on("a1", json!(1), "missed"),
            on("a1", Value::Null, "dull"),
        ] {
            let good = scene_answer(&["a3"], json!([]));
            answer(&run, json!({"s1@a1": bad, "s2@a3": good}));
            assert!(
                read_answers(&run).is_err_and(|e| e.contains("s1@a1")),
                "{bad}"
            );
        }
        assert!(!run.join(CHECK).exists());
        fs::remove_dir_all(&run).expect("cleaned");
    }
}
