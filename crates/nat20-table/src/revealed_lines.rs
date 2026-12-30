//! What the human's hero has learned of another creature by a feature of their own (Hunter's Lore,
//! CON-113; Divine Sense, ENG-76), as the seat says it: once in the story when they learn it, and
//! on their sheet while they know it. Nobody else at the table is told (Rule 3).

use nat20_api_contract::{Condition, CreatureType, DamageType, Revealed, Sheet};
use nat20_seat_contract::Language;

use crate::seat_lines::{SeatNames, damage_ru};
use crate::seat_views::feet_ru;
use crate::view::wire;

/// The entries of `now` that `told` has not said yet; `told` has them all afterwards. A quarry
/// marked again, unchanged, is not told twice, nor is one sensed again from another distance.
pub fn news(told: &mut Vec<Revealed>, now: &[Revealed]) -> Vec<Revealed> {
    let anywhere = |r: &Revealed| Revealed {
        distance_ft: None,
        ..r.clone()
    };
    let is_new = |r: &&Revealed| !told.contains(&anywhere(r));
    let fresh: Vec<Revealed> = now.iter().filter(is_new).cloned().collect();
    told.extend(fresh.iter().map(anywhere));
    fresh
}

/// The effect a Paladin's Divine Sense is on their sheet.
const DIVINE_SENSE: &str = "paladin/divine_sense";

/// Whether the hero's Divine Sense lasts.
pub fn senses(sheet: &Sheet) -> bool {
    sheet.effects.iter().any(|effect| effect.id == DIVINE_SENSE)
}

/// The story's lines for what the hero has just learned: one for each quarry, then one for each
/// kind of creature sensed.
pub fn learned_lines(news: &[Revealed], names: &SeatNames) -> Vec<String> {
    let quarries = news.iter().filter(|known| known.creature_type.is_none());
    let mut lines: Vec<String> = quarries
        .map(|known| learned_line(known, names.language))
        .collect();
    let sensed = by_kind(news, |id| names.person(id), names.language);
    lines.extend(
        sensed
            .iter()
            .map(|(kind, who)| felt(*kind, who, names.language)),
    );
    lines
}

/// The sheet's lines for all the hero knows of others now; `name` says whom an entry is about.
pub fn sheet_lines(
    known: &[Revealed],
    name: impl Fn(&str) -> String,
    language: Language,
) -> Vec<String> {
    let quarries = known.iter().filter(|known| known.creature_type.is_none());
    let mut lines: Vec<String> = quarries
        .map(|known| sheet_line(known, &name(&known.about.0), language))
        .collect();
    let sensed = by_kind(known, name, language);
    lines.extend(sensed.iter().map(|(kind, who)| {
        let who = who.join("; ");
        match (language, kind) {
            (Language::En, CreatureType::Undead) => format!("You sense the walking dead: {who}."),
            (Language::En, CreatureType::Fiend) => format!("You sense demons: {who}."),
            (Language::En, _) => format!("You sense creatures of heaven: {who}."),
            (Language::Ru, CreatureType::Undead) => format!("Чуешь нежить: {who}."),
            (Language::Ru, CreatureType::Fiend) => format!("Чуешь демонов: {who}."),
            (Language::Ru, _) => format!("Чуешь небесных созданий: {who}."),
        }
    }));
    lines
}

/// Whom Divine Sense finds, by kind, each with how far they are.
fn by_kind(
    known: &[Revealed],
    name: impl Fn(&str) -> String,
    language: Language,
) -> Vec<(CreatureType, Vec<String>)> {
    let kinds = [
        CreatureType::Undead,
        CreatureType::Fiend,
        CreatureType::Celestial,
    ];
    let of = |kind: CreatureType| {
        let of_it = known.iter().filter(|k| k.creature_type == Some(kind));
        let who = |k: &Revealed| match (k.distance_ft, language) {
            (None, _) => name(&k.about.0),
            (Some(ft), Language::En) => format!("{}, {ft} feet away", name(&k.about.0)),
            (Some(ft), Language::Ru) => {
                format!("{}, {}", name(&k.about.0), feet_ru(i64::from(ft)))
            }
        };
        (kind, of_it.map(who).collect::<Vec<String>>())
    };
    let found = kinds.into_iter().map(of);
    found.filter(|(_, who)| !who.is_empty()).collect()
}

/// The story's line for one kind Divine Sense finds: what the body feels, then who it is.
fn felt(kind: CreatureType, who: &[String], language: Language) -> String {
    let one = who.len() == 1;
    let (body, what) = match (language, kind) {
        (Language::En, CreatureType::Undead) => ("A cold breath on your neck", "The walking dead"),
        (Language::En, CreatureType::Fiend) if one => ("A taste of ash", "A demon"),
        (Language::En, CreatureType::Fiend) => ("A taste of ash", "Demons"),
        (Language::En, _) if one => ("Warmth under your ribs", "A creature of heaven"),
        (Language::En, _) => ("Warmth under your ribs", "Creatures of heaven"),
        (Language::Ru, CreatureType::Undead) => ("По затылку тянет холодом", "Нежить"),
        (Language::Ru, CreatureType::Fiend) if one => ("Во рту привкус гари", "Демон"),
        (Language::Ru, CreatureType::Fiend) => ("Во рту привкус гари", "Демоны"),
        (Language::Ru, _) if one => ("Под рёбрами теплеет", "Небесное создание"),
        (Language::Ru, _) => ("Под рёбрами теплеет", "Небесные создания"),
    };
    format!("{body}. {what}: {}.", who.join("; "))
}

/// The story's line when Divine Sense finds nobody around.
pub fn nobody_sensed(language: Language) -> String {
    match language {
        Language::En => "You listen, and all is still: no walking dead near you, no demons, \
                         nothing of heaven."
            .into(),
        Language::Ru => "Прислушиваешься, и внутри тихо: ни нежити рядом, ни демонов, ни небесных \
                         созданий."
            .into(),
    }
}

/// The story line when the hero has just learned it. The conditions that never take hold wait for the sheet, unless there is nothing else to say.
fn learned_line(revealed: &Revealed, language: Language) -> String {
    let harms = harms(revealed, language);
    let known = if harms.is_empty() {
        all(revealed, language)
    } else {
        harms.join(" ")
    };
    match language {
        Language::En => format!("Now you know what you are hunting. {known}"),
        Language::Ru => format!("Теперь ты знаешь, кого выслеживаешь. {known}"),
    }
}

/// The sheet's line: whom the hero is hunting, and all there is to know of them.
fn sheet_line(revealed: &Revealed, name: &str, language: Language) -> String {
    let known = all(revealed, language);
    match language {
        Language::En => format!("Your quarry: {name}. {known}"),
        Language::Ru => format!("Твоя добыча: {name}. {known}"),
    }
}

/// Everything known, or that there is nothing to know.
fn all(revealed: &Revealed, language: Language) -> String {
    let mut lines = harms(revealed, language);
    // Who takes no harm from poison is not said to be past poisoning as well.
    let no_poison = revealed.immunities.contains(&DamageType::Poison);
    let conditions: Vec<Condition> = revealed
        .condition_immunities
        .iter()
        .copied()
        .filter(|c| !(no_poison && *c == Condition::Poisoned))
        .collect();
    if !conditions.is_empty() {
        lines.push(match language {
            Language::En => {
                let words: Vec<String> = conditions.iter().map(cannot_be).collect();
                format!("Can't be {}.", listed(&words, " or "))
            }
            Language::Ru => {
                let words: Vec<&str> = conditions.iter().map(|c| laid_ru(*c)).collect();
                format!("Не подействует: {}.", words.join(", "))
            }
        });
    }
    if !lines.is_empty() {
        return lines.join(" ");
    }
    match language {
        Language::En => "No weak spot, and no special protection.".into(),
        Language::Ru => "Ни слабых мест, ни особой защиты.".into(),
    }
}

/// A sentence for each way the creature takes harm unlike others, what helps the hunter first.
fn harms(revealed: &Revealed, language: Language) -> Vec<String> {
    let kinds = [
        &revealed.vulnerabilities,
        &revealed.resistances,
        &revealed.immunities,
    ];
    let said = |(way, kinds): (usize, &&Vec<DamageType>)| {
        (!kinds.is_empty()).then(|| match language {
            Language::En => harm_en(way, kinds),
            Language::Ru => harm_ru(way, kinds),
        })
    };
    kinds.iter().enumerate().filter_map(said).collect()
}

fn harm_en(way: usize, kinds: &[DamageType]) -> String {
    let words: Vec<&str> = kinds.iter().map(|kind| damage_en(*kind)).collect();
    match way {
        0 => raised(&format!(
            "{} will hurt twice as much.",
            listed(&words, " and ")
        )),
        1 => raised(&format!(
            "{} will hurt half as much.",
            listed(&words, " and ")
        )),
        _ => raised(&format!("{} won't hurt at all.", listed(&words, " and "))),
    }
}

fn harm_ru(way: usize, kinds: &[DamageType]) -> String {
    let word = |kind: &DamageType| match kind {
        // «Свет» alone is a torch's.
        DamageType::Radiant => "священный свет",
        other => damage_ru(*other),
    };
    let words: Vec<&str> = kinds.iter().map(word).collect();
    let words = raised(&listed(&words, " и "));
    let hurt = if kinds.len() == 1 {
        "ранит"
    } else {
        "ранят"
    };
    match way {
        0 => format!("{words} {hurt} вдвое сильнее."),
        1 => format!("{words} {hurt} вдвое слабее."),
        _ => format!("{words} не {hurt} совсем."),
    }
}

/// `a, b and c`.
fn listed<S: AsRef<str>>(words: &[S], and: &str) -> String {
    let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{}{and}{last}", rest.join(", ")),
        _ => words.join(""),
    }
}

/// The first letter raised.
fn raised(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// A kind of damage as a thing that hurts.
fn damage_en(damage: DamageType) -> &'static str {
    match damage {
        DamageType::Acid => "acid",
        DamageType::Bludgeoning => "blunt blows",
        DamageType::Cold => "cold",
        DamageType::Fire => "fire",
        DamageType::Force => "raw magic",
        DamageType::Lightning => "lightning",
        DamageType::Necrotic => "death magic",
        DamageType::Piercing => "points and arrows",
        DamageType::Poison => "poison",
        DamageType::Psychic => "blows to the mind",
        DamageType::Radiant => "holy light",
        DamageType::Slashing => "blades",
        DamageType::Thunder => "thunder",
    }
}

/// A condition after "can't be".
fn cannot_be(condition: &Condition) -> String {
    match condition {
        Condition::Prone => "knocked down".into(),
        Condition::Unconscious => "put to sleep".into(),
        other => wire(other),
    }
}

/// A condition as something laid on a creature.
fn laid_ru(condition: Condition) -> &'static str {
    match condition {
        Condition::Blinded => "слепота",
        Condition::Charmed => "чары",
        Condition::Deafened => "глухота",
        Condition::Frightened => "страх",
        Condition::Grappled => "захват",
        Condition::Incapacitated => "оцепенение",
        Condition::Invisible => "невидимость",
        Condition::Paralyzed => "паралич",
        Condition::Petrified => "окаменение",
        Condition::Poisoned => "отравление",
        Condition::Prone => "подсечка",
        Condition::Restrained => "путы",
        Condition::Stunned => "оглушение",
        Condition::Unconscious => "сон",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nat20_api_contract::Handle;

    fn nobody_special(about: &str) -> Revealed {
        Revealed {
            about: Handle(about.into()),
            by: "ranger.hunter.hunters_lore".into(),
            creature_type: None,
            distance_ft: None,
            immunities: Vec::new(),
            condition_immunities: Vec::new(),
            resistances: Vec::new(),
            vulnerabilities: Vec::new(),
        }
    }

    fn shadow() -> Revealed {
        Revealed {
            immunities: vec![DamageType::Necrotic, DamageType::Poison],
            condition_immunities: vec![
                Condition::Frightened,
                Condition::Poisoned,
                Condition::Prone,
            ],
            resistances: vec![DamageType::Acid, DamageType::Cold, DamageType::Fire],
            vulnerabilities: vec![DamageType::Radiant],
            ..nobody_special("shadow")
        }
    }

    #[test]
    fn the_story_says_what_hurts() {
        assert_eq!(
            learned_line(&shadow(), Language::En),
            "Now you know what you are hunting. Holy light will hurt twice as much. Acid, cold and \
             fire will hurt half as much. Death magic and poison won't hurt at all."
        );
        assert_eq!(
            learned_line(&shadow(), Language::Ru),
            "Теперь ты знаешь, кого выслеживаешь. Священный свет ранит вдвое сильнее. \
             Кислота, холод и огонь ранят вдвое слабее. Тьма и яд не ранят совсем."
        );
    }

    #[test]
    fn the_sheet_says_all_of_it() {
        let en = sheet_line(&shadow(), "Shadow", Language::En);
        assert!(en.starts_with("Your quarry: Shadow. Holy light"), "{en}");
        assert!(en.ends_with("Can't be frightened or knocked down."), "{en}");
        let ru = sheet_line(&shadow(), "Тень", Language::Ru);
        assert!(ru.ends_with("Не подействует: страх, подсечка."), "{ru}");
    }

    #[test]
    fn nothing_special_is_said_too() {
        let goblin = nobody_special("goblin");
        assert_eq!(
            learned_line(&goblin, Language::En),
            "Now you know what you are hunting. No weak spot, and no special protection."
        );
        let sleepless = Revealed {
            condition_immunities: vec![Condition::Charmed],
            ..goblin
        };
        assert_eq!(
            learned_line(&sleepless, Language::Ru),
            "Теперь ты знаешь, кого выслеживаешь. Не подействует: чары."
        );
    }

    fn sensed(about: &str, kind: CreatureType, ft: u32) -> Revealed {
        Revealed {
            by: "paladin.divine_sense".into(),
            creature_type: Some(kind),
            distance_ft: Some(ft),
            ..nobody_special(about)
        }
    }

    #[test]
    fn what_is_sensed_is_said_by_kind() {
        let known = [
            sensed("quasit", CreatureType::Fiend, 36),
            sensed("skeleton", CreatureType::Undead, 40),
            nobody_special("goblin"),
            sensed("zombie", CreatureType::Undead, 51),
        ];
        let name = |id: &str| id.to_uppercase();
        assert_eq!(
            sheet_lines(&known, name, Language::En),
            [
                "Your quarry: GOBLIN. No weak spot, and no special protection.",
                "You sense the walking dead: SKELETON, 40 feet away; ZOMBIE, 51 feet away.",
                "You sense demons: QUASIT, 36 feet away."
            ]
        );
        assert_eq!(
            sheet_lines(&known[..2], name, Language::Ru),
            [
                "Чуешь нежить: SKELETON, 40 футов.",
                "Чуешь демонов: QUASIT, 36 футов."
            ]
        );
        let names = SeatNames::new(Language::Ru, [], Default::default());
        let told = learned_lines(&known[..1], &names);
        assert!(
            told[0].starts_with("Во рту привкус гари. Демон: "),
            "{told:?}"
        );
    }

    #[test]
    fn whoever_is_sensed_is_told_once_from_any_distance() {
        let mut told = Vec::new();
        let far = sensed("zombie", CreatureType::Undead, 51);
        assert_eq!(news(&mut told, std::slice::from_ref(&far)), [far]);
        assert!(news(&mut told, &[sensed("zombie", CreatureType::Undead, 12)]).is_empty());
    }

    #[test]
    fn a_quarry_is_told_once() {
        let mut told = Vec::new();
        assert_eq!(news(&mut told, &[shadow()]), [shadow()]);
        assert!(news(&mut told, &[]).is_empty());
        assert!(news(&mut told, &[shadow()]).is_empty());
        let goblin = nobody_special("goblin");
        assert_eq!(news(&mut told, &[shadow(), goblin.clone()]), [goblin]);
    }
}
