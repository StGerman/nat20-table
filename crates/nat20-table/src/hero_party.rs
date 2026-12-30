//! A made hero's saved party (CON-155, prologue party design H2): the roster the engine saves, in
//! the hero's own folder as `party.json`, and beside it the table's own record of it,
//! `party.table.json`: which pack the party last ran, whether that run ended, whether the hero
//! died in it, and the adventure that started the party while no run of it has ended. The roster
//! says the death too, at the hero's seat, and nothing of the rest.
//!
//! A pack seated by role (the prologue) starts the hero's party new; any other pack plays the
//! party the hero has, and saves nothing for a hero who has none. A dead hero's party is closed.
//!
//! Every read and write here is made by the game that holds the party
//! ([`crate::roster::Party::take`]), from the choice of how it starts to the record of how its
//! run ended: no other game, in any process, reads a record half made.

use std::path::{Path, PathBuf};

use nat20_seat_contract::Language;
use serde::{Deserialize, Serialize};

use crate::pack::characters;
use crate::roster::{PartyChoice, read_roster};

/// The roster's name in the hero's folder: `party.json`, with its lock and its chain.
pub const PARTY: &str = "party";

/// The table's own record, beside the roster.
const RECORD: &str = "party.table.json";

/// What the table keeps of a hero's party beside its roster.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// The pack the party last ran, by its folder.
    pub pack: String,
    /// Whether that run ended in play: not cut, stopped or timed out.
    #[serde(default)]
    pub ended: bool,
    /// Whether the hero died in it. The party keeps its world and is closed.
    #[serde(default)]
    pub dead: bool,
    /// The hero's seat in the party: the roster's entry there says the death too, so a hero
    /// stays dead whatever became of this file's last write.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub seat: String,
    /// The adventure seated by role that started the party, while no run of it has ended in
    /// play: it may be begun anew, whatever the party has run since.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unfinished: Option<String>,
}

/// The folder of the made hero `hero`, where their party is kept.
pub fn dir(hero: &str) -> PathBuf {
    characters::made_dir().join(hero)
}

/// The table's record of the party kept in `dir`; none when no table has played it.
pub fn read(dir: &Path) -> Result<Option<Record>, String> {
    let file = dir.join(RECORD);
    if !file.exists() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let record = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(Some(record))
}

/// Writes `record` beside the party kept in `dir`, whole or not at all.
pub fn write(dir: &Path, record: &Record) -> Result<(), String> {
    let (file, new) = (dir.join(RECORD), dir.join(format!("{RECORD}.new")));
    let text = serde_json::to_string_pretty(record).map_err(|e| e.to_string())?;
    std::fs::write(&new, text + "\n").map_err(|e| format!("{}: {e}", new.display()))?;
    std::fs::rename(&new, &file).map_err(|e| format!("{}: {e}", file.display()))
}

/// Whether the hero whose party is kept in `dir` is dead: written down so by the table, or dead
/// at their seat in the roster the engine saved.
pub fn is_dead(dir: &Path) -> bool {
    let Ok(Some(record)) = read(dir) else {
        return false;
    };
    record.dead || fell(dir, &record.seat)
}

/// Whether the roster kept in `dir` holds the character at `seat` dead.
fn fell(dir: &Path, seat: &str) -> bool {
    let Ok(Some(saved)) = read_roster(dir, PARTY) else {
        return false;
    };
    let mut party = saved.roster.characters.into_iter();
    party.any(|c| c.handle.0 == seat && c.dead)
}

/// How a new table of `pack` starts the party of the hero called `name`, kept in `dir`; none
/// when the hero plays with no saved party. The pack is its folder, its title and the title of
/// the adventure that comes after it; `by_role` says it seats its company by role.
/// - A dead hero is refused.
/// - A pack seated by role starts the party new, from the hero as the book made them. It is
///   offered to a hero with no party, or with one no run of this pack has ended for: a cut
///   run's party is replaced, whatever it has run since.
/// - Any other pack plays on with the party the hero has.
///
/// A refusal is worded in the run's `language`. Asked by the game that holds the party.
pub fn start(
    dir: &Path,
    name: &str,
    (pack, title, next): (&str, &str, Option<&str>),
    by_role: bool,
    language: Language,
) -> Result<Option<PartyChoice>, String> {
    let words = crate::words::Seat(language);
    let record = read(dir)?;
    if is_dead(dir) {
        return Err(words.hero_is_dead(name));
    }
    let saved = read_roster(dir, PARTY).map_err(|why| format!("{name}'s party: {why}"))?;
    if !by_role {
        return Ok(saved.map(|_| PartyChoice::Continue));
    }
    match record {
        Some(played) if played.unfinished.as_deref() != Some(pack) => {
            Err(words.played_once(name, title, next))
        }
        _ => Ok(Some(PartyChoice::New)),
    }
}

/// A table of `pack` begins with the party kept in `dir`, the hero at `seat`. A pack seated
/// `by_role` starts the party and stays unfinished until a run of it ends in play; any other
/// leaves that as it was.
pub fn began(dir: &Path, pack: &str, by_role: bool, seat: &str) -> Result<(), String> {
    let unfinished = if by_role {
        Some(pack.to_owned())
    } else {
        read(dir)?.and_then(|before| before.unfinished)
    };
    let record = Record {
        pack: pack.to_owned(),
        seat: seat.to_owned(),
        unfinished,
        ..Record::default()
    };
    write(dir, &record)
}

/// The run of `pack` is over for the party kept in `dir`: `ended` in play or cut, and the hero at
/// the seat `seat` dead or not by the roster it saved. A death written before stays written, and
/// the adventure that started the party is finished once a run of it ended in play.
pub fn over(dir: &Path, pack: &str, ended: bool, seat: &str) -> Result<(), String> {
    let before = read(dir)?.unwrap_or_default();
    let record = Record {
        pack: pack.to_owned(),
        ended,
        dead: before.dead || fell(dir, seat),
        seat: seat.to_owned(),
        unfinished: before.unfinished.filter(|began| !(ended && began == pack)),
    };
    write(dir, &record)
}

/// The hero's level in the party kept in `dir`, when it has one: the build in the folder is the
/// hero as the book made them.
pub fn level(dir: &Path, hero: &str) -> Option<u8> {
    let saved = read_roster(dir, PARTY).ok()??;
    let own = saved
        .roster
        .characters
        .into_iter()
        .find(|c| c.pregen == hero)?;
    Some(own.level)
}

#[cfg(test)]
mod tests {
    use nat20_api_contract::{Handle, Roster, RosterCharacter};

    use super::*;
    use crate::roster::write_roster;

    const HOUR: (&str, &str, Option<&str>) =
        ("the_first_hour", "The First Hour", Some("The Silent Mill"));
    const EN: Language = Language::En;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nat20-hero-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the folder");
        dir
    }

    fn saved(dir: &Path, level: u8, dead: bool) {
        let hero = RosterCharacter {
            handle: Handle("ilsa".into()),
            pregen: "ann".into(),
            level,
            dead,
            ..serde_json::from_value(serde_json::json!({
                "handle": "ilsa", "pregen": "ann", "level": 1, "xp": 0,
                "equipment": [], "purse": {},
            }))
            .expect("a character")
        };
        let roster = Roster {
            format: nat20_api_contract::ROSTER_FORMAT,
            characters: vec![hero],
            world: None,
            contract_start: None,
        };
        write_roster(dir, PARTY, &roster, "run").expect("saved");
    }

    #[test]
    fn a_pack_seated_by_role_starts_the_party_new_and_is_played_once() {
        let dir = folder("once");
        // Nobody has played: the prologue starts a new party, and the Mill plays with none.
        assert_eq!(
            start(&dir, "Ann", HOUR, true, EN),
            Ok(Some(PartyChoice::New))
        );
        let mill = ("the_silent_mill", "The Silent Mill", None);
        assert_eq!(start(&dir, "Ann", mill, false, EN), Ok(None));

        // A prologue that was cut is begun anew, and replaces what it saved.
        began(&dir, HOUR.0, true, "ilsa").expect("begun");
        saved(&dir, 1, false);
        assert_eq!(
            start(&dir, "Ann", HOUR, true, EN),
            Ok(Some(PartyChoice::New))
        );
        // So after its party has run the Mill: no run of the prologue has ended.
        began(&dir, mill.0, false, "ilsa").expect("begun");
        over(&dir, mill.0, true, "ilsa").expect("over");
        assert_eq!(
            start(&dir, "Ann", HOUR, true, EN),
            Ok(Some(PartyChoice::New))
        );
        began(&dir, HOUR.0, true, "ilsa").expect("begun");

        // One that ended is played once; the party goes on elsewhere.
        over(&dir, HOUR.0, true, "ilsa").expect("over");
        let played = Record {
            pack: HOUR.0.into(),
            ended: true,
            dead: false,
            seat: "ilsa".into(),
            unfinished: None,
        };
        assert_eq!(read(&dir), Ok(Some(played)));
        let refused = start(&dir, "Ann", HOUR, true, EN).expect_err("refused");
        assert_eq!(
            refused,
            "Ann has already been through The First Hour, and each hero goes through it once. \
             Ann and the company go on in The Silent Mill."
        );
        assert_eq!(
            start(&dir, "Ann", mill, false, EN),
            Ok(Some(PartyChoice::Continue))
        );
        // So after the Mill, whose run was cut or not.
        began(&dir, mill.0, false, "ilsa").expect("begun");
        assert!(start(&dir, "Ann", HOUR, true, EN).is_err());
        assert_eq!(
            start(&dir, "Ann", mill, false, EN),
            Ok(Some(PartyChoice::Continue))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_dead_hero_is_refused_at_every_table() {
        let dir = folder("dead");
        saved(&dir, 2, true);
        assert!(
            !is_dead(&dir),
            "a roster no table has a record of closes nothing"
        );
        // The roster holds the hero dead at their seat: closed, whatever comes of the record's
        // last write.
        began(&dir, HOUR.0, true, "ilsa").expect("begun");
        assert!(is_dead(&dir));
        over(&dir, HOUR.0, true, "ilsa").expect("over");
        assert!(is_dead(&dir));
        assert_eq!(read(&dir).expect("read").map(|r| r.dead), Some(true));
        for by_role in [true, false] {
            let refused = start(&dir, "Ann", HOUR, by_role, EN).expect_err("refused");
            assert!(refused.starts_with("Ann is dead"), "{refused}");
        }
        // In the run's language, and on «ты».
        let refused = start(&dir, "Ann", HOUR, true, Language::Ru).expect_err("refused");
        assert!(refused.contains("создай нового героя"), "{refused}");
        // The death stays written, whatever a later roster says.
        saved(&dir, 2, false);
        over(&dir, HOUR.0, false, "ilsa").expect("over");
        assert!(is_dead(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_heros_level_is_the_partys() {
        let dir = folder("level");
        assert_eq!(level(&dir, "ann"), None);
        saved(&dir, 2, false);
        assert_eq!(level(&dir, "ann"), Some(2));
        assert_eq!(level(&dir, "bram"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
