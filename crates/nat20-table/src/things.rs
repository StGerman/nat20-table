//! The hero's things as the sheet shows them (CON-58, nat20-app `docs/inventory-design.md` §4.3):
//! two groups, a kind for the buttons a reader offers, and one line of what each thing is for,
//! read from `things/lines.json` (CON-116): our own words (Rule 7: never the SRD's text), in «ты».

use std::collections::BTreeMap;
use std::sync::LazyLock;

use nat20_api_contract::{ItemLine, Sheet};
use nat20_seat_contract::{Language, SeatSearch, SeatThing, SeatThingGroup, SeatThingKind};

use serde::Deserialize;

use crate::seat_lines::{SeatNames, purse_ru, ru_dictionary};
use crate::words::titled;

/// `things/lines.json`: what every thing is called and what it is for (CON-116).
#[derive(Debug, Deserialize)]
struct Lines {
    kinds: BTreeMap<String, KindLine>,
    families: BTreeMap<String, Family>,
    /// English spell names an id can't spell.
    spells: BTreeMap<String, String>,
    things: BTreeMap<String, Thing>,
}

/// What a thing with no line of its own says, by its kind.
#[derive(Debug, Deserialize)]
struct KindLine {
    ru: Option<String>,
    en: Option<String>,
}

/// Things named after another: a weapon and its enchantment, a scroll and its spell. `{base}`
/// or `{spell}` in the name stands for what is left of the id.
#[derive(Debug, Deserialize)]
struct Family {
    prefix: Option<String>,
    suffix: Option<String>,
    /// Absent for a family of magic weapons or armour: the base thing's.
    kind: Option<String>,
    ru: Words,
    en: Words,
}

#[derive(Debug, Deserialize)]
struct Thing {
    kind: String,
    ru: Words,
    en: Words,
}

#[derive(Debug, Clone, Deserialize)]
struct Words {
    name: String,
    line: Option<String>,
}

/// The lines, read once. The file is built in.
fn lines() -> &'static Lines {
    static LINES: LazyLock<Lines> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../../../things/lines.json"))
            .expect("things/lines.json is the lines file")
    });
    &LINES
}

/// An item id without core's namespace (`nat20_core::item.torch` is `torch`).
fn bare(id: &str) -> &str {
    id.rsplit(['.', ':']).next().unwrap_or(id)
}

/// A thing as the lines file knows it, in one language.
struct Known {
    kind: &'static str,
    name: String,
    line: Option<&'static str>,
}

/// What the lines file says of `id`: its own entry, or its family's.
fn known(id: &str, language: Language) -> Option<Known> {
    let file = lines();
    let pick = |ru: &'static Words, en: &'static Words| match language {
        Language::Ru => ru,
        Language::En => en,
    };
    if let Some(thing) = file.things.get(id) {
        let words = pick(&thing.ru, &thing.en);
        return Some(Known {
            kind: &thing.kind,
            name: words.name.clone(),
            line: words.line.as_deref(),
        });
    }
    file.families.values().find_map(|family| {
        let rest = match (&family.prefix, &family.suffix) {
            (Some(prefix), _) => id.strip_prefix(prefix.as_str())?,
            (None, Some(suffix)) => id.strip_suffix(suffix.as_str())?,
            (None, None) => return None,
        };
        let words = pick(&family.ru, &family.en);
        if let Some(kind) = &family.kind {
            return Some(Known {
                kind,
                name: words.name.replace("{spell}", &spell_name(rest, language)),
                line: words.line.as_deref(),
            });
        }
        let base = file.things.get(rest)?;
        Some(Known {
            kind: &base.kind,
            name: words.name.replace("{base}", &pick(&base.ru, &base.en).name),
            line: words.line.as_deref(),
        })
    })
}

/// A spell's name on its scroll or wand.
fn spell_name(id: &str, language: Language) -> String {
    let ru = (language == Language::Ru)
        .then(|| ru_dictionary().things.get(id).cloned())
        .flatten();
    ru.or_else(|| lines().spells.get(id).cloned())
        .unwrap_or_else(|| titled(id))
}

/// [`known`], or for a foe's own weapon, armour or shield the plain one it is
/// (`hobgoblin_warrior_longbow` is a longbow). A bite or a claw has none.
fn known_or_plain(id: &str, language: Language) -> Option<Known> {
    let id = bare(id);
    known(id, language).or_else(|| {
        id.match_indices('_')
            .filter_map(|(at, _)| known(&id[at + 1..], language))
            .find(|k| matches!(k.kind, "weapon" | "armour" | "shield"))
    })
}

/// What the seat calls an item, or none for one the lines file doesn't know.
pub fn name_of(id: &str, language: Language) -> Option<String> {
    known_or_plain(id, language).map(|k| k.name)
}

/// What kind of thing an item is, by its id. The seat knows five kinds; the file's others are
/// `Other` to it.
pub fn kind_of(id: &str) -> SeatThingKind {
    match known_or_plain(id, Language::En).map(|k| k.kind) {
        Some("potion") => SeatThingKind::Potion,
        Some("shield") => SeatThingKind::Shield,
        Some("armour") => SeatThingKind::Armour,
        Some("weapon") => SeatThingKind::Weapon,
        Some("light") => SeatThingKind::Light,
        _ => SeatThingKind::Other,
    }
}

/// One line of what a thing is for, in our own words, in «ты»: its own, its kind's, or for a
/// thing that has neither and came off a foe (`taken`), that it is no help in a fight.
pub fn line_of(id: &str, taken: bool, language: Language) -> Option<String> {
    let ru = language == Language::Ru;
    let found = known_or_plain(id, language);
    let own = found.as_ref().and_then(|k| k.line);
    let kinds = || {
        let kind = lines().kinds.get(found.as_ref()?.kind)?;
        if ru {
            kind.ru.as_deref()
        } else {
            kind.en.as_deref()
        }
    };
    let no_help = if ru {
        "В бою не поможет."
    } else {
        "No help in a fight."
    };
    own.or_else(kinds)
        .or(taken.then_some(no_help))
        .map(Into::into)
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
                kind: kind_of(&item.id),
                line: line_of(&item.id, from.is_some(), names.language),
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

    /// Every family names a thing in both languages, a scroll by its spell; a foe's own weapon is
    /// the plain one, and a bite is no thing at all.
    #[test]
    fn a_thing_is_named_by_its_entry_its_family_or_the_plain_one() {
        let both = |id: &str| {
            (
                name_of(id, Language::Ru).unwrap_or_default(),
                name_of(id, Language::En).unwrap_or_default(),
            )
        };
        let pair = |ru: &str, en: &str| (ru.to_owned(), en.to_owned());
        assert_eq!(
            both("longsword_plus_1"),
            pair("длинный меч с чарами", "Enchanted Longsword")
        );
        assert_eq!(
            both("adamantine_chain_mail"),
            pair("кольчуга из адаманта", "Adamantine Chain Mail")
        );
        assert_eq!(
            both("nat20_core::item.spell_scroll_hunters_mark"),
            pair("свиток «Метка охотника»", "Scroll of Hunter's Mark")
        );
        assert_eq!(
            both("hobgoblin_warrior_longbow"),
            pair("длинный лук", "Longbow")
        );
        assert_eq!(both("giant_rat_bite"), pair("", ""));
        assert_eq!(kind_of("hobgoblin_warrior_longbow"), SeatThingKind::Weapon);
        assert_eq!(kind_of("longsword_plus_1"), SeatThingKind::Weapon);
        assert_eq!(kind_of("spell_scroll_bless"), SeatThingKind::Other);
        assert!(line_of("spell_scroll_bless", false, Language::En).is_some());
        assert!(line_of("longsword_plus_1", false, Language::Ru).is_some());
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
        assert_eq!(
            line_of("bowler_hat", true, Language::Ru).as_deref(),
            Some("В бою не поможет.")
        );
        assert_eq!(line_of("bowler_hat", false, Language::En), None);
        assert!(
            line_of("potion_of_healing", false, Language::Ru)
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
