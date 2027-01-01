//! A live run's record (TS `game/src/play/record.ts`): `run.json`, what ran and how it ended,
//! and `engine-log.jsonl`, every request to the engine with its answer, which Dina's digest
//! replays (`nat20-dev digest`). With `transcript.jsonl`, `session-log.jsonl` and `inputs.jsonl` the
//! folder is what the roll audit and the leak scan read (`nat20-dev audit`, decision 0033).

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};

use nat20_api_contract::{Request, Response};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::engine::EngineLog;
use crate::state::StopKind;
use crate::table_loop::SceneTime;

/// The format of `run.json`, as TS writes it.
pub const RUN_FORMAT: u32 = 1;

/// `run.json` as the Rust table writes it: TS `RunRecord`'s fields that a Rust run has. The
/// settings hold only the pack and the seed; `profile` is null and no bench is recorded.
#[derive(Debug, Clone, Serialize)]
pub struct RunRecord {
    /// The format.
    pub run_format: u32,
    /// The run folder's name.
    pub run_id: String,
    /// What started it.
    pub command: String,
    /// The player's account, by our own id for it; absent in a game that was not in the cloud.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// No profile: the Rust table has none.
    pub profile: Option<Value>,
    /// The settings, each with where it came from (TS `Settings["provenance"]`).
    pub settings: Value,
    /// What ran.
    pub build: Build,
    /// The engine's seed.
    pub seed: u32,
    /// Who played whom.
    pub seats: Seats,
    /// The scenes the run set out to play, in order.
    pub plan: Vec<String>,
    /// The pack's whole adventure, in order.
    pub adventure: Vec<String>,
    /// The stop after this many minutes; 0 for none.
    pub time_limit_min: u64,
    /// Each scene played, with the pack's time target.
    pub scenes: Vec<SceneRecord>,
    /// When the run started.
    pub started_at: String,
    /// Each time the story was opened again from its save (CON-146), in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub openings: Vec<Opening>,
    /// When it ended; null while it plays.
    pub ended_at: Option<String>,
    /// Why it ended, as the table said it.
    pub ended: Option<String>,
    /// Which stop ended it early; null when it ended in play.
    pub stop: Option<StopKind>,
    /// A living-world run: its first day and its last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign: Option<CampaignRecord>,
    /// The saved party the run played and saved (API-45).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roster: Option<crate::roster::RosterRecord>,
}

/// A story opened again from its save.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Opening {
    /// When.
    pub at: String,
    /// The beat it went on from.
    pub beat: u64,
    /// The table commit that had played it until then; `build` is the one that plays it now.
    pub from_commit: String,
}

/// What the `run.json` in `run_dir` says of a story now opened again from `beat`: when it first
/// started, and its openings with this one.
pub fn opened_again(run_dir: &Path, beat: u64) -> Result<(String, Vec<Opening>), String> {
    #[derive(Deserialize)]
    struct Before {
        started_at: String,
        build: Commit,
        #[serde(default)]
        openings: Vec<Opening>,
    }
    #[derive(Deserialize)]
    struct Commit {
        table_commit: String,
    }
    let text = std::fs::read(run_dir.join("run.json")).map_err(|e| format!("run.json: {e}"))?;
    let before: Before = serde_json::from_slice(&text).map_err(|e| format!("run.json: {e}"))?;
    let mut openings = before.openings;
    openings.push(Opening {
        at: nat20_runtime::now_iso(),
        beat,
        from_commit: before.build.table_commit,
    });
    Ok((before.started_at, openings))
}

/// What ran.
#[derive(Debug, Clone, Serialize)]
pub struct Build {
    /// The commit the table was built from.
    pub table_commit: String,
    /// The nat20-studio commit the writers' content was read at (CON-60): its checkout's `HEAD`,
    /// or a copy's `COMMIT` file (the Fly image); absent while the content lived in this repository.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub studio_commit: Option<String>,
    /// The studio commit the build's `content.lock` names; absent before the lock.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub studio_lock: Option<String>,
    /// Whether the build's Rust code had changes, the pack's checkout has changes or another
    /// commit, or the studio content has changes or another commit than the lock: such a run isn't
    /// eligible for acceptance.
    pub dirty: bool,
    /// The engine's core revision.
    pub engine_rev: String,
    /// The engine contract's version.
    pub contract: String,
    /// The engine schema's sha256.
    pub schema_sha256: String,
    /// The table: always `rust` here (TS records its Node version under `node`).
    pub table: String,
    /// The operating system and architecture.
    pub os: String,
}

/// Who played whom.
#[derive(Debug, Clone, Serialize)]
pub struct Seats {
    /// The human's character; null at an all-AI table.
    pub human: Option<String>,
    /// The AI players.
    pub ai: Vec<String>,
}

/// One scene played, with the pack's time target.
#[derive(Debug, Clone, Serialize)]
pub struct SceneRecord {
    /// The scene as played.
    #[serde(flatten)]
    pub time: SceneTime,
    /// The pack's target, in minutes.
    pub target_minutes: Option<i64>,
}

/// A living-world run's days.
#[derive(Debug, Clone, Serialize)]
pub struct CampaignRecord {
    /// The first game day.
    pub start_day: i64,
    /// The last, on the pack's clock.
    pub day_limit: Option<i64>,
}

impl RunRecord {
    /// Writes it to `<run_dir>/run.json` through a sibling file renamed over it, so a write that
    /// fails (a full disk) keeps the record already there whole.
    pub fn write(&self, run_dir: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let fresh = run_dir.join("run.json.new");
        std::fs::write(&fresh, text + "\n")
            .and_then(|()| std::fs::rename(&fresh, run_dir.join("run.json")))
            .map_err(|e| {
                let _ = std::fs::remove_file(&fresh);
                format!("could not write run.json: {e}")
            })
    }
}

/// The commit a copy without `.git` (the cloud's image, CON-77) says it is of, in its `COMMIT` file.
fn copied_commit(copy: &Path) -> Option<String> {
    let text = std::fs::read_to_string(copy.join("COMMIT")).ok()?;
    Some(text.trim().to_owned())
}

/// The checkout `repo` is: its commit, and whether tracked files had changes (TS `checkout`). A
/// copy without `.git` is clean at the commit it names.
pub fn checkout(repo: &Path) -> (String, bool) {
    if !repo.join(".git").exists()
        && let Some(commit) = copied_commit(repo)
    {
        return (commit, false);
    }
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(repo)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    let commit = git(&["rev-parse", "HEAD"]).unwrap_or_else(|| "unknown".into());
    let dirty = git(&["status", "--porcelain", "--untracked-files=no"])
        .is_none_or(|status| !status.is_empty());
    (commit, dirty)
}

/// The commit this binary was built from (`build.rs`).
pub const BUILD_COMMIT: &str = env!("NAT20_TABLE_BUILD_COMMIT");

/// This binary's version as the player is told it: how many commits its history has (`build.rs`).
pub const BUILD_NUMBER: &str = env!("NAT20_TABLE_BUILD_NUMBER");

/// The studio commit this build's `content.lock` names (`build.rs`); empty before the lock.
pub const STUDIO_LOCK: &str = env!("NAT20_TABLE_STUDIO_LOCK");

/// The writers' content at `studio` (CON-60 design §5): a git checkout's commit and whether any
/// file in it changed, untracked ones included; a copy without `.git` (the Fly image) by its `COMMIT` file, clean; else
/// `unknown` and dirty.
pub fn studio_checkout(studio: &Path) -> (String, bool) {
    if studio.join(".git").exists() {
        // Untracked files count here: a new deck or scene file changes the game (`git status`
        // still leaves out what studio's own `.gitignore` names).
        let git = |args: &[&str]| {
            Command::new("git")
                .args(args)
                .current_dir(studio)
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        };
        let commit = git(&["rev-parse", "HEAD"]).unwrap_or_else(|| "unknown".into());
        let dirty = git(&["status", "--porcelain"]).is_none_or(|status| !status.is_empty());
        return (commit, dirty);
    }
    match copied_commit(studio) {
        Some(commit) => (commit, false),
        None => ("unknown".into(), true),
    }
}

/// What ran, for `run.json`: the commit the table was built from. `table` is the checkout the
/// prompts were read from; `content` is the folder the pack was read under (its `scenarios/<pack>`'s parent): the studio checkout once `content.lock`
/// exists, the table's checkout before. The run is dirty when the build's Rust code had changes,
/// or the table's checkout has changes or sits on another commit (a binary built at A playing a
/// checkout pulled to B), or the writers' content has changes or sits on another commit than the
/// build's `content.lock` (CON-60 design §5).
pub fn build(table: &Path, content: &Path) -> Build {
    let built_dirty = env!("NAT20_TABLE_BUILD_DIRTY") == "true";
    let (checked, studio_commit, studio_dirty) = if STUDIO_LOCK.is_empty() {
        (checkout(content), None, false)
    } else {
        let (commit, dirty) = studio_checkout(content);
        let off_lock = commit != STUDIO_LOCK;
        (checkout(table), Some(commit), dirty || off_lock)
    };
    let (content_commit, content_dirty) = checked;
    Build {
        table_commit: BUILD_COMMIT.into(),
        studio_commit,
        studio_lock: (!STUDIO_LOCK.is_empty()).then(|| STUDIO_LOCK.to_string()),
        dirty: built_dirty || content_dirty || content_commit != BUILD_COMMIT || studio_dirty,
        engine_rev: nat20_api_server::adapter::engine_rev().into(),
        contract: nat20_api_contract::CONTRACT_VERSION.into(),
        schema_sha256: nat20_api_server::server::SCHEMA_SHA256.trim().into(),
        table: "rust".into(),
        os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
    }
}

/// The engine log's writer: each request and its answer as one line of `engine-log.jsonl`, the
/// shape TS's engine client writes (`{"request": …, "response": …}`). The first line it could not
/// write ends the log, and [`EngineLogFile::failed`] says so after the run. A line is written as
/// the engine answers, as TS's `appendFileSync` does, so a crash loses none.
#[derive(Clone)]
pub struct EngineLogFile {
    file: Arc<Mutex<File>>,
    failed: Arc<Mutex<Option<String>>>,
}

impl EngineLogFile {
    /// Creates `<run_dir>/engine-log.jsonl`.
    pub fn create(run_dir: &Path) -> Result<Self, String> {
        Self::at(
            run_dir,
            File::options().write(true).create(true).truncate(true),
        )
    }

    /// Goes on with the one there, for a story opened again.
    pub fn go_on(run_dir: &Path) -> Result<Self, String> {
        Self::at(run_dir, File::options().append(true))
    }

    fn at(run_dir: &Path, how: &std::fs::OpenOptions) -> Result<Self, String> {
        let path = run_dir.join("engine-log.jsonl");
        let file = how
            .open(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(EngineLogFile {
            file: Arc::new(Mutex::new(file)),
            failed: Arc::new(Mutex::new(None)),
        })
    }

    /// The engine's log callback.
    pub fn log(&self) -> EngineLog {
        let this = self.clone();
        Box::new(move |request: &Request, response: &Response| {
            // After a failed write the file may end in half a line: nothing more goes after it.
            if this.failed().is_some() {
                return;
            }
            #[derive(Serialize)]
            struct Line<'a> {
                request: &'a Request,
                response: &'a Response,
            }
            // A line that won't serialize breaks the log as a failed write does, never the run.
            let written = serde_json::to_string(&Line { request, response })
                .map_err(|e| e.to_string())
                .and_then(|line| {
                    writeln!(
                        this.file.lock().unwrap_or_else(PoisonError::into_inner),
                        "{line}"
                    )
                    .map_err(|e| e.to_string())
                });
            if let Err(e) = written {
                this.failed
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .get_or_insert_with(|| format!("the engine log could not be written: {e}"));
            }
        })
    }

    /// The first write that failed, if any.
    pub fn failed(&self) -> Option<String> {
        self.failed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A studio copy without `.git` is read by its `COMMIT` file and counts as clean; a folder with
    /// neither is unknown and dirty (CON-60 design §5).
    #[test]
    fn a_studio_copy_names_its_commit() {
        let dir = std::env::temp_dir().join(format!("studio-copy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        assert_eq!(studio_checkout(&dir), ("unknown".to_string(), true));
        std::fs::write(dir.join("COMMIT"), "0123abc\n").expect("COMMIT");
        assert_eq!(studio_checkout(&dir), ("0123abc".to_string(), false));
        assert_eq!(checkout(&dir), ("0123abc".to_string(), false));
        std::fs::remove_dir_all(&dir).expect("clean up");
    }

    /// A studio checkout with a new file nobody committed is dirty: the game reads it.
    #[test]
    fn an_untracked_studio_file_makes_the_run_dirty() {
        let dir = std::env::temp_dir().join(format!("studio-git-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let git = |args: &[&str]| {
            let ok = Command::new("git")
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .current_dir(&dir)
                .output()
                .expect("git")
                .status
                .success();
            assert!(ok, "git {args:?}");
        };
        git(&["init", "-q"]);
        std::fs::write(dir.join("a.json"), "{}").expect("a");
        git(&["add", "a.json"]);
        git(&["commit", "-q", "-m", "a"]);
        assert!(!studio_checkout(&dir).1);
        std::fs::write(dir.join("extra.json"), "{}").expect("extra");
        assert!(studio_checkout(&dir).1);
        std::fs::remove_dir_all(&dir).expect("clean up");
    }

    fn record(run_id: &str) -> RunRecord {
        RunRecord {
            run_format: RUN_FORMAT,
            run_id: run_id.into(),
            command: "nat20 new".into(),
            account: None,
            profile: None,
            settings: Value::Null,
            build: Build {
                table_commit: String::new(),
                studio_commit: None,
                studio_lock: None,
                dirty: false,
                engine_rev: String::new(),
                contract: String::new(),
                schema_sha256: String::new(),
                table: String::new(),
                os: String::new(),
            },
            seed: 1,
            seats: Seats {
                human: None,
                ai: Vec::new(),
            },
            plan: Vec::new(),
            adventure: Vec::new(),
            time_limit_min: 0,
            scenes: Vec::new(),
            started_at: String::new(),
            openings: Vec::new(),
            ended_at: None,
            ended: None,
            stop: None,
            campaign: None,
            roster: None,
        }
    }

    /// A write replaces run.json whole and leaves nothing beside it; a write that fails keeps
    /// the record already there.
    #[test]
    fn a_failed_write_keeps_the_record_there() {
        let dir = std::env::temp_dir().join(format!("nat20-run-record-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the folder");
        record("first").write(&dir).expect("the first write");
        record("second").write(&dir).expect("the second write");
        let read = || std::fs::read_to_string(dir.join("run.json")).expect("run.json");
        assert!(read().contains("\"second\""));
        assert!(!dir.join("run.json.new").exists());
        // A folder where the new file goes makes the write fail before run.json is touched.
        std::fs::create_dir(dir.join("run.json.new")).expect("the blocker");
        assert!(record("third").write(&dir).is_err());
        assert!(read().contains("\"second\""));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
