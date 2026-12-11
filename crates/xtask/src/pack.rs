// DEPRECATED(CON-56): drop `pack dump` (its parity test goes, N02) and `pack check` (F21 dropped by
// Stas, 2026-12-11); `pack places` moves to crate nat20-devkit if it is still wanted.
//! `cargo run -p xtask -- pack places [pack ...]` writes each scene file's anchors from its place,
//! as `npm run pack:places` does.
//!
//! `cargo run -p xtask -- pack check [--json] [pack ...]` checks each pack as `npm run pack:check`
//! does, with the engine in this process; `--json` prints the reports for the parity test.
//!
//! `cargo run -p xtask -- pack dump [pack ...]`: what the Rust table reads of each pack, as JSON,
//! for the TS test `game/test/pack-parity.test.ts` to hold against what the TS table reads
//! (CON-52). Every pack in `scenarios/` when none is named.

use std::path::{Path, PathBuf};

use indexmap::IndexMap;

use nat20_api_contract::WorldPosition;
use nat20_table::pack::{
    adventure, campaign,
    chapter::{self, ChapterFacts},
    check,
    pick::{self, Daylight, PickFacts},
    places, read, text_scene,
};
use serde::Serialize;

/// Every pack in the repository: each folder of `scenarios/`, by name.
fn repo_packs(root: &Path) -> Vec<PathBuf> {
    let mut packs: Vec<PathBuf> = std::fs::read_dir(root.join("scenarios"))
        .map(|dir| {
            dir.filter_map(|entry| entry.ok().map(|e| e.path()))
                .filter(|p| p.is_dir())
                .collect()
        })
        .unwrap_or_default();
    packs.sort();
    packs
}

/// One reading, or the reason it failed: `{"ok": …}` or `{"error": "…"}`.
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Either<T> {
    Ok(T),
    Error(String),
}

impl<T> From<Result<T, String>> for Either<T> {
    fn from(read: Result<T, String>) -> Self {
        read.map_or_else(Either::Error, Either::Ok)
    }
}

/// The pack read whole, and what the table derives from it. Written straight from the types, in
/// the TS dump's key order, so the comparison sees every object's order.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Whole<'a> {
    adventure: &'a adventure::Adventure,
    text: &'a str,
    text_scenes: &'a IndexMap<String, text_scene::TextScene>,
    place_names: &'a [String],
    russian_names: Vec<String>,
    russian_names_for_players: Vec<String>,
    terms_en: IndexMap<String, text_scene::SceneTerms>,
    terms_ru: IndexMap<String, text_scene::SceneTerms>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Campaign {
    start_scene: String,
    start_day: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    day_limit: Option<i64>,
}

type SeatCard = (String, Option<String>, Vec<(String, Option<String>)>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Dump<'a> {
    pack: String,
    read: Either<Whole<'a>>,
    campaign: Either<Option<Campaign>>,
    known_place_names: Either<Vec<String>>,
    world_seat_names: Either<Vec<(String, String)>>,
    seat_cards: Either<Vec<SeatCard>>,
    goods_without_ru: Either<Vec<String>>,
    roster_problems: Either<Vec<String>>,
    places: Either<Places>,
}

/// The pack's places: their problems, the pictures each scene shows, what a pick gives under
/// each of a fixed set of facts, and the chapter drawings. The facts are made from the data the
/// same way in `game/test/pack-parity.test.ts`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Places {
    problems: Vec<String>,
    pictures_en: Vec<(String, pick::ScenePictures)>,
    pictures_ru: Vec<(String, pick::ScenePictures)>,
    picks: Vec<(String, Option<String>)>,
    plans: Vec<(
        String,
        Option<(pick::PlanArt, nat20_table::pack::place::Frame)>,
    )>,
    chapter_places: Vec<(String, Option<String>)>,
    drawings: Vec<(String, Option<chapter::ChapterDrawing>)>,
}

/// Every set of facts a pick is tried under: day or night, no flag or every flag a picture
/// wants, nobody or everyone a picture or the scene file names.
fn picks(scene: &pick::ScenePictures) -> Vec<(String, Option<String>)> {
    let flags: Vec<String> = scene
        .pictures
        .iter()
        .filter_map(|p| p.when.clone())
        .collect();
    let present: Vec<String> = scene.people.keys().cloned().collect();
    let people: Vec<String> = scene
        .pictures
        .iter()
        .flat_map(|p| p.people.clone())
        .collect();
    let mut out = Vec::new();
    for daylight in [Daylight::Day, Daylight::Night] {
        for all_flags in [false, true] {
            for everyone in [false, true] {
                let facts = PickFacts {
                    daylight,
                    flags: if all_flags { flags.clone() } else { vec![] },
                    present: if everyone { present.clone() } else { vec![] },
                    people: if everyone { people.clone() } else { vec![] },
                };
                let key = format!(
                    "{} {daylight:?} flags={all_flags} everyone={everyone}",
                    scene.id
                );
                out.push((
                    key,
                    pick::pick_picture(scene, &facts).map(|p| p.art.clone()),
                ));
            }
        }
    }
    out
}

fn places_of(pack: &Path, p: &read::PackText) -> Result<Places, String> {
    let world = read::pack_world(pack, &p.adventure);
    let people: std::collections::BTreeSet<String> = read::world_people(pack, &p.adventure)?
        .into_keys()
        .collect();
    let scenes = places::scene_places(&p.adventure, &p.text_scenes);
    let problems = places::pack_place_problems(pack, world.as_deref(), &scenes, &people);
    let en = pick::read_scene_pictures(pack, &p.adventure, false)?;
    let ru = pick::read_scene_pictures(pack, &p.adventure, true)?;
    let picks = en.values().flat_map(picks).collect();
    let plans = en
        .values()
        .flat_map(|s| {
            [Daylight::Day, Daylight::Night]
                .map(|d| (format!("{} {d:?}", s.id), pick::plans_for(s, d)))
        })
        .collect();
    let mut chapter_places = Vec::new();
    let mut drawings = Vec::new();
    if let Some(book) = chapter::pack_chapter(pack, &p.adventure)? {
        let map: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(world.clone().unwrap_or_default().join("map.json"))
                .map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let ids: Vec<String> = map["places"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| p["id"].as_str().map(String::from))
            .collect();
        for inside in book.places.keys().cloned().chain(["nowhere".to_string()]) {
            let found = chapter::chapter_place(&book, Some(&inside), None);
            chapter_places.push((format!("in {inside}"), found));
        }
        for place in &ids {
            let at = WorldPosition::At {
                place: place.clone(),
            };
            chapter_places.push((
                format!("at {place}"),
                chapter::chapter_place(&book, None, Some(&at)),
            ));
        }
        for road in &book.roads {
            for came_from in [&road.from, &road.to] {
                let at = WorldPosition::OnRoad {
                    road: road.id.clone(),
                    came_from: came_from.clone(),
                    miles_left: 1,
                };
                let key = format!("road {} from {came_from}", road.id);
                chapter_places.push((key, chapter::chapter_place(&book, None, Some(&at))));
            }
        }
        let entries = book.places.values().flatten();
        let met: Vec<String> = entries
            .clone()
            .flat_map(|e| e.met.clone().unwrap_or_default())
            .collect();
        let deeds: Vec<String> = entries
            .flat_map(|e| e.deeds.clone().unwrap_or_default())
            .collect();
        for place in book.places.keys() {
            for (m, d, o) in (0..8).map(|i| (i & 1 == 1, i & 2 == 2, i & 4 == 4)) {
                let facts = ChapterFacts {
                    met: if m {
                        met.iter().cloned().collect()
                    } else {
                        Default::default()
                    },
                    deeds: if d { deeds.clone() } else { vec![] },
                    opened: if o {
                        [place.clone()].into()
                    } else {
                        Default::default()
                    },
                };
                let key = format!("{place} met={m} deeds={d} opened={o}");
                drawings.push((key, chapter::chapter_drawing(&book, place, &facts)));
            }
        }
    }
    Ok(Places {
        problems,
        pictures_en: en.into_iter().collect(),
        pictures_ru: ru.into_iter().collect(),
        picks,
        plans,
        chapter_places,
        drawings,
    })
}

/// What the Rust table reads of one pack, as JSON.
fn dump(pack: &Path) -> String {
    let read = read::read_pack(pack);
    let whole = read.as_ref().map_err(Clone::clone).map(|p| Whole {
        adventure: &p.adventure,
        text: &p.text,
        text_scenes: &p.text_scenes,
        place_names: &p.place_names,
        russian_names: adventure::russian_names(&p.adventure, true),
        russian_names_for_players: adventure::russian_names(&p.adventure, false),
        terms_en: text_scene::terms(&p.text_scenes, &p.adventure.npcs, false),
        terms_ru: text_scene::terms(&p.text_scenes, &p.adventure.npcs, true),
    });
    let dump = Dump {
        pack: pack
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        read: whole.into(),
        campaign: campaign::read_campaign(pack)
            .map(|c| {
                c.map(|c| Campaign {
                    start_scene: c.start_scene,
                    start_day: c.start_day,
                    day_limit: c.day_limit,
                })
            })
            .into(),
        known_place_names: campaign::known_place_names(pack).into(),
        world_seat_names: campaign::world_seat_names(pack)
            .map(|m| m.into_iter().collect())
            .into(),
        seat_cards: campaign::seat_cards(pack)
            .map(|m| {
                m.into_iter()
                    .map(|(id, card)| (id, card.text_ru, card.choices.into_iter().collect()))
                    .collect()
            })
            .into(),
        goods_without_ru: campaign::goods_without_ru(pack).into(),
        roster_problems: campaign::roster_problems(pack).into(),
        places: read
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|p| places_of(pack, p))
            .into(),
    };
    serde_json::to_string(&dump).unwrap_or_default()
}

/// Writes each scene file's anchors from its place, and each text scene's whole file (TS
/// `npm run pack:places`): nothing for a pack in no world.
fn write_places(pack: &Path, root: &Path) -> Result<(), String> {
    let adventure = read::read_skeleton(pack)?;
    let Some(world) = read::pack_world(pack, &adventure) else {
        return Ok(());
    };
    let text = read::read_text_scenes(pack)?;
    let scenes = places::scene_places(&adventure, &text);
    for file in places::write_pack_places(pack, &world, &scenes)? {
        let shown = file.strip_prefix(root).unwrap_or(&file);
        println!("wrote {}", shown.display());
    }
    Ok(())
}

/// A path's parts with `.` and `..` worked out on its text.
fn parts(p: &Path) -> Vec<std::path::Component<'_>> {
    use std::path::Component;
    let mut out: Vec<Component> = Vec::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// `to` relative to `from`, both worked out on their text, as Node's
/// `path.relative(cwd, path.resolve(pack))` does; `.` for the same folder.
fn relative(from: &Path, to: &Path) -> String {
    let (from, to) = (parts(from), parts(to));
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut out = PathBuf::new();
    for _ in common..from.len() {
        out.push("..");
    }
    for c in &to[common..] {
        out.push(c);
    }
    match out.display().to_string() {
        s if s.is_empty() => ".".into(),
        s => s,
    }
}

/// Prints each report as `npm run pack:check` does; true when any pack has a problem. Warnings
/// never fail the check (MAP-11: fights are a recommendation).
fn print_reports(reports: &[check::PackReport]) -> bool {
    let cwd = std::env::current_dir().unwrap_or_default();
    let mut failed = false;
    for report in reports {
        let name = relative(&cwd, &std::path::absolute(&report.pack).unwrap_or_default());
        let warnings: Vec<String> = report
            .warnings
            .iter()
            .map(|w| format!("  - warning: {w}"))
            .collect();
        if report.problems.is_empty() {
            let more = if warnings.is_empty() {
                String::new()
            } else {
                format!("; {} warning(s)", warnings.len())
            };
            println!(
                "{name}: ok, {}, {} scenes load in order{more}",
                report.title.as_deref().unwrap_or_default(),
                report.loaded.len()
            );
        } else {
            failed = true;
            println!("{name}: {} problem(s)", report.problems.len());
            for problem in &report.problems {
                println!("  - {problem}");
            }
        }
        for w in &warnings {
            println!("{w}");
        }
    }
    failed
}

/// Runs `pack <command> [pack ...]`.
pub fn run(root: &Path, args: &[&str]) {
    match args {
        ["dump", packs @ ..] => {
            let packs: Vec<PathBuf> = if packs.is_empty() {
                repo_packs(root)
            } else {
                packs.iter().map(PathBuf::from).collect()
            };
            let all: Vec<String> = packs.iter().map(|p| dump(p)).collect();
            println!("[{}]", all.join(","));
        }
        ["places", packs @ ..] => {
            let packs: Vec<PathBuf> = if packs.is_empty() {
                repo_packs(root)
            } else {
                packs.iter().map(PathBuf::from).collect()
            };
            for pack in packs {
                if let Err(error) = write_places(&pack, root) {
                    eprintln!("{}: {error}", pack.display());
                    std::process::exit(1);
                }
            }
        }
        ["check", rest @ ..] => {
            let json = rest.first() == Some(&"--json");
            let rest = if json { &rest[1..] } else { rest };
            let packs: Vec<PathBuf> = if rest.is_empty() {
                repo_packs(root)
            } else {
                rest.iter().map(PathBuf::from).collect()
            };
            let reports: Vec<check::PackReport> =
                packs.iter().map(|p| check::check_pack(p)).collect();
            let failed = if json {
                println!(
                    "{}",
                    serde_json::to_string(&reports).expect("reports serialize")
                );
                reports.iter().any(|r| !r.problems.is_empty())
            } else {
                print_reports(&reports)
            };
            if failed {
                std::process::exit(1);
            }
        }
        _ => {
            eprintln!("usage: cargo run -p xtask -- pack dump|places|check [--json] [pack ...]");
            std::process::exit(2);
        }
    }
}
