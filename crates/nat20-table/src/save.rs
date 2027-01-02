//! The exact save (saves design §3): what a table keeps after every beat, so its story opens where
//! it stopped.
//!
//! The record on disk already holds the game itself: the engine's requests, the transcript, the
//! seat's wire. A save adds what is only in memory, and how much of each of those files it stands
//! on; whatever a file holds past that is the beat that was lost.
//!
//! Every part of the table's state says of each of its fields, with `keeps!`, that it is of the
//! *story*, of the *scene*, or *not saved*. A new field does not compile until it is in one of the
//! three lists.
//!
//! A change to the rules leaves an exact save behind. For that a [`SceneSave`] is written at the
//! start of each scene: the party, and the *story* lists alone, so the story goes on from there.

use std::collections::BTreeMap;
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use nat20_api_contract::{CameTo, Handle, LeftScene, Roster};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The run folder's save, rewritten after every beat.
pub const SAVE_JSON: &str = "save.json";

/// The run folder's save of the scene's start, rewritten when a scene opens.
pub const SCENE_SAVE_JSON: &str = "scene-save.json";

/// The scene save's format. Raise it by hand when a change makes the old ones unreadable: every
/// story saved under another number is then deleted (saves design §5), and the PR says so.
pub const SCENE_FORMAT: u32 = 2;

/// The run folder's log of the engine's requests and answers.
pub const ENGINE_LOG: &str = "engine-log.jsonl";

/// The record's files that only grow, as a save counts them.
pub const RECORD: [&str; 6] = [
    ENGINE_LOG,
    crate::seat::SEAT_WIRE_JSONL,
    crate::seat::ANSWERS_JSONL,
    "transcript.jsonl",
    "inputs.jsonl",
    crate::suggest::LOG_FILE,
];

/// One part of the table's state as it is kept, each field under its own name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kept {
    /// What outlives the scene.
    pub story: Map<String, Value>,
    /// What only this scene needs.
    pub scene: Map<String, Value>,
}

/// Puts a field's value under its name.
pub(crate) fn put<T: Serialize>(
    kept: &mut Map<String, Value>,
    name: &str,
    value: &T,
) -> Result<(), String> {
    let value = serde_json::to_value(value).map_err(|e| format!("{name} is not kept: {e}"))?;
    kept.insert(name.into(), value);
    Ok(())
}

/// Takes a field's value back from under its name.
pub(crate) fn take<T: DeserializeOwned>(
    kept: &mut Map<String, Value>,
    name: &str,
    into: &mut T,
) -> Result<(), String> {
    let value = kept
        .remove(name)
        .ok_or_else(|| format!("the save has no {name}"))?;
    *into = serde_json::from_value(value)
        .map_err(|e| format!("the save's {name} is not this build's: {e}"))?;
    Ok(())
}

/// [`take`] for a field added since [`SCENE_FORMAT`] was last raised: an older save has none, and
/// its story goes on without it.
pub(crate) fn take_if_there<T: DeserializeOwned>(
    kept: &mut Map<String, Value>,
    name: &str,
    into: &mut T,
) -> Result<(), String> {
    if kept.contains_key(name) {
        take(kept, name, into)
    } else {
        Ok(())
    }
}

/// Nothing of the save may be left over: a field this build does not know is another build's.
pub(crate) fn nothing_left(kept: &Map<String, Value>) -> Result<(), String> {
    match kept.keys().next() {
        Some(name) => Err(format!("the save's {name} is not this build's")),
        None => Ok(()),
    }
}

/// Says what a struct keeps in a save: `kept` reads it and `take_back` puts it back, both over
/// every field, so one missing from the lists is a compile error.
macro_rules! keeps {
    ($part:ident {
        story: [$($story:ident),* $(,)?],
        $(story_since: [$($since:ident),* $(,)?],)?
        scene: [$($scene:ident),* $(,)?],
        not_saved: [$($left:ident),* $(,)?] $(,)?
    }) => {
        impl $part {
            /// What a save keeps of it.
            pub(crate) fn kept(&self) -> Result<$crate::save::Kept, String> {
                let $part { $($story,)* $($($since,)*)? $($scene,)* $($left: _,)* } = self;
                #[allow(unused_mut)]
                let mut kept = $crate::save::Kept::default();
                $($crate::save::put(&mut kept.story, stringify!($story), $story)?;)*
                $($($crate::save::put(&mut kept.story, stringify!($since), $since)?;)*)?
                $($crate::save::put(&mut kept.scene, stringify!($scene), $scene)?;)*
                Ok(kept)
            }

            /// Puts back what a save kept of it.
            pub(crate) fn take_back(&mut self, mut kept: $crate::save::Kept) -> Result<(), String> {
                let $part { $($story,)* $($($since,)*)? $($scene,)* $($left: _,)* } = self;
                $($crate::save::take(&mut kept.story, stringify!($story), $story)?;)*
                $($($crate::save::take_if_there(&mut kept.story, stringify!($since), $since)?;)*)?
                $($crate::save::take(&mut kept.scene, stringify!($scene), $scene)?;)*
                $crate::save::nothing_left(&kept.story)?;
                $crate::save::nothing_left(&kept.scene)
            }

            /// Puts back what outlives a scene, and leaves the rest as it is.
            pub(crate) fn take_back_story(
                &mut self,
                mut story: serde_json::Map<String, serde_json::Value>,
            ) -> Result<(), String> {
                let $part { $($story,)* $($($since,)*)? $($scene: _,)* $($left: _,)* } = self;
                $($crate::save::take(&mut story, stringify!($story), $story)?;)*
                $($($crate::save::take_if_there(&mut story, stringify!($since), $since)?;)*)?
                $crate::save::nothing_left(&story)
            }
        }
    };
}
pub(crate) use keeps;

/// Where the table's readers stand in the engine's log.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EngineMark {
    /// The log's length.
    pub head: u64,
    /// Where a reader that has not read yet starts.
    pub origin: u64,
    /// The number of the next request.
    pub next_id: u64,
    /// Up to where each reader has read.
    pub readers: BTreeMap<String, u64>,
}

/// A table between two beats.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Save {
    /// The loop's steps so far.
    pub beat: u64,
    /// The engine.
    pub engine: EngineMark,
    /// The table's state.
    pub table: Kept,
    /// The loop's own.
    pub turns: Kept,
    /// The scenes played and passed over.
    pub scenes: Kept,
    /// The Narrator's tools.
    pub dm_tools: Kept,
    /// What each agent carries from one session to the next, by handle; `dm` is the Narrator.
    pub agents: BTreeMap<String, Value>,
    /// The player's answers to a beat that was struck, not taken yet (see [`crate::seat::Past`]).
    pub unplayed: Vec<crate::seat::Unplayed>,
    /// The moves the human was offered lately, for the suggester.
    pub offered: Vec<String>,
    /// How many bytes of each file of [`RECORD`] the save stands on.
    pub record: BTreeMap<String, u64>,
}

/// The build that wrote a save.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedBy {
    /// Its commit, as `run.json` names it.
    pub commit: String,
    /// Its version, as the player is told it.
    pub number: String,
}

impl SavedBy {
    /// This build.
    pub fn here() -> Self {
        SavedBy {
            commit: crate::run_record::BUILD_COMMIT.into(),
            number: crate::run_record::BUILD_NUMBER.into(),
        }
    }
}

/// A story at the start of a scene: what goes on when the rules have changed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneSave {
    /// [`SCENE_FORMAT`].
    pub format: u32,
    /// Who wrote it.
    pub build: SavedBy,
    /// The scene.
    pub scene: String,
    /// Whose characters are in it, the dead among them.
    pub party: Vec<Handle>,
    /// The party's dead.
    pub dead: Vec<Handle>,
    /// The engine's scene flags.
    pub flags: Vec<String>,
    /// The party as the engine saves it.
    pub roster: Roster,
    /// The scenes the party has been in, as they left them (API-128). A save from before has
    /// none: each loads from its file.
    #[serde(default)]
    pub left: Vec<LeftScene>,
    /// Who came with the party into this scene (API-128).
    #[serde(default)]
    pub came_to: Option<CameTo>,
    /// The story's part of the table's state.
    pub table: Map<String, Value>,
    /// The loop's own.
    pub turns: Map<String, Value>,
    /// The scenes played and passed over, this one last.
    pub scenes: Map<String, Value>,
    /// The Narrator's tools.
    pub dm_tools: Map<String, Value>,
    /// What each agent carries from one session to the next, by handle; `dm` is the Narrator.
    pub agents: BTreeMap<String, Value>,
}

/// What a scene save is to this build.
#[derive(Debug)]
pub enum SceneStart {
    /// One it reads.
    Save(Box<SceneSave>),
    /// One of another format, by the build that wrote it: its story can't go on.
    Another(SavedBy),
}

impl SceneSave {
    /// Writes the save into `dir`, in place of the scene's before.
    pub fn write(&self, dir: &Path) -> Result<(), String> {
        write_whole(dir, SCENE_SAVE_JSON, self)
    }

    /// The scene save in `dir`.
    pub fn read(dir: &Path) -> Result<SceneStart, String> {
        /// What every format has.
        #[derive(Deserialize)]
        struct Any {
            format: u32,
            build: SavedBy,
        }
        let path = dir.join(SCENE_SAVE_JSON);
        let failed = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let text = std::fs::read(&path).map_err(|e| failed(&e))?;
        let any: Any = serde_json::from_slice(&text).map_err(|e| failed(&e))?;
        if any.format != SCENE_FORMAT {
            return Ok(SceneStart::Another(any.build));
        }
        let save = serde_json::from_slice(&text).map_err(|e| failed(&e))?;
        Ok(SceneStart::Save(Box::new(save)))
    }
}

/// Writes `save` into `dir` as `name`, in place of the one before: there is a whole one at any
/// moment.
fn write_whole(dir: &Path, name: &str, save: &impl Serialize) -> Result<(), String> {
    let (path, new) = (dir.join(name), dir.join(format!("{name}.new")));
    let text = serde_json::to_vec(save).map_err(|e| e.to_string())?;
    std::fs::File::create(&new)
        .and_then(|mut file| {
            file.write_all(&text)?;
            file.sync_data()
        })
        .and_then(|()| std::fs::rename(&new, &path))
        .map_err(|e| format!("could not write {}: {e}", path.display()))
}

/// Where the beats the table struck when it opened its story again are kept, one folder an opening.
const STRUCK: &str = "struck";

/// How long `dir/name` is; 0 when it is not there.
pub fn length(dir: &Path, name: &str) -> u64 {
    std::fs::metadata(dir.join(name)).map_or(0, |m| m.len())
}

impl Save {
    /// Writes the save into `dir`, in place of the one before.
    pub fn write(&self, dir: &Path) -> Result<(), String> {
        write_whole(dir, SAVE_JSON, self)
    }

    /// Whether the files the save stands on are all there; one that is not may still arrive, and
    /// says nothing of the save.
    pub fn arrived(&self, dir: &Path) -> Result<(), String> {
        for (name, stands) in &self.record {
            if *stands > 0 {
                let path = dir.join(name);
                std::fs::metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            }
        }
        Ok(())
    }

    /// The save in `dir`; an error for one that is damaged or another build's.
    pub fn read(dir: &Path) -> Result<Save, String> {
        let path = dir.join(SAVE_JSON);
        let text = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_slice(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// What `name` in `dir` holds: the part the save stands on, and the beat after it, which is
    /// lost.
    pub fn halves(&self, dir: &Path, name: &str) -> Result<(String, String), String> {
        let stands = self.record.get(name).copied().unwrap_or_default();
        if length(dir, name) == 0 && stands == 0 {
            return Ok(Default::default());
        }
        let mut text = std::fs::read(dir.join(name)).map_err(|e| format!("{name}: {e}"))?;
        let at = usize::try_from(stands).map_err(|e| e.to_string())?;
        if text.len() < at {
            return Err(format!("{name} is shorter than its save"));
        }
        let mut lost = text.split_off(at);
        // A line the process did not finish is no line.
        let whole = lost.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
        lost.truncate(whole);
        let read = |text| String::from_utf8(text).map_err(|e| format!("{name}: {e}"));
        Ok((read(text)?, read(lost)?))
    }

    /// Strikes the lost beat from the record in `dir`: each file ends where the save stands, and
    /// what it held after that is moved to `struck/<n>/`, so the story goes on from a whole record
    /// and nothing that was played is thrown away.
    pub fn strike(&self, dir: &Path) -> Result<(), String> {
        let mut into = None;
        for name in RECORD {
            let stands = self.record.get(name).copied().unwrap_or_default();
            if length(dir, name) <= stands {
                continue;
            }
            let into = match &into {
                Some(into) => into,
                None => into.insert(next_struck(dir)?),
            };
            strike_one(&dir.join(name), stands, &into.join(name))
                .map_err(|e| format!("could not strike {name}: {e}"))?;
        }
        Ok(())
    }
}

/// A new folder under `dir/struck`, numbered from 1.
fn next_struck(dir: &Path) -> Result<PathBuf, String> {
    let into = (1u32..)
        .map(|n| dir.join(STRUCK).join(n.to_string()))
        .find(|into| !into.exists())
        .ok_or("no number is left")?;
    std::fs::create_dir_all(&into).map_err(|e| format!("{}: {e}", into.display()))?;
    Ok(into)
}

/// Moves what `file` holds past `stands` into `into`. The copy is whole before the file is cut.
fn strike_one(file: &Path, stands: u64, into: &Path) -> std::io::Result<()> {
    let mut from = std::fs::File::options().read(true).write(true).open(file)?;
    from.seek(SeekFrom::Start(stands))?;
    let mut copy = std::fs::File::create(into)?;
    std::io::copy(&mut from, &mut copy)?;
    copy.sync_data()?;
    from.set_len(stands)
}
