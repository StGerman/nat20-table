//! The hero's things as the sheet shows them (CON-58, nat20-app `docs/inventory-design.md` §4.3):
//! two groups, a kind for the buttons a reader offers, and one line of what each thing is for, in
//! our own words (Rule 7: never the SRD's text), in «ты».

use std::collections::BTreeMap;

use nat20_api_contract::{ItemLine, Sheet};
use nat20_seat_contract::{Language, SeatSearch, SeatThing, SeatThingGroup, SeatThingKind};

use crate::seat_lines::{SeatNames, purse_ru};

/// The SRD 5.2.1 weapons by id: the simple and martial melee and ranged weapons.
const WEAPONS: &[&str] = &[
    "club",
    "dagger",
    "greatclub",
    "handaxe",
    "javelin",
    "light_hammer",
    "mace",
    "quarterstaff",
    "sickle",
    "spear",
    "dart",
    "light_crossbow",
    "shortbow",
    "sling",
    "battleaxe",
    "flail",
    "glaive",
    "greataxe",
    "greatsword",
    "halberd",
    "lance",
    "longsword",
    "maul",
    "morningstar",
    "pike",
    "rapier",
    "scimitar",
    "shortsword",
    "trident",
    "warhammer",
    "war_pick",
    "whip",
    "blowgun",
    "hand_crossbow",
    "heavy_crossbow",
    "crossbow",
    "longbow",
    "musket",
    "pistol",
];

/// The SRD 5.2.1 armour by id, beyond the ones whose id ends in `_armor`.
const ARMOUR: &[&str] = &[
    "breastplate",
    "chain_mail",
    "chain_shirt",
    "ring_mail",
    "scale_mail",
    "splint",
    "splint_armor",
];

/// The lights (design `creation-and-prologue-design.md` §5).
const LIGHTS: &[&str] = &["torch", "lamp", "hooded_lantern", "bullseye_lantern", "oil"];

/// An item id without core's namespace (`nat20_core::item.torch` is `torch`).
fn bare(id: &str) -> &str {
    id.rsplit(['.', ':']).next().unwrap_or(id)
}

/// What kind of thing an item is, by its id.
pub fn kind_of(id: &str) -> SeatThingKind {
    let id = bare(id);
    if id.starts_with("potion_") {
        SeatThingKind::Potion
    } else if id == "shield" {
        SeatThingKind::Shield
    } else if id.ends_with("_armor") || ARMOUR.contains(&id) {
        SeatThingKind::Armour
    } else if WEAPONS.contains(&id) {
        SeatThingKind::Weapon
    } else if LIGHTS.contains(&id) {
        SeatThingKind::Light
    } else {
        SeatThingKind::Other
    }
}

/// One line of what a thing is for, in our own words, in «ты»; `taken` says it came off a foe.
fn line_of(id: &str, kind: SeatThingKind, taken: bool, language: Language) -> Option<String> {
    let ru = language == Language::Ru;
    let own = match bare(id) {
        "potion_of_healing" => Some(if ru {
            "Затягивает раны. Выпей или влей раненому, если он рядом."
        } else {
            "Closes wounds. Drink it yourself, or pour it into someone hurt who is near you."
        }),
        "torch" => Some(if ru {
            "Горит около часа и светит шагов на семь вокруг. Пока держишь, одна рука занята."
        } else {
            "Burns about an hour and lights some twenty feet around you. Holding it takes a hand."
        }),
        "lamp" => Some(if ru {
            "Светит, пока есть масло. Ставь рядом или неси в руке."
        } else {
            "Gives light while it has oil. Set it down near you, or carry it."
        }),
        "hooded_lantern" => Some(if ru {
            "Фонарь на масле: светит дальше лампы, а колпаком его можно притушить."
        } else {
            "An oil lantern: it reaches further than a lamp, and its hood can dim it."
        }),
        "bullseye_lantern" => Some(if ru {
            "Фонарь на масле: бьёт светом вперёд, далеко, узким конусом."
        } else {
            "An oil lantern that throws its light forward, far, in a narrow cone."
        }),
        "oil" => Some(if ru {
            "Масло для лампы или фонаря."
        } else {
            "Oil for a lamp or a lantern."
        }),
        _ => None,
    };
    if let Some(line) = own {
        return Some(line.into());
    }
    let line = match (kind, ru) {
        (SeatThingKind::Weapon, true) => "Этим ты бьёшь в бою.",
        (SeatThingKind::Weapon, false) => "What you strike with in a fight.",
        (SeatThingKind::Armour, true) => "Не даёт клинку дойти до тела.",
        (SeatThingKind::Armour, false) => "Stops the edge before it reaches you.",
        (SeatThingKind::Shield, true) => "Ловит удары на руку.",
        (SeatThingKind::Shield, false) => "Catches blows on your arm.",
        (_, true) if taken => "В бою не поможет.",
        (_, false) if taken => "No help in a fight.",
        _ => return None,
    };
    Some(line.into())
}

/// The hero's things, each in its group with its kind and line. `taken` names, by item id, whom
/// the hero took each thing from, as the seat names them.
pub fn things_of(
    sheet: &Sheet,
    names: &SeatNames,
    taken: &BTreeMap<String, String>,
) -> Vec<SeatThing> {
    let ru = names.language == Language::Ru;
    let from_line = |item: &ItemLine| {
        taken.get(bare(&item.id)).map(|who| {
            if ru {
                format!("Снято с побеждённого: {who}.")
            } else {
                format!("Taken from a beaten foe: {who}.")
            }
        })
    };
    sheet
        .equipment
        .iter()
        .map(|item| {
            let kind = kind_of(&item.id);
            let from = from_line(item);
            SeatThing {
                id: item.id.clone(),
                name: names.thing(&item.id, &item.name),
                quantity: item.quantity,
                group: if item.equipped {
                    SeatThingGroup::OnYou
                } else {
                    SeatThingGroup::InPack
                },
                kind,
                line: line_of(&item.id, kind, from.is_some(), names.language),
                from,
            }
        })
        .collect()
}

/// The purse in words, «Кошелёк: …» / "Purse: …".
pub fn purse_of(sheet: &Sheet, language: Language) -> String {
    let c = &sheet.purse.coins;
    if language == Language::Ru {
        let words = purse_ru(c.pp, c.gp, c.ep, c.sp, c.cp);
        if words.is_empty() {
            "Кошелёк пуст.".into()
        } else {
            format!("Кошелёк: {words}.")
        }
    } else {
        let coins: Vec<String> = [
            (c.pp, "platinum"),
            (c.gp, "gold"),
            (c.ep, "electrum"),
            (c.sp, "silver"),
            (c.cp, "copper"),
        ]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, unit)| format!("{n} {unit}"))
        .collect();
        if coins.is_empty() {
            "Purse: empty.".into()
        } else {
            format!("Purse: {}.", coins.join(", "))
        }
    }
}

/// The search line in the run's language (nat20-app `docs/inventory-design.md` §4.2).
pub fn search_line(language: Language) -> SeatSearch {
    if language == Language::Ru {
        SeatSearch {
            line: "Обыскать павших".into(),
            says: "Обыскиваю павших.".into(),
        }
    } else {
        SeatSearch {
            line: "Search the fallen".into(),
            says: "I search the fallen.".into(),
        }
    }
}

/// Whether the human's words are the search line's, in either language, whatever the case,
/// the spaces around them or the stop at the end.
pub fn is_search(text: &str) -> bool {
    let plain = |t: &str| {
        t.trim()
            .trim_end_matches(['.', '!', '…'])
            .trim()
            .to_lowercase()
    };
    [Language::Ru, Language::En]
        .into_iter()
        .any(|l| plain(&search_line(l).says) == plain(text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seat_lines::PeopleBook;

    /// A Russian seat names every weapon, armour and light in Russian (Stas's phone run of
    /// 2026-12-23 offered "Torch").
    #[test]
    fn every_known_item_has_a_russian_name() {
        let known = &crate::seat_lines::ru_dictionary().things;
        for id in WEAPONS.iter().chain(ARMOUR).chain(LIGHTS) {
            assert!(known.get(*id).is_some_and(|n| !n.is_empty()), "{id}");
        }
    }

    #[test]
    fn kinds_follow_the_id() {
        assert_eq!(kind_of("potion_of_healing"), SeatThingKind::Potion);
        assert_eq!(
            kind_of("nat20_core::item.chain_mail"),
            SeatThingKind::Armour
        );
        assert_eq!(kind_of("leather_armor"), SeatThingKind::Armour);
        assert_eq!(kind_of("shield"), SeatThingKind::Shield);
        assert_eq!(kind_of("longsword"), SeatThingKind::Weapon);
        assert_eq!(kind_of("torch"), SeatThingKind::Light);
        assert_eq!(kind_of("bowler_hat"), SeatThingKind::Other);
    }

    #[test]
    fn a_thing_from_a_foe_says_it_is_no_help_and_a_plain_one_says_nothing() {
        let k = SeatThingKind::Other;
        assert_eq!(
            line_of("bowler_hat", k, true, Language::Ru).as_deref(),
            Some("В бою не поможет.")
        );
        assert_eq!(line_of("bowler_hat", k, false, Language::En), None);
        assert!(
            line_of(
                "potion_of_healing",
                SeatThingKind::Potion,
                false,
                Language::Ru
            )
            .unwrap()
            .contains("Выпей")
        );
    }

    /// The Fighter's sheet from the pregens fixture: chain mail, longsword and shield on, a potion
    /// in the pack.
    fn fighter() -> Sheet {
        let text = include_str!("../../../contract/fixtures/pregens.jsonl");
        let sheet = text
            .lines()
            .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
            .filter_map(|v| v.pointer("/response/result/sheet").cloned())
            .find(|s| s["class"].as_str().is_some_and(|c| c.contains("fighter")))
            .expect("a fighter's sheet in pregens.jsonl");
        serde_json::from_value(sheet).expect("a sheet")
    }

    #[test]
    fn the_sheet_splits_on_you_from_the_pack_and_names_the_foe_a_thing_came_from() {
        let sheet = fighter();
        let names = SeatNames::new(Language::Ru, Vec::new(), PeopleBook::default());
        let mut taken = BTreeMap::new();
        taken.insert("potion_of_healing".to_owned(), "гоблин 2".to_owned());
        let things = things_of(&sheet, &names, &taken);
        let potion = things
            .iter()
            .find(|t| t.kind == SeatThingKind::Potion)
            .unwrap();
        assert_eq!(potion.group, SeatThingGroup::InPack);
        assert_eq!(
            potion.from.as_deref(),
            Some("Снято с побеждённого: гоблин 2.")
        );
        assert!(potion.line.as_deref().unwrap().contains("Выпей"));
        let on_you: Vec<SeatThingKind> = things
            .iter()
            .filter(|t| t.group == SeatThingGroup::OnYou)
            .map(|t| t.kind)
            .collect();
        assert!(on_you.contains(&SeatThingKind::Armour));
        assert!(on_you.contains(&SeatThingKind::Weapon));
        assert!(on_you.contains(&SeatThingKind::Shield));
        assert!(purse_of(&sheet, Language::Ru).starts_with("Кошел"));
    }

    #[test]
    fn typed_search_words_count_without_the_stop() {
        assert!(is_search("I search the fallen"));
        assert!(is_search("  обыскиваю павших "));
        assert!(!is_search("I search the goblin"));
    }

    #[test]
    fn the_search_line_has_both_languages() {
        assert_eq!(search_line(Language::Ru).line, "Обыскать павших");
        assert_eq!(search_line(Language::En).says, "I search the fallen.");
    }
}
