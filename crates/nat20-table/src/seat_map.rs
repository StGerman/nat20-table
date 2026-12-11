//! The party's map as one seat may draw it (MAP-40, design §5.2; TS
//! `game/src/table/seat-map.ts`, CON-53): the engine's margin notes (0104) joined with the baked
//! layout (`worlds/<world>/sheets/layout.json`, `npm run map:pieces`) and the places the party
//! knows, cut at what this seat has been told.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use indexmap::IndexMap;
use nat20_api_contract::{MarginNoteDm, NoteHand};
use nat20_seat_contract::{
    Language, SeatMap, SeatMapHand, SeatMapPiece, SeatMapPieceKind, SeatMapSheet, SeatMapSheetId,
    SeatThemed,
};
use serde::Deserialize;

use crate::js;
use crate::pack::adventure::Adventure;
use crate::pack::read::pack_world;

/// One piece as `layout.json` lists it: `box` is x, y, w, h in sheet px.
#[derive(Debug, Clone, Deserialize)]
pub struct LayoutPiece {
    /// Its file's name under the pieces' folder.
    pub id: String,
    /// What it is.
    pub kind: SeatMapPieceKind,
    /// x, y, w, h in sheet px.
    #[serde(rename = "box")]
    pub frame: [f64; 4],
    /// Whose hand wrote it.
    #[serde(default)]
    pub hand: Option<SeatMapHand>,
    /// The margin note it belongs to.
    #[serde(default)]
    pub note: Option<String>,
    /// The place whose discovery shows it.
    #[serde(default)]
    pub place: Option<String>,
    /// Its words, for VoiceOver.
    #[serde(default)]
    pub label: Option<String>,
}

/// A value per language, as `layout.json` keys it.
#[derive(Debug, Clone, Deserialize)]
pub struct ByLanguage<T> {
    /// In English.
    #[serde(default)]
    pub en: Option<T>,
    /// In Russian.
    #[serde(default)]
    pub ru: Option<T>,
}

impl<T> ByLanguage<T> {
    /// The value in `language`, if the file has one.
    pub fn get(&self, language: Language) -> Option<&T> {
        match language {
            Language::En => self.en.as_ref(),
            Language::Ru => self.ru.as_ref(),
        }
    }
}

/// One sheet of a world's layout.
#[derive(Debug, Clone, Deserialize)]
pub struct LayoutSheet {
    /// The switch's word, per language.
    pub name: ByLanguage<String>,
    /// The sheet's size in sheet px.
    pub size: [f64; 2],
    /// The bare base pictures' file names.
    pub base: SeatThemed,
    /// Every piece, per language.
    pub pieces: ByLanguage<Vec<LayoutPiece>>,
}

/// `layout.json` as written: sheets keyed by id, in the file's order.
#[derive(Deserialize)]
struct LayoutFile {
    sheets: IndexMap<String, LayoutSheet>,
}

/// A world's baked map layout.
#[derive(Debug, Clone)]
pub struct MapLayout {
    /// The sheets by id, in the file's order.
    pub sheets: Vec<(SeatMapSheetId, LayoutSheet)>,
}

/// What the table reads once per run to draw a world's map.
#[derive(Debug, Clone)]
pub struct MapSource {
    /// The world's folder name, for art paths.
    pub world: String,
    /// The baked layout.
    pub layout: MapLayout,
    /// The place a site session plays at (`adventure.json` `site.place`): the party knows it.
    pub site: Option<String>,
}

/// The world's baked map, or `None` for a world with none (TS `readMapSource`). The seat wire has
/// only the `area` and `region` sheets, all the bake writes, so a layout naming another sheet is
/// an error rather than a sheet the app could not read.
pub fn read_map_source(world_dir: &Path, site: Option<&str>) -> Result<Option<MapSource>, String> {
    let file = world_dir.join("sheets").join("layout.json");
    if !file.exists() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let read: LayoutFile =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?;
    let sheets = read
        .sheets
        .into_iter()
        .map(|(id, sheet)| {
            serde_json::from_value(serde_json::Value::String(id.clone()))
                .map(|id| (id, sheet))
                .map_err(|_| format!("{}: unknown sheet `{id}`", file.display()))
        })
        .collect::<Result<_, _>>()?;
    let layout = MapLayout { sheets };
    let world = world_dir
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    Ok(Some(MapSource {
        world,
        layout,
        site: site.filter(|s| !s.is_empty()).map(str::to_owned),
    }))
}

/// The baked map of a pack's world, with its site for a one-shot; `None` for a pack in no world
/// (TS `packMap`).
pub fn pack_map(dir: &Path, adventure: &Adventure) -> Result<Option<MapSource>, String> {
    match pack_world(dir, adventure) {
        Some(world) => read_map_source(&world, adventure.site.as_ref().map(|s| s.place.as_str())),
        None => Ok(None),
    }
}

/// The notes that show to a seat and whether each is struck. The engine says which show now
/// (0104, `shows`); a company note shows to the seat only once its deed is told (`told`), and only
/// while the note it is written over shows. A note is struck when a note that shows is written
/// over it (TS `notesShown`).
pub fn notes_shown(notes: &[MarginNoteDm], told: impl Fn(&str) -> bool) -> HashMap<String, bool> {
    let by_id: HashMap<&str, &MarginNoteDm> = notes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut shown: HashSet<&str> = notes
        .iter()
        .filter(|n| {
            n.shows
                && (n.hand == NoteHand::Stranger
                    || n.when.as_deref().is_none_or(|w| w.is_empty() || told(w)))
        })
        .map(|n| n.id.as_str())
        .collect();
    // A company note leaves with the note it is written over, until nothing more leaves.
    loop {
        let gone: Vec<&str> = shown
            .iter()
            .copied()
            .filter(|id| {
                by_id.get(id).is_some_and(|n| {
                    n.hand == NoteHand::Company
                        && n.over
                            .as_deref()
                            .is_some_and(|o| !o.is_empty() && !shown.contains(o))
                })
            })
            .collect();
        if gone.is_empty() {
            break;
        }
        for id in gone {
            shown.remove(id);
        }
    }
    let struck: HashSet<&str> = notes
        .iter()
        .filter(|n| shown.contains(n.id.as_str()))
        .filter_map(|n| n.over.as_deref().filter(|o| !o.is_empty()))
        .collect();
    shown
        .into_iter()
        .map(|id| (id.to_owned(), struck.contains(id)))
        .collect()
}

/// Drawing order: the roads under the signs, the names, then the margin, a strike last.
fn order(kind: SeatMapPieceKind) -> u8 {
    match kind {
        SeatMapPieceKind::Road => 0,
        SeatMapPieceKind::Sign => 1,
        SeatMapPieceKind::Name => 2,
        SeatMapPieceKind::Leader => 3,
        SeatMapPieceKind::Drawing => 4,
        SeatMapPieceKind::Line => 5,
        SeatMapPieceKind::Caption => 6,
        SeatMapPieceKind::Strike => 7,
    }
}

/// What a seat's map is made from.
pub struct MapInput<'a> {
    /// The world's baked map.
    pub source: &'a MapSource,
    /// The seat's language.
    pub language: Language,
    /// Every margin note of the world, as the DM's state lists it.
    pub notes: &'a [MarginNoteDm],
    /// Whether this seat has been told the deed.
    pub told: &'a dyn Fn(&str) -> bool,
    /// The map places the party knows: their signs, names and roads show.
    pub known: &'a HashSet<String>,
    /// The map place the party is at, for the mark.
    pub here: Option<&'a str>,
}

/// The seat's map now; `last` is the map last sent to this seat this session, for `fresh` (TS
/// `seatMapOf`).
pub fn seat_map_of(input: &MapInput<'_>, last: Option<&SeatMap>) -> SeatMap {
    let source = input.source;
    let shown = notes_shown(input.notes, input.told);
    let known = |place: &str| input.known.contains(place) || source.site.as_deref() == Some(place);
    let visible = |p: &LayoutPiece| {
        let note = p.note.as_deref().unwrap_or("");
        match p.kind {
            SeatMapPieceKind::Road | SeatMapPieceKind::Sign | SeatMapPieceKind::Name => p
                .place
                .as_deref()
                .is_none_or(|place| place.is_empty() || known(place)),
            SeatMapPieceKind::Strike => shown.get(note).copied().unwrap_or(false),
            _ => shown.contains_key(note),
        }
    };
    let lang = if input.language == Language::En {
        "en"
    } else {
        "ru"
    };
    let sheets: Vec<SeatMapSheet> = source
        .layout
        .sheets
        .iter()
        .map(|(id, sheet)| {
            let listed = sheet
                .pieces
                .get(input.language)
                .map_or(&[][..], Vec::as_slice);
            let sign = input.here.filter(|h| !h.is_empty()).and_then(|here| {
                listed
                    .iter()
                    .find(|p| p.kind == SeatMapPieceKind::Sign && p.place.as_deref() == Some(here))
            });
            let mut pieces: Vec<&LayoutPiece> = listed.iter().filter(|p| visible(p)).collect();
            pieces.sort_by_key(|p| order(p.kind));
            SeatMapSheet {
                id: *id,
                // A sheet with no name in this language says none: the wire's name is not optional.
                name: sheet.name.get(input.language).cloned().unwrap_or_default(),
                base: SeatThemed {
                    light: format!("map/{}/{}", source.world, sheet.base.light),
                    dark: format!("map/{}/{}", source.world, sheet.base.dark),
                },
                size: sheet.size,
                mark: sign.map(|s| {
                    let [x, y, w, h] = s.frame;
                    [js::round(x + w / 2.0), js::round(y + h)]
                }),
                pieces: pieces
                    .into_iter()
                    .map(|p| SeatMapPiece {
                        id: p.id.clone(),
                        kind: p.kind,
                        at: [p.frame[0], p.frame[1]],
                        size: [p.frame[2], p.frame[3]],
                        hand: p.hand,
                        label: p.label.clone().filter(|l| !l.is_empty()),
                        note: p.note.clone().filter(|n| !n.is_empty()),
                    })
                    .collect(),
            }
        })
        .collect();
    let area = |s: &&SeatMapSheet| s.id == SeatMapSheetId::Area;
    let open = sheets
        .iter()
        .find(|s| area(s) && s.mark.is_some())
        .or_else(|| sheets.iter().find(|s| s.mark.is_some()))
        .or_else(|| sheets.iter().find(area))
        .or(sheets.first())
        .map_or(SeatMapSheetId::Area, |s| s.id);
    let fresh = last.map_or_else(Vec::new, |last| {
        let before: HashSet<&str> = last
            .sheets
            .iter()
            .flat_map(|s| s.pieces.iter().map(|p| p.id.as_str()))
            .collect();
        sheets
            .iter()
            .flat_map(|s| s.pieces.iter())
            .filter(|p| p.hand == Some(SeatMapHand::Company) && !before.contains(p.id.as_str()))
            .map(|p| p.id.clone())
            .collect()
    });
    SeatMap {
        open,
        pieces_art: format!("map/{}/pieces/{lang}", source.world),
        sheets,
        fresh,
    }
}

/// Whether two maps draw the same: `fresh` aside (TS `sameMap`).
pub fn same_map(a: Option<&SeatMap>, b: &SeatMap) -> bool {
    a.is_some_and(|a| a.open == b.open && a.pieces_art == b.pieces_art && a.sheets == b.sheets)
}

/// Every art path a map names: its bases, and each piece in both themes (TS `mapArt`).
pub fn map_art(map: &SeatMap) -> Vec<String> {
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
