//! The task list (decision 0085; was `tools/tasks/tasks.mjs`): one file per task in
//! `tasks/<milestone or backlog>/<ID>.md`.
//!
//! - `cargo run -p xtask -- tasks [list] [--all] [<folder>]`: open tasks as a Markdown table
//!   (`--all`: closed too).
//! - `cargo run -p xtask -- tasks check`: every file well formed and every id unique; CI job `tasks`.
//! - `cargo run -p xtask -- tasks next <PREFIX>`: the next free id, e.g. `next AGT`.
//!
//! No index is committed: this command is the index, so no shared file collects one line per PR.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const PREFIXES: [&str; 11] = [
    "API", "ENG", "MON", "CHR", "ITM", "CHK", "MAP", "AGT", "UPS", "DAT", "CON",
];
const ENUMS: [(&str, &[&str]); 4] = [
    ("pri", &["P0", "P1", "P2"]),
    ("dest", &["Fork", "Ours"]),
    ("size", &["XS", "S", "M", "L"]),
    ("state", &["todo", "partial", "done", "wont-do"]),
];
const MILESTONE_STATES: [&str; 4] = ["open", "done", "closed", "dropped"];
const BACKLOG: &str = "backlog";

type FrontMatter = BTreeMap<String, String>;

/// One task file's front matter, where it lives, and its path for messages.
struct Task {
    fm: FrontMatter,
    folder: String,
    rel: String,
}

impl Task {
    fn get(&self, key: &str) -> &str {
        self.fm.get(key).map_or("", String::as_str)
    }
    fn open(&self) -> bool {
        matches!(self.get("state"), "todo" | "partial")
    }
}

/// What a command prints and its exit code.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Out {
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
    pub code: u8,
}

/// Runs `tasks <args>` over the checkout at `root`.
pub fn run(root: &Path, args: &[&str]) -> Out {
    let (cmd, rest) = match args {
        [] => ("list", &[][..]),
        [cmd, rest @ ..] => (*cmd, rest),
    };
    match cmd {
        "check" => check(root),
        "next" => next(root, rest.first().copied().unwrap_or("")),
        "list" => list(root, rest),
        _ if cmd.starts_with("--") || root.join("tasks").join(cmd).is_dir() => list(root, args),
        _ => Out {
            stderr: vec![format!("unknown command {cmd}: list, check or next")],
            code: 2,
            ..Out::default()
        },
    }
}

/// Flat YAML front matter: `key: value`, the value bare or a JSON string.
fn front_matter(text: &str) -> Result<FrontMatter, String> {
    let text = text.replace("\r\n", "\n");
    let body = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.find("\n---\n").map(|end| &rest[..end]))
        .ok_or("no front matter")?;
    let mut fm = FrontMatter::new();
    for line in body.split('\n') {
        let parsed = line.split_once(':').and_then(|(key, value)| {
            let ok = !key.is_empty() && key.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
            ok.then(|| (key, value.trim_start()))
        });
        let Some((key, value)) = parsed else {
            return Err(format!("front matter line is not `key: value`: {line}"));
        };
        if fm.contains_key(key) {
            return Err(format!("key {key} given twice"));
        }
        let value = if value.starts_with('"') {
            serde_json::from_str::<String>(value)
                .map_err(|_| format!("bad quoted value for {key}"))?
        } else {
            value.to_owned()
        };
        fm.insert(key.to_owned(), value);
    }
    Ok(fm)
}

fn sorted_entries(dir: &Path) -> Vec<std::fs::DirEntry> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    entries
}

fn valid_id(id: &str) -> bool {
    id.split_once('-').is_some_and(|(prefix, n)| {
        PREFIXES.contains(&prefix) && !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
    })
}

/// Every task and milestone under `tasks/`, and what is wrong with them.
fn load(root: &Path) -> (Vec<Task>, BTreeMap<String, FrontMatter>, Vec<String>) {
    let mut tasks = Vec::new();
    let mut milestones = BTreeMap::new();
    let mut errors = Vec::new();
    for entry in sorted_entries(&root.join("tasks")) {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !entry.path().is_dir() {
            errors.push(format!("tasks/{name}: only folders at the bundle root"));
            continue;
        }
        for file in sorted_entries(&entry.path()) {
            let fname = file.file_name().to_string_lossy().into_owned();
            let rel = format!("tasks/{name}/{fname}");
            if !file.path().is_file() || !fname.ends_with(".md") {
                errors.push(format!("{rel}: only .md files, one folder level"));
                continue;
            }
            let text = std::fs::read_to_string(file.path()).unwrap_or_default();
            let fm = match front_matter(&text) {
                Ok(fm) => fm,
                Err(e) => {
                    errors.push(format!("{rel}: {e}"));
                    continue;
                }
            };
            if fname == "milestone.md" {
                check_milestone(&fm, &rel, &mut errors);
                milestones.insert(name.clone(), fm);
                continue;
            }
            if check_task(&fm, &rel, &fname, &mut errors) {
                tasks.push(Task {
                    fm,
                    folder: name.clone(),
                    rel,
                });
            }
        }
    }
    check_folders(&tasks, &milestones, &mut errors);
    (tasks, milestones, errors)
}

/// What is wrong with a `milestone.md`.
fn check_milestone(fm: &FrontMatter, rel: &str, errors: &mut Vec<String>) {
    let get = |k: &str| fm.get(k).map_or("", String::as_str);
    if get("type") != "Milestone" {
        errors.push(format!("{rel}: type must be Milestone"));
    }
    if !MILESTONE_STATES.contains(&get("state")) {
        errors.push(format!(
            "{rel}: state must be one of {}",
            MILESTONE_STATES.join(", ")
        ));
    }
    if get("title").is_empty() {
        errors.push(format!("{rel}: title is required"));
    }
    if get("description").is_empty() {
        errors.push(format!("{rel}: description is required"));
    }
    if let Some(n) = fm.get("number")
        && !(n.starts_with(|c: char| ('1'..='9').contains(&c))
            && n.bytes().all(|b| b.is_ascii_digit()))
    {
        errors.push(format!("{rel}: number must be a whole number"));
    }
}

/// What is wrong with a task file. False when it is no task at all, so it is not listed.
fn check_task(fm: &FrontMatter, rel: &str, fname: &str, errors: &mut Vec<String>) -> bool {
    let get = |k: &str| fm.get(k).map_or("", String::as_str);
    if get("type") != "Task" {
        errors.push(format!("{rel}: type must be Task"));
        return false;
    }
    if !valid_id(get("id")) {
        errors.push(format!("{rel}: id must be PREFIX-N with a known prefix"));
    }
    if format!("{}.md", get("id")) != fname {
        errors.push(format!("{rel}: file name must be <id>.md"));
    }
    if get("title").is_empty() {
        errors.push(format!("{rel}: title is required"));
    }
    for (key, values) in ENUMS {
        if !values.contains(&get(key)) {
            errors.push(format!("{rel}: {key} must be one of {}", values.join(", ")));
        }
    }
    true
}

/// What the files of a folder say of each other: a milestone file for each folder, a number for
/// one milestone only, and no open task in a done one.
fn check_folders(
    tasks: &[Task],
    milestones: &BTreeMap<String, FrontMatter>,
    errors: &mut Vec<String>,
) {
    let folders: BTreeSet<&str> = tasks.iter().map(|t| t.folder.as_str()).collect();
    for folder in folders {
        if folder != BACKLOG && !milestones.contains_key(folder) {
            errors.push(format!(
                "tasks/{folder}/: a milestone folder needs milestone.md"
            ));
        }
    }
    let mut numbers: BTreeMap<&str, &str> = BTreeMap::new();
    for (folder, m) in milestones {
        let Some(number) = m.get("number") else {
            continue;
        };
        if let Some(other) = numbers.get(number.as_str()) {
            errors.push(format!(
                "tasks/{folder}/milestone.md: number {number} also in tasks/{other}/"
            ));
        }
        numbers.insert(number, folder);
        if m.get("state").map(String::as_str) == Some("done")
            && tasks.iter().any(|t| &t.folder == folder && t.open())
        {
            errors.push(format!(
                "tasks/{folder}/milestone.md: done, but tasks in it are open"
            ));
        }
    }
}

/// Ids of the rows closed before decision 0085, frozen in `docs/tasks-done.md`.
fn closed_ids(root: &Path) -> BTreeSet<String> {
    let text = std::fs::read_to_string(root.join("docs/tasks-done.md")).unwrap_or_default();
    text.lines()
        .filter_map(|line| {
            let id = line.strip_prefix("| ")?.split_once(" |")?.0;
            let (prefix, n) = id.split_once('-')?;
            let ok = !prefix.is_empty()
                && prefix.bytes().all(|b| b.is_ascii_uppercase())
                && !n.is_empty()
                && n.bytes().all(|b| b.is_ascii_digit());
            ok.then(|| id.to_owned())
        })
        .collect()
}

fn check(root: &Path) -> Out {
    let (tasks, _, mut errors) = load(root);
    let frozen = closed_ids(root);
    let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
    for t in &tasks {
        let id = t.get("id");
        if let Some(other) = seen.get(id) {
            errors.push(format!("{}: id {id} also in {other}", t.rel));
        }
        seen.insert(id, &t.rel);
        if frozen.contains(id) {
            errors.push(format!(
                "{}: id {id} is a closed row in docs/tasks-done.md; take `next`",
                t.rel
            ));
        }
    }
    if !errors.is_empty() {
        let count = errors.len();
        let mut stderr = errors;
        stderr.push(format!("\n{count} problem(s) in tasks/"));
        return Out {
            stderr,
            code: 1,
            ..Out::default()
        };
    }
    let open = tasks.iter().filter(|t| t.open()).count();
    Out {
        stdout: vec![format!("tasks/ ok: {} tasks, {open} open", tasks.len())],
        ..Out::default()
    }
}

fn next(root: &Path, prefix: &str) -> Out {
    if !PREFIXES.contains(&prefix) {
        return Out {
            stderr: vec![format!("prefix must be one of {}", PREFIXES.join(", "))],
            code: 2,
            ..Out::default()
        };
    }
    let (tasks, _, _) = load(root);
    let ids = tasks
        .iter()
        .map(|t| t.get("id").to_owned())
        .chain(closed_ids(root));
    let top = ids
        .filter_map(|id| {
            id.strip_prefix(&format!("{prefix}-"))
                .and_then(|n| n.parse::<u64>().ok())
        })
        .max()
        .unwrap_or(0);
    Out {
        stdout: vec![format!("{prefix}-{}", top + 1)],
        ..Out::default()
    }
}

fn list(root: &Path, args: &[&str]) -> Out {
    let all = args.contains(&"--all");
    let only = args.iter().find(|a| !a.starts_with("--")).copied();
    let (tasks, milestones, errors) = load(root);
    let mut out = Out::default();
    if !errors.is_empty() {
        out.stderr
            .push(format!("warning: {} problem(s); run `check`", errors.len()));
    }
    let mut known: Vec<&str> = Vec::new();
    for t in &tasks {
        if !known.contains(&t.folder.as_str()) {
            known.push(&t.folder);
        }
    }
    if let Some(only) = only
        && !known.contains(&only)
    {
        out.stderr.push(format!(
            "no folder tasks/{only}/; folders: {}",
            known.join(", ")
        ));
        out.code = 2;
        return out;
    }
    // Milestones by number, unnumbered ones after them, the backlog last.
    let rank = |f: &str| -> f64 {
        if f == BACKLOG {
            return f64::INFINITY;
        }
        milestones
            .get(f)
            .and_then(|m| m.get("number"))
            .and_then(|n| n.parse::<f64>().ok())
            .unwrap_or(1e9)
    };
    let mut folders: Vec<&str> = known
        .into_iter()
        .filter(|f| only.is_none_or(|o| o == *f))
        .collect();
    folders.sort_by(|a, b| rank(a).total_cmp(&rank(b)).then_with(|| a.cmp(b)));
    let num = |id: &str| -> (String, u64) {
        let (prefix, n) = id.split_once('-').unwrap_or((id, ""));
        (prefix.to_owned(), n.parse().unwrap_or(0))
    };
    let cell = |s: &str| s.replace('|', "\\|");
    for folder in folders {
        let mut rows: Vec<&Task> = tasks
            .iter()
            .filter(|t| t.folder == folder && (all || t.open()))
            .collect();
        if rows.is_empty() {
            continue;
        }
        rows.sort_by_key(|t| num(t.get("id")));
        let heading = match milestones.get(folder) {
            Some(m) => format!(
                "{} ({})",
                m.get("title").map_or("", String::as_str),
                m.get("state").map_or("", String::as_str)
            ),
            None => "Backlog".to_owned(),
        };
        out.stdout.push(format!("## {heading}: tasks/{folder}/\n"));
        out.stdout
            .push("| ID | Title | Pri | Dest | Size | State |\n|---|---|---|---|---|---|".into());
        for t in rows {
            out.stdout.push(format!(
                "| [{}]({}) | {} | {} | {} | {} | {} |",
                t.get("id"),
                t.rel,
                cell(t.get("title")),
                t.get("pri"),
                t.get("dest"),
                t.get("size"),
                t.get("state")
            ));
        }
        out.stdout.push(String::new());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("xtask-tasks-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (path, text) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        root
    }

    const MILESTONE: &str = "---\ntype: Milestone\ntitle: \"Rust table\"\ndescription: x\nstate: open\nnumber: 3\n---\n";

    fn task(id: &str, state: &str) -> String {
        format!(
            "---\ntype: Task\nid: {id}\ntitle: \"A | B\"\npri: P1\ndest: Ours\nsize: S\nstate: {state}\n---\n\nBody.\n"
        )
    }

    #[test]
    fn a_good_list_checks_lists_and_numbers() {
        let root = tree(
            "good",
            &[
                ("tasks/rust/milestone.md", MILESTONE),
                ("tasks/rust/CON-9.md", &task("CON-9", "todo")),
                ("tasks/rust/CON-10.md", &task("CON-10", "done")),
                ("tasks/backlog/AGT-2.md", &task("AGT-2", "partial")),
                ("docs/tasks-done.md", "| ID | x |\n| CON-12 | old |\n"),
            ],
        );
        assert_eq!(
            run(&root, &["check"]).stdout,
            ["tasks/ ok: 3 tasks, 2 open"]
        );
        assert_eq!(run(&root, &["next", "CON"]).stdout, ["CON-13"]);
        assert_eq!(run(&root, &["next", "AGT"]).stdout, ["AGT-3"]);
        assert_eq!(run(&root, &["next", "XYZ"]).code, 2);
        let listed = run(&root, &[]).stdout.join("\n");
        assert_eq!(
            listed,
            "## Rust table (open): tasks/rust/\n\n| ID | Title | Pri | Dest | Size | State |\n|---|---|---|---|---|---|\n| [CON-9](tasks/rust/CON-9.md) | A \\| B | P1 | Ours | S | todo |\n\n## Backlog: tasks/backlog/\n\n| ID | Title | Pri | Dest | Size | State |\n|---|---|---|---|---|---|\n| [AGT-2](tasks/backlog/AGT-2.md) | A \\| B | P1 | Ours | S | partial |\n"
        );
        let rust_all = run(&root, &["rust", "--all"]).stdout.join("\n");
        assert!(rust_all.contains("CON-9") && rust_all.contains("CON-10"));
        assert!(rust_all.find("CON-9").unwrap() < rust_all.find("CON-10").unwrap());
        assert_eq!(run(&root, &["nope"]).code, 2);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_broken_list_names_every_problem() {
        let root = tree(
            "broken",
            &[
                ("tasks/rust/CON-1.md", &task("CON-1", "maybe")),
                ("tasks/backlog/CON-1.md", &task("CON-1", "todo")),
                ("tasks/backlog/CON-12.md", &task("CON-12", "todo")),
                ("tasks/backlog/X.md", "no front matter"),
                ("tasks/backlog/notes.txt", ""),
                ("tasks/stray.md", ""),
                ("docs/tasks-done.md", "| CON-12 | old |\n"),
            ],
        );
        let out = run(&root, &["check"]);
        assert_eq!(out.code, 1);
        let all = out.stderr.join("\n");
        for wanted in [
            "tasks/rust/CON-1.md: state must be one of todo, partial, done, wont-do",
            "tasks/rust/: a milestone folder needs milestone.md",
            "tasks/rust/CON-1.md: id CON-1 also in tasks/backlog/CON-1.md",
            "tasks/backlog/CON-12.md: id CON-12 is a closed row in docs/tasks-done.md",
            "tasks/backlog/X.md: no front matter",
            "tasks/backlog/notes.txt: only .md files, one folder level",
            "tasks/stray.md: only folders at the bundle root",
        ] {
            assert!(all.contains(wanted), "{wanted} missing from:\n{all}");
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn front_matter_is_flat_key_value() {
        let fm = front_matter("---\na: 1\nb_c: \"x \\\"y\\\"\"\n---\n").unwrap();
        assert_eq!(fm["a"], "1");
        assert_eq!(fm["b_c"], "x \"y\"");
        assert!(
            front_matter("---\na: 1\na: 2\n---\n")
                .unwrap_err()
                .contains("twice")
        );
        assert!(front_matter("---\nA: 1\n---\n").is_err());
        assert!(
            front_matter("---\nb: \"open\n---\n")
                .unwrap_err()
                .contains("bad quoted")
        );
    }
}
