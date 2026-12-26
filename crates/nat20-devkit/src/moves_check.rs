//! Dina's reading of the suggester, scene by scene (AGT-181, decision 0165): [`write_scenes`] lays
//! the finished scenes she has not read yet out as her questions (`suggestion-scenes.md`), and
//! [`read_answers`] takes hers (`suggestion-answers.json`) and writes one line a scene
//! (`suggestion-check.jsonl`). No model is called here: Dina is a Claude Code agent outside the
//! table, and it only reads the run folder, so a scene can be read while the next one is played.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use nat20_table::suggest::{Parts, REMEMBERED, ROWS, parts};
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

/// Dina's answer on one scene.
#[derive(Debug, Clone, Deserialize)]
struct Report {
    flags: Vec<Flag>,
    note: String,
}

/// A line of [`CHECK`]: one scene as Dina read it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct SceneCheck {
    /// The scene and its first question, `s1@a1`.
    pub scene: String,
    /// Which text of the prompt wrote its rows.
    pub prompt: String,
    /// How many questions it had.
    pub questions: usize,
    /// How many of them were offered rows.
    pub offered: usize,
    /// How many were answered with a row, as it was offered or changed.
    pub taken: usize,
    /// How many were answered in the player's own words.
    pub own_words: usize,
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
/// run has ended.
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
    if !ended(run) {
        scenes.pop();
    }
    scenes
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
        r#"{ "scenes": { "s1@a1": { "flags": [{ "ask": "a3", "row": 2, "kind": "absent", "claim": "…" }, { "ask": "a4", "row": null, "kind": "missed", "claim": "…" }], "note": "…" } } }"#.into(),
        "```".into(),
        String::new(),
        r#"Every scene gets an entry with a note, and an empty `"flags": []` when nothing is wrong."#.into(),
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
    let before = &asked.questions[scene.from.saturating_sub(REMEMBERED)..scene.from];
    let before: Vec<&String> = before
        .iter()
        .filter_map(|q| q.record.rows.as_ref())
        .flatten()
        .collect();
    let mut last: Option<Parts> = None;
    for question in scene.questions {
        let now = question.message.as_deref().and_then(parts);
        if last.is_none()
            && let Some(now) = &now
        {
            lines.push(now.who.trim().into());
            lines.extend([
                "The character sheet:".into(),
                now.sheet.trim().into(),
                String::new(),
            ]);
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

/// What the character sees and the story lines, less what stood at the question before.
fn moment_lines(now: &Parts, before: Option<&Parts>) -> Vec<String> {
    let mut lines = Vec::new();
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
        valid(&report, &scene).map_err(|why| format!("{ANSWERS}, {key}: {why}"))?;
        checks.push(SceneCheck {
            scene: scene.key.clone(),
            prompt: scene.questions[0].record.prompt.clone(),
            questions: scene.questions.len(),
            offered: count(&scene, |q| q.record.rows.is_some()),
            taken: count(&scene, |q| {
                matches!(sent(&q.record), Sent::Offered(_) | Sent::Changed(_))
            }),
            own_words: count(&scene, |q| sent(&q.record) == Sent::Own),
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
fn valid(report: &Report, scene: &Scene) -> Result<(), String> {
    if report.note.trim().is_empty() {
        return Err("it has no note".into());
    }
    for flag in &report.flags {
        let at = format!("the flag at {} ({})", flag.ask, flag.kind);
        let question = scene.questions.iter().find(|q| q.record.ask == flag.ask);
        let question = question.ok_or_else(|| format!("{at} is on no question of the scene"))?;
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

        answer(&run, json!({"s1@a1": {"flags": [], "note": "Sat down."}}));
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

    #[test]
    fn what_dina_found_joins_the_counts() {
        let run = run_of("read", true);
        let flag = json!({"ask": "a3", "row": 2, "kind": "absent", "claim": "the reeve is gone"});
        let missed = json!({"ask": "a2", "row": null, "kind": "missed", "claim": "nobody answers"});
        answer(
            &run,
            json!({
                "s1@a1": {"flags": [missed], "note": "Sat down."},
                "s2@a3": {"flags": [flag], "note": "Asked for the reeve."},
            }),
        );
        // An older check is written over, whatever is in it.
        fs::write(run.join(CHECK), "{}\n").expect("an old check");
        let found = read_answers(&run).expect("the check");
        assert_eq!(
            found.lines[4..],
            [
                "",
                "s2@a3: 1 questions, rows at 1, a row sent 0, own words 1; 1 flags. Asked for the reeve.",
                "  a3 absent: \"Ask the reeve\" the reeve is gone",
            ]
        );
        let counts = crate::suggestions::counts(&[read_checked(&run).expect("the run")]);
        assert_eq!(
            counts.last().map(String::as_str),
            Some("  Dina read 3 questions in 2 scenes: absent 1, missed 1")
        );
        fs::remove_dir_all(&run).expect("cleaned");
    }

    #[test]
    fn an_answer_out_of_shape_is_refused() {
        let run = run_of("bad", true);
        let good = json!({"flags": [], "note": "Sat down."});
        let on = |ask: &str, row: Value, kind: &str| json!({"flags": [{"ask": ask, "row": row, "kind": kind, "claim": "c"}], "note": "n"});
        for bad in [
            Value::Null,
            json!({"flags": [], "note": " "}),
            on("a3", json!(1), "absent"),
            on("a1", json!(4), "absent"),
            on("a1", json!(1), "missed"),
            on("a1", Value::Null, "dull"),
        ] {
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
