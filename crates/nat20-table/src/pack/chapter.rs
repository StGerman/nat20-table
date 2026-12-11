//! The drawing a new place opens its chapter page with (TS `game/src/pack/chapter-drawing.ts`;
//! MAP-52, nat20-app design §7.2): the one its map place has on the party's map, chosen by what
//! the party has done. A pure function of the world's book and the party's facts, so a test with
//! no model holds it.

use std::{collections::BTreeSet, path::Path};

use indexmap::IndexMap;
use nat20_api_contract::WorldPosition;
use serde::{Deserialize, Serialize};

use super::{adventure::Adventure, read::pack_world, read_json};

/// One drawing a map place may open with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterEntry {
    /// The drawing's art name.
    pub art: String,
    /// It holds once the party has met these kinds (a word of a creature's name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub met: Option<Vec<String>>,
    /// Or once the party holds one of these deeds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deeds: Option<Vec<String>>,
    /// Only on a later opening.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub again: Option<bool>,
}

/// A road of the world's map.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Road {
    /// One end.
    pub from: String,
    /// The other end.
    pub to: String,
    /// Its id.
    pub id: String,
}

/// A world's chapter drawings, its roads, and the world's folder name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterBook {
    /// The world's folder name.
    pub world: String,
    /// The drawings of each map place.
    pub places: IndexMap<String, Vec<ChapterEntry>>,
    /// The map's roads.
    pub roads: Vec<Road>,
}

/// What the party has done that a drawing turns on.
#[derive(Debug, Clone, Default)]
pub struct ChapterFacts {
    /// The engine's names of the creatures the party has met, in lower case.
    pub met: BTreeSet<String>,
    /// The deeds the party holds.
    pub deeds: Vec<String>,
    /// The map places a chapter page opened at before, this game.
    pub opened: BTreeSet<String>,
}

/// The drawing's art paths, one per theme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChapterDrawing {
    /// On the light sheet.
    pub light: String,
    /// On the dark sheet.
    pub dark: String,
}

/// The world's book, or none when the world has no chapter drawings.
pub fn read_chapter_book(world: &Path) -> Result<Option<ChapterBook>, String> {
    let file = world.join("chapter/drawings.json");
    if !file.exists() {
        return Ok(None);
    }
    #[derive(Deserialize)]
    struct Book {
        places: IndexMap<String, Vec<ChapterEntry>>,
    }
    #[derive(Deserialize)]
    struct Map {
        roads: Vec<Road>,
    }
    let book: Book = read_json(&file)?;
    let map: Map = read_json(&world.join("map.json"))?;
    Ok(Some(ChapterBook {
        world: world
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        places: book.places,
        roads: map.roads,
    }))
}

/// The pack's world's book, or none.
pub fn pack_chapter(dir: &Path, adventure: &Adventure) -> Result<Option<ChapterBook>, String> {
    match pack_world(dir, adventure) {
        Some(world) => read_chapter_book(&world),
        None => Ok(None),
    }
}

/// The map place whose drawing a scene's place opens with: the one it lies `in`; for a stretch
/// of road, the next place on the way that has a drawing, else the nearest from where the caravan
/// set out. None when no place near has one.
pub fn chapter_place(
    book: &ChapterBook,
    place_in: Option<&str>,
    at: Option<&WorldPosition>,
) -> Option<String> {
    // TS `if (placeIn)`: an empty name counts as none.
    if let Some(inside) = place_in.filter(|p| !p.is_empty()) {
        return book.places.contains_key(inside).then(|| inside.to_string());
    }
    match at? {
        WorldPosition::At { place } => nearest(book, place, &BTreeSet::new()),
        WorldPosition::OnRoad {
            road, came_from, ..
        } => {
            let road = book.roads.iter().find(|r| r.id == *road)?;
            let ahead = if road.from == *came_from {
                &road.to
            } else {
                &road.from
            };
            nearest(book, ahead, &BTreeSet::from([came_from.clone()]))
                .or_else(|| nearest(book, came_from, &BTreeSet::new()))
        }
    }
}

/// The first place with a drawing, walking the roads out from `start` fewest roads first, never
/// through `behind`.
fn nearest(book: &ChapterBook, start: &str, behind: &BTreeSet<String>) -> Option<String> {
    let mut seen: BTreeSet<String> = behind.clone();
    seen.insert(start.into());
    let mut ring = vec![start.to_string()];
    while !ring.is_empty() {
        if let Some(found) = ring.iter().find(|p| book.places.contains_key(*p)) {
            return Some(found.clone());
        }
        let mut next = Vec::new();
        for p in &ring {
            for r in &book.roads {
                let other = if r.from == *p {
                    Some(&r.to)
                } else if r.to == *p {
                    Some(&r.from)
                } else {
                    None
                };
                if let Some(other) = other.filter(|o| !seen.contains(*o)) {
                    seen.insert(other.clone());
                    next.push(other.clone());
                }
            }
        }
        ring = next;
    }
    None
}

/// The drawing a map place opens with now: the last of its entries whose conditions hold.
pub fn chapter_drawing(
    book: &ChapterBook,
    place: &str,
    facts: &ChapterFacts,
) -> Option<ChapterDrawing> {
    let met = |kind: &String| {
        facts.met.iter().any(|name| {
            // JavaScript's `/[\s_-]+/`: any white space, `_` or `-`.
            name.split(|c: char| c.is_whitespace() || c == '\u{feff}' || c == '_' || c == '-')
                .filter(|w| !w.is_empty())
                .any(|w| w == kind)
        })
    };
    let earned = |e: &ChapterEntry| {
        e.met.iter().flatten().all(met) || e.deeds.iter().flatten().any(|d| facts.deeds.contains(d))
    };
    let holds =
        |e: &&ChapterEntry| earned(e) && (e.again != Some(true) || facts.opened.contains(place));
    let entry = book.places.get(place)?.iter().rev().find(holds)?;
    Some(ChapterDrawing {
        light: format!("chapter/{}/light/{}.webp", book.world, entry.art),
        dark: format!("chapter/{}/dark/{}.webp", book.world, entry.art),
    })
}
