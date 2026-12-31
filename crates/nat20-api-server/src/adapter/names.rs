//! How engine ids read on the wire: option ids, display names, damage types.

use nat20_api_contract::{DamageType as WireDamage, OptionItem, OptionSpell};
use nat20_core::hecs::Entity;
use nat20_core::{
    components::{
        actions::action::{ActionAttackKind, ActionContext},
        damage::DamageType,
        id::{ActionId, ActionVariantId, EffectId, ItemId},
        items::{equipment::slots::EquipmentSlot, inventory::ItemContainer},
        spells::{concentration::ConcentrationInstance, spell::SpellFlag},
    },
    engine::{action_prompt::ActionData, engine_state::EngineState},
    registry::registry::{ActionsRegistry, ItemsRegistry, SpellsRegistry},
    systems,
};

/// The option id stem for an engine action: `nat20_core::action.fighter.second_wind` becomes
/// `fighter/second_wind`.
pub fn option_stem(id: &ActionId) -> String {
    let id = id.id();
    let tail = id.strip_prefix("action.").unwrap_or(id);
    tail.strip_prefix(COMPELLED)
        .unwrap_or(tail)
        .replace('.', "/")
}

/// The folder of what only a compelling effect gives (protocol §4.22): `resist`, `drop` and
/// `grovel` go by their own word.
const COMPELLED: &str = "compelled.";

/// The wire id of an action variant: `nat20_core::variant.help.sleight_of_hand` becomes
/// `help/sleight_of_hand`.
pub fn variant_stem(id: &ActionVariantId) -> String {
    let id = id.id();
    id.strip_prefix("variant.").unwrap_or(id).replace('.', "/")
}

/// A variant's display name from its last word: `help/sleight_of_hand` becomes
/// `Sleight of Hand`. Lay On Hands' amounts say what they do instead: `One` and `Poisoned` alone
/// don't.
pub fn variant_name(id: &ActionVariantId) -> String {
    let id = id.id();
    match id {
        "variant.lay_on_hands.one" => return "1 Hit Point".into(),
        "variant.lay_on_hands.five" => return "5 Hit Points".into(),
        "variant.lay_on_hands.full" => return "As much as it needs, while the pool lasts".into(),
        "variant.lay_on_hands.poisoned" => return "Cure poison".into(),
        _ => {}
    }
    let last = id.rsplit('.').next().unwrap_or(id);
    title(&last.replace('_', " ")).replace(" Of ", " of ")
}

/// A spell cast as one of its variants: `Command` as `nat20_core::variant.command.flee` becomes
/// `Command: Flee`.
pub fn spell_variant_name(spell: &str, variant: &ActionVariantId) -> String {
    format!("{spell}: {}", variant_name(variant))
}

/// The action's words: `nat20_core::action.melee_attack` becomes `melee attack`, and an
/// item's or a monster's own action loses its folder: `nat20_core::action.item.snare_missile`
/// becomes `snare missile`, `nat20_core::action.monster.nimble_escape` `nimble escape`.
pub fn action_words(id: &ActionId) -> String {
    let id = id.id();
    let tail = id.strip_prefix("action.").unwrap_or(id);
    let tail = ["item.", "monster.", COMPELLED]
        .iter()
        .find_map(|folder| tail.strip_prefix(folder))
        .unwrap_or(tail);
    tail.replace(['.', '_'], " ")
}

/// The weapon an attack context uses, as an id word, e.g. `longsword`.
pub fn weapon_of(engine: &EngineState, entity: Entity, context: &ActionContext) -> Option<String> {
    context.attack.as_ref()?;
    let slot = context.equipped_slot()?;
    weapon_name(engine, entity, slot)
}

fn weapon_name(engine: &EngineState, entity: Entity, slot: &EquipmentSlot) -> Option<String> {
    let loadout = systems::loadout::loadout(&engine.world, entity);
    let id = loadout.item_in_slot(slot)?;
    Some(id.id().strip_prefix("item.").unwrap_or(id.id()).to_string())
}

/// The option id and display name for an action with an optional weapon, without the
/// duplicate suffix `legal_actions` adds when two contexts would share an id.
pub fn option_id_and_name(action_id: &ActionId, weapon: Option<&str>) -> (String, String) {
    let stem = option_stem(action_id);
    match weapon {
        Some(weapon) => (
            format!("{stem}/{weapon}"),
            format!("{} attack", title(&weapon.replace('_', " "))),
        ),
        None => (stem, title(&action_words(action_id))),
    }
}

/// The option id and display name of an action taken in `context`: a spell is
/// `cast/<spell>/<slot level>` (a cantrip `cast/<spell>`) named after the spell, and after the
/// weapon it is cast with, if any ("True Strike (Longsword)"), and its cast as a Ritual is
/// `cast/<spell>/<level>/ritual` ("Unseen Servant (Ritual)"); an item used
/// from the pack or worn (a potion, the Periapt of Health) is `use/<item>` named after the item,
/// except a deed done with it (`DEEDS`), `item/<deed>` named after the deed; anything else is
/// [`option_id_and_name`] with the weapon the context uses, and an action made with an attack that is more than the attack (Reckless
/// Attack, an Opportunity Attack) is named after itself and what it attacks with, e.g.
/// "Barbarian Reckless Attack (Greataxe)" or "Barbarian Reckless Attack (Unarmed)".
pub fn option_for(
    engine: &EngineState,
    entity: Entity,
    action_id: &ActionId,
    context: &ActionContext,
) -> (String, String) {
    if let Some(item) = context.carried_item().or(context.worn_item()) {
        let stem = option_stem(action_id);
        if let Some(deed) = stem.strip_prefix("item/").filter(|d| DEEDS.contains(d)) {
            let name = title(&deed.replace('_', " "));
            return (stem, name);
        }
        return (format!("use/{}", item_word(item)), item_name(item));
    }
    match &context.spell {
        Some(spell) => {
            let id = spell.id.id();
            let word = id.strip_prefix("spell.").unwrap_or(id);
            let mut name = title(&word.replace('_', " "));
            // A spell cast with a weapon (True Strike) is offered once for each in hand
            if let Some(weapon) = weapon_of(engine, entity, context) {
                name = format!("{name} ({})", title(&weapon.replace('_', " ")));
            }
            match spell.level {
                level if spell.ritual => (
                    format!("cast/{word}/{level}/ritual"),
                    format!("{name} (Ritual)"),
                ),
                0 => (format!("cast/{word}"), name),
                level => (format!("cast/{word}/{level}"), name),
            }
        }
        None => {
            let weapon = weapon_of(engine, entity, context);
            let (option_id, name) = option_id_and_name(action_id, weapon.as_deref());
            match context.attack.as_ref() {
                // Anything else made with an attack keeps its own name and says what it attacks
                // with, so Reckless Attack with a greataxe doesn't read like a plain "Greataxe
                // attack", and its Unarmed Strike doesn't read like the greataxe swing.
                // The second form of a Push weapon's attack, beside the plain one.
                Some(_) if PUSH_ATTACKS.contains(&option_stem(action_id).as_str()) => {
                    (option_id, format!("{name} with a push"))
                }
                // Cleave's second hit, which the engine makes by itself.
                Some(_) if option_stem(action_id) == "cleave" => {
                    let weapon = name.strip_suffix(" attack").unwrap_or(&name);
                    (option_id, format!("{weapon} follow-through"))
                }
                Some(attack) if !PLAIN_ATTACKS.contains(&option_stem(action_id).as_str()) => {
                    let with = match (&weapon, &attack.kind) {
                        (Some(weapon), _) => title(&weapon.replace('_', " ")),
                        (None, ActionAttackKind::Unarmed) => "Unarmed".to_string(),
                        (None, _) => return (option_id, name),
                    };
                    (
                        option_id,
                        format!("{} ({with})", title(&action_words(action_id))),
                    )
                }
                _ => (option_id, name),
            }
        }
    }
}

/// What is done to a creature with a thing from the pack that has another use, or none of its
/// own: the thing's name would not say which ("Torch" lights it, "Rope" ties up or binds).
const DEEDS: [&str; 6] = [
    "bind_with_manacles",
    "bind_with_rope",
    "put_out_fire",
    "strike_with_torch",
    "tie_up_with_manacles",
    "tie_up_with_rope",
];

/// The actions that are nothing but an attack: their options are named after the weapon
/// ("Longsword attack") or "Unarmed Attack".
const PLAIN_ATTACKS: [&str; 3] = ["melee_attack", "ranged_attack", "unarmed_attack"];

/// The attacks with a Push weapon that shove whoever they hit ("Warhammer attack with a push").
const PUSH_ATTACKS: [&str; 2] = ["melee_push_attack", "ranged_push_attack"];

/// An item's id word, as on the sheet: `nat20_core::item.potion_of_healing` becomes
/// `potion_of_healing`.
pub fn item_word(id: &ItemId) -> String {
    let id = id.id();
    id.strip_prefix("item.").unwrap_or(id).to_string()
}

/// An item's display name from the registry, e.g. "Potion of Healing".
pub fn item_name(id: &ItemId) -> String {
    ItemsRegistry::get(id)
        .map(|item| item.item().name.clone())
        .unwrap_or_else(|| title(&item_word(id).replace('_', " ")))
}

/// The item a context uses up and how many `entity` carries, for an option's `item`.
pub fn option_item(
    engine: &EngineState,
    entity: Entity,
    context: &ActionContext,
) -> Option<OptionItem> {
    let item = context.carried_item()?;
    Some(OptionItem {
        id: item_word(item),
        remaining: systems::inventory::item_count(&engine.world, entity, item) as u32,
    })
}

/// The rule's own short text for an option: the spell's for a cast, the action's otherwise (a
/// potion's is its drinking action's). `None` when core has no summary; never the long
/// `description`, which carries DCs and dice (Rule 3).
pub fn option_summary(action_id: &ActionId, context: &ActionContext) -> Option<String> {
    match &context.spell {
        Some(spell) => SpellsRegistry::get(&spell.id)?.action().summary.clone(),
        None => ActionsRegistry::get(action_id)?.summary.clone(),
    }
}

/// The words of what an action does that core only records and somebody tells, when a phase it
/// runs is marked `narrated`: its variant's own text, else its short text, so that a caster who
/// slams a door isn't told with every wonder of Thaumaturgy. `None` when core resolves all of it.
pub fn narrated(action: &ActionData) -> Option<String> {
    let act = match &action.context.spell {
        Some(spell) => SpellsRegistry::get(&spell.id)?.action(),
        None => ActionsRegistry::get(&action.action_id)?,
    };
    let variant = action.variant.as_ref();
    let phases = act.kind.phases(variant);
    if !phases.iter().any(|phase| phase.payload.is_narrated()) {
        return None;
    }
    match variant.and_then(|v| act.kind.variant(v)) {
        Some(variant) => Some(variant.description.clone()),
        None => act.summary.clone(),
    }
}

/// The spell a context casts, for an option's `spell`.
pub fn option_spell(context: &ActionContext) -> Option<OptionSpell> {
    let spell = context.spell.as_ref()?;
    let id = spell.id.id();
    Some(OptionSpell {
        id: id.strip_prefix("spell.").unwrap_or(id).to_string(),
        level: spell.level,
        concentration: SpellsRegistry::get(&spell.id)
            .is_some_and(|s| s.has_flag(SpellFlag::Concentration)),
        verbal: SpellsRegistry::get(&spell.id).is_some_and(|s| s.has_flag(SpellFlag::Verbal)),
        ritual: spell.ritual,
    })
}

/// Whether the option `option_id` casts a spell with a Verbal component. It asks the registry, not
/// the caster's options, where a spell whose last slot is spent is offered no more.
pub fn said_aloud(option_id: &str) -> bool {
    let mut parts = option_id.split('/');
    let Some(word) = parts.next().filter(|p| *p == "cast").and(parts.next()) else {
        return false;
    };
    SpellsRegistry::keys()
        .filter(|id| id.id().strip_prefix("spell.") == Some(word))
        .filter_map(SpellsRegistry::get)
        .any(|spell| spell.has_flag(SpellFlag::Verbal))
}

/// The spell a concentration instance belongs to, by the id the sheet uses: core names a
/// spell's effects `effect.spell.<spell>` (a variant adds `.<variant>`).
pub fn concentration_spell(instance: &ConcentrationInstance) -> String {
    let ConcentrationInstance::Effect { effect, .. } = instance;
    effect_spell(effect)
}

/// The spell an effect belongs to (`effect.spell.bless` is `bless`), or the effect's own id.
pub fn effect_spell(effect: &EffectId) -> String {
    let id = effect.id();
    let rest = id.strip_prefix("effect.spell.").unwrap_or(id);
    rest.split('.').next().unwrap_or(rest).to_string()
}

/// Id words that are a possessive.
const POSSESSIVES: [(&str, &str); 3] = [
    ("devils", "devil's"),
    ("hunters", "hunter's"),
    ("paladins", "paladin's"),
];

/// `second wind` becomes `Second Wind`, and `paladins smite` `Paladin's Smite`: an id drops the
/// apostrophe.
pub fn title(words: &str) -> String {
    words
        .split(' ')
        .enumerate()
        .map(|(i, w)| {
            // Short joining words stay lowercase, as in "Shield of Faith".
            if i > 0 && ["a", "an", "and", "of", "the", "to"].contains(&w) {
                return w.to_string();
            }
            let w = POSSESSIVES
                .iter()
                .find(|(id, _)| *id == w)
                .map_or(w, |(_, word)| word);
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

pub fn damage_type(kind: &DamageType) -> WireDamage {
    match kind {
        DamageType::Acid => WireDamage::Acid,
        DamageType::Bludgeoning => WireDamage::Bludgeoning,
        DamageType::Cold => WireDamage::Cold,
        DamageType::Fire => WireDamage::Fire,
        DamageType::Force => WireDamage::Force,
        DamageType::Lightning => WireDamage::Lightning,
        DamageType::Necrotic => WireDamage::Necrotic,
        DamageType::Piercing => WireDamage::Piercing,
        DamageType::Poison => WireDamage::Poison,
        DamageType::Psychic => WireDamage::Psychic,
        DamageType::Radiant => WireDamage::Radiant,
        DamageType::Slashing => WireDamage::Slashing,
        DamageType::Thunder => WireDamage::Thunder,
    }
}

/// Every damage type, in the order of the SRD's table.
pub const DAMAGE_TYPES: [DamageType; 13] = [
    DamageType::Acid,
    DamageType::Bludgeoning,
    DamageType::Cold,
    DamageType::Fire,
    DamageType::Force,
    DamageType::Lightning,
    DamageType::Necrotic,
    DamageType::Piercing,
    DamageType::Poison,
    DamageType::Psychic,
    DamageType::Radiant,
    DamageType::Slashing,
    DamageType::Thunder,
];

/// The core damage type behind a wire damage type.
pub fn core_damage_type(wire: WireDamage) -> DamageType {
    DAMAGE_TYPES
        .into_iter()
        .find(|core| damage_type(core) == wire)
        .expect("every wire damage type has a core one")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spell_cast_as_a_variant_names_the_variant() {
        let name = |id: &str| spell_variant_name("Command", &id.parse().unwrap());
        assert_eq!(name("nat20_core::variant.command.flee"), "Command: Flee");
        assert_eq!(name("nat20_core::variant.command.halt"), "Command: Halt");
    }

    /// What a narrated act says is public (contract `action.narrated`): every one has words, and
    /// none gives a DC (Rule 3).
    #[test]
    fn a_narrated_act_has_words_with_no_dc() {
        use nat20_core::components::actions::action::ActionKind;

        // A Russian seat prints the words too (AGENTS.md): a spell's by its id, and any other act's
        // by the English ones, since two acts of one item share an option id.
        let russian: serde_json::Value =
            serde_json::from_str(include_str!("../../../nat20-table/src/ru/narrated.json"))
                .expect("the Russian words");
        let russian = russian["words"].as_object().expect("a map");
        let spells = SpellsRegistry::values().map(|s| (true, s.action()));
        let acts = ActionsRegistry::values().map(|a| (false, a));
        let mut told = 0;
        for (spell, act) in spells.chain(acts) {
            let variants: Vec<Option<&ActionVariantId>> = match &act.kind {
                ActionKind::Variant { variants, .. } => variants.iter().map(Some).collect(),
                _ => vec![None],
            };
            for variant in variants {
                let phases = act.kind.phases(variant);
                if !phases.iter().any(|p| p.payload.is_narrated()) {
                    continue;
                }
                let words = match variant.and_then(|v| act.kind.variant(v)) {
                    Some(variant) => variant.description.clone(),
                    None => act.summary.clone().unwrap_or_default(),
                };
                assert!(!words.is_empty(), "{:?} says nothing", act.id);
                assert!(!words.contains("DC"), "{:?}: {words}", act.id);
                assert!(
                    spell || russian.contains_key(&words),
                    "{:?} has no Russian words: {words}",
                    act.id
                );
                told += 1;
            }
        }
        assert!(told > 100, "{told}");
    }

    /// An amount of healing and a cure say what they do, not `One` or `Poisoned`.
    #[test]
    fn lay_on_hands_variants_say_what_they_do() {
        let name = |id: &str| variant_name(&id.parse().unwrap());
        assert_eq!(name("nat20_core::variant.lay_on_hands.one"), "1 Hit Point");
        assert_eq!(
            name("nat20_core::variant.lay_on_hands.poisoned"),
            "Cure poison"
        );
    }

    /// An item's own action is named without its folder: "Snare Missile", not "Item Snare
    /// Missile".
    #[test]
    fn an_item_action_drops_its_folder() {
        let (id, name) = option_id_and_name(
            &"nat20_core::action.item.snare_missile".parse().unwrap(),
            None,
        );
        assert_eq!(id, "item/snare_missile");
        assert_eq!(name, "Snare Missile");
    }

    /// So is a monster's: "Nimble Escape", not "Monster Nimble Escape" (API-114).
    #[test]
    fn a_monster_action_drops_its_folder() {
        let (id, name) = option_id_and_name(
            &"nat20_core::action.monster.nimble_escape".parse().unwrap(),
            None,
        );
        assert_eq!(id, "monster/nimble_escape");
        assert_eq!(name, "Nimble Escape");
    }

    /// Ids drop the apostrophe; names keep it.
    #[test]
    fn a_possessive_keeps_its_apostrophe() {
        assert_eq!(title("paladins smite"), "Paladin's Smite");
        assert_eq!(title("shield of faith"), "Shield of Faith");
    }
}
