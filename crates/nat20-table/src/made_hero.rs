//! A made hero joins the company (CON-92, own-hero design §4.6, §6.2 and §7 E7): where the hero
//! is saved, and who sits beside the hero by the role the hero leaves.
//!
//! The hero is saved as decision 0116 lays a character out, `characters/<id>/build.json` (a
//! pregen file the engine builds) and `character.md` (its header), in the player's own
//! characters folder ([`nat20_api_server::paths::characters_dir`]), not in the repository. At a
//! scene that seats the company, the hero takes the seat of the companion who shares the
//! hero's trade (`load_scene.cast`); the other three sit as they are.

use std::{io, path::PathBuf};

use nat20_api_contract::{CastSeat, Handle, PregenFile};
use nat20_api_server::template;

/// One companion of the company: the handle the Mill's scenes give them and the trade of the made
/// hero who takes their seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Companion {
    /// The creature handle in the Mill's first scene, e.g. `bren`.
    pub handle: &'static str,
    /// The trade, as in [`nat20_api_server::template::TRADES`]. Kit is a Paladin; he leaves his
    /// seat to a made Cleric, one healer for another (CHR-19).
    pub trade: &'static str,
}

/// The four companions, in the Mill's seat order.
pub const COMPANY: [Companion; 4] = [
    Companion {
        handle: "bren",
        trade: "fighter",
    },
    Companion {
        handle: "torva",
        trade: "barbarian",
    },
    Companion {
        handle: "kit",
        trade: "cleric",
    },
    Companion {
        handle: "ilsa",
        trade: "wizard",
    },
];

/// Who the hero travels with, by the role the hero leaves (design §6.2's table).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartyByRole {
    /// The one who shares the hero's trade: left the company this autumn at Saltmouth.
    pub left: &'static str,
    /// Stayed in Saltmouth to find a fourth hand: met at the second stop.
    pub saltmouth: &'static str,
    /// Went ahead: met at the Halfway inn.
    pub halfway: [&'static str; 2],
}

/// The company around a hero of `trade`; `None` for a trade the company has no seat for.
pub fn party_by_role(trade: &str) -> Option<PartyByRole> {
    let left = COMPANY.iter().find(|c| c.trade == trade)?.handle;
    // Kit meets the hero at Saltmouth, since the road needs a healer, unless the hero is the
    // cleric; then Bren covers.
    let saltmouth = if left == "kit" { "bren" } else { "kit" };
    let mut halfway = COMPANY
        .iter()
        .map(|c| c.handle)
        .filter(|h| *h != left && *h != saltmouth);
    let halfway = [halfway.next()?, halfway.next()?];
    Some(PartyByRole {
        left,
        saltmouth,
        halfway,
    })
}

/// The `load_scene.cast` that seats a hero of `trade`, built from the pregen `hero`, in the
/// seat of the companion who left.
pub fn cast(trade: &str, hero: &str) -> Option<Vec<CastSeat>> {
    let party = party_by_role(trade)?;
    Some(vec![CastSeat {
        handle: Handle(party.left.to_owned()),
        pregen: hero.to_owned(),
    }])
}

/// What `character.md`'s header says of a made hero.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Header {
    /// The name in the arrivals book.
    pub name: String,
    /// `he/him` or `she/her`, from the book's second question.
    pub pronouns: String,
    /// The description the clerk wrote and the player let stand (`look`, design §4.6).
    pub look: String,
}

/// Saves a made hero as `characters/<id>/build.json` and `character.md` in the characters
/// folder; returns the hero's folder. The build's `id` names the folder; it is refused when the
/// header's name is not the build's, or when another build has the id.
pub fn save(build: &PregenFile, header: &Header) -> io::Result<PathBuf> {
    let plain = !build.id.is_empty()
        && build
            .id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !plain {
        return Err(io::Error::other(format!(
            "a hero's id is a plain name of letters, digits and _, not {}",
            build.id
        )));
    }
    if header.name != build.name {
        return Err(io::Error::other(format!(
            "a hero's header names {}, and the build names {}: decision 0116 keeps one name",
            header.name, build.name
        )));
    }
    // The engine finds a build by its id and refuses an id two builds share (MAP-47): never take
    // one another build has, a shipped companion's above all.
    let dir = nat20_api_server::paths::characters_dir().join(&build.id);
    let own = dir.join("build.json");
    if let Some((_, other)) = nat20_api_server::paths::builds()
        .into_iter()
        .find(|(id, file)| *id == build.id && *file != own)
    {
        return Err(io::Error::other(format!(
            "{} is the id of the build {}; a made hero takes another",
            build.id,
            other.display()
        )));
    }
    std::fs::create_dir_all(&dir)?;
    let json = serde_json::to_string_pretty(build).map_err(io::Error::other)?;
    std::fs::write(dir.join("build.json"), json + "\n")?;
    std::fs::write(dir.join("character.md"), character_md(header))?;
    Ok(dir)
}

/// The header of decision 0116's `character.md`, with no card below it yet: a made hero's
/// card is the entry the Narrator reads (CON-89).
fn character_md(header: &Header) -> String {
    let quote = |s: &str| serde_json::to_string(s).unwrap_or_default();
    format!(
        "---\nname: {}\npronouns: {}\nlook: {}\n---\n",
        quote(&header.name),
        quote(&header.pronouns),
        quote(&header.look)
    )
}

/// The registry id of what the hero is, by the arrivals book's id: ours for the goblin (CHR-17),
/// core's for the rest.
pub fn species_id(book: &str) -> String {
    match book {
        "goblin" => "nat20_demo::species.goblin".to_owned(),
        other => format!("nat20_core::species.{other}"),
    }
}

/// The trade's template on the written origin's background (design §4.8), or on the trade's
/// own when the origin is the hero's own words.
pub fn template_of(made: &crate::arrivals::Made) -> Result<template::HeroTemplate, String> {
    let t = template::read(&made.trade)?;
    match &made.background {
        Some(bg) => template::with_background(&t, &template::read_backgrounds()?, bg),
        None => Ok(t),
    }
}

/// The hero a closed book makes: the trade's template fitted to the clerk's picks
/// (`template::fit`, design §4.9), given the pregen id. A species the templates do not have yet
/// (CHR-18: kobold, hobgoblin, satyr) builds as a human, said in `refused`.
pub fn fitted(made: &crate::arrivals::Made, id: &str) -> Result<template::Fitted, String> {
    let t = template_of(made)?;
    let all = template::read_species()?;
    let want = species_id(&made.species);
    let (species, missing) = match all.species.iter().find(|s| s.species == want) {
        Some(s) => (s.clone(), None),
        None => {
            let human = all
                .species
                .iter()
                .find(|s| s.species == "nat20_core::species.human")
                .cloned()
                .ok_or("the species defaults have no human")?;
            (
                human,
                Some(format!(
                    "species {}: no template yet (CHR-18), built as a human",
                    made.species
                )),
            )
        }
    };
    let mut fitted = template::fit(&t, &species, &made.picks, id, &made.name)?;
    fitted.refused.extend(missing);
    Ok(fitted)
}

/// The name in plain Latin letters and digits (a Russian name spelled in them), `_` between
/// words; `hero` when nothing is left.
fn plain_name(name: &str) -> String {
    const RU: [(char, &str); 33] = [
        ('а', "a"),
        ('б', "b"),
        ('в', "v"),
        ('г', "g"),
        ('д', "d"),
        ('е', "e"),
        ('ё', "e"),
        ('ж', "zh"),
        ('з', "z"),
        ('и', "i"),
        ('й', "y"),
        ('к', "k"),
        ('л', "l"),
        ('м', "m"),
        ('н', "n"),
        ('о', "o"),
        ('п', "p"),
        ('р', "r"),
        ('с', "s"),
        ('т', "t"),
        ('у', "u"),
        ('ф', "f"),
        ('х', "kh"),
        ('ц', "ts"),
        ('ч', "ch"),
        ('ш', "sh"),
        ('щ', "shch"),
        ('ъ', ""),
        ('ы', "y"),
        ('ь', ""),
        ('э', "e"),
        ('ю', "yu"),
        ('я', "ya"),
    ];
    let mut plain = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            plain.push(c);
        } else if let Some((_, latin)) = RU.iter().find(|(r, _)| *r == c) {
            plain.push_str(latin);
        } else if !plain.ends_with('_') {
            plain.push('_');
        }
    }
    let base = plain.trim_matches('_').to_owned();
    if base.is_empty() {
        "hero".to_owned()
    } else {
        base
    }
}

/// The ids a hero of this name may take, in order: the plain name, then `_2`, `_3`, ….
fn candidates(name: &str) -> impl Iterator<Item = String> {
    let base = plain_name(name);
    std::iter::once(base.clone()).chain((2..).map(move |n| format!("{base}_{n}")))
}

/// A plain id for a made hero from the name: Latin letters and digits, a Russian name spelled in
/// them, `_` between words; `hero` when nothing is left. The first one no build has, as id or
/// folder (a companion's `bren`), with
/// `_2`, `_3`, … after it when taken.
pub fn hero_id(name: &str) -> String {
    let taken = taken();
    candidates(name)
        .find(|id| !taken.contains(id))
        .expect("an id is free")
}

/// Every build's id and folder name: a hero never takes a companion's folder name (`bren`,
/// whose build is `fighter_l2`), so the two are never read for each other.
fn taken() -> Vec<String> {
    nat20_api_server::paths::builds()
        .into_iter()
        .flat_map(|(id, file)| {
            let folder = file
                .parent()
                .and_then(|p| p.file_name())
                .map(|f| f.to_string_lossy().into_owned());
            std::iter::once(id).chain(folder)
        })
        .collect()
}

/// Takes the made hero's folder for itself: the first id from [`hero_id`] whose folder it can
/// create, so two books closing at once with the same name never share one (`_2` and on).
fn reserve(name: &str) -> io::Result<(String, PathBuf)> {
    let root = nat20_api_server::paths::characters_dir();
    std::fs::create_dir_all(&root)?;
    let taken = taken();
    for id in candidates(name).take(1000) {
        if taken.contains(&id) {
            continue;
        }
        let dir = root.join(&id);
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok((id, dir)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other(format!("no free id for {name}")))
}

/// What saving a closed book did: the hero's id and folder, and each pick code refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    /// The id the hero is found by (`--table`, `--hero`).
    pub id: String,
    /// `characters/<id>/` in the player's characters folder.
    pub dir: PathBuf,
    /// The clerk's picks the template's replaced, with why.
    pub refused: Vec<String>,
}

/// Saves the hero a closed book made (CON-92, design §4.6 and §4.9): the clerk's build checked
/// and fitted, taken to level 2 as the table levels it for the Mill, written as
/// `characters/<id>/` with its header (name, pronouns, the entry as `look`).
pub fn save_made(made: &crate::arrivals::Made) -> Result<Saved, String> {
    let (id, reserved) = reserve(&made.name).map_err(|e| e.to_string())?;
    let built = fitted(made, &id).and_then(|fitted| {
        let t = template_of(made)?;
        Ok((template::at_level_two(&t, &fitted.hero), fitted))
    });
    let (build, fitted) = match built {
        Ok(b) => b,
        Err(why) => {
            // The empty folder it took goes back.
            let _ = std::fs::remove_dir(&reserved);
            return Err(why);
        }
    };
    let pronouns = match made.pronoun {
        Some(crate::arrivals::Pronoun::He) => "he/him",
        Some(crate::arrivals::Pronoun::She) => "she/her",
        Some(crate::arrivals::Pronoun::They) | None => "they/them",
    };
    let header = Header {
        name: made.name.clone(),
        pronouns: pronouns.to_owned(),
        look: made.entry.clone(),
    };
    let dir = save(&build, &header).map_err(|e| {
        let _ = std::fs::remove_dir_all(&reserved);
        e.to_string()
    })?;
    Ok(Saved {
        id,
        dir,
        refused: fitted.refused,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_party_by_role_is_design_six_two() {
        let table = [
            ("fighter", "bren", "kit", ["torva", "ilsa"]),
            ("barbarian", "torva", "kit", ["bren", "ilsa"]),
            ("cleric", "kit", "bren", ["torva", "ilsa"]),
            ("wizard", "ilsa", "kit", ["bren", "torva"]),
        ];
        for (trade, left, saltmouth, halfway) in table {
            assert_eq!(
                party_by_role(trade),
                Some(PartyByRole {
                    left,
                    saltmouth,
                    halfway
                }),
                "{trade}"
            );
        }
        assert_eq!(party_by_role("bard"), None);
    }
}
