//! Pregenerated characters, read from `characters/<character>/build.json` and built through the
//! engine's normal level-up path (contract/protocol.md §2.2).

use std::collections::{HashMap, HashSet};

use nat20_api_contract::{EquipSlot, PregenFile, RosterCharacter, RosterChoice, Skill};
use nat20_core::hecs::Entity;
use nat20_core::{
    components::{
        ability::{Ability, AbilityScoreDistribution},
        exhaustion::{Exhaustion, Hunger},
        id::{
            BackgroundId, ClassId, DEFAULT_NAMESPACE, ItemId, NAMESPACE_SEPARATOR, Name, SpeciesId,
            SubspeciesId,
        },
        items::{equipment::slots::EquipmentSlot, inventory::Inventory, money::MonetaryValue},
        level::CharacterLevels,
        level_up::{ChoiceItem, ChoiceSpec, LevelUpPrompt},
        modifier::ModifierSource,
        resource::RechargeRule,
    },
    engine::engine_state::EngineState,
    entities::creature::Character,
    registry::registry::{ClassesRegistry, ItemsRegistry, rules},
    systems::{
        self,
        level_up::{LevelUpDecision, LevelUpPromptError, LevelUpSession},
    },
};

use super::{
    choices::{self, book},
    game::{bonds, goods},
    sheet::{core_ability, core_skill},
};

/// The ids of every build, sorted: the shipped characters' `characters/<character>/build.json`
/// ([`crate::paths::builds`]).
pub fn known() -> Vec<String> {
    let mut ids: Vec<String> = crate::paths::builds()
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

/// Reads and parses the build whose `id` is `id` ([`crate::paths::find_build`]). The message
/// names what is wrong, for a `bad_scene`.
pub fn read(id: &str) -> Result<PregenFile, String> {
    let plain = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !plain {
        return Err(format!(
            "There is no pregen {id}; known pregens: {}.",
            known().join(", ")
        ));
    }
    let path = crate::paths::find_build(id)?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Pregen {id}: {e}."))?;
    let file: PregenFile = serde_json::from_str(&text).map_err(|e| format!("Pregen {id}: {e}."))?;
    if file.id != id {
        return Err(format!(
            "Pregen {id}: {} does not read as a build with that id.",
            path.display()
        ));
    }
    Ok(file)
}

/// Spawns the character a pregen file describes, unplaced. On failure nothing is left behind.
pub fn spawn(engine: &mut EngineState, file: &PregenFile) -> Result<Entity, String> {
    let entity = nat20_core::entities::common::spawn_bundle(
        engine,
        Character::new(Name::new(file.name.clone())),
        None,
    );
    // An owner keeps core's random AI off the character (see `table_owner`)
    let owned = engine
        .world
        .insert_one(entity, super::table_owner())
        .map_err(|e| e.to_string());
    match owned.and_then(|()| build(engine, entity, file)) {
        Ok(()) => Ok(entity),
        Err(e) => {
            let _ = engine.despawn(entity);
            Err(format!("Pregen {}: {e}.", file.id))
        }
    }
}

/// Spawns a character the roster saved (API-45): its pregen at the pregen's level, the levels
/// it gained since with the answers it gave, its XP, gear, coins and Exhaustion, after one Long
/// Rest by the rule. On failure nothing is left behind.
pub fn spawn_saved(
    engine: &mut EngineState,
    file: &PregenFile,
    saved: &RosterCharacter,
) -> Result<Entity, String> {
    let who = &saved.handle.0;
    if saved.pregen != file.id {
        return Err(format!(
            "{who} is saved as pregen {}, not {}",
            saved.pregen, file.id
        ));
    }
    if saved.level < file.level || saved.level > 20 {
        return Err(format!(
            "{who} is saved at level {}, below the pregen's {} or above 20",
            saved.level, file.level
        ));
    }
    let mut kit = file.clone();
    kit.equipment = saved.equipment.clone();
    kit.money = "0 GP".to_owned();
    let entity = spawn(engine, &kit).map_err(|e| format!("{who}: {e}"))?;
    match grow(engine, entity, file, saved) {
        Ok(()) => Ok(entity),
        Err(e) => {
            let _ = engine.despawn(entity);
            Err(format!("{who}: {e}"))
        }
    }
}

/// What the character answered at `level`, by its roster. What went into a spellbook always has an
/// answer (rule S1): a roster of before the book fills it with what the character had ready, then
/// with what the file would, and a spell the file has since written already makes room for another.
fn saved_answer(
    file: &PregenFile,
    saved: &RosterCharacter,
    level: u8,
    offer: &choices::Offer,
) -> Result<Vec<String>, String> {
    let of = |level: u8, prompt: &str| {
        let made = |c: &&RosterChoice| c.level == level && c.prompt_id == prompt;
        saved.choices.iter().find(made).map(|c| c.picks.clone())
    };
    let made = of(level, &offer.id);
    if offer.asks_of_the_book() == Some(book::Asks::Write) {
        let readied = (level..=saved.level).filter_map(|l| of(l, book::SPELLS_CHOICE));
        let wishes = made
            .into_iter()
            .chain(readied)
            .flatten()
            .chain(book::readied_from(file, level));
        return Ok(book::fill(&offer.ids(), offer.picks, wishes));
    }
    // A roster of before API-100 was never asked: every spell stayed.
    made.or_else(|| choices::keeps_all(offer)).ok_or_else(|| {
        format!(
            "level {level} asks {} and the roster has no answer",
            offer.id
        )
    })
}

/// Makes the changes of ready spells the character made in the mornings of `level`, each trade in
/// its order (API-111): the next level's choices were asked with these spells ready.
fn mornings(
    engine: &mut EngineState,
    entity: Entity,
    saved: &RosterCharacter,
    level: u8,
) -> Result<(), String> {
    let made = |c: &&RosterChoice| {
        c.level == level && choices::swaps::MORNING.contains(&c.prompt_id.as_str())
    };
    for trade in saved.choices.iter().filter(made) {
        let refused = || {
            format!(
                "level {level}: {} can't be traded",
                trade.picks.join(" for ")
            )
        };
        let mut session =
            LevelUpSession::after_a_long_rest(&engine.world, entity).ok_or_else(refused)?;
        let (prompt, decision) = session
            .pending_prompts()
            .iter()
            .find_map(|p| Some((p.clone(), choices::swaps::trade(p, &trade.picks)?)))
            .ok_or_else(refused)?;
        session
            .advance(engine, &decision)
            .map_err(|e| refusal(&prompt, level, e))?;
    }
    Ok(())
}

fn grow(
    engine: &mut EngineState,
    entity: Entity,
    file: &PregenFile,
    saved: &RosterCharacter,
) -> Result<(), String> {
    mornings(engine, entity, saved, file.level)?;
    for level in file.level + 1..=saved.level {
        let mut session = LevelUpSession::new(&engine.world, entity);
        let mut steps = choices::Steps::default();
        while let Some(prompt) = choices::next(&session).cloned() {
            let decision = match choices::automatic(&engine.world, entity, &prompt) {
                Ok(Some(decision)) => decision,
                Ok(None) => {
                    let offer = choices::offer(&engine.world, entity, &prompt, &steps);
                    let made = saved_answer(file, saved, level, &offer)?;
                    let chosen = choices::pick(&offer, &made).ok_or_else(|| {
                        format!(
                            "level {level}: {} are not {} options of {}",
                            made.join(", "),
                            offer.picks,
                            offer.id
                        )
                    })?;
                    match choices::decision(&prompt, &offer, &chosen, &mut steps) {
                        Some(decision) => decision,
                        // The prompt's next step is asked.
                        None => continue,
                    }
                }
                Err(why) => return Err(format!("level {level}: {why}")),
            };
            session
                .advance(engine, &decision)
                .map_err(|e| refusal(&prompt, level, e))?;
        }
        mornings(engine, entity, saved, level)?;
    }
    if let Ok(mut levels) = engine.world.get::<&mut CharacterLevels>(entity) {
        let have = levels.experience();
        levels.add_experience(saved.xp.saturating_sub(have));
    }
    systems::inventory::add_money(&mut engine.world, entity, goods::monetary(&saved.purse));
    // Before the rest, so that what an attuned item gives counts in what the rest gives back.
    bonds::restore_attunements(engine, entity, &saved.attuned)?;
    // The next session starts after a Long Rest (design S2 §4): full Hit Points, uses back,
    // and one Exhaustion level gone unless malnutrition holds it.
    let _ = systems::health::heal_full(&mut engine.world, entity);
    systems::resources::recharge(&mut engine.world, entity, &RechargeRule::Daily);
    systems::exhaustion::restore(
        engine,
        entity,
        Exhaustion {
            level: saved.exhaustion,
            from_malnutrition: saved.malnutrition,
        },
        Hunger {
            days_without_food: saved.days_without_food,
        },
    );
    systems::exhaustion::reduce_after_long_rest(engine, entity);
    Ok(())
}

/// A saved item id, if there is such an item.
pub(super) fn known_item(item: &str) -> Result<ItemId, String> {
    let id: ItemId = parse(renamed_item(item))?;
    match ItemsRegistry::get(&id) {
        Some(_) => Ok(id),
        None => Err(format!("there is no item {item}")),
    }
}

fn build(engine: &mut EngineState, entity: Entity, file: &PregenFile) -> Result<(), String> {
    if !(1..=20).contains(&file.level) {
        return Err(format!("level {} is outside 1 to 20", file.level));
    }
    let answers = Answers::new(file)?;
    let mut used = Used {
        choices: vec![false; file.choices.len()],
        skill_choices: vec![false; file.skill_choices.len()],
    };
    for level in 1..=file.level {
        let mut session = LevelUpSession::new(&engine.world, entity);
        while let Some(prompt) = session.pending_prompts().first().cloned() {
            let decision = answers.decide(&prompt, &mut used, level)?;
            session
                .advance(engine, &decision)
                .map_err(|e| refusal(&prompt, level, e))?;
        }
    }
    if let Some(i) = used.choices.iter().position(|u| !u) {
        return Err(format!(
            "choice {} answers no prompt core asked",
            file.choices[i].prompt_id
        ));
    }
    if let Some(i) = used.skill_choices.iter().position(|u| !u) {
        return Err(format!(
            "skill choice for {} answers no prompt core asked",
            file.skill_choices[i].source
        ));
    }

    outfit(engine, entity, file)?;

    // A character built to a level starts with that level's XP (SRD 5.2.1), as core's own
    // `CharacterTemplate` does; levelling up in core no longer adds it.
    let start = rules()
        .experience_per_level
        .get(&file.level)
        .copied()
        .unwrap_or(0);
    if let Ok(mut levels) = engine.world.get::<&mut CharacterLevels>(entity) {
        let have = levels.experience();
        levels.add_experience(start.saturating_sub(have));
    }

    let _ = systems::health::heal_full(&mut engine.world, entity);
    systems::resources::recharge(&mut engine.world, entity, &RechargeRule::Daily);
    Ok(())
}

/// Which of the file's `choices` and `skill_choices` have answered a prompt.
struct Used {
    choices: Vec<bool>,
    skill_choices: Vec<bool>,
}

/// The file's answers, parsed into core's types.
struct Answers<'a> {
    file: &'a PregenFile,
    species: String,
    subspecies: Option<String>,
    background: String,
    class: String,
    abilities: AbilityScoreDistribution,
}

impl<'a> Answers<'a> {
    fn new(file: &'a PregenFile) -> Result<Self, String> {
        let scores = &file.ability_scores;
        Ok(Self {
            file,
            species: parse::<SpeciesId>(&file.species)?.to_string(),
            subspecies: file
                .subspecies
                .as_deref()
                .map(parse::<SubspeciesId>)
                .transpose()?
                .map(|id| id.to_string()),
            background: parse::<BackgroundId>(&file.background)?.to_string(),
            class: parse::<ClassId>(&file.class)?.to_string(),
            abilities: AbilityScoreDistribution {
                scores: HashMap::from([
                    (Ability::Strength, scores.strength),
                    (Ability::Dexterity, scores.dexterity),
                    (Ability::Constitution, scores.constitution),
                    (Ability::Intelligence, scores.intelligence),
                    (Ability::Wisdom, scores.wisdom),
                    (Ability::Charisma, scores.charisma),
                ]),
                plus_2_bonus: core_ability(scores.plus_2),
                plus_1_bonus: core_ability(scores.plus_1),
            },
        })
    }

    /// The decision answering `prompt`, or why the file has none.
    fn decide(
        &self,
        prompt: &LevelUpPrompt,
        used: &mut Used,
        level: u8,
    ) -> Result<LevelUpDecision, String> {
        match prompt {
            LevelUpPrompt::Choice(spec) => self.choose(spec, used, level),
            LevelUpPrompt::AbilityScores(_, _) => {
                Ok(LevelUpDecision::AbilityScores(self.abilities.clone()))
            }
            LevelUpPrompt::SkillProficiency {
                source, expertise, ..
            } => {
                let skills = match source {
                    // The class's own Expertise (Rogue, Bard) is not its skill proficiencies.
                    ModifierSource::Class(_) if !expertise => &self.file.skills,
                    _ => self.skills_from(source, used, level)?,
                };
                Ok(LevelUpDecision::SkillProficiency(
                    skills
                        .iter()
                        .map(|s| core_skill(*s))
                        .collect::<HashSet<_>>(),
                ))
            }
            // A swap is the player's to make; a file already names the spells it wants.
            LevelUpPrompt::ReplaceSpells { .. } => {
                Ok(LevelUpDecision::ReplaceSpells { spells: Vec::new() })
            }
            // So is a feat's: a file names the feat it wants at the level that gives it.
            LevelUpPrompt::ReplaceFeat { choice, .. } => Ok(choices::keep_feat(choice)),
            LevelUpPrompt::AbilityScoreImprovement { .. } => Err(format!(
                "core asks for an Ability Score Improvement at level {level}, which pregen files \
                 cannot answer yet"
            )),
        }
    }

    /// The file's pick for one of core's choices. A tool the file leaves open is the first one
    /// offered, and starting equipment is always the gold.
    fn choose(
        &self,
        spec: &ChoiceSpec,
        used: &mut Used,
        level: u8,
    ) -> Result<LevelUpDecision, String> {
        let picks: Vec<String> = match spec.id.as_str() {
            "choice.species" => vec![self.species.clone()],
            "choice.subspecies" => vec![self.subspecies.clone().ok_or_else(|| {
                format!("core asks for a subspecies at level {level}; set `subspecies`")
            })?],
            "choice.background" => vec![self.background.clone()],
            "choice.class" => vec![self.class.clone()],
            _ if is_equipment(spec) => return gold_option(spec),
            id => match self.unused_choice(id, used) {
                Some(i) => {
                    used.choices[i] = true;
                    let picks = &self.file.choices[i].picks;
                    picks.iter().map(|p| normalize(p)).collect()
                }
                None if is_tool(spec) => return first_tool(spec),
                None if book::asks(id, &spec.options) == Some(book::Asks::Write) => {
                    self.written(spec)
                }
                None => {
                    return Err(format!(
                        "core asks {id} ({}) at level {level} and the file has no answer",
                        spec.label
                    ));
                }
            },
        };
        let selected = picks
            .iter()
            .map(|pick| {
                spec.options
                    .iter()
                    .find(|o| option_id(o).as_deref() == Some(pick.as_str()))
                    .cloned()
                    .ok_or_else(|| format!("{pick} is not one of the options of {}", spec.id))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(LevelUpDecision::from_choice(spec.id.clone(), selected))
    }

    /// What goes into the spellbook of a hero whose file doesn't say (rule S1): the spells it has
    /// ready, then the ones it recommends for a later level, then the first of the list.
    fn written(&self, spec: &ChoiceSpec) -> Vec<String> {
        let options: Vec<String> = spec.options.iter().filter_map(option_id).collect();
        let ready = self.file.choices.iter();
        let ready = ready.filter(|c| c.prompt_id == book::SPELLS_CHOICE);
        let wishes = ready
            .flat_map(|c| c.picks.clone())
            .chain(book::readied_from(self.file, 1));
        book::fill(&options, spec.picks, wishes)
    }

    /// The first of the file's answers to core's choice `id` that no earlier prompt took.
    fn unused_choice(&self, id: &str, used: &Used) -> Option<usize> {
        self.file
            .choices
            .iter()
            .enumerate()
            .position(|(i, c)| !used.choices[i] && c.prompt_id == id)
    }

    /// The skills the file picks where `source` (a feat, a species) asks for some.
    fn skills_from(
        &self,
        source: &ModifierSource,
        used: &mut Used,
        level: u8,
    ) -> Result<&[nat20_api_contract::Skill], String> {
        let asker = source_id(source);
        let i = self
            .file
            .skill_choices
            .iter()
            .enumerate()
            .position(|(i, c)| !used.skill_choices[i] && Some(normalize(&c.source)) == asker)
            .ok_or_else(|| {
                format!(
                    "core asks for skills from {} at level {level} and \
                     `skill_choices` has no answer",
                    asker.unwrap_or_else(|| source.to_string())
                )
            })?;
        used.skill_choices[i] = true;
        Ok(&self.file.skill_choices[i].skills)
    }
}

/// Starting equipment comes from the file's `equipment`, so a kit prompt takes its gold option.
fn is_equipment(spec: &ChoiceSpec) -> bool {
    spec.options
        .iter()
        .all(|o| matches!(o, ChoiceItem::Equipment { .. }))
}

/// A tool proficiency to choose, e.g. the Soldier's one kind of Gaming Set.
fn is_tool(spec: &ChoiceSpec) -> bool {
    spec.options
        .iter()
        .all(|o| matches!(o, ChoiceItem::ToolProficiency(_)))
}

/// A file that names no tool for a tool prompt takes its first option, as a kit prompt
/// takes its gold: until the hero files name their own (Things, CHR-30), no check
/// uses a tool, so the pick changes nothing at the table.
fn first_tool(spec: &ChoiceSpec) -> Result<LevelUpDecision, String> {
    spec.options
        .first()
        .map(|o| LevelUpDecision::single_choice_with_id(spec.id.clone(), o.clone()))
        .ok_or_else(|| format!("{} offers no tool", spec.id))
}

fn gold_option(spec: &ChoiceSpec) -> Result<LevelUpDecision, String> {
    spec.options
        .iter()
        .find(|o| matches!(o, ChoiceItem::Equipment { items, .. } if items.is_empty()))
        .map(|o| LevelUpDecision::single_choice_with_id(spec.id.clone(), o.clone()))
        .ok_or_else(|| format!("{} has no gold option to take", spec.id))
}

/// The registry id a choice option stands for; `None` for an equipment kit.
fn option_id(item: &ChoiceItem) -> Option<String> {
    Some(match item {
        ChoiceItem::Action(id) => id.to_string(),
        ChoiceItem::Spell(id, _) => id.to_string(),
        ChoiceItem::Background(id) => id.to_string(),
        ChoiceItem::Class(id) => id.to_string(),
        ChoiceItem::Subclass(id) => id.to_string(),
        ChoiceItem::Effect(id) => id.to_string(),
        ChoiceItem::Feat(id) => id.to_string(),
        ChoiceItem::Species(id) => id.to_string(),
        ChoiceItem::Subspecies(id) => id.to_string(),
        ChoiceItem::ToolProficiency(id) => id.to_string(),
        ChoiceItem::Equipment { .. } => return None,
    })
}

/// Whether `class` lists `skill` among the ones it trains; false for a class core has not.
pub fn trains_in(class: &str, skill: Skill) -> bool {
    super::use_registry_overlay();
    parse::<ClassId>(&normalize(class))
        .ok()
        .and_then(|id| ClassesRegistry::get(&id))
        .is_some_and(|class| class.base.skill_proficiencies.contains(&core_skill(skill)))
}

/// How many skills `class` doubles at `level` where `source` asks (the Rogue's and the Bard's
/// Expertise, the Ranger's Deft Explorer, the Wizard's Scholar); 0 when it asks for none.
pub fn expertise_picks(class: &str, level: u8, source: &str) -> usize {
    super::use_registry_overlay();
    let source = normalize(source);
    parse::<ClassId>(&normalize(class))
        .ok()
        .and_then(|id| ClassesRegistry::get(&id))
        .and_then(|class| class.base.prompts_by_level.get(&level).cloned())
        .into_iter()
        .flatten()
        .find_map(|prompt| match prompt {
            LevelUpPrompt::SkillProficiency {
                source: asker,
                choices,
                expertise: true,
                ..
            } if source_id(&asker).as_ref() == Some(&source) => Some(usize::from(choices)),
            _ => None,
        })
        .unwrap_or(0)
}

/// The registry id of what asks a prompt, for matching `skill_choices`.
fn source_id(source: &ModifierSource) -> Option<String> {
    Some(match source {
        ModifierSource::Class(id) => id.to_string(),
        ModifierSource::Species(id) => id.to_string(),
        ModifierSource::Subspecies(id) => id.to_string(),
        ModifierSource::Background(id) => id.to_string(),
        ModifierSource::Feat(id) | ModifierSource::FeatRepeatable(id, _) => id.to_string(),
        ModifierSource::Effect(id) => id.to_string(),
        _ => return None,
    })
}

/// A registry id with its namespace spelled out.
fn normalize(id: &str) -> String {
    if id.contains(NAMESPACE_SEPARATOR) {
        id.to_owned()
    } else {
        format!("{DEFAULT_NAMESPACE}{NAMESPACE_SEPARATOR}{id}")
    }
}

fn parse<T: std::str::FromStr>(id: &str) -> Result<T, String> {
    id.parse()
        .map_err(|_| format!("{id} is not a registry id of the right kind"))
}

fn refusal(prompt: &LevelUpPrompt, level: u8, error: LevelUpPromptError) -> String {
    let what = match prompt {
        LevelUpPrompt::Choice(spec) => spec.id.clone(),
        LevelUpPrompt::AbilityScores(_, _) => "ability_scores".into(),
        LevelUpPrompt::SkillProficiency { .. } => "skills".into(),
        LevelUpPrompt::AbilityScoreImprovement { .. } => "an Ability Score Improvement".into(),
        LevelUpPrompt::ReplaceSpells { .. } => "a spell replacement".into(),
        LevelUpPrompt::ReplaceFeat { choice, .. } => format!("a replacement in {choice}"),
    };
    let why = match error {
        LevelUpPromptError::InvalidDecision {
            message: Some(m), ..
        } => m,
        _ => "not an answer core allows".into(),
    };
    format!("core refuses the answer to {what} at level {level}: {why}")
}

/// An item id core has since renamed, mapped to its current id, so a roster saved before the
/// rename still loads (upstream renamed `item.chainmail` to `item.chain_mail`, CON-57).
fn renamed_item(item: &str) -> &str {
    match item {
        "nat20_core::item.chainmail" => "nat20_core::item.chain_mail",
        other => other,
    }
}

/// Gives the character the file's items, equipping those with a slot, and its coins.
fn outfit(engine: &mut EngineState, entity: Entity, file: &PregenFile) -> Result<(), String> {
    give(engine, entity, &file.equipment)?;
    let money: MonetaryValue = file
        .money
        .parse()
        .map_err(|_| format!("{} is not a coin amount such as 54 GP", file.money))?;
    let held = systems::helpers::get_component::<Inventory>(&engine.world, entity)
        .money()
        .clone();
    let _ = systems::inventory::remove_money(&mut engine.world, entity, held);
    systems::inventory::add_money(&mut engine.world, entity, money);
    // A slotless magic item works while carried.
    systems::attunement::sync_carried(engine, entity);
    Ok(())
}

/// Gives a creature the items of `equipment`, equipping those with a slot.
pub(super) fn give(
    engine: &mut EngineState,
    entity: Entity,
    equipment: &[nat20_api_contract::PregenItem],
) -> Result<(), String> {
    for line in equipment {
        let id: ItemId = parse(renamed_item(&line.item))?;
        if ItemsRegistry::get(&id).is_none() {
            return Err(format!("there is no item {}", line.item));
        }
        if line.quantity == 0 {
            return Err(format!("{} has quantity 0", line.item));
        }
        match line.equip {
            Some(slot) => {
                if line.quantity != 1 {
                    return Err(format!(
                        "{} is equipped, so its quantity must be 1",
                        line.item
                    ));
                }
                let displaced =
                    systems::loadout::equip_in_slot(engine, entity, &core_slot(slot), &id)
                        .map_err(|e| format!("{} cannot be equipped there: {e:?}", line.item))?;
                for item in displaced {
                    systems::inventory::add_item(&mut engine.world, entity, item);
                }
            }
            None => {
                for _ in 0..line.quantity {
                    systems::inventory::add_item(&mut engine.world, entity, id.clone());
                }
            }
        }
    }
    Ok(())
}

fn core_slot(slot: EquipSlot) -> EquipmentSlot {
    match slot {
        EquipSlot::Armor => EquipmentSlot::Armor,
        EquipSlot::MeleeMainHand => EquipmentSlot::MeleeMainHand,
        EquipSlot::MeleeOffHand => EquipmentSlot::MeleeOffHand,
        EquipSlot::RangedMainHand => EquipmentSlot::RangedMainHand,
        EquipSlot::RangedOffHand => EquipmentSlot::RangedOffHand,
        EquipSlot::Headwear => EquipmentSlot::Headwear,
        EquipSlot::Cloak => EquipmentSlot::Cloak,
        EquipSlot::Gloves => EquipmentSlot::Gloves,
        EquipSlot::Boots => EquipmentSlot::Boots,
        EquipSlot::Amulet => EquipmentSlot::Amulet,
        EquipSlot::Ring1 => EquipmentSlot::Ring1,
        EquipSlot::Ring2 => EquipmentSlot::Ring2,
    }
}

#[cfg(test)]
mod tests {
    use nat20_core::components::{
        health::hit_points::HitPoints,
        modifier::FlatModifiable,
        proficiency::ProficiencyLevel,
        skill::{Skill, SkillSet},
    };

    use super::*;
    use crate::adapter::game::load_geometry;

    fn engine() -> EngineState {
        EngineState::new(load_geometry(None))
    }

    fn bren() -> PregenFile {
        read("fighter_l2").expect("Bren's file reads")
    }

    /// Core leaves a creature with no owner to its own random AI, which would act for a
    /// character or a monster in a fight; the table owns everything it spawns
    #[test]
    fn core_ai_acts_for_nothing_the_table_spawns() {
        let mut engine = engine();
        let bren = spawn(&mut engine, &bren()).unwrap();
        let goblin = super::super::monster::spawn(&mut engine, "goblin_warrior").unwrap();
        for entity in [bren, goblin] {
            assert!(nat20_core::systems::control::controller(&engine, entity).is_some());
        }
    }

    /// Builds `file`, expecting a refusal that contains `needle` and leaves no entity behind.
    fn refused(file: PregenFile, needle: &str) {
        let mut engine = engine();
        let before = engine.world.len();
        let error = spawn(&mut engine, &file).expect_err("the pregen is refused");
        assert!(error.contains(needle), "{needle:?} not in {error:?}");
        assert_eq!(engine.world.len(), before, "{error}");
    }

    #[test]
    fn every_pregen_file_builds() {
        for id in known() {
            let file = read(&id).unwrap_or_else(|e| panic!("{e}"));
            spawn(&mut engine(), &file).unwrap_or_else(|e| panic!("{e}"));
        }
    }

    /// Armor Class and Hit Points of a built pregen.
    fn ac_and_hp(id: &str) -> (i32, u32) {
        let mut engine = engine();
        let entity = spawn(&mut engine, &read(id).unwrap()).unwrap();
        let ac = systems::loadout::armor_class(&engine, entity).total();
        let hp = systems::helpers::get_component::<HitPoints>(&engine.world, entity).current();
        (ac, hp)
    }

    #[test]
    fn the_pregens_have_the_specs_ac_and_hit_points() {
        // Milestone 4 spec §3: Chain Mail 16, Shield 2, Defense 1; 10+2, 6+2
        assert_eq!(ac_and_hp("fighter_l2"), (19, 20));
        // Unarmored Defense 10, Dex 1, Con 2; 12+2, 7+2
        assert_eq!(ac_and_hp("barbarian_l2"), (13, 23));
        // Chain Mail 16, Shield 2 (Protector's Heavy armour training); 8+2, 5+2
        assert_eq!(ac_and_hp("cleric_l2"), (18, 17));
        // No armour: 10, Dex 1; 6+2, 4+2
        assert_eq!(ac_and_hp("wizard_l2"), (11, 14));
    }

    #[test]
    fn skill_choices_answer_the_species_and_feat_prompts() {
        let mut engine = engine();
        let bren = spawn(&mut engine, &bren()).unwrap();
        let skills = systems::helpers::get_component::<SkillSet>(&engine.world, bren);
        for skill in [
            Skill::Insight,
            Skill::Medicine,
            Skill::Persuasion,
            Skill::Survival,
            Skill::Acrobatics,
            Skill::Athletics,
            Skill::Perception,
            Skill::Intimidation,
        ] {
            assert_eq!(
                skills.get(&skill).proficiency().map(|p| p.level()),
                Some(&ProficiencyLevel::Proficient),
                "{skill:?}"
            );
        }
        let inventory = systems::helpers::get_component::<Inventory>(&engine.world, bren);
        assert_eq!(inventory.money().to_string(), "54 GP");
    }

    #[test]
    fn skill_choices_are_checked() {
        let mut file = bren();
        file.skill_choices.remove(1);
        refused(
            file,
            "core asks for skills from nat20_core::feat.skilled at level 1 and `skill_choices` has no answer",
        );
        let mut file = bren();
        let mut extra = file.skill_choices[0].clone();
        extra.source = "feat.alert".into();
        file.skill_choices.push(extra);
        refused(file, "skill choice for feat.alert answers no prompt");
        let mut file = bren();
        file.skill_choices[0]
            .skills
            .push(nat20_api_contract::Skill::Arcana);
        refused(file, "core refuses the answer to skills at level 1");
    }

    #[test]
    fn unknown_keys_are_refused() {
        let mut value = serde_json::to_value(bren()).unwrap();
        value["armour_class"] = 19.into();
        let error = serde_json::from_value::<PregenFile>(value).unwrap_err();
        assert!(
            error.to_string().contains("unknown field `armour_class`"),
            "{error}"
        );
        let mut value = serde_json::to_value(bren()).unwrap();
        value["equipment"][0]["equipped"] = true.into();
        assert!(serde_json::from_value::<PregenFile>(value).is_err());
    }

    #[test]
    fn comments_are_allowed_on_the_file_and_its_sections() {
        let mut value = serde_json::to_value(bren()).unwrap();
        value["choices"][1]["_comment"] = "Defense: +1 AC in armour.".into();
        value["equipment"][0]["_comment"] = "Heavy armour.".into();
        let file: PregenFile = serde_json::from_value(value).unwrap();
        spawn(&mut engine(), &file).unwrap();
    }

    #[test]
    fn an_unanswered_prompt_is_refused() {
        let mut file = bren();
        file.choices.remove(1);
        refused(file, "core asks choice.fighting_style");
    }

    #[test]
    fn a_choice_no_prompt_asks_is_refused() {
        let mut file = bren();
        let mut extra = file.choices[0].clone();
        extra.prompt_id = "choice.divine_order".into();
        file.choices.push(extra);
        refused(file, "choice.divine_order answers no prompt");
    }

    #[test]
    fn a_pick_that_is_not_an_option_is_refused() {
        let mut file = bren();
        file.choices[1].picks = vec!["feat.fighting_style.dueling".into()];
        refused(
            file,
            "nat20_core::feat.fighting_style.dueling is not one of the options",
        );
        let mut file = bren();
        file.class = "nat20_core::class.toll_collector".into();
        refused(
            file,
            "class.toll_collector is not one of the options of choice.class",
        );
    }

    #[test]
    fn core_refusing_an_answer_names_the_prompt() {
        let mut file = bren();
        file.skills.push(nat20_api_contract::Skill::Insight);
        refused(file, "core refuses the answer to skills at level 1");
        let mut file = bren();
        file.ability_scores.strength = 18;
        refused(file, "core refuses the answer to ability_scores");
    }

    #[test]
    fn equipment_is_checked() {
        let mut file = bren();
        file.equipment[2].quantity = 0;
        refused(file, "quantity 0");
        let mut file = bren();
        file.equipment[0].quantity = 2;
        refused(file, "its quantity must be 1");
        let mut file = bren();
        file.equipment[2].item = "nat20_core::item.vorpal_sword".into();
        refused(file, "there is no item nat20_core::item.vorpal_sword");
        let mut file = bren();
        file.money = "a lot".into();
        refused(file, "not a coin amount");
        let mut file = bren();
        file.level = 0;
        refused(file, "outside 1 to 20");
    }

    #[test]
    fn a_displaced_item_stays_in_the_inventory() {
        let mut file = bren();
        file.equipment.push(nat20_api_contract::PregenItem {
            comment: None,
            item: "nat20_core::item.flail".into(),
            quantity: 1,
            equip: Some(EquipSlot::MeleeMainHand),
        });
        let mut engine = engine();
        let bren = spawn(&mut engine, &file).unwrap();
        let inventory = systems::helpers::get_component::<Inventory>(&engine.world, bren);
        assert!(
            inventory.items().iter().any(|i| i.id() == "item.longsword"),
            "{:?}",
            inventory.items()
        );
    }

    #[test]
    fn a_roster_saved_before_the_chain_mail_rename_still_loads() {
        let mut file = bren();
        let armor = file
            .equipment
            .iter_mut()
            .find(|line| line.item == "nat20_core::item.chain_mail")
            .unwrap();
        armor.item = "nat20_core::item.chainmail".into();
        let mut engine = engine();
        let bren = spawn(&mut engine, &file).unwrap();
        let loadout = systems::helpers::get_component::<
            nat20_core::components::items::equipment::loadout::Loadout,
        >(&engine.world, bren);
        let armor = loadout.item_in_slot(&EquipmentSlot::Armor);
        assert_eq!(
            armor.map(|id| id.to_string()),
            Some("nat20_core::item.chain_mail".into())
        );
    }

    /// The spells in the hero's book, and how many of them are ready.
    fn book_of(engine: &EngineState, entity: Entity) -> (Vec<String>, usize) {
        let (_, spells) = super::super::sheet::spellcasting(engine, entity);
        let book: Vec<_> = spells.into_iter().filter(|s| s.level > 0).collect();
        let ready = book.iter().filter(|s| s.prepared).count();
        (book.into_iter().map(|s| s.id).collect(), ready)
    }

    /// A Wizard at level 3 who answered `choices` there, on the pregen `file`.
    fn saved_wizard(file: &PregenFile, choices: serde_json::Value) -> RosterCharacter {
        serde_json::from_value(serde_json::json!({
            "handle": "ilsa", "pregen": file.id, "level": 3, "xp": 900, "choices": choices,
            "equipment": [], "purse": {"cp": 0, "sp": 0, "ep": 0, "gp": 0, "pp": 0},
            "exhaustion": 0, "malnutrition": 0, "days_without_food": 0
        }))
        .unwrap()
    }

    /// Rule S1 of the spellbook design: a hero of before the book, or of before their file changed,
    /// still loads, with the book full and what they had ready in it.
    #[test]
    fn a_wizard_of_before_the_book_loads_with_a_full_one() {
        let mut file = read("wizard_l2").unwrap();
        file.choices.retain(|c| c.prompt_id != book::BOOK_CHOICE);
        let mut game = engine();
        let ilsa = spawn(&mut game, &file).unwrap();
        let (book, ready) = book_of(&game, ilsa);
        assert_eq!((book.len(), ready), (8, 5), "{book:?}");

        let old = serde_json::json!([
            {"level": 3, "prompt_id": "choice.spells", "picks": ["misty_step"]}
        ]);
        let mut game = engine();
        let ilsa = spawn_saved(&mut game, &file, &saved_wizard(&file, old)).unwrap();
        let (book, ready) = book_of(&game, ilsa);
        assert_eq!((book.len(), ready), (12, 6), "{book:?}");
        assert!(book.contains(&"misty_step".to_owned()), "{book:?}");

        // The file writes Alarm at level 1 by itself, which this Wizard wrote at level 3.
        let written = serde_json::json!([
            {"level": 3, "prompt_id": "choice.spellbook", "picks": ["alarm", "misty_step"]},
            {"level": 3, "prompt_id": "choice.evocation_savant", "picks": ["shatter", "darkness"]},
            {"level": 3, "prompt_id": "choice.spells", "picks": ["shatter"]}
        ]);
        let mut game = engine();
        let ilsa = spawn_saved(&mut game, &file, &saved_wizard(&file, written)).unwrap();
        let (book, ready) = book_of(&game, ilsa);
        assert_eq!((book.len(), ready), (12, 6), "{book:?}");
        for spell in ["alarm", "misty_step", "shatter", "darkness"] {
            assert!(book.iter().any(|s| s == spell), "{spell} not in {book:?}");
        }
    }

    /// What a morning traded is replayed where it was made (API-111): the next level's choices were
    /// asked with those spells ready, and a trade the prompt never allowed is refused.
    #[test]
    fn a_mornings_trades_are_replayed_before_the_next_level() {
        let file = read("wizard_l2").unwrap();
        let choices = |new: &str| {
            serde_json::json!([
                {"level": 2, "prompt_id": "choice.morning_spells", "picks": ["burning_hands", new]},
                {"level": 3, "prompt_id": "choice.spellbook", "picks": ["misty_step", "sleep"]},
                {"level": 3, "prompt_id": "choice.evocation_savant", "picks": ["shatter", "darkness"]},
                {"level": 3, "prompt_id": "choice.spells", "picks": ["burning_hands"]},
                {"level": 3, "prompt_id": "choice.morning_spells", "picks": [new, "sleep"]}
            ])
        };
        let mut game = engine();
        let saved = saved_wizard(&file, choices("detect_magic"));
        let ilsa = spawn_saved(&mut game, &file, &saved).unwrap();
        let (_, spells) = super::super::sheet::spellcasting(&game, ilsa);
        let ready = |id: &str| spells.iter().any(|s| s.id == id && s.prepared);
        assert!(ready("burning_hands") && ready("sleep") && !ready("detect_magic"));

        let mut game = engine();
        let refused = spawn_saved(&mut game, &file, &saved_wizard(&file, choices("fly")));
        let why = refused.unwrap_err();
        assert!(
            why.contains("burning_hands for fly can't be traded"),
            "{why}"
        );
    }

    /// Pact Magic's slots are a resource of their own in core and spell slots on the wire (CON-112).
    #[test]
    fn a_warlocks_pact_slot_is_a_spell_slot_on_the_sheet() {
        let mut file = serde_json::to_value(bren()).unwrap();
        file["class"] = "nat20_core::class.warlock".into();
        file["species"] = "nat20_core::species.dwarf".into();
        file["background"] = "nat20_core::background.criminal".into();
        file["level"] = 1.into();
        file["ability_scores"] = serde_json::json!({
            "strength": 8, "dexterity": 14, "constitution": 13, "intelligence": 12, "wisdom": 10,
            "charisma": 15, "plus_2": "dexterity", "plus_1": "constitution"
        });
        file["skills"] = serde_json::json!(["arcana", "history"]);
        file["equipment"] = serde_json::json!([]);
        file["skill_choices"] = serde_json::json!([]);
        file["choices"] = serde_json::json!([
            {"prompt_id": "choice.cantrips",
             "picks": ["nat20_core::spell.eldritch_blast", "nat20_core::spell.minor_illusion"]},
            {"prompt_id": "choice.spells",
             "picks": ["nat20_core::spell.hex", "nat20_core::spell.charm_person"]},
            {"prompt_id": "choice.warlock.eldritch_invocations",
             "picks": ["nat20_core::feat.warlock.invocation.armor_of_shadows"]}
        ]);
        let mut engine = engine();
        let entity = spawn(&mut engine, &serde_json::from_value(file).unwrap()).unwrap();
        let (slots, pools) = super::super::sheet::resources(&engine, entity, &[]);
        let slots: Vec<_> = slots
            .iter()
            .map(|s| (s.level, s.remaining, s.max))
            .collect();
        assert_eq!(slots, [(1, 1, 1)]);
        assert!(pools.iter().all(|p| !p.id.contains("slot")));
    }

    #[test]
    fn a_missing_pregen_names_the_known_ones() {
        let error = read("wizard_l9").unwrap_err();
        assert!(
            error.contains(
                "known pregens: barbarian_l2, cleric_l2, fighter_l2, paladin_l2, wizard_l2"
            ),
            "{error}"
        );
        assert!(read("../fighter_l2").is_err());
    }
}
