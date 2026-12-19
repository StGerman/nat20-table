//! What the `/admin` lists read (CON-106): the adventures the checkout can open, the heroes the
//! arrivals book saved, and a character's face, so a launcher on the same Mac never reads the
//! table's files itself (nat20-app `docs/table-launcher-design.md` §5).

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use nat20_seat_contract::{AdventureInfo, AdventureList, HeroInfo, HeroList};
use serde_json::Value;

use crate::art::{self, ArtRoots};
use crate::pack::{self, characters};

/// Every folder under `scenarios/` that reads as a pack's skeleton, in folder order; a folder
/// that does not read is left out, as `nat20-dev pack load` is where it is reported.
pub fn adventures(repo: &Path) -> AdventureList {
    let dir = pack::studio_of(repo).join("scenarios");
    let mut folders: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    folders.sort();
    let adventures = folders
        .into_iter()
        .filter(|p| p.is_dir())
        .filter_map(|p| {
            let id = p.file_name()?.to_str()?.to_owned();
            if !plain_id(&id) {
                return None;
            }
            let skeleton = pack::read::read_skeleton(&p).ok()?;
            let hero = characters::world_table(&p)
                .ok()
                .flatten()
                .and_then(|t| t.human);
            Some(AdventureInfo {
                id,
                title: skeleton.title,
                hero,
            })
        })
        .collect();
    AdventureList { adventures }
}

/// Every hero in the player's characters folder (`NAT20_CHARACTERS_DIR`) whose header and build
/// read, newest first by when its card was written; one that does not read is left out.
pub fn heroes(roots: &ArtRoots) -> HeroList {
    heroes_in(&characters::made_dir(), roots)
}

fn heroes_in(made: &Path, roots: &ArtRoots) -> HeroList {
    let folders: Vec<String> = std::fs::read_dir(made)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| e.path().is_dir())
                .filter_map(|e| e.file_name().to_str().map(str::to_owned))
                .filter(|id| plain_id(id))
                .collect()
        })
        .unwrap_or_default();
    let mut heroes: Vec<(SystemTime, HeroInfo)> = folders
        .into_iter()
        .filter_map(|id| {
            let character = characters::read_character_in(made, &id).ok()?;
            let build: Value = pack::read_json(&made.join(&id).join("build.json")).ok()?;
            let written = std::fs::metadata(&character.file)
                .and_then(|m| m.modified())
                .ok()?;
            let face = face_file(&id, roots, made).is_some();
            Some((
                written,
                HeroInfo {
                    name: character.header.name,
                    species: plain_word(build["species"].as_str()?),
                    trade: plain_word(build["class"].as_str()?),
                    level: u32::try_from(build["level"].as_u64()?).ok()?,
                    written: day(written),
                    face,
                    id,
                },
            ))
        })
        .collect();
    heroes.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));
    HeroList {
        heroes: heroes.into_iter().map(|(_, h)| h).collect(),
    }
}

/// A character's face: a made hero's own `face.jpg` in their folder (CON-91 draws it), else the
/// face the seat's art route serves for that id (`portraits/<id>.jpg`, a world's first). None for
/// an id that is not a plain folder name.
pub fn face(id: &str, roots: &ArtRoots) -> Option<PathBuf> {
    face_file(id, roots, &characters::made_dir())
}

fn face_file(id: &str, roots: &ArtRoots, made: &Path) -> Option<PathBuf> {
    if !plain_id(id) {
        return None;
    }
    let own = made.join(id).join("face.jpg");
    if own.is_file() {
        return Some(own);
    }
    art::file_of(&format!("portraits/{id}.jpg"), roots).filter(|f| f.is_file())
}

/// A folder name a route may take: lowercase letters, digits, `_` and `-`, not starting with `-`.
fn plain_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('-')
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

/// `nat20_core::species.hill_dwarf` → `hill dwarf`.
fn plain_word(id: &str) -> String {
    id.rsplit(['.', ':']).next().unwrap_or(id).replace('_', " ")
}

/// The UTC day of a time, `YYYY-MM-DD`.
fn day(time: SystemTime) -> String {
    jiff::Timestamp::try_from(time)
        .map(|t| t.strftime("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roots(dir: &Path) -> ArtRoots {
        ArtRoots {
            worlds: dir.join("worlds"),
            portraits: dir.join("portraits"),
        }
    }

    fn hero(made: &Path, id: &str, name: &str, class: &str) {
        let dir = made.join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("build.json"),
            format!(r#"{{"id":"{id}","name":"{name}","species":"nat20_core::species.hill_dwarf","class":"nat20_core::class.{class}","level":2}}"#),
        )
        .unwrap();
        std::fs::write(
            dir.join("character.md"),
            format!("---\nname: \"{name}\"\npronouns: \"he/him\"\n---\n\n# {name}\n"),
        )
        .unwrap();
    }

    #[test]
    fn heroes_read_newest_first_and_skip_what_does_not_read() {
        let dir = std::env::temp_dir().join(format!("admin-lists-{}", std::process::id()));
        let made = dir.join("made");
        hero(&made, "korney", "Korney", "fighter");
        std::thread::sleep(std::time::Duration::from_millis(20));
        hero(&made, "ansa", "Ansa", "wizard");
        std::fs::create_dir_all(made.join("half_written")).unwrap();
        std::fs::create_dir_all(made.join("korney")).unwrap();
        std::fs::write(made.join("korney/face.jpg"), b"jpeg").unwrap();

        let list = heroes_in(&made, &roots(&dir));
        let ids: Vec<&str> = list.heroes.iter().map(|h| h.id.as_str()).collect();
        assert_eq!(ids, ["ansa", "korney"]);
        let korney = &list.heroes[1];
        assert_eq!(
            (
                korney.name.as_str(),
                korney.species.as_str(),
                korney.trade.as_str(),
                korney.level
            ),
            ("Korney", "hill dwarf", "fighter", 2)
        );
        assert_eq!(korney.written.len(), 10);
        assert!(korney.face);
        assert!(!list.heroes[0].face);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_face_is_the_heros_own_else_the_portrait_and_never_a_path() {
        let dir = std::env::temp_dir().join(format!("admin-faces-{}", std::process::id()));
        let made = dir.join("made");
        std::fs::create_dir_all(dir.join("portraits")).unwrap();
        std::fs::write(dir.join("portraits/bren.jpg"), b"jpeg").unwrap();
        hero(&made, "korney", "Korney", "fighter");
        let roots = roots(&dir);
        assert_eq!(
            face_file("bren", &roots, &made),
            Some(dir.join("portraits/bren.jpg"))
        );
        assert_eq!(face_file("korney", &roots, &made), None);
        std::fs::write(made.join("korney/face.jpg"), b"jpeg").unwrap();
        assert_eq!(
            face_file("korney", &roots, &made),
            Some(made.join("korney/face.jpg"))
        );
        for bad in ["../bren", "Bren", "", "-x", "bren.jpg"] {
            assert_eq!(face_file(bad, &roots, &made), None, "{bad}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_checkouts_adventures_name_their_hero() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let list = adventures(&repo);
        let mill = list
            .adventures
            .iter()
            .find(|a| a.id == "the_silent_mill")
            .expect("the Mill");
        assert_eq!(mill.title, "The Silent Mill");
        assert_eq!(mill.hero.as_deref(), Some("bren"));
    }

    #[test]
    fn species_and_trades_read_plain() {
        assert_eq!(plain_word("nat20_core::species.hill_dwarf"), "hill dwarf");
        assert_eq!(plain_word("nat20_demo::species.goblin"), "goblin");
        assert_eq!(plain_word("fighter"), "fighter");
    }
}
