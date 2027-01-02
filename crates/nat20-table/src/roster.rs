//! The party between runs (API-45, TS `game/src/play/roster.ts`): `rosters/<name>.json` holds
//! what the engine's `save_roster` returned, as is, and `new_session{roster}` reads it back.
//! Rosters stay out of the repo, like run folders (`rosters/` is gitignored).
//!
//! The hash chain: each save appends `{run_id, sha256, at}` to `rosters/<name>.chain.jsonl`, and
//! `run.json` records the roster's sha256 when the run loaded it and when it saved it. A roster
//! whose file has neither of the last two logged hashes was changed by hand: the run says so and
//! plays on.
//!
//! One game at a time plays a party: `Party::open` takes an exclusive lock on `<name>.lock` there
//! before it reads the roster and holds it until the game's last save, across processes (two
//! `nat20-dev play`, or one beside `nat20 serve`) as within one. The system lets go of it when
//! the process ends, however it ends.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nat20_api_contract::{Command, CommandResult, ROSTER_FORMAT, Roster};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::engine::GameEngine;
use crate::state::TableEngine;

/// How a run starts its saved party.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PartyChoice {
    /// The saved party plays on.
    Continue,
    /// The pack's characters start, and replace the saved party at the end.
    New,
    /// The saved party's last journey again from where it began, with the party and the world as
    /// the engine kept them then (API-51).
    Again,
}

/// Whether the roster file is the one its last save wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Chain {
    /// Its hash is one of the last two logged.
    Held,
    /// It differs from both: a hand edit.
    Broken,
    /// No save was logged for it.
    Unlogged,
}

/// `run.json`'s `roster`: which roster the run used, and its hash in and out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RosterRecord {
    /// Its name.
    pub name: String,
    /// How the run started it.
    pub party: PartyChoice,
    /// The sha256 of the file the run loaded; null for a new party.
    pub loaded_sha256: Option<String>,
    /// The chain of the file loaded; null for a new party.
    pub chain: Option<Chain>,
    /// The sha256 of the file the run saved; null when nothing was saved.
    pub saved_sha256: Option<String>,
    /// Why nothing was saved on exit, when nothing was.
    pub not_saved: Option<String>,
    /// When the save on exit failed: the last night's save, which the roster file still holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub night_sha256: Option<String>,
}

/// A saved roster read back.
#[derive(Debug, Clone)]
pub struct SavedRoster {
    /// The party as the engine saved it.
    pub roster: Roster,
    /// Its file's sha256.
    pub sha256: String,
    /// Whether its last save wrote that file.
    pub chain: Chain,
}

/// The party a run plays and saves: read and checked before anything starts.
#[derive(Debug, Clone)]
pub struct Party {
    /// Where the roster lives: `rosters/`.
    pub dir: PathBuf,
    /// Its name.
    pub name: String,
    /// How the run starts it.
    pub choice: PartyChoice,
    /// What the engine's session starts from; none for a new party.
    pub loaded: Option<SavedRoster>,
    /// The lock on `<name>.lock`, shared by every copy: let go when the last one goes.
    _lock: Arc<Lock>,
}

impl Party {
    /// The characters the saved party holds dead (API-122). The engine builds none of them
    /// again, unless they ride with a caravan on the road: [`crate::live::check_party`] asks it
    /// whose seats are empty.
    pub fn dead(&self) -> Vec<String> {
        let characters = self.loaded.iter().flat_map(|l| &l.roster.characters);
        let dead = characters.filter(|c| c.dead);
        dead.map(|c| c.handle.0.clone()).collect()
    }

    /// Takes the party called `name` in `dir` for this game, then reads its roster and checks it
    /// can start as `asked` (`continue` unless said otherwise). A `continue` with no saved file
    /// starts a new party. Refused while another game, in any process, plays it.
    pub fn open(dir: &Path, name: &str, asked: PartyChoice) -> Result<Party, String> {
        Party::take(dir, name)?.read(asked)
    }

    /// Takes the party called `name` in `dir` for this game and reads nothing yet: whatever
    /// decides how it starts is read while no other game can change it. Refused while another
    /// game, in any process, plays it.
    pub fn take(dir: &Path, name: &str) -> Result<Taken, String> {
        if !is_roster_name(name) {
            return Err(format!(
                "{name}: a roster's name is lowercase letters, digits and dashes, not starting with a dash"
            ));
        }
        Ok(Taken {
            dir: dir.to_path_buf(),
            name: name.to_owned(),
            lock: lock(dir, name)?,
        })
    }
}

/// A party taken for a game and not read yet ([`Party::take`]).
#[derive(Debug)]
pub struct Taken {
    dir: PathBuf,
    name: String,
    lock: Lock,
}

impl Taken {
    /// Reads the roster and checks it can start as `asked`, as [`Party::open`] says.
    pub fn read(self, asked: PartyChoice) -> Result<Party, String> {
        let Taken { dir, name, lock } = self;
        let saved = if asked == PartyChoice::New {
            None
        } else {
            read_roster(&dir, &name).map_err(|why| format!("{name}: {why}"))?
        };
        let (choice, loaded) = match (asked, saved) {
            (PartyChoice::New, _) | (PartyChoice::Continue, None) => (PartyChoice::New, None),
            (PartyChoice::Again, None) => {
                return Err(format!(
                    "{name}: this party has no journey to play again yet."
                ));
            }
            (asked, Some(saved)) => {
                if asked == PartyChoice::Again {
                    let Some(roster) = replay_roster(&saved.roster) else {
                        return Err(format!(
                            "{name}: this party has no journey to play again yet."
                        ));
                    };
                    (asked, Some(SavedRoster { roster, ..saved }))
                } else {
                    (asked, Some(saved))
                }
            }
        };
        Ok(Party {
            dir,
            name,
            choice,
            loaded,
            _lock: Arc::new(lock),
        })
    }
}

impl Party {
    /// The run's record of it, before anything was saved.
    pub fn record(&self) -> RosterRecord {
        RosterRecord {
            name: self.name.clone(),
            party: self.choice,
            loaded_sha256: self.loaded.as_ref().map(|l| l.sha256.clone()),
            chain: self.loaded.as_ref().map(|l| l.chain),
            saved_sha256: None,
            not_saved: None,
            night_sha256: None,
        }
    }

    /// The transcript's line for it, as TS logs it at the start.
    pub fn line(&self) -> String {
        match &self.loaded {
            None => format!("a new party, saved as {} when the run ends", self.name),
            Some(loaded) => format!(
                "the party saved as {}{}: {}{}",
                self.name,
                if self.choice == PartyChoice::Again {
                    ", playing its last journey again from where it began"
                } else {
                    ""
                },
                roster_line(&loaded.roster),
                if loaded.chain == Chain::Broken {
                    "; its file was changed after its last save"
                } else {
                    ""
                },
            ),
        }
    }

    /// This party as its file holds it now, under the same lock: what a save of this game
    /// wrote, for the adventure that follows to start from (CON-155).
    pub fn as_saved(&self) -> Result<Party, String> {
        Ok(Party {
            choice: PartyChoice::Continue,
            loaded: read_roster(&self.dir, &self.name)?,
            ..self.clone()
        })
    }

    /// Asks the engine for the party and writes it: the sha256, or why nothing was saved.
    pub async fn save(&self, engine: &GameEngine, run_id: &str) -> Result<String, String> {
        save_roster(engine, &self.dir, &self.name, run_id).await
    }

    /// This party holding `roster`, which no file has yet: what the adventure that follows is
    /// asked to take before the party's file changes (CON-155).
    pub fn holding(&self, roster: Roster) -> Party {
        Party {
            choice: PartyChoice::Continue,
            loaded: Some(SavedRoster {
                roster,
                sha256: String::new(),
                chain: Chain::Unlogged,
            }),
            ..self.clone()
        }
    }

    /// Writes `roster` as this party's file: the sha256, or why nothing was saved.
    pub fn write(&self, roster: &Roster, run_id: &str) -> Result<String, String> {
        write_roster(&self.dir, &self.name, roster, run_id)
    }
}

/// A roster's name: lowercase letters, digits and dashes, not starting with a dash.
pub fn is_roster_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// A lock on an open file, let go by name when it is dropped. Closing the file is not enough: a
/// process started at that moment (`git`, for a run's record) has its own copy of the open file
/// until it becomes its program, and the lock would last as long as that copy.
#[derive(Debug)]
struct Lock(File);

impl Drop for Lock {
    fn drop(&mut self) {
        // Closing the file lets it go too, if a moment later.
        let _ = self.0.unlock();
    }
}

/// The lock on `<name>.lock` in `dir`, taken now or refused.
fn lock(dir: &Path, name: &str) -> Result<Lock, String> {
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("{name}: cannot make {}: {e}", dir.display()))?;
    let path = dir.join(format!("{name}.lock"));
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|e| format!("{name}: cannot open {}: {e}", path.display()))?;
    match file.try_lock() {
        Ok(()) => Ok(Lock(file)),
        Err(TryLockError::WouldBlock) => Err(format!(
            "{name}: another table is playing this party, or a stopped one is still saving it: a `nat20 serve` table (`nat20 ls` lists it, `nat20 stop` ends it; a stopped one leaves the list while it saves) or a `nat20-dev play` (Ctrl+C ends it). Stop it, or try again shortly."
        )),
        Err(TryLockError::Error(e)) => Err(format!("{name}: cannot lock {}: {e}", path.display())),
    }
}

/// Saves made by this process, for their temp files' names.
static SAVES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn roster_file(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}.json"))
}

fn chain_file(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}.chain.jsonl"))
}

fn sha256(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The saved roster called `name`, or none when there is none.
pub fn read_roster(dir: &Path, name: &str) -> Result<Option<SavedRoster>, String> {
    let file = roster_file(dir, name);
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", file.display())),
    };
    let hash = sha256(&text);
    let log = match std::fs::read_to_string(chain_file(dir, name)) {
        Ok(log) => log,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", chain_file(dir, name).display())),
    };
    let logged: Vec<Option<String>> = log
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            serde_json::from_str::<serde_json::Value>(line)
                .ok()
                .and_then(|v| v.get("sha256")?.as_str().map(str::to_owned))
        })
        .collect();
    // A save logs its hash before it replaces the file, so a crash in between leaves the file the
    // save before it wrote: either of the last two logged hashes is a file a save wrote.
    let chain = if logged.is_empty() {
        Chain::Unlogged
    } else if logged[logged.len().saturating_sub(2)..]
        .iter()
        .any(|h| h.as_deref() == Some(hash.as_str()))
    {
        Chain::Held
    } else {
        Chain::Broken
    };
    // The format first: a party saved by another version may hold fields this one doesn't know,
    // and its refusal says so rather than that the file is not a party.
    let value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| format!("{} is not a saved party: {e}", file.display()))?;
    if let Some(refused) = value
        .get("format")
        .and_then(serde_json::Value::as_u64)
        .and_then(refusal)
    {
        return Err(refused.to_owned());
    }
    let roster: Roster = serde_json::from_value(value).map_err(|e| {
        format!(
            "{} is not a saved party: it needs a characters list, each with a handle, a pregen and a level ({e})",
            file.display()
        )
    })?;
    Ok(Some(SavedRoster {
        roster,
        sha256: hash,
        chain,
    }))
}

/// Writes `roster` as `name` and logs its hash for `run_id`. The file is written whole, its hash
/// logged, and only then renamed over the old one: a crash at any point leaves a roster a save
/// wrote, and a failed log leaves the old roster in place. Returns the sha256.
pub fn write_roster(
    dir: &Path,
    name: &str,
    roster: &Roster,
    run_id: &str,
) -> Result<String, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let text = serde_json::to_string_pretty(roster).map_err(|e| e.to_string())? + "\n";
    let file = roster_file(dir, name);
    let hash = sha256(&text);
    // A temp file of its own, so two saves never write into one.
    let tmp = dir.join(format!(
        "{name}.json.{}-{}.tmp",
        std::process::id(),
        SAVES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let entry =
        serde_json::json!({"run_id": run_id, "sha256": hash, "at": nat20_runtime::now_iso()});
    let saved = std::fs::write(&tmp, &text)
        .map_err(|e| format!("{}: {e}", tmp.display()))
        .and_then(|()| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(chain_file(dir, name))
                .and_then(|mut log| writeln!(log, "{entry}"))
                .map_err(|e| format!("{}: {e}", chain_file(dir, name).display()))
        })
        .and_then(|()| {
            std::fs::rename(&tmp, &file).map_err(|e| format!("{}: {e}", file.display()))
        });
    if saved.is_err() {
        // A failed save leaves no temp file behind.
        let _ = std::fs::remove_file(&tmp);
    }
    saved.map(|()| hash)
}

/// Asks the engine for the party and writes it as `name`. A party with nobody in it (no scene was
/// loaded) is not written, so the saved roster stays as it was. Returns the sha256, or why
/// nothing was saved.
pub async fn save_roster(
    engine: &GameEngine,
    dir: &Path,
    name: &str,
    run_id: &str,
) -> Result<String, String> {
    let roster = held_by(engine).await?;
    write_roster(dir, name, &roster, run_id)
}

/// The party as the engine holds it now: what a save would write. A party with nobody in it (no
/// scene was loaded) is none.
pub async fn held_by(engine: &GameEngine) -> Result<Roster, String> {
    let answer = engine.request("dm", Command::SaveRoster).await?;
    let roster = match answer.result {
        Some(CommandResult::SaveRoster { roster, .. }) if answer.ok => roster,
        _ => {
            let why = answer.error.map(|e| e.message).unwrap_or_default();
            return Err(format!("the engine refused save_roster: {why}"));
        }
    };
    if roster.characters.is_empty() {
        return Err("the party never reached a scene".into());
    }
    Ok(roster)
}

/// Why a party saved in roster `format` can't be carried on, in one plain line; none when it can.
pub fn refusal(format: u64) -> Option<&'static str> {
    use std::cmp::Ordering;
    match format.cmp(&u64::from(ROSTER_FORMAT)) {
        Ordering::Equal => None,
        Ordering::Greater => Some(
            "this party was saved by a newer version of the game, which this version can't read. Its file stays as it is. To play it, update the game; to play now, start a new party.",
        ),
        Ordering::Less => Some(
            "this party was saved by an older version of the game, which this version can't read. Its file stays as it is. To play now, start a new party.",
        ),
    }
}

/// The roster that plays the last journey again from where it began (API-51): the party and the
/// world as the engine kept them at the contract's start. None when the saved party has no
/// journey behind it.
pub fn replay_roster(roster: &Roster) -> Option<Roster> {
    let start = roster.contract_start.as_ref()?;
    roster.world.as_ref()?;
    // The start goes along too, so a replay saved before its contract begins can be played again.
    Some(Roster {
        format: roster.format,
        characters: start.characters.clone(),
        world: start.world.clone(),
        contract_start: Some(start.clone()),
    })
}

/// The saved party in one line: "torva (level 3), maren (level 2)".
pub fn roster_line(roster: &Roster) -> String {
    roster
        .characters
        .iter()
        .map(|c| format!("{} (level {})", c.handle.0, c.level))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use nat20_api_contract::{Handle, RosterCharacter};

    fn roster(format: u32) -> Roster {
        serde_json::from_value(serde_json::json!({
            "format": format,
            "characters": [],
        }))
        .expect("a roster")
    }

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nat20-roster-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_roster_name_is_lowercase_letters_digits_and_dashes() {
        for good in ["allies", "mill-2", "9lives"] {
            assert!(is_roster_name(good), "{good}");
        }
        for bad in ["", "-x", "Our Party", "a/b", "../x", "x.json", "ф"] {
            assert!(!is_roster_name(bad), "{bad}");
        }
    }

    #[test]
    fn the_chain_tells_a_saved_file_from_a_hand_edit() {
        let dir = dir("chain");
        assert!(read_roster(&dir, "p").expect("reads").is_none());
        let first = write_roster(&dir, "p", &roster(ROSTER_FORMAT), "run1").expect("written");
        let read = read_roster(&dir, "p").expect("reads").expect("saved");
        assert_eq!(
            (read.sha256.as_str(), read.chain),
            (first.as_str(), Chain::Held)
        );
        // The save before the last still counts: a crash between the log and the rename leaves it.
        let mut next = roster(ROSTER_FORMAT);
        next.contract_start = Some(nat20_api_contract::RosterStart {
            characters: Vec::new(),
            world: None,
        });
        let second = write_roster(&dir, "p", &next, "run2").expect("written");
        assert_ne!(first, second, "the second save differs from the first");
        std::fs::write(
            dir.join("p.json"),
            serde_json::to_string_pretty(&roster(ROSTER_FORMAT)).expect("json") + "\n",
        )
        .expect("written");
        assert_eq!(
            read_roster(&dir, "p").expect("reads").expect("saved").chain,
            Chain::Held
        );
        std::fs::write(dir.join("p.json"), "{\"format\": 2, \"characters\": []}").expect("edited");
        assert_eq!(
            read_roster(&dir, "p").expect("reads").expect("saved").chain,
            Chain::Broken
        );
        std::fs::remove_file(dir.join("p.chain.jsonl")).expect("removed");
        assert_eq!(
            read_roster(&dir, "p").expect("reads").expect("saved").chain,
            Chain::Unlogged
        );
        std::fs::write(dir.join("p.json"), "{\"characters\": 3}").expect("broken");
        assert!(read_roster(&dir, "p").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_save_leaves_no_temp_file() {
        let dir = dir("tmp");
        std::fs::create_dir_all(dir.join("p.chain.jsonl")).expect("a folder where the log goes");
        assert!(write_roster(&dir, "p", &roster(ROSTER_FORMAT), "run1").is_err());
        let left: Vec<_> = std::fs::read_dir(&dir)
            .expect("the folder")
            .map(|e| e.expect("an entry").file_name())
            .collect();
        assert_eq!(left, ["p.chain.jsonl"], "nothing but the log's folder");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_game_at_a_time_plays_a_party() {
        let dir = dir("lock");
        let party = Party::open(&dir, "crew", PartyChoice::New).expect("opens");
        let copy = party.clone();
        // Refused before the roster is read, for any start, while a game holds it.
        let refused = Party::open(&dir, "crew", PartyChoice::Continue).expect_err("refused");
        assert!(
            refused.contains("another table is playing this party"),
            "{refused}"
        );
        // Another party is another lock.
        Party::open(&dir, "other", PartyChoice::New).expect("opens");
        // The game's copies hold it until the last one goes.
        drop(party);
        assert!(Party::open(&dir, "crew", PartyChoice::New).is_err());
        drop(copy);
        Party::open(&dir, "crew", PartyChoice::New).expect("free again");
    }

    /// A process started while a game ends holds a copy of the party's lock file for a moment, as
    /// this clone does: the party is free all the same.
    #[test]
    fn a_copy_of_the_lock_file_does_not_keep_the_party() {
        let dir = dir("lock-copy");
        let party = Party::open(&dir, "crew", PartyChoice::New).expect("opens");
        let copy = party._lock.0.try_clone().expect("a copy");
        drop(party);
        Party::open(&dir, "crew", PartyChoice::New).expect("free at once");
        drop(copy);
    }

    #[test]
    fn a_party_opens_as_asked_or_says_why_not() {
        let dir = dir("open");
        // Nothing saved: continue starts a new party, again has no journey.
        let party = Party::open(&dir, "p", PartyChoice::Continue).expect("opens");
        assert_eq!(
            (party.choice, party.loaded.is_none()),
            (PartyChoice::New, true)
        );
        assert_eq!(party.line(), "a new party, saved as p when the run ends");
        drop(party);
        let refused = Party::open(&dir, "p", PartyChoice::Again).expect_err("refused");
        assert!(refused.contains("no journey"), "{refused}");
        assert!(Party::open(&dir, "Bad Name", PartyChoice::New).is_err());
        // A party saved by another format is refused, unless the run starts it over.
        write_roster(&dir, "old", &roster(1), "run1").expect("written");
        let refused = Party::open(&dir, "old", PartyChoice::Continue).expect_err("refused");
        assert!(refused.contains("older version"), "{refused}");
        // A newer party is refused as newer even with fields this version doesn't know.
        std::fs::write(
            dir.join("new.json"),
            "{\"format\": 3, \"characters\": [], \"reputation\": {}}",
        )
        .expect("written");
        let refused = Party::open(&dir, "new", PartyChoice::Continue).expect_err("refused");
        assert!(refused.contains("newer version"), "{refused}");
        assert_eq!(
            Party::open(&dir, "old", PartyChoice::New)
                .expect("opens")
                .choice,
            PartyChoice::New
        );
        // A saved party with no journey behind it can't play one again.
        write_roster(&dir, "p", &roster(ROSTER_FORMAT), "run1").expect("written");
        let party = Party::open(&dir, "p", PartyChoice::Continue).expect("opens");
        assert_eq!(
            (party.choice, party.record().chain),
            (PartyChoice::Continue, Some(Chain::Held))
        );
        assert!(Party::open(&dir, "p", PartyChoice::Again).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn again_plays_the_party_and_world_of_the_journey_start() {
        let character = |level: u8| -> RosterCharacter {
            serde_json::from_value(serde_json::json!({
                "handle": "torva", "pregen": "torva", "level": level, "xp": 0,
                "equipment": [], "purse": {},
            }))
            .expect("a character")
        };
        let world: nat20_api_contract::RosterWorld =
            serde_json::from_value(serde_json::json!({"map": "wend", "state": {}}))
                .expect("a world");
        let mut saved = roster(ROSTER_FORMAT);
        saved.characters = vec![character(3)];
        saved.world = Some(world.clone());
        assert!(replay_roster(&saved).is_none(), "no journey behind it");
        saved.contract_start = Some(nat20_api_contract::RosterStart {
            characters: vec![character(2)],
            world: None,
        });
        let again = replay_roster(&saved).expect("a journey to play again");
        assert_eq!(again.characters[0].level, 2);
        assert_eq!(again.world, None);
        assert_eq!(again.contract_start, saved.contract_start);
        assert_eq!(roster_line(&saved), "torva (level 3)");
        assert_eq!(saved.characters[0].handle, Handle("torva".into()));
    }
}
