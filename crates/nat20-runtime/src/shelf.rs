//! Where the agents of one table are kept on the device (CON-98, design
//! `docs/design/agents-on-device-design.md` §3), so a run goes on after the system took the app away:
//! a file per agent with its last turn as it stood between two steps, its session's history in it.
//! The device alone holds them, and no token or sign-in is among them.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use nat20_seat_contract::AgentMind;

use crate::pack::pack_id;
use crate::session::Checkpoint;

/// How long a table no one came back to is kept.
const KEPT_FOR: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// An agent's last turn.
#[derive(Serialize, Deserialize)]
pub(crate) struct Kept {
    pub(crate) agent: String,
    pub(crate) session: u64,
    /// What the session thinks with, when not its pack's model and effort.
    #[serde(default)]
    pub(crate) mind: Option<AgentMind>,
    pub(crate) wake: String,
    pub(crate) limit_ms: u64,
    /// How many of the turn's calls the table has answered.
    pub(crate) ops: u64,
    pub(crate) turn: Checkpoint,
}

/// One table's agents in a folder of the app's.
pub struct Shelf {
    folder: PathBuf,
}

impl Shelf {
    /// The shelf in `root`, a folder with nothing else in it, of the table whose agents `token`
    /// runs. The token is the game's alone, so no other game finds what this one kept; the folder is
    /// named by its hash. Tables left long ago are cleared away.
    pub fn new(root: &Path, token: &str) -> Self {
        let folder = root.join(pack_id(token.as_bytes()));
        for old in fs::read_dir(root).into_iter().flatten().flatten() {
            let kept = old.metadata().and_then(|data| data.modified());
            let long_ago = kept.is_ok_and(|at| {
                let age = SystemTime::now().duration_since(at);
                age.is_ok_and(|age| age > KEPT_FOR)
            });
            if long_ago && old.path() != folder {
                let _ = fs::remove_dir_all(old.path());
            }
        }
        Shelf { folder }
    }

    /// What is kept; a file that doesn't read, as one of another version, is as good as none.
    pub(crate) fn read(&self) -> Vec<Kept> {
        let files = fs::read_dir(&self.folder).into_iter().flatten().flatten();
        files
            .filter(|file| file.path().extension().is_some_and(|ext| ext == "json"))
            .filter_map(|file| serde_json::from_slice(&fs::read(file.path()).ok()?).ok())
            .collect()
    }

    /// Keeps an agent's turn in the place of the one before it, whole or not at all. When it can't,
    /// the one before goes too: its calls were answered since.
    pub(crate) fn keep(&self, kept: &Kept) {
        let file = self
            .folder
            .join(pack_id(kept.agent.as_bytes()))
            .with_extension("json");
        if self.write(&file, kept).is_err() {
            let _ = fs::remove_file(file);
        }
    }

    fn write(&self, file: &Path, kept: &Kept) -> std::io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let new = file.with_extension("new");
        fs::write(&new, serde_json::to_vec(kept)?)?;
        fs::rename(new, file)
    }
}
