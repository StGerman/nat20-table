//! The art a seat may fetch (TS `game/src/seat-wire/art.ts`, CON-42): `GET /table/{id}/art/<path>`
//! with `Authorization: Bearer <seat token>`, served only once this seat's own events have named the
//! file: a place's picture, plans, chapter drawing and model's pictures once a scene opened there
//! with them, a portrait once the character has seen that creature or met that person, the party
//! map's sheets and pieces once the seat's map names them, the made hero's doodle once the arrivals
//! book's page names it. A guessed name, or one not named yet, gets the same 404 as a
//! missing file, so the route says nothing a window was not told. The token never rides in the URL,
//! so an address is the same across runs and caches; a URL that carries one is refused.

use std::{
    collections::{BTreeSet, HashMap},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::SystemTime,
};

use nat20_seat_contract::{PersonState, SeatMap, TableEvent};
use sha2::{Digest, Sha256};

/// Where each kind of art lies on this machine: a world's place pictures, plans, chapter drawings,
/// map sheets and faces under `worlds/`, and the party's and the kinds' faces beside the page.
#[derive(Debug, Clone)]
pub struct ArtRoots {
    /// `worlds/` under the content root.
    pub worlds: PathBuf,
    /// The page's portraits, `portraits/`.
    pub portraits: PathBuf,
}

impl ArtRoots {
    /// The roots under a content root ([`crate::pack::studio_of`]); the worlds' pictures come
    /// from `$NAT20_WORLDS_DIR` when it is set, where the table reads the worlds' records.
    pub fn of_studio(studio: &Path) -> Self {
        Self {
            worlds: std::env::var_os(nat20_api_server::paths::WORLDS_DIR_VAR)
                .filter(|dir| !dir.is_empty())
                .map_or_else(|| studio.join("worlds"), std::path::PathBuf::from),
            portraits: studio.join("portraits"),
        }
    }
}

/// The art a seat's events have named so far, as `places/<world>/<file>`, `portraits/<file>` and
/// the like. Shared by the seat actor, which fills it, and the art route, which reads it.
#[derive(Debug, Clone, Default)]
pub struct ArtGate(Arc<Mutex<BTreeSet<String>>>);

impl ArtGate {
    /// Reads what an event shown to the seat names.
    pub fn see(&self, event: &TableEvent) {
        if let TableEvent::Book { book } = event {
            if let Some(doodle) = &book.doodle {
                let mut named = self.0.lock().expect("art gate lock");
                named.insert(doodle.light.clone());
                named.insert(doodle.dark.clone());
            }
            return;
        }
        let TableEvent::Situation {
            situation,
            positions,
            place,
            map,
            ..
        } = event
        else {
            return;
        };
        let mut named = self.0.lock().expect("art gate lock");
        if let Some(map) = map {
            named.extend(map_art(map));
        }
        if let Some(place) = place {
            named.extend(place.picture.as_ref().map(|p| p.art.clone()));
            if let Some(plan) = &place.plan_art {
                named.insert(plan.light.clone());
                named.extend(plan.dark.clone());
            }
            if let Some(drawing) = &place.drawing {
                named.insert(drawing.light.clone());
                named.insert(drawing.dark.clone());
            }
            if let Some(model) = &place.model {
                named.insert(model.ground.clone());
                named.extend(model.skins.values().map(|s| s.art.clone()));
            }
        }
        // The English seat sends the engine's name for a kind as the creature's `name`; only the
        // Russian one adds `kind`.
        let mut seen: Vec<(&str, Option<&str>)> = Vec::new();
        if let Some(s) = situation {
            seen.push((
                &s.me.handle.0,
                Some(s.me.kind.as_deref().unwrap_or(&s.me.name)),
            ));
            for c in &s.creatures {
                seen.push((&c.handle.0, Some(c.kind.as_deref().unwrap_or(&c.name))));
            }
            for p in s.people.iter().flatten() {
                if p.state != PersonState::Heard {
                    seen.push((&p.id, None));
                }
            }
        }
        for handle in positions.iter().flat_map(|p| p.creatures.keys()) {
            let kind = situation
                .as_ref()
                .and_then(|s| s.creatures.iter().find(|c| &c.handle.0 == handle))
                .map(|c| c.kind.as_deref().unwrap_or(&c.name));
            seen.push((handle, kind));
        }
        for (handle, kind) in seen {
            for file in face_files(handle, kind) {
                named.insert(format!("portraits/{file}"));
            }
        }
    }

    /// Whether the seat was told of this art.
    pub fn has(&self, art: &str) -> bool {
        self.0.lock().expect("art gate lock").contains(art)
    }
}

/// Kinds that share a file's face: the living world's Goblin Warriors (not the Goblin Boss) and the
/// Wend road's grey wolves (TS `page/portraits.ts`).
fn same(kind: &str) -> Option<&'static str> {
    match kind {
        "goblin_warrior" => Some("goblin"),
        "grey_wolf" => Some("wolf"),
        _ => None,
    }
}

/// Every file that could give this creature a face: by handle, by kind, and the files they share.
fn face_files(handle: &str, kind: Option<&str>) -> Vec<String> {
    let by_handle = strip_number(handle);
    // As TS `replace(/\s+/g, "_")`: each run of white space one `_`, kept at the ends too.
    let mut by_kind = String::new();
    let mut in_space = false;
    for c in kind.unwrap_or("").to_lowercase().chars() {
        if !c.is_whitespace() {
            by_kind.push(c);
        } else if !in_space {
            by_kind.push('_');
        }
        in_space = c.is_whitespace();
    }
    let mut files: Vec<String> = Vec::new();
    for name in [
        Some(handle),
        Some(by_handle),
        same(by_handle),
        Some(by_kind.as_str()),
        same(&by_kind),
    ]
    .into_iter()
    .flatten()
    .filter(|name| !name.is_empty())
    {
        let file = format!("{name}.jpg");
        if !files.contains(&file) {
            files.push(file);
        }
    }
    files
}

/// `wolf_2` → `wolf`; a handle with no trailing number stays.
fn strip_number(handle: &str) -> &str {
    match handle.rsplit_once('_') {
        Some((head, tail)) if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) => head,
        _ => handle,
    }
}

/// The map's art: each sheet's bases and each piece in both themes.
fn map_art(map: &SeatMap) -> Vec<String> {
    map.sheets
        .iter()
        .flat_map(|s| {
            [s.base.light.clone(), s.base.dark.clone()]
                .into_iter()
                .chain(s.pieces.iter().flat_map(|p| {
                    [
                        format!("{}/light/{}.webp", map.pieces_art, p.id),
                        format!("{}/dark/{}.webp", map.pieces_art, p.id),
                    ]
                }))
        })
        .collect()
}

fn name_of(part: &str, extra: &str) -> bool {
    !part.is_empty()
        && part
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || extra.contains(c))
}

/// `stem.ext` with a stem of the given characters.
fn file_of_kind(part: &str, stem_extra: &str, ext: &str) -> bool {
    part.strip_suffix(ext)
        .is_some_and(|stem| name_of(stem, stem_extra))
}

/// The file on disk for an art path, or `None` for a path outside the kinds served.
pub fn file_of(art: &str, roots: &ArtRoots) -> Option<PathBuf> {
    let p: Vec<&str> = art.split('/').collect();
    let world = |w: &str| name_of(w, "_-");
    match p.as_slice() {
        ["places", w, f] if world(w) && file_of_kind(f, "-", ".jpg") => {
            Some(roots.worlds.join(w).join("places/pictures").join(f))
        }
        ["plans", w, f] if world(w) && file_of_kind(f, "-", ".jpg") => {
            Some(roots.worlds.join(w).join("places/plans").join(f))
        }
        [kind @ ("ground" | "skins"), w, f] if world(w) && file_of_kind(f, "-", ".webp") => {
            Some(roots.worlds.join(w).join("places").join(kind).join(f))
        }
        ["chapter", w, theme @ ("light" | "dark"), f]
            if world(w) && file_of_kind(f, "_", ".webp") =>
        {
            Some(roots.worlds.join(w).join("chapter").join(theme).join(f))
        }
        ["map", w, f] if world(w) && sheet(f) => Some(roots.worlds.join(w).join("sheets").join(f)),
        [
            "map",
            w,
            "pieces",
            lang @ ("en" | "ru"),
            theme @ ("light" | "dark"),
            f,
        ] if world(w) && file_of_kind(f, "_.", ".webp") && !f.starts_with('.') => Some(
            roots
                .worlds
                .join(w)
                .join("sheets/pieces")
                .join(lang)
                .join(theme)
                .join(f),
        ),
        ["heroes", theme @ ("light" | "dark"), f] if file_of_kind(f, "-", ".webp") => {
            Some(roots.portraits.join("heroes").join(theme).join(f))
        }
        ["portraits", f] if file_of_kind(f, "_", ".jpg") => {
            Some(world_face(f, roots).unwrap_or_else(|| roots.portraits.join(f)))
        }
        _ => None,
    }
}

/// `area-light.webp`, `region-dark.webp` and the like.
fn sheet(file: &str) -> bool {
    matches!(
        file,
        "area-light.webp" | "area-dark.webp" | "region-light.webp" | "region-dark.webp"
    )
}

/// A person's drawn face from a world's people (`worlds/<world>/portraits/`), which the app shows in
/// place of the page's older one; the party and the kinds stay beside the page.
fn world_face(file: &str, roots: &ArtRoots) -> Option<PathBuf> {
    let mut worlds: Vec<PathBuf> = std::fs::read_dir(&roots.worlds)
        .ok()?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .collect();
    worlds.sort();
    worlds
        .into_iter()
        .map(|w| w.join("portraits").join(file))
        .find(|candidate| candidate.is_file())
}

/// Each file's ETag, kept while its time and size stay, so a request that already has the file
/// is answered 304 without reading it.
#[derive(Debug, Default)]
pub struct Etags(Mutex<HashMap<PathBuf, (SystemTime, u64, String)>>);

impl Etags {
    /// The ETag known for the file at this time and size.
    pub fn known(&self, file: &Path, modified: SystemTime, size: u64) -> Option<String> {
        let known = self.0.lock().expect("etag lock");
        known
            .get(file)
            .filter(|(time, len, _)| *time == modified && *len == size)
            .map(|(_, _, etag)| etag.clone())
    }

    /// The file's ETag from its bytes: the first 32 hex digits of its sha256, quoted; kept.
    pub fn of(&self, file: &Path, body: &[u8], modified: SystemTime) -> String {
        let digest = Sha256::digest(body);
        let hex: String = digest.iter().take(16).map(|b| format!("{b:02x}")).collect();
        let etag = format!("\"{hex}\"");
        let mut known = self.0.lock().expect("etag lock");
        known.insert(file.to_owned(), (modified, body.len() as u64, etag.clone()));
        etag
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roots() -> ArtRoots {
        ArtRoots {
            worlds: PathBuf::from("/w"),
            portraits: PathBuf::from("/p"),
        }
    }

    #[test]
    fn each_kind_of_art_has_its_file_and_nothing_else_does() {
        let r = roots();
        for (art, file) in [
            ("places/wend/green.jpg", "/w/wend/places/pictures/green.jpg"),
            (
                "plans/wend/green-day-dark.jpg",
                "/w/wend/places/plans/green-day-dark.jpg",
            ),
            (
                "chapter/wend/dark/mill_dog.webp",
                "/w/wend/chapter/dark/mill_dog.webp",
            ),
            ("map/wend/area-light.webp", "/w/wend/sheets/area-light.webp"),
            (
                "ground/wend/mill-yard.webp",
                "/w/wend/places/ground/mill-yard.webp",
            ),
            ("skins/wend/hedge.webp", "/w/wend/places/skins/hedge.webp"),
            (
                "map/wend/pieces/ru/dark/area.line.x.webp",
                "/w/wend/sheets/pieces/ru/dark/area.line.x.webp",
            ),
            ("portraits/bren.jpg", "/p/bren.jpg"),
            (
                "heroes/dark/halfling-she-wizard.webp",
                "/p/heroes/dark/halfling-she-wizard.webp",
            ),
        ] {
            assert_eq!(file_of(art, &r), Some(PathBuf::from(file)), "{art}");
        }
        for art in [
            "places/wend/../secret.jpg",
            "places/wend/green.png",
            "ground/wend/mill-yard.jpg",
            "skins/wend/skins.json",
            "skins/wend/../hedge.webp",
            "places/Wend/green.jpg",
            "chapter/wend/grey/mill_dog.webp",
            "map/wend/pieces/de/dark/x.webp",
            "map/wend/pieces/ru/dark/.hidden.webp",
            "map/wend/coast-light.webp",
            "portraits/../bren.jpg",
            "portraits/sub/bren.jpg",
            "heroes/halfling-she-wizard.webp",
            "heroes/grey/halfling-she-wizard.webp",
            "heroes/dark/../../bren.webp",
            "heroes/dark/halfling-she-wizard.png",
            "",
        ] {
            assert_eq!(file_of(art, &r), None, "{art}");
        }
    }

    #[test]
    fn a_face_is_found_by_handle_kind_and_the_files_they_share() {
        assert_eq!(
            face_files("wolf_2", Some("Grey Wolf")),
            ["wolf_2.jpg", "wolf.jpg", "grey_wolf.jpg"]
        );
        assert_eq!(
            face_files("goblin_warrior_1", None),
            ["goblin_warrior_1.jpg", "goblin_warrior.jpg", "goblin.jpg"]
        );
        assert_eq!(face_files("bren", Some("Bren")), ["bren.jpg"]);
        // As TS `replace(/\s+/g, "_")`: the ends kept.
        assert_eq!(
            face_files("x", Some(" Grey  Wolf")),
            ["x.jpg", "_grey_wolf.jpg"]
        );
    }

    #[test]
    fn the_gate_opens_on_what_a_situation_names() {
        let event: TableEvent = serde_json::from_str(
            r#"{"kind":"situation","place":{"name":"Yard","plate":"p","plan":"wend/yard",
            "picture":{"art":"places/wend/mill-yard.jpg","focus":{"x":0.5,"y":0.5},"shows":"A yard."},
            "plan_art":{"light":"plans/wend/yard.jpg"},
            "drawing":{"light":"chapter/wend/light/mill_dog.webp","dark":"chapter/wend/dark/mill_dog.webp"},
            "model":{"frame_ft":{"west_ft":0,"east_ft":9,"south_ft":0,"north_ft":9},"ground":"ground/wend/yard.webp",
            "solids":[],"skins":{"hedge":{"art":"skins/wend/hedge.webp","cut":true}},"lamps":[],
            "around":{"land":"meadow","runs":[]}}},
            "positions":{"me":{"x_ft":0,"y_ft":0,"z_ft":0},"anchors":[],"creatures":{"wolf_2":{"x_ft":5,"y_ft":0,"z_ft":0}}},
            "situation":{"creatures":[{"conditions":[],"distance_ft":5,"handle":"wolf_2","health":"unhurt",
            "in_reach":true,"name":"Grey Wolf","side":"hostile"}],"down":[],"me":{"conditions":[],"effects":[],
            "handle":"bren","hp":20,"hp_max":20,"life_state":"conscious","name":"Bren","temp_hp":0},
            "mode":"explore","next":[]}}"#,
        )
        .expect("a situation");
        let gate = ArtGate::default();
        assert!(!gate.has("places/wend/mill-yard.jpg"));
        gate.see(&event);
        for art in [
            "places/wend/mill-yard.jpg",
            "plans/wend/yard.jpg",
            "chapter/wend/light/mill_dog.webp",
            "chapter/wend/dark/mill_dog.webp",
            "ground/wend/yard.webp",
            "skins/wend/hedge.webp",
            "portraits/bren.jpg",
            "portraits/wolf.jpg",
            "portraits/grey_wolf.jpg",
        ] {
            assert!(gate.has(art), "{art}");
        }
        assert!(!gate.has("portraits/goblin.jpg"));
    }

    #[test]
    fn the_book_page_names_the_heros_doodle_and_nothing_before_it() {
        let page = |doodle: &str| -> TableEvent {
            serde_json::from_str(&format!(
                r#"{{"kind":"book","book":{{"fields":[],"description":[],"observations":[],"closed":false{doodle}}}}}"#
            ))
            .expect("a book page")
        };
        let gate = ArtGate::default();
        gate.see(&page(""));
        assert!(!gate.has("heroes/light/halfling-she-wizard.webp"));
        gate.see(&page(
            r#","doodle":{"light":"heroes/light/halfling-she-wizard.webp","dark":"heroes/dark/halfling-she-wizard.webp"}"#,
        ));
        assert!(gate.has("heroes/light/halfling-she-wizard.webp"));
        assert!(gate.has("heroes/dark/halfling-she-wizard.webp"));
        assert!(!gate.has("heroes/light/halfling-he-wizard.webp"));
    }
}
