//! A creature's full sheet, read from the engine without rolling anything.
//!
//! Check bonuses come from core's own check templates after its pre-roll hooks (ability
//! modifier, proficiency, effects), so the sheet shows what the engine will add when it rolls.
//! Dice modifiers such as Bless are left out of a bonus: the sheet shows the flat part.

use std::collections::{BTreeMap, HashMap};

use super::{
    conditions,
    events::wire_life_state,
    names::{self, title},
    powers,
};
use nat20_api_contract::{
    Ability as WireAbility, AbilityLine, Attunement, DeathSaves, Experience, FeatureLine, Handle,
    HitDicePool, ItemCharges, ItemLine, ProficiencyLevel as WireProficiency, Recharge,
    ResourcePool, Sheet, SheetConcentration, Side, Skill as WireSkill, SkillLine, SpellLine,
    SpellSlots, SpellcastingLine, ToolLine,
};
use nat20_core::hecs::{Entity, World};
use nat20_core::uom;
use nat20_core::{
    components::{
        ability::{Ability, AbilityScoreMap},
        class::{CastingReadinessModel, ClassAndSubclass},
        d20::{D20Check, D20CheckDC},
        health::{hit_point_dice::HitPointDice, life_state::LifeState},
        id::ResourceId,
        id::{
            ActionId, ClassId, EntityIdentifier, FeatId, ItemId, SpeciesId, SpellId, SubspeciesId,
        },
        items::{
            equipment::slots::EquipmentSlot,
            inventory::{Inventory, ItemContainer},
        },
        level::CharacterLevels,
        modifier::{FlatModifiable, Modifiable, ModifierKind, ModifierSource},
        proficiency::ProficiencyLevel,
        resource::{RechargeRule, ResourceBudgetKind, ResourceMap},
        saving_throw::{SavingThrowKind, SavingThrowSet},
        skill::{Skill, SkillSet},
        species::CreatureType,
        spells::{
            spell::SpellFlag,
            spellbook::{GrantedSpellSource, Spellbook},
        },
    },
    engine::engine_state::EngineState,
    registry::registry::{
        ClassesRegistry, ItemsRegistry, ResourcesRegistry, SpeciesRegistry, SpellsRegistry,
        SubclassesRegistry, SubspeciesRegistry,
    },
    systems::{self, time::RestKind},
};

const METERS_PER_FOOT: f32 = 0.3048;

/// The sheet of `entity`, known on the wire as `handle`.
pub fn sheet(
    engine: &EngineState,
    entity: Entity,
    handle: &str,
    side: Side,
    handles: &HashMap<Entity, String>,
) -> Sheet {
    let world = &engine.world;
    let CharacterLines {
        xp,
        level,
        class,
        subclass,
    } = character_lines(world, entity);
    let species = species(world, entity);
    let proficiency_bonus =
        systems::helpers::level(world, entity).map_or(0, |level| level.proficiency_bonus());
    let abilities = ability_lines(engine, entity);
    let (skills, initiative_bonus) = skill_lines(engine, entity);

    let points = systems::helpers::get_component::<
        nat20_core::components::health::hit_points::HitPoints,
    >(world, entity);
    let (hp, hp_max, temp_hp) = (
        points.current(),
        points.max(),
        points.temp().map_or(0, |t| t.amount()),
    );
    drop(points);

    let (life_state, death_saves) = life(world, entity);

    let speed_m: f32 = systems::movement::speed(engine, entity)
        .total_speed()
        .get::<uom::si::length::meter>();

    // Ids name their class or species first (`fighter.second_wind`); display names drop it.
    let owners: Vec<&str> = class
        .iter()
        .map(String::as_str)
        .chain([species.as_str()])
        .collect();
    let (spell_slots, resources) = resources(engine, entity, &owners);
    let top_slot = spell_slots.last().map_or(0, |slots| slots.level);
    let features = features(engine, entity, &owners, top_slot);
    let (spellcasting, spells) = spellcasting(engine, entity);

    Sheet {
        handle: Handle(handle.to_owned()),
        name: engine
            .entity_name(&EntityIdentifier::from_world(world, entity))
            .as_str()
            .to_string(),
        side,
        level,
        class,
        subclass,
        species,
        form: conditions::form_of(engine, entity).map(|f| f.form),
        proficiency_bonus,
        abilities,
        skills,
        ac: systems::loadout::armor_class(engine, entity).total().max(0) as u32,
        speed_ft: (speed_m / METERS_PER_FOOT).round() as u32,
        initiative_bonus,
        passive_perception: systems::d20::passive_score(engine, entity, Skill::Perception).max(0)
            as u8,
        hp,
        hp_max,
        temp_hp,
        hit_dice: hit_dice(world, entity),
        spell_slots,
        spellcasting,
        spells,
        // The game knows whether a night has just ended (`Game::sheet`).
        can_change_spells: false,
        concentration: concentration(engine, entity),
        resources,
        conditions: conditions::conditions_of(engine, entity),
        condition_sources: conditions::sources_of(engine, entity, handles),
        effects: conditions::effects_of(engine, entity, handles)
            .into_iter()
            .map(|e| e.line)
            .collect(),
        exhaustion: systems::exhaustion::level(&engine.world, entity),
        life_state,
        death_saves,
        equipment: equipment(engine, entity),
        features,
        tools: tools(engine, entity),
        purse: super::game::purse(engine, entity),
        xp,
        revealed: super::revealed::to(engine, entity, handles),
    }
}

/// What a sheet says of a character's levels; all `None` for a creature without any.
#[derive(Default)]
struct CharacterLines {
    xp: Option<Experience>,
    level: Option<u8>,
    class: Option<String>,
    subclass: Option<String>,
}

fn character_lines(world: &World, entity: Entity) -> CharacterLines {
    let Ok(levels) = world.get::<&CharacterLevels>(entity) else {
        return CharacterLines::default();
    };
    // Characters in the demo have one class; the first class is the one listed.
    let first = levels.all_classes().iter().max_by_key(|(_, p)| p.level());
    CharacterLines {
        xp: Some(Experience {
            points: levels.experience(),
            next_level: levels.experience_for_next_level(),
            can_level_up: levels.can_level_up(),
        }),
        level: Some(levels.total_level()),
        class: first.map(|(id, _)| class_word(id)),
        subclass: first
            .and_then(|(_, p)| p.subclass())
            .map(|id| tail(id.id(), "subclass.")),
    }
}

/// A character's species, or a monster's creature type.
fn species(world: &World, entity: Entity) -> String {
    match world.get::<&SpeciesId>(entity) {
        Ok(id) if !id.id().is_empty() => tail(id.id(), "species."),
        _ => world
            .get::<&CreatureType>(entity)
            .map(|t| t.to_string().to_lowercase())
            .unwrap_or_default(),
    }
}

fn ability_lines(engine: &EngineState, entity: Entity) -> Vec<AbilityLine> {
    let world = &engine.world;
    let scores = systems::helpers::get_component::<AbilityScoreMap>(world, entity);
    let saves = systems::helpers::get_component::<SavingThrowSet>(world, entity);
    ABILITIES
        .iter()
        .map(|&(ability, wire)| {
            let save = saves.get(&SavingThrowKind::Ability(ability));
            AbilityLine {
                ability: wire,
                score: scores.get(&ability).total().clamp(0, 30) as u8,
                modifier: scores.ability_modifier(&ability).total() as i8,
                save_bonus: bonus(engine, entity, save),
                save_proficient: save.proficiency().is_some(),
            }
        })
        .collect()
}

/// The skill lines, and the initiative bonus, which core keeps as a skill.
fn skill_lines(engine: &EngineState, entity: Entity) -> (Vec<SkillLine>, i8) {
    let skill_set = systems::helpers::get_component::<SkillSet>(&engine.world, entity);
    let skills = SKILLS
        .iter()
        .map(|&(skill, wire)| {
            let check = skill_set.get(&skill);
            SkillLine {
                skill: wire,
                bonus: bonus(engine, entity, check),
                proficiency: wire_proficiency(check.proficiency().map(|p| p.level())),
            }
        })
        .collect();
    let initiative = bonus(engine, entity, skill_set.get(&Skill::Initiative));
    (skills, initiative)
}

/// The life state, with the death saves an unconscious creature has made. A creature knocked out
/// lies at 1 Hit Point with core's life state unchanged.
pub(super) fn life(world: &World, entity: Entity) -> (nat20_api_contract::LifeState, DeathSaves) {
    let state = world.get::<&LifeState>(entity).ok();
    let (successes, failures) = match state.as_deref() {
        Some(LifeState::Unconscious(throws)) => (throws.successes(), throws.failures()),
        _ => (0, 0),
    };
    let life_state = match state.as_deref() {
        Some(LifeState::Normal) if systems::knock_out::is_knocked_out(world, entity) => {
            nat20_api_contract::LifeState::KnockedOut
        }
        Some(state) => wire_life_state(state),
        None => nat20_api_contract::LifeState::Dead,
    };
    (
        life_state,
        DeathSaves {
            successes,
            failures,
        },
    )
}

fn hit_dice(world: &World, entity: Entity) -> Vec<HitDicePool> {
    world
        .get::<&HitPointDice>(entity)
        .map(|dice| {
            dice.pools()
                .map(|(die, remaining, max)| HitDicePool {
                    die: die as u8,
                    remaining: remaining.into(),
                    max: max.into(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The flat bonus the engine adds to `check` when it rolls it for `entity`. Runs the same
/// pre-roll hooks as a roll does, on a copy, and rolls nothing.
pub(super) fn bonus(engine: &EngineState, entity: Entity, check: &D20Check) -> i8 {
    let mut check = check.clone();
    check.apply_pre_roll_hooks(engine, entity);
    check
        .modifiers()
        .values()
        .map(flat_part)
        .sum::<i32>()
        .clamp(i8::MIN.into(), i8::MAX.into()) as i8
}

fn flat_part(kind: &ModifierKind) -> i32 {
    match kind {
        ModifierKind::Flat(value) => *value,
        ModifierKind::Dice(_) => 0,
        ModifierKind::Composite(kinds) => kinds.iter().map(flat_part).sum(),
    }
}

/// Whether a resource is a pool of limited uses that comes back with a rest, such as Focus Points:
/// not the turn's economy, and not a count core keeps for itself (Extra Attack, the second strike
/// of a Flurry of Blows).
pub(super) fn is_pool(id: &ResourceId) -> bool {
    ResourcesRegistry::get(id)
        .is_some_and(|r| !matches!(r.recharge, RechargeRule::Turn | RechargeRule::Never))
}

/// Whether a resource is a count core keeps for itself and no rest brings back: how many kinds of
/// weapon a mastery covers, a change of them earned, the second strike of a Flurry of Blows. A thing
/// with one use for good is no such count: its uses are its owner's to know.
fn is_own_count(word: &str, recharge: Option<RechargeRule>) -> bool {
    recharge == Some(RechargeRule::Never) && !word.starts_with("item.")
}

/// Spell slots by level and limited-use features. Per-turn action economy (action, bonus
/// action, reaction, Extra Attack) is what `legal_actions` reports, so it is not listed; neither is
/// a count of core's own.
pub(super) fn resources(
    engine: &EngineState,
    entity: Entity,
    owners: &[&str],
) -> (Vec<SpellSlots>, Vec<ResourcePool>) {
    let Ok(map) = engine.world.get::<&ResourceMap>(entity) else {
        return (Vec::new(), Vec::new());
    };
    let mut slots: BTreeMap<u8, SpellSlots> = BTreeMap::new();
    let mut pools = BTreeMap::new();
    for (id, budget) in map.iter() {
        let definition = ResourcesRegistry::get(id);
        let recharge = definition.map(|r| r.recharge);
        if recharge == Some(RechargeRule::Turn) {
            continue;
        }
        match budget {
            // The only tiered resources are spell slots and a Warlock's Pact Magic slots.
            ResourceBudgetKind::Tiered(tiers) => {
                for (level, budget) in tiers {
                    let slot = slots.entry(*level).or_insert(SpellSlots {
                        level: *level,
                        remaining: 0,
                        max: 0,
                    });
                    slot.remaining += u32::from(budget.current_uses());
                    slot.max += u32::from(budget.max_uses_total());
                }
            }
            ResourceBudgetKind::Flat(budget) => {
                let word = tail(id.id(), "resource.");
                if is_own_count(&word, recharge) {
                    continue;
                }
                let name = display_name(&word, owners);
                pools.insert(
                    word.clone(),
                    ResourcePool {
                        id: word,
                        name,
                        remaining: budget.current_uses().into(),
                        max: budget.max_uses_total().into(),
                        recharge: match recharge {
                            Some(RechargeRule::Rest(RestKind::Short)) => Recharge::ShortRest,
                            Some(RechargeRule::Rest(RestKind::Long) | RechargeRule::Daily) => {
                                Recharge::LongRest
                            }
                            _ => Recharge::Never,
                        },
                        short_rest_regain: definition
                            .into_iter()
                            .flat_map(|r| &r.partial_recharge)
                            .filter(|p| p.on == RechargeRule::Rest(RestKind::Short))
                            .map(|p| u32::from(p.uses))
                            .max(),
                    },
                );
            }
        }
    }
    (slots.into_values().collect(), pools.into_values().collect())
}

/// Each class's Spellcasting line, then the spells it can cast or prepare: cantrips first,
/// then by level and name. A class that prepares from its entire list lists what is prepared.
/// The spell the creature concentrates on, from its spellbook's concentration tracker.
pub fn concentration(engine: &EngineState, entity: Entity) -> Option<SheetConcentration> {
    let book = engine.world.get::<&Spellbook>(entity).ok()?;
    let instance = book.concentration_tracker().instances().first()?;
    Some(SheetConcentration {
        spell: names::concentration_spell(instance),
    })
}

/// A spell's line on the sheet; `None` for one the registry doesn't have.
fn spell_line(id: &SpellId, prepared: bool) -> Option<SpellLine> {
    let spell = SpellsRegistry::get(id)?;
    let word = tail(id.id(), "spell.");
    Some(SpellLine {
        name: title(&word.replace('_', " ")),
        id: word,
        level: spell.base_level(),
        prepared,
        concentration: spell.has_flag(SpellFlag::Concentration),
        summary: powers::spell(id),
    })
}

pub(super) fn spellcasting(
    engine: &EngineState,
    entity: Entity,
) -> (Vec<SpellcastingLine>, Vec<SpellLine>) {
    let world = &engine.world;
    let (Ok(levels), Ok(book)) = (
        world.get::<&CharacterLevels>(entity),
        world.get::<&Spellbook>(entity),
    ) else {
        return (Vec::new(), Vec::new());
    };
    let scores = systems::helpers::get_component::<AbilityScoreMap>(world, entity);
    let mut lines = Vec::new();
    let mut spells = Vec::new();
    for (class_id, progress) in levels.all_classes() {
        let source = ClassAndSubclass {
            class: class_id.clone(),
            subclass: progress.subclass().cloned(),
        };
        let Some(rules) = ClassesRegistry::get(class_id)
            .and_then(|class| class.spellcasting_rules(&source.subclass).cloned())
        else {
            continue;
        };
        let Some(state) = book.class_state(&source) else {
            continue;
        };
        let ability = rules.spellcasting_ability;
        let save_dc = match book.class_saving_throw(
            world,
            entity,
            class_id,
            SavingThrowKind::Ability(ability),
        ) {
            D20CheckDC::SavingThrow { dc, .. } => dc.total(),
            _ => continue,
        };
        let mut attack = book.attack_roll_template().clone();
        attack.add_modifier(
            ModifierSource::Ability(ability),
            scores.ability_modifier(&ability).total(),
        );
        lines.push(SpellcastingLine {
            class: class_word(class_id),
            ability: ABILITIES
                .iter()
                .find(|(core, _)| *core == ability)
                .map(|(_, wire)| *wire)
                .expect("six abilities"),
            save_dc: save_dc.clamp(0, u8::MAX.into()) as u8,
            attack_bonus: bonus(engine, entity, &attack),
        });

        let selections = &state.selections;
        let prepared: Vec<_> = selections
            .cantrips
            .iter()
            .chain(&selections.always_prepared)
            .chain(selections.prepared_spells.iter())
            .collect();
        // A learned spell is castable for a class that casts what it knows (the Warlock), and
        // waits to be prepared for one that prepares from what it learned (the Wizard). A spell
        // listed twice keeps its first line, so a prepared one stays `true`.
        let learned_castable = rules.readiness_model == CastingReadinessModel::Known;
        for (id, is_prepared) in prepared.iter().map(|id| (*id, true)).chain(
            selections
                .learned_spells
                .iter()
                .map(|id| (id, learned_castable)),
        ) {
            let word = tail(id.id(), "spell.");
            if spells.iter().any(|s: &SpellLine| s.id == word) {
                continue;
            }
            spells.extend(spell_line(id, is_prepared));
        }
    }
    // What a feat or a species gives (Magic Initiate) is always ready. A spell also cast as a
    // class's keeps that line, now marked ready.
    for (source, granted) in book.granted_spells() {
        if !matches!(
            source,
            GrantedSpellSource::Feat(_) | GrantedSpellSource::Species(_)
        ) {
            continue;
        }
        for id in granted.spells.keys() {
            let word = tail(id.id(), "spell.");
            if let Some(known) = spells.iter_mut().find(|s| s.id == word) {
                known.prepared = true;
            } else if let Some(line) = spell_line(id, true) {
                spells.push(line);
            }
        }
    }
    spells.sort_by(|a, b| (a.level, &a.name).cmp(&(b.level, &b.name)));
    (lines, spells)
}

/// Equipped items in slot order, then carried items in the order they were picked up, with
/// duplicates counted.
fn equipment(engine: &EngineState, entity: Entity) -> Vec<ItemLine> {
    let world = &engine.world;
    let mut lines: Vec<ItemLine> = Vec::new();
    let loadout = systems::loadout::loadout(world, entity);
    for slot in SLOTS {
        if let Some(id) = loadout.item_in_slot(&slot) {
            lines.push(item_line(engine, entity, id, true));
        }
    }
    drop(loadout);
    if let Ok(inventory) = world.get::<&Inventory>(entity) {
        for id in inventory.items() {
            let word = tail(id.id(), "item.");
            match lines.iter_mut().find(|l| !l.equipped && l.id == word) {
                Some(line) => line.quantity += 1,
                None => lines.push(item_line(engine, entity, id, false)),
            }
        }
    }
    lines
}

fn item_line(engine: &EngineState, entity: Entity, id: &ItemId, equipped: bool) -> ItemLine {
    let word = tail(id.id(), "item.");
    let world = &engine.world;
    let attunement = systems::attunement::requires_attunement(id).then(|| {
        if systems::attunement::is_attuned(world, entity, id) {
            Attunement::Attuned
        } else if super::game::bonds::wishes_for(world, entity, id) {
            Attunement::Pending
        } else {
            Attunement::Needed
        }
    });
    let charges = systems::charges::definition(id).map(|definition| ItemCharges {
        left: systems::charges::left(engine, id).unwrap_or(0),
        max: definition.max,
    });
    ItemLine {
        name: ItemsRegistry::get(id)
            .map(|item| item.item().name.clone())
            .unwrap_or_else(|| title(&word.replace('_', " "))),
        id: word,
        quantity: 1,
        equipped,
        attunement,
        charges,
        mastery: powers::mastery(world, entity, id),
    }
}

/// The tools `entity` is proficient with, in id order.
fn tools(engine: &EngineState, entity: Entity) -> Vec<ToolLine> {
    let mut tools: Vec<ToolLine> = systems::tools::tool_proficiencies(&engine.world, entity)
        .iter()
        .map(|id| ToolLine {
            id: names::item_word(id),
            name: names::item_name(id),
        })
        .collect();
    tools.sort_by(|a, b| a.id.cmp(&b.id));
    tools
}

/// Feats, then the actions class levels and species grant (Second Wind, Tactical Mind), then
/// the lasting effects class levels, species and background grant, each once. `top_slot` is the
/// highest level of spell slot the creature has.
fn features(
    engine: &EngineState,
    entity: Entity,
    owners: &[&str],
    top_slot: u8,
) -> Vec<FeatureLine> {
    let world = &engine.world;
    let mut lines: Vec<FeatureLine> = Vec::new();
    if let Ok(feats) = world.get::<&Vec<FeatId>>(entity) {
        for id in feats.iter() {
            let word = tail(id.id(), "feat.");
            push_feature(&mut lines, word, owners, |word| powers::feat(word, id));
        }
    }
    for id in granted_actions(engine, entity) {
        let word = tail(id.id(), "action.");
        // Core grants a Sorcerer the trade of all nine slot levels at once.
        if slot_traded(&word).is_some_and(|level| level > top_slot) {
            continue;
        }
        push_feature(&mut lines, word, owners, |word| powers::action(word, &id));
    }
    let effects = systems::effects::effects(world, entity);
    let mut granted: Vec<String> = effects
        .effects
        .values()
        .filter(|e| e.parent.is_none())
        .filter(|e| {
            matches!(
                e.source,
                ModifierSource::Class(_)
                    | ModifierSource::Subclass(_)
                    | ModifierSource::Species(_)
                    | ModifierSource::Subspecies(_)
                    | ModifierSource::Background(_)
            )
        })
        .map(|e| tail(e.effect_id.id(), "effect."))
        .collect();
    granted.sort();
    for word in granted {
        push_feature(&mut lines, word, owners, powers::feature);
    }
    lines
}

/// Actions granted by class and subclass levels and by species, in level order. Generic actions
/// every creature has (attacks, Dash) are not features, and no registry grants them.
fn granted_actions(engine: &EngineState, entity: Entity) -> Vec<ActionId> {
    let world = &engine.world;
    let up_to = |by_level: &std::collections::HashMap<u8, Vec<ActionId>>, level: u8| {
        (1..=level)
            .filter_map(|l| by_level.get(&l))
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
    };
    let mut actions = Vec::new();
    let mut total = 0;
    if let Ok(levels) = world.get::<&CharacterLevels>(entity) {
        total = levels.total_level();
        let mut classes: Vec<_> = levels.all_classes().iter().collect();
        classes.sort_by_key(|(id, _)| id.id().to_string());
        for (class, progression) in classes {
            if let Some(class) = ClassesRegistry::get(class) {
                actions.extend(up_to(&class.base.actions_by_level, progression.level()));
            }
            if let Some(subclass) = progression.subclass().and_then(SubclassesRegistry::get) {
                actions.extend(up_to(&subclass.base.actions_by_level, progression.level()));
            }
        }
    }
    if let Ok(species) = world.get::<&SpeciesId>(entity)
        && let Some(species) = SpeciesRegistry::get(&species)
    {
        actions.extend(up_to(&species.base.actions_by_level, total));
    }
    if let Ok(subspecies) = world.get::<&Option<SubspeciesId>>(entity)
        && let Some(subspecies) = subspecies.as_ref().and_then(SubspeciesRegistry::get)
    {
        actions.extend(up_to(&subspecies.base.actions_by_level, total));
    }
    actions
}

/// The level of the spell slot a Sorcerer trades for Sorcery Points by this feature.
fn slot_traded(word: &str) -> Option<u8> {
    word.strip_prefix("sorcerer.convert_spell_slot_")?
        .parse()
        .ok()
}

/// Adds a feature once, with what it does as `summary` tells it by the feature's id.
fn push_feature(
    lines: &mut Vec<FeatureLine>,
    word: String,
    owners: &[&str],
    summary: impl FnOnce(&str) -> Option<String>,
) {
    if lines.iter().any(|l| l.id == word) {
        return;
    }
    let name = display_name(&word, owners);
    lines.push(FeatureLine {
        summary: summary(&word),
        id: word,
        name,
    });
}

/// `fighting_style.defense` reads `Fighting Style: Defense`; a leading class or species word
/// is dropped, so `fighter.second_wind` reads `Second Wind`.
fn display_name(word: &str, owners: &[&str]) -> String {
    let mut parts: Vec<&str> = word.split('.').collect();
    if parts.len() > 1 && owners.contains(&parts[0]) {
        parts.remove(0);
    }
    parts
        .iter()
        .map(|part| title(&part.replace('_', " ")))
        .collect::<Vec<_>>()
        .join(": ")
}

/// `class.fighter` becomes `fighter`.
fn class_word(id: &ClassId) -> String {
    tail(id.id(), "class.")
}

/// The id without its namespace prefix: `species.dragonborn` becomes `dragonborn`.
pub(super) fn tail(id: &str, prefix: &str) -> String {
    id.strip_prefix(prefix).unwrap_or(id).to_string()
}

/// The six abilities in sheet order.
/// The core ability behind a wire ability.
/// Whether `skill` is a check of `ability` (a ladder check needs the skill's own ability).
pub fn skill_fits(ability: WireAbility, skill: WireSkill) -> bool {
    core_ability(ability) == core_skill(skill).ability()
}

pub(super) fn core_ability(ability: WireAbility) -> Ability {
    ABILITIES
        .iter()
        .find(|(_, wire)| *wire == ability)
        .map(|(core, _)| *core)
        .expect("ABILITIES lists every wire ability")
}

/// The core skill behind a wire skill.
pub(super) fn core_skill(skill: WireSkill) -> Skill {
    SKILLS
        .iter()
        .find(|(_, wire)| *wire == skill)
        .map(|(core, _)| *core)
        .expect("SKILLS lists every wire skill")
}

/// A wire skill's name as the rules write it, e.g. `Sleight of Hand`.
pub(super) fn skill_word(skill: WireSkill) -> String {
    core_skill_word(core_skill(skill))
}

/// A core skill's name as the rules write it, e.g. `Sleight of Hand`.
pub(super) fn core_skill_word(skill: Skill) -> String {
    let mut out = String::new();
    for (i, c) in format!("{skill:?}").chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push(' ');
        }
        out.push(c);
    }
    out.replace(" Of ", " of ")
}

/// A wire ability's name as the rules write it, e.g. `Wisdom`.
pub(super) fn ability_word(ability: WireAbility) -> String {
    format!("{:?}", core_ability(ability))
}

const ABILITIES: [(Ability, WireAbility); 6] = [
    (Ability::Strength, WireAbility::Strength),
    (Ability::Dexterity, WireAbility::Dexterity),
    (Ability::Constitution, WireAbility::Constitution),
    (Ability::Intelligence, WireAbility::Intelligence),
    (Ability::Wisdom, WireAbility::Wisdom),
    (Ability::Charisma, WireAbility::Charisma),
];

/// The contract's eighteen skills, alphabetical. Initiative is a check in the core but not a
/// skill on the wire; the sheet shows it as `initiative_bonus`.
const SKILLS: [(Skill, WireSkill); 18] = [
    (Skill::Acrobatics, WireSkill::Acrobatics),
    (Skill::AnimalHandling, WireSkill::AnimalHandling),
    (Skill::Arcana, WireSkill::Arcana),
    (Skill::Athletics, WireSkill::Athletics),
    (Skill::Deception, WireSkill::Deception),
    (Skill::History, WireSkill::History),
    (Skill::Insight, WireSkill::Insight),
    (Skill::Intimidation, WireSkill::Intimidation),
    (Skill::Investigation, WireSkill::Investigation),
    (Skill::Medicine, WireSkill::Medicine),
    (Skill::Nature, WireSkill::Nature),
    (Skill::Perception, WireSkill::Perception),
    (Skill::Performance, WireSkill::Performance),
    (Skill::Persuasion, WireSkill::Persuasion),
    (Skill::Religion, WireSkill::Religion),
    (Skill::SleightOfHand, WireSkill::SleightOfHand),
    (Skill::Stealth, WireSkill::Stealth),
    (Skill::Survival, WireSkill::Survival),
];

/// Equipment slots in sheet order: armor, then weapons, then worn items.
pub(crate) const SLOTS: [EquipmentSlot; 12] = [
    EquipmentSlot::Armor,
    EquipmentSlot::MeleeMainHand,
    EquipmentSlot::MeleeOffHand,
    EquipmentSlot::RangedMainHand,
    EquipmentSlot::RangedOffHand,
    EquipmentSlot::Headwear,
    EquipmentSlot::Cloak,
    EquipmentSlot::Gloves,
    EquipmentSlot::Boots,
    EquipmentSlot::Amulet,
    EquipmentSlot::Ring1,
    EquipmentSlot::Ring2,
];

fn wire_proficiency(level: Option<&ProficiencyLevel>) -> WireProficiency {
    match level {
        None => WireProficiency::None,
        Some(ProficiencyLevel::Expertise) => WireProficiency::Expertise,
        // Half proficiency (Jack of All Trades) has no wire value; it adds half the bonus.
        _ => WireProficiency::Proficient,
    }
}

#[cfg(test)]
mod tests {
    use nat20_core::components::resource::RechargeRule;

    use super::is_own_count;

    #[test]
    fn a_count_of_cores_own_is_no_limited_use() {
        let never = Some(RechargeRule::Never);
        assert!(is_own_count("weapon_mastery", never));
        assert!(is_own_count("monk.flurry_strike", never));
        // One use for good is still a use.
        assert!(!is_own_count("item.family_scrapbook_page", never));
        assert!(!is_own_count("monk.focus_point", Some(RechargeRule::Daily)));
    }
}
