//! Level-up prompts in API terms (API-44, API-45): which have one answer, how the others are
//! offered, and how picks become core's decision. Shared by `level_up` in play and by the
//! roster, which replays the picks a character made.

use std::collections::HashMap;

use nat20_api_contract::LevelUpOption;
use nat20_core::{
    components::{
        ability::{Ability, AbilityScoreMap},
        id::{FeatId, SpellId},
        level::CharacterLevels,
        level_up::{ChoiceItem, LevelUpPrompt},
        modifier::FlatModifiable,
        skill::Skill,
    },
    hecs::{Entity, World},
    registry::registry::{ClassesRegistry, FeatsRegistry, SpellsRegistry},
    systems::level_up::{LevelUpDecision, LevelUpSession},
};

use super::{names, sheet};

pub mod book;
mod feat_swaps;
mod forms;
mod gifts;
pub mod swaps;

/// The id a skill prompt goes by, which core asks without one.
pub const SKILLS_PROMPT: &str = "choice.skills";

/// The option id of the Ability Score Improvement among the feats of level 4.
const IMPROVEMENT: &str = "ability_score_improvement";

/// The ids an Ability Score Improvement goes by: one choice for each point, so the same ability
/// can take both (rule T5).
pub const POINT_PROMPTS: [&str; 2] = ["choice.ability_first", "choice.ability_second"];

const ABILITIES: [Ability; 6] = [
    Ability::Strength,
    Ability::Dexterity,
    Ability::Constitution,
    Ability::Intelligence,
    Ability::Wisdom,
    Ability::Charisma,
];

/// One option of a prompt, as core knows it.
#[derive(Clone, PartialEq)]
pub enum Item {
    Ability(Ability),
    Choice(ChoiceItem),
    Skill(Skill),
    /// A spell in a swap: one to give up, or the one to take for it.
    Spell(SpellId),
    /// Every spell, or every feat, stays.
    Keep,
}

/// What the player has said so far of a prompt that is asked in steps: core gets one decision,
/// once it is whole.
#[derive(Default)]
pub struct Steps {
    /// The abilities an improvement has raised, each by 1.
    points: Vec<Ability>,
    /// The spells swapped, old for new.
    swaps: Vec<(SpellId, SpellId)>,
    /// The spell given up, while its replacement is asked.
    giving: Option<SpellId>,
    /// How many kinds of a swap are settled, kept or traded.
    settled: usize,
    /// The feat given up, while its replacement is asked.
    feat: Option<FeatId>,
    /// The swap is the one a Long Rest allows, not a new level's.
    after_a_rest: bool,
}

impl Steps {
    /// The steps of the change of ready spells a Long Rest allows.
    pub fn after_a_rest() -> Self {
        Self {
            after_a_rest: true,
            ..Self::default()
        }
    }
}

/// A prompt the player answers: its id, label, how many picks, and its options in wire order
/// (sorted by id), each with core's option.
pub struct Offer {
    pub id: String,
    pub label: String,
    pub picks: u8,
    pub options: Vec<(LevelUpOption, Item)>,
}

impl Offer {
    /// The options' ids, in wire order.
    pub fn ids(&self) -> Vec<String> {
        self.options.iter().map(|(o, _)| o.id.clone()).collect()
    }

    /// What the choice asks of the hero's spellbook, if anything.
    pub fn asks_of_the_book(&self) -> Option<book::Asks> {
        let Item::Choice(item) = &self.options.first()?.1 else {
            return None;
        };
        book::asks(&self.id, std::slice::from_ref(item))
    }
}

/// The answer to a prompt that has only one (the class it already has, a choice with no more
/// options than picks, a swap with nothing to take); `Ok(None)` when the player chooses. A prompt
/// the API cannot ask (the ability scores of level 1) is an error.
pub fn automatic(
    world: &World,
    entity: Entity,
    prompt: &LevelUpPrompt,
) -> Result<Option<LevelUpDecision>, String> {
    match prompt {
        LevelUpPrompt::Choice(spec) if spec.id == "choice.class" => {
            let class = world
                .get::<&CharacterLevels>(entity)
                .ok()
                .and_then(|levels| levels.latest_class().cloned());
            spec.options
                .iter()
                .find(|o| matches!(o, ChoiceItem::Class(id) if Some(id) == class.as_ref()))
                .map(|item| {
                    Some(LevelUpDecision::single_choice_with_id(
                        spec.id.clone(),
                        item.clone(),
                    ))
                })
                .ok_or_else(|| "it has no class to gain a level in".to_owned())
        }
        LevelUpPrompt::Choice(spec) if spec.options.len() <= usize::from(spec.picks) => Ok(Some(
            LevelUpDecision::from_choice(spec.id.clone(), spec.options.clone()),
        )),
        LevelUpPrompt::Choice(_) => Ok(None),
        LevelUpPrompt::SkillProficiency {
            skills, choices, ..
        } if skills.len() <= usize::from(*choices) => {
            Ok(Some(LevelUpDecision::SkillProficiency(skills.clone())))
        }
        LevelUpPrompt::SkillProficiency { .. } => Ok(None),
        LevelUpPrompt::AbilityScoreImprovement { .. } => Ok(None),
        LevelUpPrompt::ReplaceSpells { .. }
            if swaps::offer(prompt, &Steps::default()).is_none() =>
        {
            Ok(Some(LevelUpDecision::ReplaceSpells { spells: Vec::new() }))
        }
        LevelUpPrompt::ReplaceSpells { .. } => Ok(None),
        LevelUpPrompt::ReplaceFeat {
            choice,
            feats,
            options,
            ..
        } => {
            let nothing = feats.is_empty() || options.is_empty();
            Ok(nothing.then(|| keep_feat(choice)))
        }
        LevelUpPrompt::AbilityScores(..) => {
            Err("it asks for ability scores, which level_up cannot ask".into())
        }
    }
}

/// The decision that keeps the feats an earlier level's `choice` gave.
pub fn keep_feat(choice: &str) -> LevelUpDecision {
    LevelUpDecision::ReplaceFeat {
        choice: choice.to_owned(),
        feat: None,
    }
}

/// The prompt to answer now: what the level brings comes first, and the spells and the feat to swap
/// for another last, whatever core lists first.
pub fn next(session: &LevelUpSession) -> Option<&LevelUpPrompt> {
    let prompts = session.pending_prompts();
    prompts
        .iter()
        .find(|p| !is_swap(p))
        .or_else(|| prompts.first())
}

/// Whether the prompt changes what an earlier level gave.
fn is_swap(prompt: &LevelUpPrompt) -> bool {
    matches!(
        prompt,
        LevelUpPrompt::ReplaceSpells { .. } | LevelUpPrompt::ReplaceFeat { .. }
    )
}

/// How a prompt that [`automatic`] leaves to the player is offered. `steps` is what they have
/// said of it so far, when it is asked in steps.
pub fn offer(world: &World, entity: Entity, prompt: &LevelUpPrompt, steps: &Steps) -> Offer {
    if let Some(offer) = swaps::offer(prompt, steps).or_else(|| feat_swaps::offer(prompt, steps)) {
        return offer;
    }
    let points = steps.points.as_slice();
    let (id, label, picks, mut options): (String, String, u8, Vec<(LevelUpOption, Item)>) =
        match prompt {
            LevelUpPrompt::Choice(spec) => (
                spec.id.clone(),
                book::label(&spec.id, &spec.options).map_or_else(|| spec.label.clone(), Into::into),
                spec.picks,
                spec.options
                    .iter()
                    .map(|item| (choice_option(item), Item::Choice(item.clone())))
                    .collect(),
            ),
            LevelUpPrompt::SkillProficiency {
                skills,
                choices,
                expertise,
                ..
            } => (
                SKILLS_PROMPT.to_owned(),
                if *expertise {
                    "Expertise"
                } else {
                    "Skill Proficiency"
                }
                .to_owned(),
                *choices,
                skills
                    .iter()
                    .map(|skill| (skill_option(*skill), Item::Skill(*skill)))
                    .collect(),
            ),
            LevelUpPrompt::AbilityScoreImprovement {
                abilities,
                max_score,
                ..
            } => {
                let second = usize::from(!points.is_empty());
                (
                    POINT_PROMPTS[second].to_owned(),
                    format!(
                        "Ability Score Improvement, {} point",
                        ["first", "second"][second]
                    ),
                    1,
                    abilities
                        .iter()
                        .map(|ability| (*ability, score(world, entity, *ability, points)))
                        .filter(|(_, now)| *now < i32::from(*max_score))
                        .map(|(ability, now)| {
                            (ability_option(ability, now), Item::Ability(ability))
                        })
                        .collect(),
                )
            }
            LevelUpPrompt::AbilityScores(..)
            | LevelUpPrompt::ReplaceSpells { .. }
            | LevelUpPrompt::ReplaceFeat { .. } => (String::new(), String::new(), 0, Vec::new()),
        };
    // Core keeps some options in hash sets: the wire lists them by id.
    options.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    Offer {
        id,
        label,
        picks,
        options,
    }
}

/// The options `picks` names, in order; `None` when one is not an option, one repeats, or
/// there are not as many as the offer asks.
pub fn pick(offer: &Offer, picks: &[String]) -> Option<Vec<Item>> {
    let mut chosen: Vec<Item> = Vec::new();
    for pick in picks {
        let (_, item) = offer.options.iter().find(|(o, _)| o.id == *pick)?;
        if chosen.contains(item) {
            return None;
        }
        chosen.push(item.clone());
    }
    (chosen.len() == usize::from(offer.picks)).then_some(chosen)
}

/// Core's decision for the chosen options of an offer; `None` while the prompt has a step left to
/// ask. `steps` keeps what was said so far and is empty again once the decision is whole.
pub fn decision(
    prompt: &LevelUpPrompt,
    offer: &Offer,
    chosen: &[Item],
    steps: &mut Steps,
) -> Option<LevelUpDecision> {
    if matches!(prompt, LevelUpPrompt::ReplaceSpells { .. }) {
        return swaps::decision(prompt, chosen, steps);
    }
    if matches!(prompt, LevelUpPrompt::ReplaceFeat { .. }) {
        return feat_swaps::decision(prompt, chosen, steps);
    }
    let points = &mut steps.points;
    if let LevelUpPrompt::AbilityScoreImprovement { budget, .. } = prompt {
        points.extend(chosen.iter().filter_map(|c| match c {
            Item::Ability(ability) => Some(*ability),
            _ => None,
        }));
        if points.len() < usize::from(*budget) {
            return None;
        }
        let mut raised = HashMap::new();
        for ability in points.drain(..) {
            *raised.entry(ability).or_insert(0) += 1;
        }
        return Some(LevelUpDecision::AbilityScoreImprovement(raised));
    }
    if offer.id == SKILLS_PROMPT {
        return Some(LevelUpDecision::SkillProficiency(
            chosen
                .iter()
                .filter_map(|c| match c {
                    Item::Skill(s) => Some(*s),
                    _ => None,
                })
                .collect(),
        ));
    }
    Some(LevelUpDecision::from_choice(
        offer.id.clone(),
        chosen
            .iter()
            .filter_map(|c| match c {
                Item::Choice(item) => Some(item.clone()),
                _ => None,
            })
            .collect(),
    ))
}

/// The pick recommended where the hero's file names none (rules Lv1, T5): everything kept where a
/// spell or a feat may be swapped, the improvement among the feats of level 4, and for each of its
/// points the hero's own ability, which is their highest score. The second point goes to
/// Constitution where it raises those rolls and would not raise the hero's own; so does every point
/// once the hero's own stands at 20.
pub fn recommended(world: &World, entity: Entity, offer: &Offer, steps: &Steps) -> Option<String> {
    let points = steps.points.as_slice();
    let listed = |id: &str| offer.options.iter().any(|(o, _)| o.id == id);
    if !POINT_PROMPTS.contains(&offer.id.as_str()) {
        return [IMPROVEMENT, swaps::KEEP]
            .into_iter()
            .find(|id| listed(id))
            .map(str::to_owned);
    }
    let own = own_ability(world, entity);
    // An odd score's next point raises its rolls, an even one's doesn't.
    let odd = |ability| score(world, entity, ability, points) % 2 == 1;
    let spare = !points.is_empty() && !odd(own) && odd(Ability::Constitution);
    let full = score(world, entity, own, points) >= 20;
    let id = ability_id(if spare || full {
        Ability::Constitution
    } else {
        own
    });
    listed(&id).then_some(id)
}

/// The pick that swaps nothing, where the offer is the first step of a swap.
pub fn keeps_all(offer: &Offer) -> Option<Vec<String>> {
    let first = swaps::asks_what_to_trade(&offer.id) || feat_swaps::asks_first(&offer.id);
    first.then(|| vec![swaps::KEEP.to_owned()])
}

/// The hero's highest score; of two equal ones the ability their class puts first.
fn own_ability(world: &World, entity: Entity) -> Ability {
    let class_first = world
        .get::<&CharacterLevels>(entity)
        .ok()
        .and_then(|levels| levels.latest_class().cloned())
        .and_then(|class| ClassesRegistry::get(&class).map(|c| c.default_abilities.plus_2_bonus));
    ABILITIES
        .into_iter()
        .max_by_key(|a| (score(world, entity, *a, &[]), Some(*a) == class_first))
        .unwrap_or(Ability::Strength)
}

/// An ability's score with the points taken so far.
fn score(world: &World, entity: Entity, ability: Ability, points: &[Ability]) -> i32 {
    let now = world
        .get::<&AbilityScoreMap>(entity)
        .map_or(0, |scores| scores.get(&ability).total());
    let taken = points.iter().filter(|a| **a == ability).count();
    now + i32::try_from(taken).unwrap_or(0)
}

fn ability_id(ability: Ability) -> String {
    format!("{ability:?}").to_lowercase()
}

/// What an ability is for, in a few words.
fn ability_line(ability: Ability) -> &'static str {
    match ability {
        Ability::Strength => "Force and lifting.",
        Ability::Dexterity => "Balance and quick hands.",
        Ability::Constitution => "Health and stamina.",
        Ability::Intelligence => "Memory and reasoning.",
        Ability::Wisdom => "Noticing and reading people.",
        Ability::Charisma => "Words and presence.",
    }
}

/// An ability on the wire: what it is for, its score before and after, and what the point brings
/// to its rolls, which rise with every even score.
fn ability_option(ability: Ability, now: i32) -> LevelUpOption {
    let after = now + 1;
    let bonus = |score: i32| (score - 10).div_euclid(2);
    let rolls = if bonus(after) == bonus(now) {
        format!("its rolls stay at {:+} until {}", bonus(now), after + 1)
    } else {
        format!("{:+} to its rolls, up from {:+}", bonus(after), bonus(now))
    };
    LevelUpOption {
        id: ability_id(ability),
        name: format!("{ability:?}"),
        summary: Some(format!(
            "{} {now} now, {after} after: {rolls}.",
            ability_line(ability)
        )),
    }
}

/// The registry id of the feat a level-up lists under `option`.
pub fn feat_of(option: &str) -> Option<String> {
    FeatsRegistry::keys()
        .map(|feat| ChoiceItem::Feat(feat.clone()))
        .find(|item| choice_option(item).id == option)
        .map(|item| item.to_string())
}

/// The line a level-up page tells an option by.
pub(super) fn line(item: &ChoiceItem) -> Option<String> {
    choice_option(item).summary
}

/// A core choice option on the wire: the id's last part, its name, and a spell's summary.
fn choice_option(item: &ChoiceItem) -> LevelUpOption {
    let full = item.to_string();
    let last = full.rsplit(['.', ':']).next().unwrap_or(&full);
    let named = |id: String| (id.clone(), names::title(&id.replace('_', " ")));
    let (id, name) = match item {
        // Magic Initiate is one feat per spell list: its last part alone would read "Cleric"
        ChoiceItem::Feat(_) if full.contains(".magic_initiate.") => {
            named(format!("magic_initiate_{last}"))
        }
        ChoiceItem::Feat(_) => {
            gifts::for_a_cantrip(&full).unwrap_or_else(|| named(last.to_owned()))
        }
        _ => named(last.to_owned()),
    };
    let summary = match item {
        ChoiceItem::Spell(spell, _) => {
            SpellsRegistry::get(spell).and_then(|s| s.action().summary.clone())
        }
        ChoiceItem::Feat(_) if full.contains(".wild_shape.") => forms::line(last).map(String::from),
        ChoiceItem::Feat(feat) => FeatsRegistry::get(feat).map(|f| feat_line(&id, f.description())),
        ChoiceItem::Effect(_) => gifts::prey_line(last)
            .or_else(|| gifts::land_line(last))
            .map(String::from),
        _ => None,
    };
    LevelUpOption { id, name, summary }
}

/// A feat's rule as a line in a list. The feats most heroes are offered at level 4 have a line of
/// ours, since their rules run long; of any other long rule its first sentence stands.
fn feat_line(id: &str, rule: &str) -> String {
    const LINE: usize = 240;
    if let Some(line) = gifts::metamagic_line(id).or_else(|| gifts::invocation_line(id)) {
        return line.to_owned();
    }
    match id {
        IMPROVEMENT => {
            "Two points for your abilities: both to one, or one each to two. You say where each goes \
             next."
        }
        "alert" => {
            "You act sooner in a fight: your proficiency is added to the roll for who goes first."
        }
        "magic_initiate_cleric" => {
            "Two cantrips and one level 1 spell of a Cleric's. The spell is free once a day."
        }
        "magic_initiate_druid" => {
            "Two cantrips and one level 1 spell of a Druid's. The spell is free once a day."
        }
        "magic_initiate_wizard" => {
            "Two cantrips and one level 1 spell of a Wizard's. The spell is free once a day."
        }
        "archery" => "Your arrows and bolts fly truer: +2 to hit with a ranged weapon.",
        "defense" => "You are harder to hit in armor: +1 to your Armor Class.",
        "great_weapon_fighting" => {
            "Your weakest blows with a weapon held in both hands land harder: a 1 or 2 on a damage \
             die counts as a 3."
        }
        "two_weapon_fighting" => {
            "With a light weapon in each hand, the second blow lands as hard as the first."
        }
        "savage_attacker" => {
            "Once a turn, when your weapon hits, its damage is rolled twice and the better one counts."
        }
        "skilled" => "You learn three skills. You say which next.",
        _ => match rule.split_once(". ") {
            Some((first, _)) if rule.chars().count() > LINE => return format!("{first}."),
            _ => rule,
        },
    }
    .to_owned()
}

/// A skill option on the wire: its id as the contract spells it and the ability it uses.
fn skill_option(skill: Skill) -> LevelUpOption {
    let name = sheet::core_skill_word(skill);
    let ability = format!("{:?}", skill.ability());
    let article = if ability.starts_with(['A', 'E', 'I', 'O', 'U']) {
        "An"
    } else {
        "A"
    };
    LevelUpOption {
        id: name.to_lowercase().replace(' ', "_"),
        summary: Some(format!("{article} {ability} skill.")),
        name,
    }
}
