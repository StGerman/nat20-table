//! A made hero off the disk they were made on (CON-144, your-stories design §5): the folder the
//! table keeps for them, as text, and what the player's list says of them. A cloud table's disk is
//! thrown away with its Machine, so the lobby keeps the hero between tables.

use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path},
};

use nat20_seat_contract::{GameHero, HeroFiles, SeatThemed};
use serde_json::Value;

use crate::{
    admin_lists::{figure_of, plain_word},
    hero_party,
    pack::{self, characters},
};

/// The hero `id` of the characters folder `made`, with everything their folder holds.
pub fn read(made: &Path, id: &str) -> Result<GameHero, String> {
    let folder = made.join(id);
    let told = |e: std::io::Error| format!("{}: {e}", folder.display());
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(&folder).map_err(told)? {
        let entry = entry.map_err(told)?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        // A lock is this disk's own.
        if !name.ends_with(".lock") && entry.file_type().map_err(told)?.is_file() {
            files.insert(name, fs::read_to_string(entry.path()).map_err(told)?);
        }
    }
    let character = characters::read_character_in(made, id)?;
    let build: Value = pack::read_json(&folder.join("build.json"))?;
    let word = |key: &str| build[key].as_str().map(plain_word).unwrap_or_default();
    let made_at = build["level"].as_u64().and_then(|l| u32::try_from(l).ok());
    let reached = hero_party::level(&folder, id).map(u32::from);
    let party = hero_party::read(&folder)?;
    let art = |figure: &str, theme: &str| format!("heroes/{theme}/{figure}.webp");
    Ok(GameHero {
        name: character.header.name,
        species: word("species"),
        trade: word("class"),
        level: reached.or(made_at).unwrap_or(1),
        doodle: figure_of(made, id).map(|figure| SeatThemed {
            light: art(&figure, "light"),
            dark: art(&figure, "dark"),
        }),
        travelled: party.is_some_and(|party| party.unfinished.is_none()),
        dead: hero_party::is_dead(&folder),
        files: HeroFiles {
            id: id.to_owned(),
            files,
        },
    })
}

/// Lays `hero` down in the characters folder `made`, as a table finds them.
pub fn lay(made: &Path, hero: &HeroFiles) -> Result<(), String> {
    let plain = |name: &str| {
        let mut parts = Path::new(name).components();
        matches!(parts.next(), Some(Component::Normal(_))) && parts.next().is_none()
    };
    let folder = made.join(&hero.id);
    if !plain(&hero.id) || !hero.files.keys().all(|name| plain(name)) {
        return Err(format!("{} is no hero's folder", hero.id));
    }
    let told = |e: std::io::Error| format!("{}: {e}", folder.display());
    fs::create_dir_all(&folder).map_err(told)?;
    for (name, text) in &hero.files {
        fs::write(folder.join(name), text).map_err(told)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hero_is_laid_down_in_a_folder_of_their_own_only() {
        let made = std::env::temp_dir().join(format!("nat20-hero-files-{}", std::process::id()));
        let _ = fs::remove_dir_all(&made);
        let hero = |id: &str, name: &str| HeroFiles {
            id: id.into(),
            files: [(name.to_owned(), "{}".to_owned())].into(),
        };
        lay(&made, &hero("wren", "build.json")).unwrap();
        assert!(made.join("wren/build.json").is_file());
        for (id, name) in [
            ("..", "a"),
            ("", "a"),
            ("a/b", "a"),
            ("a", "../b"),
            ("a", "/b"),
        ] {
            assert!(lay(&made, &hero(id, name)).is_err(), "{id} {name}");
        }
        fs::remove_dir_all(&made).unwrap();
    }
}
