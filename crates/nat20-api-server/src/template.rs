//! Hero templates (CHR-16, own-hero design §4.9 and §7 E2): one per trade, the default for
//! every pick SRD 5.2.1 leaves open at level 1, the sets of arms the trade can start with, the
//! class pack, and the `recommended` picks for levels 2 and 3.
//!
//! The files live in `characters/templates/`: `<trade>.json` (a [`HeroTemplate`]) and
//! `species.json` (the [`SpeciesDefaults`] every trade shares). A template is not a pregen and
//! not on the wire: [`compose`] turns one, a species and a set of arms into the [`PregenFile`]
//! the engine builds. The clerk's build (AGT-183) overrides picks; the template is its default
//! and its fallback.

use std::collections::BTreeMap;
use std::path::PathBuf;

use nat20_api_contract::{
    Ability, PregenAbilityScores, PregenChoice, PregenFile, PregenItem, PregenRecommendation,
    PregenSkillChoice, Skill,
};
use serde::{Deserialize, Serialize};

pub use crate::adapter::choices::book::{BOOK_CHOICE, SPELLS_CHOICE};
use crate::adapter::choices::{self, SKILLS_PROMPT};
use crate::adapter::pregen::{expertise_picks, trains_in};

/// The trades a made hero can follow: the SRD's twelve classes. One is offered once it has its
/// template ([`present`]).
pub const TRADES: [&str; 12] = [
    "fighter",
    "barbarian",
    "cleric",
    "wizard",
    "bard",
    "druid",
    "monk",
    "paladin",
    "ranger",
    "rogue",
    "sorcerer",
    "warlock",
];

/// One trade's template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroTemplate {
    /// Notes for humans reading the file.
    #[serde(default, rename = "_comment", skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The trade, as in [`TRADES`]; the file's name.
    pub trade: String,
    /// The hero at level 1 with every default: a pregen file whose species, subspecies, species
    /// choices and arms [`compose`] fills in. Its `equipment` is the class's pack and a Potion of
    /// Healing, then its own background's gear ([`Background::equipment`]), and its `money` counts
    /// that background's coin ([`with_background`] swaps both); its `recommended` holds the picks
    /// for levels 2 and 3.
    pub hero: PregenFile,
    /// The sets of arms and armour the trade can start with, the default first. Every item is
    /// SRD and in core; the clerk picks one and never adds a thing (design §4.9).
    pub arms: Vec<ArmsSet>,
    /// What the clerk may pick at level 1 (AGT-183); [`fit`] checks his picks against it.
    pub open: OpenPicks,
    /// The skill picks a level 2 feature asks for, by the registry id that asks (the Wizard's
    /// Scholar, `nat20_core::effect.wizard.scholar`): the skills in the order the trade prefers
    /// them. [`at_level_two`] takes the first ones the hero is trained in, as many as it asks.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub level_two_skills: BTreeMap<String, Vec<Skill>>,
    /// The same at level 1 (the Rogue's Expertise, `nat20_core::class.rogue`): [`compose`] and
    /// [`fit`] answer it, after the clerk's skills are known.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub level_one_skills: BTreeMap<String, Vec<Skill>>,
}

/// What a trade leaves open at level 1 for the clerk: each list is SRD 5.2.1 and in core.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenPicks {
    /// Notes for humans reading the file.
    #[serde(default, rename = "_comment", skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The trade's own ability: never below the second-best score (design §4.9).
    pub ability: Ability,
    /// The background's three abilities, which its +2 and +1 go to.
    pub background_abilities: Vec<Ability>,
    /// The two skills the background gives: a species pick that would repeat one takes a spare
    /// ([`SpeciesDefaults::skill_spares`]).
    #[serde(default)]
    pub background_skills: Vec<Skill>,
    /// The class skills, the background's left out.
    pub skills: PickList<Skill>,
    /// The choice prompts the clerk may answer, by prompt id (cantrips, spells, the fighting
    /// style); the others keep the template's answer.
    #[serde(default)]
    pub choices: BTreeMap<String, PickList<String>>,
}

/// How many to pick, and from what.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PickList<T> {
    /// How many.
    pub count: usize,
    /// The legal picks.
    pub from: Vec<T>,
}

/// The Standard Array, highest first (SRD 5.2.1, "Ability Scores"): nobody rolls.
pub const STANDARD_ARRAY: [u8; 6] = [15, 14, 13, 12, 10, 8];

/// The clerk's build of a made hero (design §4.9, AGT-183): every pick SRD 5.2.1 leaves open at
/// level 1 that is in scope. Anything left out takes the template's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Picks {
    /// The six abilities, best first: they take the Standard Array in that order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<Vec<Ability>>,
    /// The background's +2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plus_2: Option<Ability>,
    /// The background's +1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plus_1: Option<Ability>,
    /// The class skills.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skills: Option<Vec<Skill>>,
    /// Answers to the open choice prompts, by prompt id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub choices: BTreeMap<String, Vec<String>>,
    /// The set of arms, by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arms: Option<String>,
    /// For each pick, the line of the entry it rests on.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub because: BTreeMap<String, String>,
}

/// A made hero fitted to the clerk's picks: the pregen, and each pick that was refused with why
/// (the template's was taken).
#[derive(Debug, Clone, PartialEq)]
pub struct Fitted {
    /// The hero.
    pub hero: PregenFile,
    /// Each refused pick: what it was and why.
    pub refused: Vec<String>,
}

const ABILITIES: [Ability; 6] = [
    Ability::Strength,
    Ability::Dexterity,
    Ability::Constitution,
    Ability::Intelligence,
    Ability::Wisdom,
    Ability::Charisma,
];

fn set_score(scores: &mut PregenAbilityScores, a: Ability, v: u8) {
    match a {
        Ability::Strength => scores.strength = v,
        Ability::Dexterity => scores.dexterity = v,
        Ability::Constitution => scores.constitution = v,
        Ability::Intelligence => scores.intelligence = v,
        Ability::Wisdom => scores.wisdom = v,
        Ability::Charisma => scores.charisma = v,
    }
}

/// A score before its background bonus.
fn base(scores: &PregenAbilityScores, a: Ability) -> u8 {
    match a {
        Ability::Strength => scores.strength,
        Ability::Dexterity => scores.dexterity,
        Ability::Constitution => scores.constitution,
        Ability::Intelligence => scores.intelligence,
        Ability::Wisdom => scores.wisdom,
        Ability::Charisma => scores.charisma,
    }
}

/// A score with its background bonus.
fn effective(scores: &PregenAbilityScores, a: Ability) -> u8 {
    let bonus = if scores.plus_2 == a {
        2
    } else if scores.plus_1 == a {
        1
    } else {
        0
    };
    base(scores, a) + bonus
}

/// Why the scores the hero ends with (background bonus included) break a limit: the trade's
/// ability below the second-best, or Constitution the lowest or tied for it; `None` when they hold.
pub fn limits(scores: &PregenAbilityScores, main: Ability) -> Option<&'static str> {
    let of = |a: Ability| effective(scores, a);
    let above_main = ABILITIES.iter().filter(|a| of(**a) > of(main)).count();
    if above_main > 1 {
        return Some("the trade's ability below the second-best score");
    }
    let con = of(Ability::Constitution);
    if !ABILITIES.iter().any(|a| of(*a) < con) {
        return Some("Constitution the lowest");
    }
    None
}

/// Distinct picks, as many as asked, each on the list, none in `taken`.
fn legal<T: PartialEq + std::fmt::Debug>(
    picks: &[T],
    list: &PickList<T>,
    taken: &[T],
) -> Result<(), String> {
    if picks.len() != list.count {
        return Err(format!("{} picked, {} asked", picks.len(), list.count));
    }
    for (i, p) in picks.iter().enumerate() {
        if !list.from.contains(p) {
            return Err(format!("{p:?} is not on the list"));
        }
        if picks[..i].contains(p) {
            return Err(format!("{p:?} twice"));
        }
        if taken.contains(p) {
            return Err(format!("{p:?} comes from elsewhere already"));
        }
    }
    Ok(())
}

/// The hero of `template`, `species` and the clerk's `picks`, given the id and the name. Each
/// pick is checked against the template's open lists, and the scores the hero ends with (the
/// background bonus included) against the two limits ([`limits`]); a pick that fails takes the
/// template's and is listed in [`Fitted::refused`]. The engine builds the result; nobody
/// rolls.
pub fn fit(
    template: &HeroTemplate,
    species: &SpeciesDefaults,
    picks: &Picks,
    id: &str,
    name: &str,
) -> Result<Fitted, String> {
    let open = &template.open;
    let mut refused = Vec::new();
    let arms = match picks.arms.as_deref() {
        Some(want) if template.arms.iter().any(|a| a.id == want) => Some(want),
        Some(want) => {
            refused.push(format!("arms {want}: not one of the template's sets"));
            None
        }
        None => None,
    };
    let mut hero = dressed(template, species, arms, id, name)?;

    fit_scores(&mut hero, open, picks, &mut refused);

    if let Some(skills) = &picks.skills {
        // A skill a species or feat already gives is not picked again.
        let taken: Vec<Skill> = hero
            .skill_choices
            .iter()
            .flat_map(|c| c.skills.iter().copied())
            .collect();
        match legal(skills, &open.skills, &taken) {
            Ok(()) => hero.skills = skills.clone(),
            Err(why) => refused.push(format!("skills {skills:?}: {why}")),
        }
    }

    fit_choices(&mut hero, open, picks, &mut refused);
    double_skills(&mut hero, template, &template.level_one_skills);

    Ok(Fitted { hero, refused })
}

/// The clerk's answers to the open choice prompts, each checked against its list.
fn fit_choices(hero: &mut PregenFile, open: &OpenPicks, picks: &Picks, refused: &mut Vec<String>) {
    let mut wrote = false;
    // By prompt id, so the book comes before what of it is ready.
    for (prompt, chosen) in &picks.choices {
        let Some(list) = open.choices.get(prompt) else {
            refused.push(format!("{prompt}: not a choice the clerk makes"));
            continue;
        };
        // A spell the template's other answers (Magic Initiate) already give is not picked again.
        let taken = elsewhere(hero, prompt);
        let outside = |book: &[String]| chosen.iter().find(|s| !book.contains(s)).cloned();
        let unwritten = match picks_of(hero, BOOK_CHOICE) {
            Some(book) if wrote && prompt == SPELLS_CHOICE => outside(book),
            _ => None,
        };
        let checked = legal(chosen, list, &taken).and_then(|()| match unwritten {
            Some(spell) => Err(format!("{spell:?} is not in the book he wrote")),
            None => Ok(()),
        });
        match checked {
            Ok(()) => {
                wrote |= prompt == BOOK_CHOICE;
                if let Some(c) = hero.choices.iter_mut().find(|c| &c.prompt_id == prompt) {
                    c.picks = chosen.clone();
                }
            }
            Err(why) => refused.push(format!("{prompt} {chosen:?}: {why}")),
        }
    }
    agree_with_the_book(hero, wrote);
}

/// What a hero answers to `prompt`, the first time it is asked.
fn picks_of<'a>(hero: &'a PregenFile, prompt: &str) -> Option<&'a Vec<String>> {
    let answer = hero.choices.iter().find(|c| c.prompt_id == prompt)?;
    Some(&answer.picks)
}

/// The spells and cantrips the hero has from other answers than `prompt`. What is written into a
/// spellbook and what of it is ready are the same spells, so neither counts against the other.
fn elsewhere(hero: &PregenFile, prompt: &str) -> Vec<String> {
    let book = [BOOK_CHOICE, SPELLS_CHOICE];
    hero.choices
        .iter()
        .filter(|c| c.prompt_id != prompt)
        .filter(|c| !(book.contains(&prompt) && book.contains(&c.prompt_id.as_str())))
        .flat_map(|c| c.picks.iter().cloned())
        .collect()
}

/// Only a spell written in the book can be ready. Where the clerk `wrote` the book, the hero has
/// its first spells ready in place of the template's that aren't in it; where he only said what is
/// ready, the book takes that in place of the last spells the template writes.
fn agree_with_the_book(hero: &mut PregenFile, wrote: bool) {
    let (Some(book), Some(ready)) = (
        picks_of(hero, BOOK_CHOICE).cloned(),
        picks_of(hero, SPELLS_CHOICE).cloned(),
    ) else {
        return;
    };
    if ready.iter().all(|s| book.contains(s)) {
        return;
    }
    let first = |these: Vec<&String>, others: &[String], count: usize| -> Vec<String> {
        let rest = others.iter().filter(|s| !these.contains(s));
        let rest: Vec<&String> = rest.collect();
        these.into_iter().chain(rest).take(count).cloned().collect()
    };
    let (prompt, picks) = if wrote {
        let written = ready.iter().filter(|s| book.contains(s)).collect();
        (SPELLS_CHOICE, first(written, &book, ready.len()))
    } else {
        (
            BOOK_CHOICE,
            first(ready.iter().collect(), &book, book.len()),
        )
    };
    if let Some(answer) = hero.choices.iter_mut().find(|c| c.prompt_id == prompt) {
        answer.picks = picks;
    }
}

/// The clerk's order of the scores and his background bonus. Each is checked on its own, then the
/// two limits on the scores the hero ends with (bonus included): his order with his bonus, else
/// with the template's bonus, else the template's order with his bonus, else the template's.
fn fit_scores(hero: &mut PregenFile, open: &OpenPicks, picks: &Picks, refused: &mut Vec<String>) {
    let order = picks.order.as_ref().and_then(|order| {
        let distinct = order.len() == 6 && ABILITIES.iter().all(|a| order.contains(a));
        if distinct {
            Some(order.clone())
        } else {
            refused.push(format!("scores {order:?}: not the six abilities once each"));
            None
        }
    });
    let bonus = (picks.plus_2.is_some() || picks.plus_1.is_some())
        .then(|| {
            let p2 = picks.plus_2.unwrap_or(hero.ability_scores.plus_2);
            let p1 = picks.plus_1.unwrap_or(hero.ability_scores.plus_1);
            let on = |a: Ability| open.background_abilities.contains(&a);
            if p2 != p1 && on(p2) && on(p1) {
                Some((p2, p1))
            } else {
                refused.push(format!(
                    "background bonus +2 {p2:?} +1 {p1:?}: two different abilities of the background's three"
                ));
                None
            }
        })
        .flatten();
    let with = |order: Option<&Vec<Ability>>, bonus: Option<(Ability, Ability)>| {
        let mut scores = hero.ability_scores.clone();
        if let Some(order) = order {
            for (a, v) in order.iter().zip(STANDARD_ARRAY) {
                set_score(&mut scores, *a, v);
            }
        }
        if let Some((p2, p1)) = bonus {
            scores.plus_2 = p2;
            scores.plus_1 = p1;
        }
        scores
    };
    let tries = [
        (order.as_ref(), bonus),
        (order.as_ref(), None),
        (None, bonus),
        (None, None),
    ];
    let mut kept = None;
    for (o, b) in tries {
        let scores = with(o, b);
        if limits(&scores, open.ability).is_none() {
            kept = Some((o.is_some(), b.is_some(), scores));
            break;
        }
    }
    match kept {
        Some((kept_order, kept_bonus, scores)) => {
            let why = limits(&with(order.as_ref(), bonus), open.ability).unwrap_or_default();
            if let Some(order) = order.as_ref().filter(|_| !kept_order) {
                refused.push(format!("scores {order:?}: {why}"));
            }
            if let Some((p2, p1)) = bonus.filter(|_| !kept_bonus) {
                refused.push(format!("background bonus +2 {p2:?} +1 {p1:?}: {why}"));
            }
            hero.ability_scores = scores;
        }
        None => refused.push(format!(
            "scores: the template's own break the limits ({})",
            limits(&hero.ability_scores, open.ability).unwrap_or_default()
        )),
    }
}

/// One set of arms and armour.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmsSet {
    /// Notes for humans reading the file.
    #[serde(default, rename = "_comment", skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// A plain id, unique in the template, e.g. `sword_and_shield`.
    pub id: String,
    /// The items, put on in order before the pack.
    pub items: Vec<PregenItem>,
}

/// What a species asks at level 1 beyond its id, answered the same for every trade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeciesDefaults {
    /// Notes for humans reading the file.
    #[serde(default, rename = "_comment", skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The species' registry id, e.g. `nat20_core::species.elf`.
    pub species: String,
    /// The default subspecies, when the species asks for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subspecies: Option<String>,
    /// Answers to the species' and subspecies' own choice prompts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<PregenChoice>,
    /// Skill picks the species or a feat it grants asks for. They avoid every trade's default
    /// skills and its own background's; a pick the hero has from elsewhere takes a spare.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skill_choices: Vec<PregenSkillChoice>,
    /// For each skill choice, by source, the skills it takes in order instead of a default the
    /// hero already has (a background put on by [`with_background`], or a class skill); each
    /// is on that choice's own list in core.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub skill_spares: BTreeMap<String, Vec<Skill>>,
}

/// The shared species file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeciesFile {
    /// Notes for humans reading the file.
    #[serde(default, rename = "_comment", skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// One entry per species a made hero can be.
    pub species: Vec<SpeciesDefaults>,
}

/// `characters/templates/`, in the shipped characters' directory (no build there, so no character).
pub fn dir() -> PathBuf {
    crate::paths::pregens_dir().join("templates")
}

/// The trades whose template is in the writers' content: a made hero can follow these.
pub fn present() -> Vec<&'static str> {
    let dir = dir();
    TRADES
        .into_iter()
        .filter(|trade| dir.join(format!("{trade}.json")).is_file())
        .collect()
}

/// Reads `characters/templates/<trade>.json`.
pub fn read(trade: &str) -> Result<HeroTemplate, String> {
    if !TRADES.contains(&trade) {
        return Err(format!(
            "There is no template {trade}; trades: {}.",
            TRADES.join(", ")
        ));
    }
    let path = dir().join(format!("{trade}.json"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Template {trade}: {e}."))?;
    let template: HeroTemplate =
        serde_json::from_str(&text).map_err(|e| format!("Template {trade}: {e}."))?;
    if template.trade != trade {
        return Err(format!(
            "Template {trade}: the file's trade is {}, not its file name.",
            template.trade
        ));
    }
    Ok(template)
}

/// Reads `characters/templates/species.json`.
pub fn read_species() -> Result<SpeciesFile, String> {
    let path = dir().join("species.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Species defaults: {e}."))?;
    serde_json::from_str(&text).map_err(|e| format!("Species defaults: {e}."))
}

/// One background a written origin can carry (design §4.8): `characters/templates/backgrounds.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Background {
    /// The arrivals book's id (`soldier`, `criminal`, `acolyte`, `sage`).
    pub id: String,
    /// Core's registry id.
    pub background: String,
    /// The three abilities its bonus goes to.
    pub abilities: Vec<Ability>,
    /// The two skills it gives.
    pub skills: Vec<Skill>,
    /// The default answers to its feat's prompts.
    pub choices: Vec<PregenChoice>,
    /// The gear it starts a hero with (SRD 5.2.1, option A of its Equipment), all carried.
    #[serde(default)]
    pub equipment: Vec<PregenItem>,
    /// The coin in that option, in GP.
    #[serde(default)]
    pub gold: u32,
}

/// The backgrounds file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackgroundsFile {
    /// Notes for humans reading the file.
    #[serde(default, rename = "_comment", skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// Every background, by the book's id.
    pub backgrounds: Vec<Background>,
}

/// Reads `characters/templates/backgrounds.json`.
pub fn read_backgrounds() -> Result<BackgroundsFile, String> {
    let path = dir().join("backgrounds.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Backgrounds: {e}."))?;
    serde_json::from_str(&text).map_err(|e| format!("Backgrounds: {e}."))
}

/// `template` put on the background `id` of `all` ([`read_backgrounds`]) (design §4.8: a written origin's own background): the
/// background and its feat's default answers replace the template's; the bonus goes to the two
/// best of its three abilities; the clerk's skill list is the class's less the new background's,
/// and a default skill the background now gives takes the first free one on that list. The
/// template's own background leaves it as it is; an id there is no background for is an error. The
/// old background's gear and coin leave the pack and the new one's go in (CHR-30). The open spell
/// lists get back the old background's Magic Initiate picks of the trade's class and
/// lose the new one's.
pub fn with_background(
    template: &HeroTemplate,
    all: &BackgroundsFile,
    id: &str,
) -> Result<HeroTemplate, String> {
    let find =
        |pred: &dyn Fn(&Background) -> bool| all.backgrounds.iter().find(|b| pred(b)).cloned();
    let new = find(&|b| b.id == id).ok_or_else(|| format!("There is no background {id}."))?;
    if new.background == template.hero.background {
        return Ok(template.clone());
    }
    let old = find(&|b| b.background == template.hero.background).ok_or_else(|| {
        format!(
            "Template {}: its background {} is not in backgrounds.json.",
            template.trade, template.hero.background
        )
    })?;
    let mut t = template.clone();
    let hero = &mut t.hero;
    hero.background = new.background.clone();
    let old_prompts: Vec<&str> = old.choices.iter().map(|c| c.prompt_id.as_str()).collect();
    hero.choices
        .retain(|c| !old_prompts.contains(&c.prompt_id.as_str()));
    hero.choices.extend(new.choices.iter().cloned());
    swap_gear(hero, &old, &new).map_err(|e| format!("Template {}: {e}", template.trade))?;

    // The bonus: +2 on the best of the three, +1 on the next; the trade's own ability first in a tie.
    let main = t.open.ability;
    let mut ranked = new.abilities.clone();
    ranked.sort_by_key(|a| {
        (
            std::cmp::Reverse(base(&hero.ability_scores, *a)),
            *a != main,
        )
    });
    hero.ability_scores.plus_2 = ranked[0];
    hero.ability_scores.plus_1 = ranked[1];
    t.open.background_abilities = new.abilities.clone();
    t.open.background_skills = new.skills.clone();

    // The class's spell lists get back what the old background's Magic Initiate kept off them
    // (its picks of the trade's own class) and lose every spell the new background's gives.
    let class = hero.class.rsplit('.').next().unwrap_or_default().to_owned();
    for c in &old.choices {
        for list in magic_initiate_lists(&c.prompt_id, &class) {
            let Some(list) = t.open.choices.get_mut(*list) else {
                continue;
            };
            for p in &c.picks {
                if !list.from.contains(p) {
                    list.from.push(p.clone());
                }
            }
        }
    }
    let given: Vec<&String> = new.choices.iter().flat_map(|c| &c.picks).collect();
    for list in t.open.choices.values_mut() {
        list.from.retain(|p| !given.contains(&p));
    }

    // The class's skills are the open list with the old background's that it trains put back.
    let class: Vec<Skill> = t
        .open
        .skills
        .from
        .iter()
        .chain(old.skills.iter().filter(|s| trains_in(&hero.class, **s)))
        .copied()
        .fold(Vec::new(), |mut v, s| {
            if !v.contains(&s) {
                v.push(s);
            }
            v
        });
    t.open.skills.from = class
        .into_iter()
        .filter(|s| !new.skills.contains(s))
        .collect();
    let mut skills: Vec<Skill> = hero
        .skills
        .iter()
        .copied()
        .filter(|s| !new.skills.contains(s))
        .collect();
    for s in &t.open.skills.from {
        if skills.len() >= hero.skills.len() {
            break;
        }
        if !skills.contains(s) {
            skills.push(*s);
        }
    }
    hero.skills = skills;
    Ok(t)
}

/// Takes `old`'s gear and coin out of the hero's pack and puts `new`'s in. A template that does not
/// hold its own background's gear is an error: the hero would keep things nobody gave them.
fn swap_gear(hero: &mut PregenFile, old: &Background, new: &Background) -> Result<(), String> {
    for gone in &old.equipment {
        let mut left = gone.quantity;
        for line in hero.equipment.iter_mut().filter(|l| l.item == gone.item) {
            let taken = left.min(line.quantity);
            line.quantity -= taken;
            left -= taken;
        }
        if left > 0 {
            return Err(format!(
                "its pack lacks {left} of the {} of {}.",
                gone.item, old.id
            ));
        }
    }
    hero.equipment.retain(|l| l.quantity > 0);
    hero.equipment.extend(new.equipment.iter().cloned());
    if old.gold != new.gold {
        let gold = hero
            .money
            .strip_suffix(" GP")
            .and_then(|n| n.parse::<u32>().ok())
            .and_then(|n| n.checked_sub(old.gold))
            .ok_or_else(|| {
                format!(
                    "its money is {}, not whole GP with the {} of {} in it.",
                    hero.money, old.gold, old.id
                )
            })?;
        hero.money = format!("{} GP", gold + new.gold);
    }
    Ok(())
}

/// The class's own lists a Magic Initiate prompt of `class` adds to (`choice.magic_initiate.
/// cleric.cantrips` to a cleric's `choice.cantrips`), the spellbook's too; none for another
/// class's or another prompt.
fn magic_initiate_lists(prompt: &str, class: &str) -> &'static [&'static str] {
    let asked = prompt
        .strip_prefix("choice.magic_initiate.")
        .and_then(|rest| rest.split_once('.'));
    match asked {
        Some((of, "cantrips")) if of == class => &["choice.cantrips"],
        Some((of, "spell")) if of == class => &[SPELLS_CHOICE, BOOK_CHOICE],
        _ => &[],
    }
}

/// The pregen file of a hero made from `template` with `species` and the set of arms `arms`
/// (`None` takes the first), given the pregen id `id` and the name `name`.
pub fn compose(
    template: &HeroTemplate,
    species: &SpeciesDefaults,
    arms: Option<&str>,
    id: &str,
    name: &str,
) -> Result<PregenFile, String> {
    let mut hero = dressed(template, species, arms, id, name)?;
    double_skills(&mut hero, template, &template.level_one_skills);
    Ok(hero)
}

/// Answers what doubles skills at the hero's level: each source in `asked` takes the first of its
/// preferred skills the hero is trained in, as many as core asks.
fn double_skills(
    hero: &mut PregenFile,
    template: &HeroTemplate,
    asked: &BTreeMap<String, Vec<Skill>>,
) {
    // At level 1 core asks before the species' and its feat's own skills are answered, so only the
    // class's and the background's can be doubled there.
    let answered = hero.skill_choices.iter().filter(|_| hero.level > 1);
    let trained: Vec<Skill> = hero
        .skills
        .iter()
        .chain(&template.open.background_skills)
        .chain(answered.flat_map(|c| &c.skills))
        .copied()
        .collect();
    for (source, preferred) in asked {
        let count = expertise_picks(&hero.class, hero.level, source);
        let skills: Vec<Skill> = preferred
            .iter()
            .filter(|s| trained.contains(s))
            .take(count)
            .copied()
            .collect();
        if !skills.is_empty() {
            hero.skill_choices.push(PregenSkillChoice {
                comment: None,
                source: source.clone(),
                skills,
            });
        }
    }
}

/// [`compose`] before the skills a level 1 feature doubles.
fn dressed(
    template: &HeroTemplate,
    species: &SpeciesDefaults,
    arms: Option<&str>,
    id: &str,
    name: &str,
) -> Result<PregenFile, String> {
    let set = match arms {
        None => template.arms.first(),
        Some(want) => template.arms.iter().find(|a| a.id == want),
    }
    .ok_or_else(|| {
        format!(
            "Template {} has no set of arms {}.",
            template.trade,
            arms.unwrap_or("at all")
        )
    })?;
    let mut hero = template.hero.clone();
    hero.comment = None;
    hero.id = id.to_owned();
    hero.name = name.to_owned();
    hero.species = species.species.clone();
    hero.subspecies = species.subspecies.clone();
    // Species prompts come first in core's level 1, but the builder matches answers by prompt
    // id, so their order in the file does not matter.
    hero.choices.extend(species.choices.iter().cloned());
    // A species pick the hero already has from its background or class takes the first spare
    // nothing holds, one off the clerk's class list first (a Human Criminal's Skilled gives up
    // Sleight of Hand and Stealth).
    let outside: Vec<Skill> = hero
        .skills
        .iter()
        .chain(&template.open.background_skills)
        .copied()
        .collect();
    let mut held: Vec<Skill> = outside
        .iter()
        .copied()
        .chain(
            species
                .skill_choices
                .iter()
                .flat_map(|c| c.skills.iter().copied()),
        )
        .collect();
    for choice in &species.skill_choices {
        let spares = species
            .skill_spares
            .get(&choice.source)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let mut choice = choice.clone();
        for skill in &mut choice.skills {
            if !outside.contains(skill) {
                continue;
            }
            // A class skill the clerk may still pick comes last.
            let class = &template.open.skills.from;
            let spare = spares
                .iter()
                .find(|s| !held.contains(s) && !class.contains(s))
                .or_else(|| spares.iter().find(|s| !held.contains(s)))
                .copied()
                .ok_or_else(|| {
                    format!(
                        "{}: {skill:?} the hero has already and no spare left for {}.",
                        species.species, choice.source
                    )
                })?;
            held.push(spare);
            *skill = spare;
        }
        hero.skill_choices.push(choice);
    }
    let pack = std::mem::take(&mut hero.equipment);
    hero.equipment = set.items.iter().cloned().chain(pack).collect();
    Ok(hero)
}

/// A level 1 hero of `template` taken to level 2 as the table levels it (design §4.9: levels 2
/// and 3 are not the clerk's): each level 2 pick is the template's recommended one, or, when the
/// clerk's level 1 picks already hold it, the first one on the template's open list that nothing
/// holds yet. A level 2 skill pick ([`HeroTemplate::level_two_skills`]) is the first preferred skill
/// the hero is trained in. The level 3 picks stay recommended.
pub fn at_level_two(template: &HeroTemplate, hero: &PregenFile) -> PregenFile {
    let mut out = hero.clone();
    if out.level >= 2 {
        return out;
    }
    out.level = 2;
    let full = |pick: &str, list: Option<&PickList<String>>| -> String {
        if pick.contains("::") {
            return pick.to_owned();
        }
        list.and_then(|l| l.from.iter().find(|f| f.rsplit('.').next() == Some(pick)))
            .cloned()
            // A fighting style, a Metamagic option or an invocation is on no open list.
            .or_else(|| choices::feat_of(pick))
            .unwrap_or_else(|| pick.to_owned())
    };
    // A skill pick is answered below, by what asks for it, not by its prompt's id.
    let level_two = |r: &&PregenRecommendation| r.level == 2 && r.prompt_id != SKILLS_PROMPT;
    let mut asked: Vec<&PregenRecommendation> =
        template.hero.recommended.iter().filter(level_two).collect();
    // What goes into the spellbook is asked before what of it is ready.
    asked.sort_by_key(|r| r.prompt_id != BOOK_CHOICE);
    for r in asked {
        let book = from_the_book(&out, &r.prompt_id);
        let list = book
            .as_ref()
            .or_else(|| template.open.choices.get(&r.prompt_id));
        let mut held = held_against(&out, &r.prompt_id);
        let wanted: Vec<String> = r.picks.iter().map(|p| full(p, list)).collect();
        let mut picks: Vec<String> = Vec::new();
        for want in &wanted {
            let unwritten = book.as_ref().is_some_and(|b| !b.from.contains(want));
            let pick = if held.contains(want) || unwritten {
                // Neither held yet nor another of the picks recommended here.
                list.and_then(|l| {
                    l.from
                        .iter()
                        .find(|f| !held.contains(f) && !wanted.contains(f))
                })
                .unwrap_or(want)
            } else {
                want
            };
            held.push(pick.clone());
            picks.push(pick.clone());
        }
        out.choices.push(PregenChoice {
            comment: None,
            prompt_id: r.prompt_id.clone(),
            picks,
        });
    }
    double_skills(&mut out, template, &template.level_two_skills);
    out.recommended.retain(|r| r.level > 2);
    out
}

/// What a hero with a spellbook may have ready: every spell in it, the last written first. `None`
/// for another prompt, and for a hero whose file names no book.
fn from_the_book(hero: &PregenFile, prompt: &str) -> Option<PickList<String>> {
    let written = |c: &&PregenChoice| c.prompt_id == BOOK_CHOICE;
    let mut from: Vec<String> = hero
        .choices
        .iter()
        .filter(written)
        .flat_map(|c| c.picks.clone())
        .collect();
    from.reverse();
    (prompt == SPELLS_CHOICE && !from.is_empty()).then_some(PickList { count: 1, from })
}

/// The picks a new answer to `prompt` may not repeat: a spell the book holds can still be made
/// ready.
fn held_against(hero: &PregenFile, prompt: &str) -> Vec<String> {
    hero.choices
        .iter()
        .filter(|c| !(prompt == SPELLS_CHOICE && c.prompt_id == BOOK_CHOICE))
        .flat_map(|c| c.picks.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(item: &str, quantity: u8) -> PregenItem {
        PregenItem {
            comment: None,
            item: format!("nat20_core::item.{item}"),
            quantity,
            equip: None,
        }
    }

    /// The Wizard's template with a Scholar's Pack, the Sage's gear and coin in it, and two
    /// backgrounds that give gear (CHR-30).
    fn wizard_with_gear() -> (HeroTemplate, BackgroundsFile) {
        let mut all = read_backgrounds().unwrap();
        for b in &mut all.backgrounds {
            (b.equipment, b.gold) = match b.id.as_str() {
                "sage" => (vec![line("book", 1), line("parchment", 8)], 8),
                "criminal" => (vec![line("dagger", 2), line("crowbar", 1)], 16),
                _ => (Vec::new(), 0),
            };
        }
        let mut t = read("wizard").unwrap();
        t.hero.equipment = vec![
            line("scholars_pack", 1),
            line("dagger", 1),
            line("book", 1),
            line("parchment", 9),
        ];
        t.hero.money = "13 GP".into();
        (t, all)
    }

    #[test]
    fn another_background_swaps_the_gear_and_the_coin() {
        let (t, all) = wizard_with_gear();
        let same = with_background(&t, &all, "sage").unwrap();
        assert_eq!(same.hero.equipment, t.hero.equipment);
        assert_eq!(same.hero.money, "13 GP");

        let on = with_background(&t, &all, "criminal").unwrap();
        assert_eq!(
            on.hero.equipment,
            [
                line("scholars_pack", 1),
                line("dagger", 1),
                line("parchment", 1),
                line("dagger", 2),
                line("crowbar", 1),
            ]
        );
        assert_eq!(on.hero.money, "21 GP");
    }

    #[test]
    fn a_wizard_made_at_level_two_is_a_scholar_of_a_skill_they_have() {
        let (t, all) = wizard_with_gear();
        let scholar = |t: &HeroTemplate| {
            let two = at_level_two(t, &t.hero);
            // The live level-up's recommended pick is no answer in the build.
            assert!(two.choices.iter().all(|c| c.prompt_id != SKILLS_PROMPT));
            two.skill_choices
                .into_iter()
                .find(|c| c.source == "nat20_core::effect.wizard.scholar")
                .expect("an answer to Scholar")
                .skills
        };
        // The Sage gives Arcana; without the Sage, the first preferred class skill.
        assert_eq!(scholar(&t), [Skill::Arcana]);
        let mut on = with_background(&t, &all, "criminal").unwrap();
        on.hero.skills = vec![Skill::Medicine, Skill::Investigation];
        assert_eq!(scholar(&on), [Skill::Investigation]);
    }

    fn spells<const N: usize>(ids: [&str; N]) -> Vec<String> {
        ids.map(|id| format!("nat20_core::spell.{id}")).into()
    }

    /// The Wizard's template with six spells in the book, four of them ready, and two more to
    /// write at level 2 (API-110).
    fn wizard_with_a_book() -> HeroTemplate {
        let mut t = read("wizard").unwrap();
        let ready = ["burning_hands", "magic_missile", "shield", "thunderwave"];
        let ready = spells(ready);
        let mut book = ready.clone();
        book.extend(spells(["ice_knife", "longstrider"]));
        let answer = |prompt_id: &str, picks: Vec<String>| PregenChoice {
            comment: None,
            prompt_id: prompt_id.into(),
            picks,
        };
        let both = [BOOK_CHOICE, SPELLS_CHOICE];
        t.hero
            .choices
            .retain(|c| !both.contains(&c.prompt_id.as_str()));
        t.hero.choices.push(answer(BOOK_CHOICE, book));
        t.hero.choices.push(answer(SPELLS_CHOICE, ready));
        let from = t.open.choices[SPELLS_CHOICE].from.clone();
        let list = PickList { count: 6, from };
        t.open.choices.insert(BOOK_CHOICE.into(), list);
        t.hero.recommended.retain(|r| r.prompt_id != BOOK_CHOICE);
        t.hero.recommended.push(PregenRecommendation {
            comment: None,
            level: 2,
            prompt_id: BOOK_CHOICE.into(),
            picks: vec!["ray_of_sickness".into(), "expeditious_retreat".into()],
        });
        t
    }

    /// The clerk's hero from these answers: the book, what is ready, and what was refused.
    fn clerks(answers: &[(&str, Vec<String>)]) -> (Vec<String>, Vec<String>, Vec<String>) {
        let t = wizard_with_a_book();
        let human = read_species().unwrap().species;
        let human = human.iter().find(|s| s.species.ends_with(".human"));
        let picks = Picks {
            choices: answers
                .iter()
                .map(|(prompt, picks)| ((*prompt).to_owned(), picks.clone()))
                .collect(),
            ..Picks::default()
        };
        let made = fit(&t, human.unwrap(), &picks, "hero", "Hero").unwrap();
        let of = |prompt| picks_of(&made.hero, prompt).unwrap().clone();
        (of(BOOK_CHOICE), of(SPELLS_CHOICE), made.refused)
    }

    #[test]
    fn the_clerk_writes_six_spells_and_readies_four_of_them() {
        let six = spells([
            "ice_knife",
            "ray_of_sickness",
            "shield",
            "longstrider",
            "thunderwave",
            "expeditious_retreat",
        ]);
        let four = spells(["ice_knife", "shield", "longstrider", "expeditious_retreat"]);
        let both = [(SPELLS_CHOICE, four.clone()), (BOOK_CHOICE, six.clone())];
        assert_eq!(clerks(&both), (six.clone(), four, Vec::new()));

        // Only the book: the template's spells that are in it stay ready, and its first ones.
        let (book, ready, refused) = clerks(&[(BOOK_CHOICE, six.clone())]);
        assert_eq!((book, refused.len()), (six.clone(), 0));
        let kept = ["shield", "thunderwave", "ice_knife", "ray_of_sickness"];
        assert_eq!(ready, spells(kept));

        // Only what is ready: it goes into the template's book.
        let four = spells([
            "ray_of_sickness",
            "shield",
            "longstrider",
            "expeditious_retreat",
        ]);
        let (book, ready, refused) = clerks(&[(SPELLS_CHOICE, four.clone())]);
        assert_eq!((ready, refused.len()), (four.clone(), 0));
        assert_eq!(book.len(), 6);
        assert!(four.iter().all(|s| book.contains(s)), "{book:?}");

        // A spell he didn't write can't be ready.
        let four = spells(["burning_hands", "shield", "longstrider", "ice_knife"]);
        let (book, ready, refused) = clerks(&[(BOOK_CHOICE, six.clone()), (SPELLS_CHOICE, four)]);
        assert_eq!(book, six);
        assert_eq!(ready, spells(kept));
        assert!(refused[0].contains("not in the book"), "{refused:?}");
    }

    #[test]
    fn a_wizard_made_at_level_two_writes_two_more_and_readies_one() {
        let t = wizard_with_a_book();
        let two = at_level_two(&t, &t.hero);
        let last = |prompt: &str| {
            let mut answers = two.choices.iter().filter(|c| c.prompt_id == prompt);
            answers.next_back().unwrap().picks.clone()
        };
        let written = spells(["ray_of_sickness", "expeditious_retreat"]);
        assert_eq!(last(BOOK_CHOICE), written);
        // The template's own: Ice Knife, in the book since level 1.
        assert_eq!(last(SPELLS_CHOICE), spells(["ice_knife"]));

        // A clerk who readied it already leaves the hero what level 2 wrote.
        let mut hero = t.hero.clone();
        let mut ready = hero.choices.iter_mut();
        let ready = ready.rfind(|c| c.prompt_id == SPELLS_CHOICE);
        ready.unwrap().picks[0] = "nat20_core::spell.ice_knife".into();
        let two = at_level_two(&t, &hero);
        let mut answers = two.choices.iter().filter(|c| c.prompt_id == SPELLS_CHOICE);
        assert_eq!(
            answers.next_back().unwrap().picks,
            spells(["expeditious_retreat"])
        );
    }

    #[test]
    fn a_template_without_its_own_backgrounds_gear_is_refused() {
        let (mut t, all) = wizard_with_gear();
        t.hero.equipment.pop();
        let why = with_background(&t, &all, "criminal").unwrap_err();
        assert!(why.contains("item.parchment of sage"), "{why}");

        let (mut t, all) = wizard_with_gear();
        t.hero.money = "5 GP".into();
        let why = with_background(&t, &all, "criminal").unwrap_err();
        assert!(why.contains("5 GP"), "{why}");
    }
}
