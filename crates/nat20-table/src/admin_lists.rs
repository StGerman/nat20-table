//! What the `/admin` lists read (CON-106): the adventures the checkout can open, the heroes the
//! arrivals book saved, and a character's face and doodle, so a launcher on the same Mac never reads the
//! table's files itself (nat20-app `docs/table-launcher-design.md` §5).

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use nat20_seat_contract::{AdventureInfo, AdventureList, HeroInfo, HeroList};
use serde_json::Value;

use crate::arrivals::{self, Pronoun};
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
            let hero = pack_hero(&pack::campaign::worlds(), &p);
            Some(AdventureInfo {
                id,
                title: skeleton.title,
                hero,
            })
        })
        .collect();
    AdventureList { adventures }
}

/// The character at the human's seat in the pack's world table. A pack seated by role has none:
/// its scenes place no party, and only a made hero opens it (prologue party design S1).
pub(crate) fn pack_hero(worlds: &Path, pack: &Path) -> Option<String> {
    let seated = pack::read::read_text_scenes(pack)
        .is_ok_and(|scenes| pack::company::seated_by_role(&scenes));
    if seated {
        return None;
    }
    characters::world_table_among(worlds, pack)
        .ok()
        .flatten()?
        .human
}

/// Every hero in the player's characters folder (`NAT20_CHARACTERS_DIR`) whose header and build
/// read, newest first by when its card was written; one that does not read is left out, and so
/// is a dead one, whose story is closed (CON-155, prologue party design H2). A hero with a
/// saved party is at the level they reached in it.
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
        .filter(|id| !crate::hero_party::is_dead(&made.join(id)))
        .filter_map(|id| {
            let character = characters::read_character_in(made, &id).ok()?;
            let build: Value = pack::read_json(&made.join(&id).join("build.json")).ok()?;
            let made_at = u32::try_from(build["level"].as_u64()?).ok()?;
            let reached = crate::hero_party::level(&made.join(&id), &id).map(u32::from);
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
                    level: reached.unwrap_or(made_at),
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

/// A character's doodle for the middle of a table's code: the pencil figure the arrivals book drew
/// the hero as (`portraits/heroes/light/`, since a code is dark on light), the character's own by id
/// first. None where the studio has no such figure, and for an id that is not a plain folder name.
pub fn doodle(id: &str, roots: &ArtRoots) -> Option<PathBuf> {
    doodle_file(
        id,
        roots,
        &[characters::characters_dir(), characters::made_dir()],
    )
}

/// `folders` are searched in order, the companions before the made heroes, as a table seats them.
fn doodle_file(id: &str, roots: &ArtRoots, folders: &[PathBuf]) -> Option<PathBuf> {
    if !plain_id(id) {
        return None;
    }
    let figure = |stem: &str| {
        let file = roots.portraits.join(format!("heroes/light/{stem}.webp"));
        file.is_file().then_some(file)
    };
    figure(id).or_else(|| {
        let folder = folders.iter().find(|f| f.join(id).is_dir())?;
        figure(&figure_of(folder, id)?)
    })
}

/// The figure of a character by what their folder says: people, how they are spoken of, trade.
pub(crate) fn figure_of(folder: &Path, id: &str) -> Option<String> {
    let header = characters::read_character_in(folder, id).ok()?.header;
    let build: Value = pack::read_json(&folder.join(id).join("build.json")).ok()?;
    let pronoun = match header.pronouns.as_deref()?.split('/').next()? {
        "he" => Pronoun::He,
        "she" => Pronoun::She,
        _ => Pronoun::They,
    };
    let last = |key: &str| build[key].as_str()?.rsplit(['.', ':']).next();
    let figure = arrivals::figure(last("species")?, pronoun, &header.name, last("class")?);
    plain_id(&figure).then_some(figure)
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
pub(crate) fn plain_word(id: &str) -> String {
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

        // A dead hero's story is closed: the list does not offer them (CON-155).
        let dead = crate::hero_party::Record {
            pack: "the_first_hour".into(),
            ended: true,
            dead: true,
            ..Default::default()
        };
        crate::hero_party::write(&made.join("korney"), &dead).unwrap();
        let list = heroes_in(&made, &roots(&dir));
        let ids: Vec<&str> = list.heroes.iter().map(|h| h.id.as_str()).collect();
        assert_eq!(ids, ["ansa"]);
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
    fn a_doodle_is_the_characters_own_figure_else_the_books() {
        let dir = std::env::temp_dir().join(format!("admin-doodles-{}", std::process::id()));
        let (party, made) = (dir.join("characters"), dir.join("made"));
        let figures = dir.join("portraits/heroes/light");
        std::fs::create_dir_all(&figures).unwrap();
        hero(&party, "kit", "Kit", "paladin");
        hero(&party, "bren", "Bren", "fighter");
        hero(&made, "korney", "Korney", "ranger");
        hero(&made, "ansa", "Ansa", "wizard");
        for stem in ["bren", "hill_dwarf-he-fighter", "hill_dwarf-he-leather"] {
            std::fs::write(figures.join(format!("{stem}.webp")), b"webp").unwrap();
        }
        let (roots, folders) = (roots(&dir), [party, made]);
        let doodle = |id| doodle_file(id, &roots, &folders);
        assert_eq!(doodle("bren"), Some(figures.join("bren.webp")));
        assert_eq!(
            doodle("kit"),
            Some(figures.join("hill_dwarf-he-fighter.webp"))
        );
        assert_eq!(
            doodle("korney"),
            Some(figures.join("hill_dwarf-he-leather.webp"))
        );
        for none in ["ansa", "nobody", "../bren", "Bren", ""] {
            assert_eq!(doodle(none), None, "{none}");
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
        // The prologue is seated by role: nobody of the pack sits at the human's seat.
        let hour = list
            .adventures
            .iter()
            .find(|a| a.id == "the_lodgers_birthday")
            .expect("the prologue");
        assert_eq!(hour.title, "The Lodger's Birthday");
        assert_eq!(hour.hero, None);
    }

    #[test]
    fn species_and_trades_read_plain() {
        assert_eq!(plain_word("nat20_core::species.hill_dwarf"), "hill dwarf");
        assert_eq!(plain_word("nat20_demo::species.goblin"), "goblin");
        assert_eq!(plain_word("fighter"), "fighter");
    }
}
