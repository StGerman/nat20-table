//! The adventures a player of the cloud may begin (CON-73, your-stories design §5): every pack
//! whose skeleton has an `offer`. A draft on main has none, so nobody is offered it.

use std::path::{Path, PathBuf};

use nat20_seat_contract::{Language, Offer, OfferList, OfferedHero};

use crate::pack::{self, characters};

/// The packs of `studio` that are offered, in their own order, in `language`. One that does not
/// read is left out, as `nat20-dev pack load` is where it is reported.
pub fn offers(studio: &Path, language: Language) -> OfferList {
    let mut folders: Vec<PathBuf> = std::fs::read_dir(studio.join("scenarios"))
        .map(|entries| entries.filter_map(|e| Some(e.ok()?.path())).collect())
        .unwrap_or_default();
    folders.sort();
    let mut found: Vec<(u32, Offer)> = folders
        .iter()
        .filter_map(|folder| offer(studio, folder, language))
        .collect();
    found.sort_by_key(|(order, _)| *order);
    OfferList {
        adventures: found.into_iter().map(|(_, offer)| offer).collect(),
    }
}

fn offer(studio: &Path, folder: &Path, language: Language) -> Option<(u32, Offer)> {
    let id = folder.file_name()?.to_str()?.to_owned();
    let skeleton = pack::read::read_skeleton(folder).ok()?;
    let offered = skeleton.offer?;
    let (title, line) = match language {
        Language::Ru => (skeleton.title_ru.unwrap_or(skeleton.title), offered.line_ru),
        Language::En => (skeleton.title, offered.line),
    };
    let hero = crate::admin_lists::pack_hero(&studio.join("worlds"), folder).and_then(|id| {
        let header = characters::read_character_in(&studio.join("characters"), &id)
            .ok()?
            .header;
        let name = match language {
            Language::Ru => header.name_ru.unwrap_or(header.name),
            Language::En => header.name,
        };
        Some(OfferedHero { id, name })
    });
    Some((
        offered.order,
        Offer {
            id,
            title,
            line,
            hero,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    /// A copy of the checkout's world and of `packs`, the offered ones offered.
    fn studio(name: &str, packs: &[(&str, Option<u32>)]) -> PathBuf {
        let from = pack::studio();
        let to = std::env::temp_dir().join(format!("nat20-offers-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&to);
        std::fs::create_dir_all(to.join("scenarios")).unwrap();
        for shared in ["worlds", "characters", "lore"] {
            std::os::unix::fs::symlink(from.join(shared), to.join(shared)).unwrap();
        }
        for (pack, order) in packs {
            let (source, folder) = (
                from.join("scenarios").join(pack),
                to.join("scenarios").join(pack),
            );
            std::fs::create_dir(&folder).unwrap();
            for part in ["prose", "scenes"] {
                std::os::unix::fs::symlink(source.join(part), folder.join(part)).unwrap();
            }
            let text = std::fs::read(source.join("adventure.json")).unwrap();
            let mut skeleton: Value = serde_json::from_slice(&text).unwrap();
            skeleton.as_object_mut().unwrap().remove("offer");
            if let Some(order) = order {
                skeleton["offer"] =
                    json!({"order": order, "line": "A line.", "line_ru": "Строка."});
            }
            std::fs::write(folder.join("adventure.json"), skeleton.to_string()).unwrap();
        }
        to
    }

    /// The hero is the one of that studio, not of the checkout the process reads.
    #[test]
    fn the_hero_is_named_by_the_studio_asked() {
        let studio = studio("hero", &[("the_silent_mill", Some(1))]);
        std::fs::remove_file(studio.join("characters")).unwrap();
        let bren = studio.join("characters/bren");
        std::fs::create_dir_all(&bren).unwrap();
        let card = pack::studio().join("characters/bren/character.md");
        let card = std::fs::read_to_string(card).unwrap();
        let card = card.replacen("\"Bren\"", "\"Brenna\"", 1);
        std::fs::write(bren.join("character.md"), card).unwrap();
        let hero = offers(&studio, Language::En).adventures[0].hero.clone();
        assert_eq!(hero.unwrap().name, "Brenna");
        std::fs::remove_dir_all(&studio).unwrap();
    }

    #[test]
    fn only_offered_packs_are_offered_in_their_order_and_language() {
        let studio = studio(
            "order",
            &[
                ("full_board", None),
                ("the_lodgers_birthday", Some(2)),
                ("the_silent_mill", Some(1)),
            ],
        );
        let english = offers(&studio, Language::En).adventures;
        let ids: Vec<&str> = english.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["the_silent_mill", "the_lodgers_birthday"]);
        assert_eq!(
            english[0],
            Offer {
                id: "the_silent_mill".into(),
                title: "The Silent Mill".into(),
                line: "A line.".into(),
                hero: Some(OfferedHero {
                    id: "bren".into(),
                    name: "Bren".into(),
                }),
            }
        );
        // Seated by role: only a made hero begins it.
        assert_eq!(english[1].hero, None);

        let russian = offers(&studio, Language::Ru).adventures;
        assert_eq!(russian[0].title, "Тихая мельница");
        assert_eq!(russian[0].line, "Строка.");
        std::fs::remove_dir_all(&studio).unwrap();
    }
}
