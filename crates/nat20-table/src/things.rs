//! The hero's things as the sheet shows them (CON-58, nat20-app `docs/inventory-design.md` §4.3):
//! two groups, a kind for the buttons a reader offers, and one line of what each thing is for,
//! read from `things/lines.json` (CON-116): our own words (Rule 7: never the SRD's text), in «ты».

use std::collections::BTreeMap;
use std::sync::LazyLock;

use nat20_api_contract::{Attunement, ItemLine, Sheet};
use nat20_seat_contract::{
    Language, SeatSearch, SeatThing, SeatThingGroup, SeatThingKind, SeatThingMove,
};

use serde::Deserialize;

use crate::seat_lines::{SeatNames, purse_ru, ru_dictionary};
use crate::words::titled;

/// `things/lines.json`: what every thing is called and what it is for (CON-116).
#[derive(Debug, Deserialize)]
struct Lines {
    kinds: BTreeMap<String, KindLine>,
    families: BTreeMap<String, Family>,
    /// What a thing has in it now, by the state's id.
    states: BTreeMap<String, Pair>,
    /// The buttons, by the move's id.
    moves: BTreeMap<String, MoveWords>,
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

/// A line in both languages.
#[derive(Debug, Deserialize)]
struct Pair {
    ru: String,
    en: String,
}

/// A button in both languages.
#[derive(Debug, Deserialize)]
struct MoveWords {
    ru: MoveLine,
    en: MoveLine,
}

/// The button's words, and the hero's own words it sends: `{acc}` or `{name}` is the thing.
#[derive(Debug, Deserialize)]
struct MoveLine {
    line: String,
    says: String,
}

/// Things named after another: a weapon and its enchantment, a scroll and its spell. `{base}`
/// or `{spell}` in the name stands for what is left of the id.
#[derive(Debug, Deserialize)]
struct Family {
    prefix: Option<String>,
    suffix: Option<String>,
    /// Absent for a family of magic weapons or armour: the base thing's.
    kind: Option<String>,
    #[serde(rename = "use")]
    using: Option<String>,
    ru: Words,
    en: Words,
}

#[derive(Debug, Deserialize)]
struct Thing {
    kind: String,
    /// `wear` or `wield`, for a thing with a slot.
    on: Option<String>,
    /// The move that spends it or sets it off.
    #[serde(rename = "use")]
    using: Option<String>,
    /// What its last charge does: `crumbles` (it may), `ends` (it does), `fades` (the thing
    /// stays, and its power never returns).
    last: Option<String>,
    /// The charges its cheapest use takes, when more than one.
    takes: Option<u32>,
    ru: Words,
    en: Words,
}

#[derive(Debug, Clone, Deserialize)]
struct Words {
    name: String,
    /// The Russian name after «беру», where it differs.
    acc: Option<String>,
    line: Option<String>,
}

impl Words {
    fn acc(&self) -> &str {
        self.acc.as_deref().unwrap_or(&self.name)
    }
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
    /// The name inside a sentence: Russian after «беру», English in small letters.
    said: String,
    line: Option<&'static str>,
    on: Option<&'static str>,
    using: Option<&'static str>,
    last: Option<&'static str>,
    /// The charges its cheapest use takes.
    takes: u32,
}

/// What the lines file says of `id`: its own entry, or its family's.
fn known(id: &str, language: Language) -> Option<Known> {
    let file = lines();
    let pick = |ru: &'static Words, en: &'static Words| match language {
        Language::Ru => ru,
        Language::En => en,
    };
    let said = |acc: String| match language {
        Language::Ru => acc,
        Language::En => acc.to_lowercase(),
    };
    if let Some(thing) = file.things.get(id) {
        let words = pick(&thing.ru, &thing.en);
        return Some(Known {
            kind: &thing.kind,
            name: words.name.clone(),
            said: said(words.acc().to_owned()),
            line: words.line.as_deref(),
            on: thing.on.as_deref(),
            using: thing.using.as_deref(),
            last: thing.last.as_deref(),
            takes: thing.takes.unwrap_or(1),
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
            let spell = spell_name(rest, language);
            return Some(Known {
                kind,
                name: words.name.replace("{spell}", &spell),
                said: said(words.acc().replace("{spell}", &spell)),
                line: words.line.as_deref(),
                on: None,
                using: family.using.as_deref(),
                last: None,
                takes: 1,
            });
        }
        let base = file.things.get(rest)?;
        let of = pick(&base.ru, &base.en);
        Some(Known {
            kind: &base.kind,
            name: words.name.replace("{base}", &of.name),
            said: said(words.acc().replace("{base}", of.acc())),
            line: words.line.as_deref(),
            on: base.on.as_deref(),
            using: None,
            last: None,
            takes: 1,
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

/// Whether an item is taken in hand: a weapon, a shield, a staff.
pub fn goes_in_hand(id: &str) -> bool {
    known_or_plain(id, Language::En).is_some_and(|k| k.on == Some("wield"))
}

/// How a thing is used, as a line of the story needs it.
pub struct Used {
    /// The move that uses it: `drink`, `eat`, `read`, `light`, `throw`, `coat`, `play` or `use`.
    pub by: &'static str,
    /// Its name inside a sentence: Russian after «беру», English in small letters.
    pub said: String,
}

/// How `id` is used, or none for a thing with no use of its own.
pub fn used(id: &str, language: Language) -> Option<Used> {
    let found = known_or_plain(id, language)?;
    Some(Used {
        by: found.using?,
        said: found.said,
    })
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

/// A state line's words.
fn state(id: &str, language: Language) -> &'static str {
    let pair = &lines().states[id];
    match language {
        Language::Ru => &pair.ru,
        Language::En => &pair.en,
    }
}

/// How many more times, in words: «три раза» / "three more times"; from forty on in digits.
fn times(n: u32, language: Language) -> String {
    const RU: [&str; 20] = [
        "ноль",
        "один",
        "два",
        "три",
        "четыре",
        "пять",
        "шесть",
        "семь",
        "восемь",
        "девять",
        "десять",
        "одиннадцать",
        "двенадцать",
        "тринадцать",
        "четырнадцать",
        "пятнадцать",
        "шестнадцать",
        "семнадцать",
        "восемнадцать",
        "девятнадцать",
    ];
    const EN: [&str; 20] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    let (small, twenty, thirty, join) = match language {
        Language::Ru => (RU, "двадцать", "тридцать", " "),
        Language::En => (EN, "twenty", "thirty", "-"),
    };
    let word = match n {
        0..20 => small[n as usize].to_owned(),
        20 => twenty.to_owned(),
        21..30 => format!("{twenty}{join}{}", small[n as usize - 20]),
        30 => thirty.to_owned(),
        31..40 => format!("{thirty}{join}{}", small[n as usize - 30]),
        _ => n.to_string(),
    };
    match (language, n) {
        (Language::Ru, _) => {
            let few = matches!(n % 10, 2..=4) && !matches!(n % 100, 12..=14);
            format!("{word} {}", if few { "раза" } else { "раз" })
        }
        (Language::En, 1) => "once more".into(),
        (Language::En, 2) => "twice more".into(),
        (Language::En, _) => format!("{word} more times"),
    }
}

/// What the thing has in it now: whether it serves its owner, what a weapon its owner has mastered
/// does besides the wound, what its charges allow, and for a tool whether the owner has learned it. None for a thing there is nothing to say of.
fn state_of(item: &ItemLine, found: &Known, sheet: &Sheet, language: Language) -> Option<String> {
    let bond = item.attunement.map(|a| match a {
        Attunement::Needed => "attunement_needed",
        Attunement::Pending => "attunement_pending",
        Attunement::Attuned => "attuned",
    });
    // What does not serve its owner yet can't be used, so its charges wait.
    let serves = !matches!(
        item.attunement,
        Some(Attunement::Needed | Attunement::Pending)
    );
    let charges = item.charges.filter(|_| serves).map(|c| {
        let id = match (c.left, found.last) {
            (0, Some("fades" | "ends")) => "gone_for_good",
            (left, _) if left < found.takes => "no_charges",
            (left, Some("crumbles")) if left == found.takes => "last_charge",
            (left, Some(_)) if left == found.takes => "last_charge_ends",
            _ => "charges",
        };
        state(id, language).replace("{times}", &times(c.left / found.takes, language))
    });
    let tool = matches!(found.kind, "tool" | "instrument" | "game").then(|| {
        let known = sheet.tools.iter().any(|t| bare(&t.id) == bare(&item.id));
        state(if known { "tool_known" } else { "tool_unknown" }, language).to_owned()
    });
    let mastery = item
        .mastery
        .as_ref()
        .map(|m| state(&format!("mastery_{}", m.id), language).to_owned());
    let said: Vec<String> = bond
        .map(|id| state(id, language).to_owned())
        .into_iter()
        .chain(mastery)
        .chain(charges)
        .chain(tool)
        .collect();
    (!said.is_empty()).then(|| said.join(" "))
}

/// The buttons the thing's row offers out of a fight, each with the hero's words it sends. A
/// button promises nothing: the Narrator answers the words. A thing that is thrown has none, since
/// its throw is one of the hero's own options in a fight.
/// Healing is drunk only while the hero is hurt (nat20-app `docs/inventory-design.md` §4.3).
fn moves_of(
    item: &ItemLine,
    found: &Known,
    sheet: &Sheet,
    language: Language,
) -> Vec<SeatThingMove> {
    let gear = match (found.on, item.equipped) {
        (Some("wield"), true) => Some("put_away"),
        (Some(_), true) => Some("take_off"),
        (on, false) => on,
        (None, true) => None,
    };
    let serves = !matches!(
        item.attunement,
        Some(Attunement::Needed | Attunement::Pending)
    );
    // A thing with a slot works only while it is on.
    let ready = serves
        && item.charges.is_none_or(|c| c.left >= found.takes)
        && (found.on.is_none() || item.equipped);
    let wasted = heals(&item.id) && sheet.hp >= sheet.hp_max;
    let using = found.using.filter(|by| ready && !wasted && *by != "throw");
    let bond = item.attunement.and_then(|a| match a {
        Attunement::Needed => Some("attune"),
        Attunement::Pending => None,
        Attunement::Attuned => Some("let_go"),
    });
    [gear, using, bond]
        .into_iter()
        .flatten()
        .filter_map(|id| lines().moves.get(id))
        .map(|words| {
            let words = match language {
                Language::Ru => &words.ru,
                Language::En => &words.en,
            };
            SeatThingMove {
                line: words.line.clone(),
                says: words
                    .says
                    .replace("{acc}", &found.said)
                    .replace("{name}", &found.said),
            }
        })
        .collect()
}

/// Whether a potion heals: there is no use drinking one unhurt.
fn heals(id: &str) -> bool {
    bare(id).starts_with("potion_of_") && id.ends_with("healing")
}

/// The hero's words that hand a thing over; the reader puts the name in at `{who}`. The name stands
/// apart, so no language has to bend it.
fn handed_over(said: &str, language: Language) -> String {
    match language {
        Language::Ru => format!("{{who}}, держи {said}."),
        Language::En => format!("{{who}}, take the {said}."),
    }
}

/// The hero's things, each in its group with its kind, its line, its state and its buttons. `taken` names, by item id, whom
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
            let found = known_or_plain(&item.id, names.language);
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
                state: found
                    .as_ref()
                    .and_then(|f| state_of(item, f, sheet, names.language)),
                moves: found
                    .as_ref()
                    .map(|f| moves_of(item, f, sheet, names.language))
                    .unwrap_or_default(),
                give: found
                    .as_ref()
                    .filter(|_| !item.equipped)
                    .map(|f| handed_over(&f.said, names.language)),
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
    use nat20_api_contract::ItemCharges;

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

    /// One thing on the fighter, with what the engine says of it.
    fn row(
        language: Language,
        id: &str,
        equipped: bool,
        attunement: Option<Attunement>,
        charges: Option<(u32, u32)>,
    ) -> SeatThing {
        let mut sheet = fighter();
        sheet.equipment = vec![ItemLine {
            id: id.into(),
            name: id.into(),
            quantity: 1,
            equipped,
            attunement,
            charges: charges.map(|(left, max)| ItemCharges { left, max }),
            mastery: None,
        }];
        let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
        things_of(&sheet, &names, &BTreeMap::new()).remove(0)
    }

    fn says(thing: &SeatThing) -> Vec<&str> {
        thing.moves.iter().map(|m| m.says.as_str()).collect()
    }

    /// The cloak's road from the pack to serving its owner (design §8).
    #[test]
    fn a_cloak_is_put_on_kept_through_a_rest_and_then_serves() {
        let ru = |on, bond| row(Language::Ru, "cloak_of_protection", on, Some(bond), None);
        let found = ru(false, Attunement::Needed);
        assert!(
            found
                .state
                .as_deref()
                .unwrap()
                .starts_with("Пока это просто вещь")
        );
        assert_eq!(
            says(&found),
            [
                "Надеваю плащ-оберег.",
                "Весь привал держу при себе плащ-оберег: пора нам свыкнуться.",
            ]
        );
        let waits = ru(true, Attunement::Pending);
        assert_eq!(says(&waits), ["Снимаю плащ-оберег."]);
        let serves = ru(true, Attunement::Attuned);
        assert_eq!(serves.state.as_deref(), Some("Служит тебе."));
        assert_eq!(serves.moves.len(), 2);
        assert_eq!(serves.moves[1].line, "Отпустить на привале");
        let en = row(Language::En, "greataxe", false, None, None);
        assert_eq!(says(&en), ["I take up the greataxe."]);
        assert_eq!(en.state, None);
    }

    /// A wand counts down in words; its last charge warns, and an empty one offers no button. One
    /// that does not serve its owner yet says only that.
    #[test]
    fn a_wand_says_what_is_left_in_it() {
        let wand = |left| {
            row(
                Language::Ru,
                "wand_of_magic_missiles",
                false,
                None,
                Some((left, 7)),
            )
        };
        let state = |left| wand(left).state.unwrap();
        assert_eq!(state(3), "Хватит ещё на три раза.");
        assert_eq!(state(7), "Хватит ещё на семь раз.");
        assert!(state(1).contains("рассыплется"));
        assert!(state(0).contains("К рассвету"));
        assert_eq!(wand(1).moves.len(), 1);
        assert!(wand(0).moves.is_empty());
        let boots = |left| row(Language::En, "satyr_boots", true, None, Some((left, 1)));
        assert_eq!(
            boots(1).state.as_deref(),
            Some("It will work once more, and that will be all.")
        );
        assert!(boots(0).state.unwrap().contains("for good"));
        // The opal eye takes two charges at a time and keeps an odd one until dawn.
        let eye = |left| row(Language::Ru, "focusing_eye", false, None, Some((left, 3)));
        assert_eq!(eye(3).state.as_deref(), Some("Хватит ещё на один раз."));
        assert!(eye(2).state.unwrap().contains("на этом всё"));
        assert!(eye(1).state.unwrap().contains("К рассвету"));
        assert!(eye(1).moves.is_empty());
        let bound = row(
            Language::En,
            "wand_of_erudition",
            false,
            Some(Attunement::Needed),
            Some((5, 5)),
        );
        assert!(!bound.state.unwrap().contains("times"));
        assert_eq!(bound.moves.len(), 1);
    }

    /// A tool says whether its owner has learned it; a thing worn is used only while it is on, and
    /// a flask that is thrown has no button.
    #[test]
    fn a_button_is_offered_only_where_it_can_be_pressed() {
        let lute = row(Language::En, "lute", false, None, None);
        assert!(lute.state.unwrap().starts_with("You never learned"));
        let boots = |on| row(Language::En, "satyr_boots", on, None, Some((1, 1)));
        assert_eq!(says(&boots(false)), ["I put on the satyr boots."]);
        assert_eq!(boots(true).moves.len(), 2);
        assert!(
            row(Language::En, "acid", false, None, None)
                .moves
                .is_empty()
        );
        let scroll = row(Language::Ru, "spell_scroll_bless", false, None, None);
        assert_eq!(says(&scroll), ["Читаю свиток «Благословение»."]);
    }

    /// Healing is offered to the hero only while they are hurt, and to anyone at any time; what is
    /// worn or in hand is not handed over.
    #[test]
    fn a_potion_is_handed_over_whole_or_hurt() {
        let mut sheet = fighter();
        let potion = |sheet: &Sheet, language| {
            let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
            things_of(sheet, &names, &BTreeMap::new()).remove(0)
        };
        sheet.equipment = vec![ItemLine {
            id: "potion_of_healing".into(),
            name: "Potion of Healing".into(),
            quantity: 1,
            equipped: false,
            attunement: None,
            charges: None,
            mastery: None,
        }];
        sheet.hp = sheet.hp_max;
        let whole = potion(&sheet, Language::Ru);
        assert!(whole.moves.is_empty());
        assert_eq!(whole.give.as_deref(), Some("{who}, держи зелье лечения."));
        sheet.hp = 1;
        let hurt = potion(&sheet, Language::En);
        assert_eq!(says(&hurt), ["I drink the potion of healing."]);
        assert_eq!(
            hurt.give.as_deref(),
            Some("{who}, take the potion of healing.")
        );
        assert_eq!(row(Language::En, "longsword", true, None, None).give, None);
    }

    #[test]
    fn counts_are_said_in_words() {
        let ru = |n| times(n, Language::Ru);
        assert_eq!(ru(2), "два раза");
        assert_eq!(ru(12), "двенадцать раз");
        assert_eq!(ru(25), "двадцать пять раз");
        assert_eq!(ru(22), "двадцать два раза");
        assert_eq!(ru(50), "50 раз");
        let en = |n| times(n, Language::En);
        assert_eq!(en(1), "once more");
        assert_eq!(en(3), "three more times");
        assert_eq!(en(25), "twenty-five more times");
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
