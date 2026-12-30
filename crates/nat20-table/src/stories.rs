//! The stories this machine keeps (saves design §7), so a restarted server knows them and a
//! phone's link goes on working.
//!
//! A story is the run's folder, which holds its save, and one small file here that says which
//! table it was, whose link opens it and what it plays: `<run>.json`, for this user only. The
//! tokens are in that file and never in the save (R9). A story that ended has no file.

use std::{
    fs::{self, File, TryLockError},
    path::{Path, PathBuf},
    time::Duration,
};

use nat20_seat_contract::TableSource;
use serde::{Deserialize, Serialize};

use crate::home;
use crate::save::{SAVE_JSON, SCENE_SAVE_JSON};

/// One story a phone can come back to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Story {
    /// Its table's number: `3` for `t3`.
    pub table: u64,
    /// The seat's token, as its link has it.
    pub seat_token: String,
    /// The relay's and the agents' token.
    pub relay_token: String,
    /// The run's folder.
    pub run_dir: PathBuf,
    /// How many times it was opened again.
    pub openings: u64,
    /// Its save of the last beat no longer opens; the scene's does.
    #[serde(default)]
    pub outdated: bool,
    /// The adventure's title, in the table's language.
    pub title: String,
    /// What the table plays, as it was asked for.
    pub source: TableSource,
}

impl Story {
    /// The run's name, which names the story's file too.
    pub fn name(&self) -> &str {
        run_name(&self.run_dir)
    }
}

/// The name of the run in `run_dir`.
pub fn run_name(run_dir: &Path) -> &str {
    let name = run_dir.file_name().and_then(|name| name.to_str());
    name.unwrap_or_default()
}

/// The name of the server's own lock; no run has it, since a run's name ends in its time.
const SERVER: &str = "server";

/// The folder the stories' files are in.
#[derive(Debug, Clone)]
pub struct Shelf(PathBuf);

/// The leave to write in a run's folder, or to keep the stories at all: one has it at a time, in
/// this process or another. Dropped, it lets the next one in.
pub struct Hold {
    _locked: File,
}

impl Shelf {
    /// The stories in `dir`, made when the first one is written.
    pub fn new(dir: PathBuf) -> Self {
        Shelf(dir)
    }

    fn file(&self, run: &str, kind: &str) -> PathBuf {
        self.0.join(format!("{run}.{kind}"))
    }

    /// Writes `story` down, in place of what was said of it before.
    pub fn write(&self, story: &Story) -> Result<(), String> {
        let path = self.file(story.name(), "json");
        let text = serde_json::to_vec_pretty(story).map_err(|e| e.to_string())?;
        // Beside it first, so there is a whole one at any moment.
        let new = self.file(story.name(), "json.new");
        home::write_private(&new, &text)
            .and_then(|()| fs::rename(&new, &path))
            .map_err(|e| format!("could not write {}: {e}", path.display()))
    }

    /// Every story here; one this build can't read is left alone and said on stderr.
    pub fn stories(&self) -> Vec<Story> {
        let Ok(entries) = fs::read_dir(&self.0) else {
            return Vec::new();
        };
        let paths = entries.filter_map(|e| Some(e.ok()?.path()));
        paths
            .filter(|path| path.extension().is_some_and(|x| x == "json"))
            .filter_map(|path| {
                let text = fs::read(&path).map_err(|e| e.to_string());
                let story =
                    text.and_then(|t| serde_json::from_slice(&t).map_err(|e| e.to_string()));
                story
                    .inspect_err(|why| eprintln!("nat20: {} is no story: {why}", path.display()))
                    .ok()
            })
            .collect()
    }

    /// The story is over, or goes on under another name: its file and its saves go, and the run's
    /// record stays (R8).
    pub fn forget(&self, run_dir: &Path) {
        let run = run_name(run_dir);
        for file in [
            self.file(run, "json"),
            self.file(run, "lock"),
            run_dir.join(SAVE_JSON),
            run_dir.join(SCENE_SAVE_JSON),
        ] {
            let _ = fs::remove_file(file);
        }
    }

    /// Waits, `patience` at most, until no table writes in `run_dir`: one that was stopped is
    /// writing its end.
    pub async fn hold(&self, run_dir: &Path, patience: Duration) -> Result<Hold, String> {
        let held = self.lock(run_name(run_dir), patience).await?;
        held.ok_or_else(|| format!("another table still plays {}", run_dir.display()))
    }

    /// Waits, `patience` at most, until no other server keeps the stories here: each server counts
    /// the tables and their openings by itself, so two would give one number twice.
    pub async fn keep(&self, patience: Duration) -> Result<Hold, String> {
        let mut kept = self.lock(SERVER, Duration::ZERO).await?;
        if kept.is_none() && !patience.is_zero() {
            eprintln!("nat20: waiting for the server before this one to write its tables' ends");
            kept = self.lock(SERVER, patience).await?;
        }
        kept.ok_or_else(|| format!("another server keeps the stories in {}", self.0.display()))
    }

    /// The lock `name`, or `None` when another still has it after `patience`.
    async fn lock(&self, name: &str, patience: Duration) -> Result<Option<Hold>, String> {
        let path = self.file(name, "lock");
        let failed = |e: std::io::Error| format!("{}: {e}", path.display());
        fs::create_dir_all(&self.0).map_err(failed)?;
        let mut how = File::options();
        how.create(true).truncate(false).write(true);
        let file = how.open(&path).map_err(failed)?;
        let until = tokio::time::Instant::now() + patience;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Some(Hold { _locked: file })),
                Err(TryLockError::Error(e)) => return Err(failed(e)),
                Err(TryLockError::WouldBlock) if tokio::time::Instant::now() > until => {
                    return Ok(None);
                }
                Err(TryLockError::WouldBlock) => {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_story_is_known_until_it_ends() {
        let dir = std::env::temp_dir().join(format!("nat20-shelf-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let run_dir = dir.join("runs/the_silent_mill-now");
        fs::create_dir_all(&run_dir).unwrap();
        for save in [SAVE_JSON, SCENE_SAVE_JSON] {
            fs::write(run_dir.join(save), "{}").unwrap();
        }
        fs::write(run_dir.join("transcript.jsonl"), "").unwrap();
        let source = r#"{"kind": "adventure", "adventure": "the_silent_mill"}"#;
        let story = Story {
            table: 3,
            seat_token: "seat".into(),
            relay_token: "relay".into(),
            run_dir: run_dir.clone(),
            openings: 0,
            outdated: false,
            title: "The Silent Mill".into(),
            source: serde_json::from_str(source).unwrap(),
        };
        let shelf = Shelf::new(dir.join("stories"));
        assert_eq!(shelf.stories(), []);
        shelf.write(&story).unwrap();
        let opened = Story {
            openings: 1,
            ..story
        };
        shelf.write(&opened).unwrap();
        fs::write(dir.join("stories/another.json"), "not a story").unwrap();
        assert_eq!(shelf.stories(), [opened]);

        // One table at a time writes in the run's folder.
        let hold = shelf.hold(&run_dir, Duration::ZERO).await.unwrap();
        assert!(shelf.hold(&run_dir, Duration::ZERO).await.is_err());
        drop(hold);
        assert!(shelf.hold(&run_dir, Duration::ZERO).await.is_ok());

        // One server at a time counts the tables.
        let kept = shelf.keep(Duration::ZERO).await.unwrap();
        assert!(shelf.keep(Duration::ZERO).await.is_err());
        drop(kept);
        assert!(shelf.keep(Duration::ZERO).await.is_ok());

        shelf.forget(&run_dir);
        assert_eq!(shelf.stories(), []);
        for save in [SAVE_JSON, SCENE_SAVE_JSON] {
            assert!(!run_dir.join(save).exists());
        }
        assert!(
            run_dir.join("transcript.jsonl").exists(),
            "the record stays"
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
