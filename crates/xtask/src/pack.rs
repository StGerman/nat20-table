//! `cargo run -p xtask -- pack dump [pack ...]`: what the Rust table reads of each pack, as JSON,
//! for the TS test `game/test/pack-parity.test.ts` to hold against what the TS table reads
//! (CON-52). Every pack in `scenarios/` when none is named.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use nat20_table::pack::{adventure, campaign, read, text_scene};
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
    text_scenes: &'a BTreeMap<String, text_scene::TextScene>,
    place_names: &'a [String],
    russian_names: Vec<String>,
    russian_names_for_players: Vec<String>,
    terms_en: BTreeMap<String, text_scene::SceneTerms>,
    terms_ru: BTreeMap<String, text_scene::SceneTerms>,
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
    };
    serde_json::to_string(&dump).unwrap_or_default()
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
        _ => {
            eprintln!("usage: cargo run -p xtask -- pack dump [pack ...]");
            std::process::exit(2);
        }
    }
}
