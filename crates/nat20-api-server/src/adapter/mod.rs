//! The only module that may `use nat20_core` (CLAUDE.md Rule 5). Upstream churn stays here.

pub mod choices;
pub mod conditions;
pub mod events;
pub mod game;
pub mod monster;
pub mod names;
mod powers;
pub mod pregen;
mod revealed;
pub mod sheet;

use nat20_core::{
    components::{ownership::OwnedBy, rng},
    engine::command::PlayerId,
    registry::registry::{
        ClassesRegistry, ItemsRegistry, MonstersRegistry, SpeciesRegistry, SpellsRegistry,
    },
    uuid::Uuid,
};

/// The one player who owns every creature the table spawns. Core leaves a creature without an
/// owner to its built-in random AI; the table's own agents and scripted policy act for every
/// creature, so nothing may be left ownerless. A constant, so a rebuilt game names the same owner.
pub(crate) fn table_owner() -> OwnedBy {
    OwnedBy(PlayerId(Uuid::nil()))
}

/// The `nat20_core` git revision this binary was built against, read from Cargo.lock at build time.
pub fn engine_rev() -> &'static str {
    env!("NAT20_CORE_REV")
}

/// Adds our registry overlay ([`crate::paths::registry_overlay_dir`]) to core's registries.
/// Call it before anything reads them; later calls change nothing.
pub fn use_registry_overlay() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if !nat20_core::registry::registry::add_registry_overlay(
            crate::paths::registry_overlay_dir(),
        ) {
            crate::log::log_line!("registries were loaded before our overlay was added");
        }
    });
}

/// Number of classes in core's registry. Forces the registry to load, so a broken pin or a
/// missing asset folder fails at startup instead of on the first real command.
pub fn loaded_class_count() -> usize {
    use_registry_overlay();
    ClassesRegistry::keys().count()
}

/// What [`registered`] lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Registered<'a> {
    /// Every monster's stat block.
    Monsters,
    /// Every spell.
    Spells,
    /// Every item, magic or not.
    Items,
    /// Every people a hero can be.
    Species,
    /// The spell list of one class, by its registry id (`nat20_core::class.wizard`); empty for a
    /// class that casts nothing and for one core does not have.
    ClassSpells(&'a str),
    /// The spells one stat block casts (ENG-64), by its registry id
    /// (`nat20_core::monster.cultist_fanatic`); empty for a block that casts nothing and for one
    /// core does not have.
    BlockSpells(&'a str),
}

/// The registry ids of `what`, sorted, as strings: core's registries with our overlay
/// (DAT-14, the tier 1 coverage check). No core type leaves this module (Rule 5).
pub fn registered(what: Registered<'_>) -> Vec<String> {
    use_registry_overlay();
    let mut ids: Vec<String> = match what {
        Registered::Monsters => MonstersRegistry::keys().map(ToString::to_string).collect(),
        Registered::Spells => SpellsRegistry::keys().map(ToString::to_string).collect(),
        Registered::Items => ItemsRegistry::keys().map(ToString::to_string).collect(),
        Registered::Species => SpeciesRegistry::keys().map(ToString::to_string).collect(),
        Registered::ClassSpells(class) => ClassesRegistry::keys()
            .filter(|id| id.to_string() == class)
            .filter_map(ClassesRegistry::get)
            .filter_map(|class| class.base.spellcasting.as_ref())
            .flat_map(|casting| casting.spell_list.iter().map(ToString::to_string))
            .collect(),
        Registered::BlockSpells(block) => MonstersRegistry::keys()
            .filter(|id| id.to_string() == block)
            .filter_map(MonstersRegistry::get)
            .filter_map(|block| block.spellcasting.as_ref())
            .flat_map(|casting| casting.spells.iter().map(|spell| spell.id.to_string()))
            .collect(),
    };
    ids.sort_unstable();
    ids
}

/// Rolls one die with `sides` sides on core's seeded dice, for a world table (API-43): a
/// world roll replays with the session seed like every other roll. `None` for a die core
/// does not have.
pub fn roll_world_die(sides: u32) -> Option<u32> {
    use nat20_core::components::dice::{DiceSet, DieSize};
    let size = match sides {
        4 => DieSize::D4,
        6 => DieSize::D6,
        8 => DieSize::D8,
        10 => DieSize::D10,
        12 => DieSize::D12,
        20 => DieSize::D20,
        100 => DieSize::D100,
        _ => return None,
    };
    DiceSet::new(1, size).roll().rolls().first().copied()
}

/// Seeds core's dice for this thread. Every roll after the call follows from `seed`, so the same
/// seed and the same request stream replay the same session. Core keeps one generator per thread;
/// the server handles every request on one thread.
pub fn seed_dice(seed: u32) {
    rng::seed(u64::from(seed));
}
