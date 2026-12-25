//! `nat20-dev runs upload`: a run folder goes to the private runs repo (`StGerman/nat20-runs`,
//! Stas 2026-10-27) at `runs/<run-id>/`, with plain git and the developer's own login, from a
//! clone kept at `~/.nat20/runs-repo`. Run records never go into nat20-table or nat20.
//!
//! It is idempotent: it copies the folder over the clone's copy (adding and replacing, never
//! deleting, and never replacing `confirmations.json`), commits only if a file changed, and pushes whenever the clone is ahead. So it retries
//! a failed push, sends older runs, and does nothing for a run already up to date.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::LazyLock;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use regex::Regex;
use serde_json::Value;

/// Names the destination when no `--repo` is given: `owner/repo`, a git URL, or a path.
pub const RUNS_REPO_ENV: &str = "NAT20_RUNS_REPO";
/// Where the clone lives; `~/.nat20/runs-repo` by default.
pub const RUNS_CLONE_ENV: &str = "NAT20_RUNS_CLONE";
/// Stas's rulings on a run's flags, kept in the runs repo and never overwritten by an upload.
pub use crate::check::CONFIRMATIONS;

/// What would leak a credential: Anthropic, OpenAI and GitHub tokens, AWS keys, private keys, an
/// API key assignment.
static SECRETS: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    [
        ("an Anthropic API key", r"sk-ant-[A-Za-z0-9_-]{20,}"),
        // Not inside a longer token: an encrypted reasoning blob can hold `…x-sk-…`.
        (
            "an OpenAI API key",
            r"(?:^|[^A-Za-z0-9_-])sk-(?:proj-|svcacct-|admin-)?[A-Za-z0-9_-]{20,}",
        ),
        (
            "a GitHub token",
            r"\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,})",
        ),
        ("an AWS access key", r"\bAKIA[0-9A-Z]{16}\b"),
        ("a private key", r"-----BEGIN [A-Z ]*PRIVATE KEY-----"),
        // Quotes around the name or the value may be JSON-escaped, once or more.
        (
            "an API key assignment",
            r#"\b[A-Z_]*API_KEY(?:\\*["'])?\s*[=:]\s*(?:\\*["'])?[A-Za-z0-9_-]{16,}"#,
        ),
        // A ChatGPT sign-in's tokens are JWTs; one in a run folder is the token file's.
        (
            "a sign-in token",
            r"\beyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}",
        ),
    ]
    .into_iter()
    .map(|(what, re)| (what, Regex::new(re).expect("a secret pattern")))
    .collect()
});

/// What an upload did.
#[derive(Debug, PartialEq, Eq)]
pub enum Uploaded {
    /// The run is in the repo: whether a commit was made, whether it was pushed, the head.
    Done {
        changed: bool,
        pushed: bool,
        commit: String,
        at: String,
    },
    /// A folder with no `run.json`: the run stopped before it started, nothing to send.
    Skipped(String),
}

/// Every file under `dir`, relative to it, in name order; a link is followed, as TS's `statSync` did.
fn files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    let mut stack = vec![PathBuf::new()];
    while let Some(under) = stack.pop() {
        let mut entries: Vec<_> = fs::read_dir(dir.join(&under))
            .map_err(|e| format!("cannot read {}: {e}", dir.join(&under).display()))?
            .filter_map(Result::ok)
            .collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let rel = under.join(entry.file_name());
            if fs::metadata(entry.path()).is_ok_and(|m| m.is_dir()) {
                stack.push(rel);
            } else if rel.extension().is_some_and(|x| x == "new") {
                // A file still being written (`run.json.new`, `narration-check.jsonl.new`), or
                // one a killed writer left: never the run's record.
            } else {
                out.push(rel);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Every file of the folder, read once: what is scanned is what is sent, even while a live table
/// still writes to it.
fn read_all(dir: &Path) -> Result<Vec<(PathBuf, Vec<u8>)>, String> {
    files(dir)?
        .into_iter()
        .map(|file| {
            let bytes = fs::read(dir.join(&file))
                .map_err(|e| format!("cannot read {}: {e}", file.display()))?;
            Ok((file, bytes))
        })
        .collect()
}

/// The first credential among the files, if any: the file and what it looks like.
fn secret_in(files: &[(PathBuf, Vec<u8>)]) -> Option<(PathBuf, &'static str)> {
    files.iter().find_map(|(file, bytes)| {
        let text = String::from_utf8_lossy(bytes);
        SECRETS
            .iter()
            .find(|(_, re)| re.is_match(&text))
            .map(|(what, _)| (file.clone(), *what))
    })
}

/// The first credential in the folder, if any: the file and what it looks like.
pub fn find_secret(dir: &Path) -> Result<Option<(PathBuf, &'static str)>, String> {
    Ok(secret_in(&read_all(dir)?))
}

/// How long one git command may take: TS's uploader gave each two minutes.
const GIT_TIMEOUT: Duration = Duration::from_secs(120);

/// How long git has to clean up after it is asked to stop, before it is killed.
const GIT_GRACE: Duration = Duration::from_secs(5);

/// Runs git with no credential prompt to wait on, a stalled HTTP transfer given up after a minute,
/// and any command still running after two minutes stopped, as TS's uploader did: asked to stop
/// first (SIGTERM, so git removes its locks and half-made files), killed after a grace. Git stays
/// in the terminal's process group, so ssh can still ask about a host key and Ctrl+C reaches it.
fn git(cwd: &Path, args: &[&str]) -> Result<Output, String> {
    let mut child = Command::new("git")
        .args([
            "-c",
            "http.lowSpeedLimit=1000",
            "-c",
            "http.lowSpeedTime=60",
        ])
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("git didn't run: {e}"))?;
    // Both pipes are read as they fill, so a chatty git never blocks on a full pipe; a helper
    // git started may keep a pipe open after git ends, so the reads are waited on with a deadline.
    let drain = |pipe: Option<Box<dyn Read + Send>>| {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut bytes);
            }
            let _ = tx.send(bytes);
        });
        rx
    };
    let out = drain(
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let err = drain(
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let started = Instant::now();
    let name = args.first().copied().unwrap_or_default();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() > GIT_TIMEOUT => {
                stop(&mut child);
                return Err(format!(
                    "git {name} took over {} s and was stopped",
                    GIT_TIMEOUT.as_secs()
                ));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => {
                stop(&mut child);
                return Err(format!("git {name} could not be waited on: {e}"));
            }
        }
    };
    let collect = |rx: mpsc::Receiver<Vec<u8>>| rx.recv_timeout(GIT_GRACE).unwrap_or_default();
    Ok(Output {
        status,
        stdout: collect(out),
        stderr: collect(err),
    })
}

/// Asks git to stop, and kills it if it is still running after the grace.
fn stop(child: &mut Child) {
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-TERM", &child.id().to_string()])
            .status();
        let asked = Instant::now();
        while asked.elapsed() < GIT_GRACE {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn ok(out: &Output) -> bool {
    out.status.success()
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).trim().to_owned()
}

/// `owner/repo` is a GitHub repo, unless a folder of that name exists here.
fn on_github(repo: &str) -> bool {
    static NAME: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[\w.-]+/[\w.-]+$").expect("a repo pattern"));
    NAME.is_match(repo) && !Path::new(repo).exists()
}

/// The git URL for `repo`: a path that exists made absolute, `owner/repo` on GitHub, else as given.
pub fn remote_url(repo: &str) -> String {
    match fs::canonicalize(repo) {
        Ok(path) => path.display().to_string(),
        Err(_) if on_github(repo) => format!("https://github.com/{repo}.git"),
        Err(_) => repo.to_owned(),
    }
}

/// Clones the runs repo on first use, or brings the clone up to date. A clone of another repo is
/// refused rather than send runs to the wrong place.
fn ensure_clone(remote: &str, clone: &Path) -> Result<(), String> {
    if !clone.join(".git").exists() {
        let parent = clone.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(parent).map_err(|e| format!("cannot make {}: {e}", parent.display()))?;
        // Cloned beside the folder and moved in whole: a clone that failed or was stopped
        // never leaves a `.git` that later uploads would take for an empty repo.
        let name = clone
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "runs".into());
        let half = parent.join(format!(".{name}.cloning-{}", std::process::id()));
        let _ = fs::remove_dir_all(&half);
        let half_arg = half.display().to_string();
        let cloned = git(parent, &["clone", "--quiet", remote, &half_arg]);
        match cloned {
            Ok(out) if ok(&out) => fs::rename(&half, clone).map_err(|e| {
                let _ = fs::remove_dir_all(&half);
                format!("cannot move the clone to {}: {e}", clone.display())
            })?,
            failed => {
                let _ = fs::remove_dir_all(&half);
                return Err(match failed {
                    Ok(out) => format!("git clone {remote} failed: {}", stderr(&out)),
                    Err(e) => e,
                });
            }
        }
    }
    // Every URL origin fetches from and pushes to, as the config holds them (before any
    // `insteadOf` rewrite, as TS read them): a push goes to all of them.
    let fetch = stdout(&git(clone, &["config", "--get-all", "remote.origin.url"])?);
    let push = stdout(&git(
        clone,
        &["config", "--get-all", "remote.origin.pushurl"],
    )?);
    let push = if push.is_empty() { fetch.clone() } else { push };
    let urls: Vec<&str> = fetch.lines().chain(push.lines()).collect();
    let urls = if urls.is_empty() { vec![""] } else { urls };
    for url in urls {
        if url != remote {
            let url = if url.is_empty() { "no remote" } else { url };
            return Err(format!(
                "the clone {} belongs to {url}, not {remote}: point {RUNS_CLONE_ENV} at another folder for this repo",
                clone.display()
            ));
        }
    }
    heal(clone)?;
    // An empty repo has no branch yet: the first commit makes main.
    if !ok(&git(clone, &["rev-parse", "--verify", "--quiet", "HEAD"])?) {
        git(clone, &["symbolic-ref", "HEAD", "refs/heads/main"])?;
        return Ok(());
    }
    if !ok(&git(clone, &["rev-parse", "--abbrev-ref", "@{u}"])?) {
        return Ok(());
    }
    let pulled = git(clone, &["pull", "--rebase", "--autostash", "--quiet"])?;
    if ok(&pulled) {
        Ok(())
    } else {
        Err(format!(
            "git pull --rebase in {} failed: {}",
            clone.display(),
            stderr(&pulled)
        ))
    }
}

/// Clears what a failed upload left in the clone: a rebase stopped on a conflict is aborted, and
/// staged files that never got their commit are unstaged (the next upload copies them again, and
/// the pull carries their changes across with `--autostash`).
fn heal(clone: &Path) -> Result<(), String> {
    for state in ["rebase-merge", "rebase-apply"] {
        let path = stdout(&git(clone, &["rev-parse", "--git-path", state])?);
        if clone.join(path).exists() {
            git(clone, &["rebase", "--abort"])?;
        }
    }
    if !ok(&git(clone, &["rev-parse", "--verify", "--quiet", "HEAD"])?) {
        return Ok(());
    }
    let reset = git(clone, &["reset", "--quiet"])?;
    if ok(&reset) {
        Ok(())
    } else {
        Err(format!(
            "cannot unstage in {}: {}",
            clone.display(),
            stderr(&reset)
        ))
    }
}

/// Pushes the clone if it is ahead of its remote; on a rejection, pulls with rebase and tries once more.
fn push_if_ahead(clone: &Path) -> Result<bool, String> {
    let upstream = ok(&git(clone, &["rev-parse", "--abbrev-ref", "@{u}"])?);
    let ahead = !upstream
        || stdout(&git(clone, &["rev-list", "--count", "@{u}..HEAD"])?)
            .parse::<u64>()
            .unwrap_or(0)
            > 0;
    if !ahead {
        return Ok(false);
    }
    let push = || git(clone, &["push", "--quiet", "-u", "origin", "HEAD"]);
    let mut pushed = push()?;
    if !ok(&pushed) && upstream {
        if ok(&git(
            clone,
            &["pull", "--rebase", "--autostash", "--quiet"],
        )?) {
            pushed = push()?;
        } else {
            git(clone, &["rebase", "--abort"])?;
        }
    }
    if ok(&pushed) {
        Ok(true)
    } else {
        Err(format!("git push failed: {}", stderr(&pushed)))
    }
}

/// The clone to upload through: `$NAT20_RUNS_CLONE`, else `~/.nat20/runs-repo`.
pub fn default_clone() -> Result<PathBuf, String> {
    if let Some(clone) = std::env::var(RUNS_CLONE_ENV).ok().filter(|c| !c.is_empty()) {
        return Ok(PathBuf::from(clone));
    }
    let home = std::env::var_os("HOME").ok_or("no HOME to keep the runs clone in")?;
    Ok(PathBuf::from(home).join(".nat20").join("runs-repo"))
}

/// The commit's subject: the run, its build and seed.
fn subject(run_id: &str, run: &Path) -> String {
    let record: Value = fs::read_to_string(run.join("run.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null);
    let commit = record["build"]["table_commit"]
        .as_str()
        .unwrap_or("unknown");
    let dirty = if record["build"]["dirty"].as_bool() == Some(true) {
        " (dirty)"
    } else {
        ""
    };
    let studio = record["build"]["studio_commit"]
        .as_str()
        .map(|c| format!(", studio {}", c.chars().take(7).collect::<String>()))
        .unwrap_or_default();
    format!(
        "{run_id}: table {}{studio}{dirty}, seed {}",
        commit.chars().take(7).collect::<String>(),
        record["seed"]
    )
}

/// Uploads one run folder to `repo` through `clone`.
pub fn upload(run: &Path, repo: &str, clone: &Path) -> Result<Uploaded, String> {
    if !run.is_dir() {
        return Err(format!("{} is not a run folder", run.display()));
    }
    let run = fs::canonicalize(run).map_err(|e| format!("{}: {e}", run.display()))?;
    let run_id = run
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or("a run folder has a name")?;
    if !run.join("run.json").exists() {
        return Ok(Uploaded::Skipped(format!(
            "{run_id} has no run.json, so the run stopped before it started; nothing is uploaded"
        )));
    }
    // Only the Rust table's runs go up here. The TS table's goes up with `runs.ts upload`, which
    // recomputes its verdict in the clone, where a copy from here would put a stale one over a
    // confirmed one; a run.json cut off while it was written says neither, and fails.
    let record: Value = fs::read_to_string(run.join("run.json"))
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
        .map_err(|e| format!("{run_id}: its run.json doesn't read ({e}); nothing is uploaded"))?;
    if record["build"]["table"] != "rust" {
        return Ok(Uploaded::Skipped(format!(
            "{run_id} is the TS table's run: a checkout from before CON-56 sends it (`node --experimental-strip-types --no-warnings game/src/play/runs.ts upload '{}'`) and recomputes its verdict",
            run.display()
        )));
    }
    let files = read_all(&run)?;
    if let Some((file, what)) = secret_in(&files) {
        return Err(format!(
            "refused: {} holds what looks like {what}; remove it and upload again",
            file.display()
        ));
    }
    let clone = &std::path::absolute(clone).map_err(|e| format!("{}: {e}", clone.display()))?;
    ensure_clone(&remote_url(repo), clone)?;
    let target = clone.join("runs").join(&run_id);
    for (file, bytes) in &files {
        let to = target.join(file);
        // Stas's rulings on Dina's flags live in the repo: an upload never overwrites them.
        if file == Path::new(CONFIRMATIONS) && to.exists() {
            continue;
        }
        if let Some(dir) = to.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
        }
        fs::write(&to, bytes).map_err(|e| format!("cannot copy {}: {e}", file.display()))?;
    }
    let rel = format!("runs/{run_id}");
    let added = git(clone, &["add", "--", &rel])?;
    if !ok(&added) {
        return Err(format!("git add failed: {}", stderr(&added)));
    }
    let changed = !ok(&git(clone, &["diff", "--cached", "--quiet"])?);
    if changed {
        let committed = git(clone, &["commit", "--quiet", "-m", &subject(&run_id, &run)])?;
        if !ok(&committed) {
            return Err(format!(
                "git commit failed: {} {}",
                stderr(&committed),
                stdout(&committed)
            ));
        }
    }
    let pushed = push_if_ahead(clone).map_err(|why| {
        format!(
            "{why}; the commit is in {}, `cargo run --release --locked -p nat20-devkit -- runs upload` sends it",
            clone.display()
        )
    })?;
    let at = if on_github(repo) {
        format!("https://github.com/{repo}/tree/main/runs/{run_id}")
    } else {
        format!("{repo} runs/{run_id}")
    };
    Ok(Uploaded::Done {
        changed,
        pushed,
        commit: stdout(&git(clone, &["rev-parse", "--short", "HEAD"])?),
        at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The upload's commit names the studio commit beside the table's when the run has one.
    #[test]
    fn the_subject_names_the_studio_commit() {
        let run = std::env::temp_dir().join(format!("runs-subject-{}", std::process::id()));
        fs::create_dir_all(&run).expect("run");
        fs::write(
            run.join("run.json"),
            r#"{"seed": 7, "build": {"table_commit": "abcdef0123", "studio_commit": "0123456789", "dirty": true}}"#,
        )
        .expect("run.json");
        assert_eq!(
            subject("r1", &run),
            "r1: table abcdef0, studio 0123456 (dirty), seed 7"
        );
        fs::remove_dir_all(&run).expect("clean up");
    }

    fn run_git(cwd: &Path, args: &[&str]) {
        let out = git(cwd, args).expect("git");
        assert!(ok(&out), "git {args:?}: {}", stderr(&out));
    }

    /// A bare runs repo, a clone of it and a run folder in a folder of the test's own.
    struct Bench {
        root: PathBuf,
        bare: PathBuf,
        clone: PathBuf,
        /// The bare repo's address, as an upload is given it.
        remote: String,
        run: PathBuf,
    }

    impl Bench {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("runs-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            let bare = root.join("runs.git");
            fs::create_dir_all(&bare).expect("bare");
            run_git(&bare, &["init", "--quiet", "--bare", "-b", "main"]);
            let run = root.join("the_silent_mill-2026-12-11T00-00-00-000Z");
            fs::create_dir_all(&run).expect("run");
            fs::write(run.join("transcript.jsonl"), "{}\n").expect("transcript");
            let remote = remote_url(&bare.display().to_string());
            let mut bench = Self {
                clone: PathBuf::new(),
                root,
                bare,
                remote,
                run,
            };
            bench.clone = bench.cloned("clone");
            bench
        }

        /// A bench whose run is in the runs repo already.
        fn uploaded(name: &str) -> Self {
            let bench = Self::new(name);
            bench.record();
            bench.upload().expect("first upload");
            bench
        }

        /// A clone made here, so the test's commits have an author whatever the machine's git says.
        fn cloned(&self, name: &str) -> PathBuf {
            let clone = self.root.join(name);
            run_git(&self.root, &["clone", "--quiet", &self.remote, name]);
            run_git(&clone, &["config", "user.name", "t"]);
            run_git(&clone, &["config", "user.email", "t@example.invalid"]);
            // Nor does the machine's signing or hooks reach them.
            run_git(&clone, &["config", "commit.gpgsign", "false"]);
            let hooks = self.root.join("no-hooks");
            fs::create_dir_all(&hooks).expect("hooks");
            run_git(
                &clone,
                &["config", "core.hooksPath", &hooks.display().to_string()],
            );
            clone
        }

        /// Writes the run's `run.json`, as the Rust table does.
        fn record(&self) {
            let record = r#"{"seed": 7, "build": {"table_commit": "abcdef0123", "dirty": false, "table": "rust"}}"#;
            fs::write(self.run.join("run.json"), record).expect("run.json");
        }

        fn upload(&self) -> Result<Uploaded, String> {
            upload(&self.run, &self.remote, &self.clone)
        }

        /// The run's own file in the clone.
        fn in_clone(&self, file: &str) -> PathBuf {
            self.clone
                .join("runs")
                .join(self.run.file_name().expect("name"))
                .join(file)
        }
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    /// A folder with no run.json is skipped, and so is the TS table's run, left to runs.ts; a
    /// run.json cut off while written fails.
    #[test]
    fn a_folder_that_is_no_rust_run_is_not_sent() {
        let at = Bench::new("no-run");
        assert!(matches!(at.upload(), Ok(Uploaded::Skipped(_))));
        fs::write(
            at.run.join("run.json"),
            r#"{"build": {"table_commit": "abc"}}"#,
        )
        .expect("ts");
        assert!(matches!(
            at.upload(),
            Ok(Uploaded::Skipped(why)) if why.contains("TS table's run")
        ));
        fs::write(at.run.join("run.json"), r#"{"build": {"tab"#).expect("cut off");
        assert!(at.upload().is_err());
    }

    /// A run goes up once, a second upload changes nothing, and a new file goes up with a commit.
    #[test]
    fn a_run_goes_to_the_runs_repo_once() {
        let at = Bench::new("once");
        at.record();
        let first = at.upload().expect("first upload");
        assert!(matches!(
            first,
            Uploaded::Done {
                changed: true,
                pushed: true,
                ..
            }
        ));
        let log = stdout(&git(&at.bare, &["log", "-1", "--format=%s", "main"]).expect("log"));
        assert_eq!(
            log,
            "the_silent_mill-2026-12-11T00-00-00-000Z: table abcdef0, seed 7"
        );

        let again = at.upload().expect("second upload");
        assert!(matches!(
            again,
            Uploaded::Done {
                changed: false,
                pushed: false,
                ..
            }
        ));

        fs::write(at.run.join("narration-check.jsonl"), "").expect("check");
        let more = at.upload().expect("third upload");
        assert!(matches!(
            more,
            Uploaded::Done {
                changed: true,
                pushed: true,
                ..
            }
        ));
    }

    #[test]
    fn a_folder_holding_a_key_is_refused() {
        let at = Bench::uploaded("key");
        fs::write(
            at.run.join("inputs.jsonl"),
            r#"{"text":"OPENAI_API_KEY=\"sk-abcdefghijklmnopqrstuvwxyz\""}"#,
        )
        .expect("inputs");
        let refused = at.upload().expect_err("a key is refused");
        assert!(refused.contains("inputs.jsonl") && refused.contains("API key"));
        fs::write(
            at.run.join("inputs.jsonl"),
            "my key is sk-proj-AbCdEfGhIjKlMnOpQrStUvWx",
        )
        .expect("inputs");
        let bare_key = at.upload().expect_err("a bare OpenAI key is refused");
        assert!(bare_key.contains("OpenAI"), "{bare_key}");
    }

    /// Stas's rulings in the repo stay; a clone left with staged files uploads again.
    #[test]
    fn rulings_in_the_repo_stay() {
        let at = Bench::uploaded("rulings");
        let ruled = at.in_clone(CONFIRMATIONS);
        fs::write(&ruled, r#"{"n27-1":"confirmed"}"#).expect("ruling");
        run_git(&at.clone, &["add", "--", "."]);
        run_git(&at.clone, &["commit", "--quiet", "-m", "ruling"]);
        fs::write(at.run.join(CONFIRMATIONS), "{}").expect("stale local copy");
        fs::write(at.clone.join("stray.txt"), "left staged").expect("stray");
        run_git(&at.clone, &["add", "--", "stray.txt"]);
        at.upload().expect("upload over a dirty clone");
        assert_eq!(
            fs::read_to_string(&ruled).ok().as_deref(),
            Some(r#"{"n27-1":"confirmed"}"#)
        );
    }

    /// A clone whose tracked run file was changed by an upload that never committed still pulls
    /// what another machine pushed, and uploads.
    #[test]
    fn a_clone_with_a_changed_file_still_pulls_and_uploads() {
        let at = Bench::uploaded("changed");
        let elsewhere = at.cloned("elsewhere");
        fs::write(elsewhere.join("README.md"), "runs\n").expect("readme");
        run_git(&elsewhere, &["add", "--", "README.md"]);
        run_git(&elsewhere, &["commit", "--quiet", "-m", "readme"]);
        run_git(&elsewhere, &["push", "--quiet", "origin", "HEAD"]);
        let tracked = at.in_clone("transcript.jsonl");
        fs::write(&tracked, "{\"half\": true}\n").expect("a change never committed");
        fs::write(at.run.join("transcript.jsonl"), "{}\n{}\n").expect("transcript");
        at.upload().expect("upload over a changed tracked file");
        assert!(at.clone.join("README.md").is_file());
        assert_eq!(
            fs::read_to_string(&tracked).ok().as_deref(),
            Some("{}\n{}\n")
        );
    }

    /// A rewrite rule in git's config (here file:// for the plain path) is no other repo, and a
    /// file still being written is not sent.
    #[test]
    fn a_rewrite_rule_is_no_other_repo() {
        let at = Bench::uploaded("rewrite");
        let rule = format!("url.file://{}.insteadOf", at.remote);
        run_git(&at.clone, &["config", &rule, &at.remote]);
        fs::write(at.run.join("run.json.new"), "{").expect("half a record");
        fs::write(at.run.join("transcript.jsonl"), "{}\n{}\n{}\n").expect("transcript");
        at.upload().expect("upload through a rewrite rule");
        assert!(!at.in_clone("run.json.new").exists());
    }

    /// A clone of another repo is refused, and so is a second push URL that is not the runs
    /// repo: a push goes to every one.
    #[test]
    fn a_clone_of_another_repo_is_refused() {
        let at = Bench::uploaded("other");
        let other = at.root.join("other.git");
        fs::create_dir_all(&other).expect("other");
        run_git(&other, &["init", "--quiet", "--bare"]);
        let other_url = other.display().to_string();
        run_git(
            &at.clone,
            &["remote", "set-url", "--add", "--push", "origin", &other_url],
        );
        run_git(
            &at.clone,
            &["remote", "set-url", "--add", "--push", "origin", &at.remote],
        );
        let two = at.upload().expect_err("two push URLs");
        assert!(
            two.contains("belongs to") && two.contains("other.git"),
            "{two}"
        );
        run_git(
            &at.clone,
            &["config", "--unset-all", "remote.origin.pushurl"],
        );
        let wrong =
            upload(&at.run, &other.display().to_string(), &at.clone).expect_err("wrong clone");
        assert!(wrong.contains("belongs to"));
    }

    #[test]
    fn a_sign_in_token_is_a_secret() {
        let root = std::env::temp_dir().join(format!("nat20-devkit-jwt-{}", std::process::id()));
        fs::create_dir_all(&root).expect("folder");
        fs::write(
            root.join("log.txt"),
            "token eyJhbGciOiJSUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.c2lnbmF0dXJlLXZhbHVl",
        )
        .expect("log");
        let found = find_secret(&root).expect("read");
        assert_eq!(found.map(|(_, what)| what), Some("a sign-in token"));
        let _ = fs::remove_dir_all(&root);
    }
}
