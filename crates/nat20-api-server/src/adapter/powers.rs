//! What the spells, features and weapons on a sheet do, in words (CHR-33): the text a player
//! reads before the first scene, where an option's summary comes only with the option.
//!
//! A spell and a feature that is an action are told by core's own summary, the one their option
//! carries. Core has only long rule texts for feats and lasting effects, so those have lines of
//! ours, in `powers.json` and on the level-up page.

use std::{collections::HashMap, sync::OnceLock};

use nat20_api_contract::FeatureLine;
use nat20_core::{
    components::{
        id::{ActionId, FeatId, ItemId, SpellId},
        items::inventory::ItemInstance,
        level_up::ChoiceItem,
    },
    hecs::{Entity, World},
    registry::registry::{ActionsRegistry, ItemsRegistry, SpellsRegistry},
    systems,
};
use serde::Deserialize;

use super::{choices, names::title};

#[derive(Deserialize)]
struct Lines {
    features: HashMap<String, String>,
    masteries: HashMap<String, String>,
}

fn lines() -> &'static Lines {
    static LINES: OnceLock<Lines> = OnceLock::new();
    LINES.get_or_init(|| {
        serde_json::from_str(include_str!("powers.json")).expect("powers.json has its two maps")
    })
}

/// What a spell does: core's summary.
pub(super) fn spell(id: &SpellId) -> Option<String> {
    SpellsRegistry::get(id)?.action().summary.clone()
}

/// What a lasting feature does, by its id on the wire: a line of ours.
pub(super) fn feature(word: &str) -> Option<String> {
    lines().features.get(word).cloned()
}

/// What a feat does: its own line, or the one the level-up page offered it with.
pub(super) fn feat(word: &str, id: &FeatId) -> Option<String> {
    feature(word).or_else(|| choices::line(&ChoiceItem::Feat(id.clone())))
}

/// What a feature that is an action does: core's summary.
pub(super) fn action(word: &str, id: &ActionId) -> Option<String> {
    feature(word).or_else(|| ActionsRegistry::get(id)?.summary.clone())
}

/// The mastery property of a weapon `entity` has mastered; `None` for a weapon it can't use so,
/// and for anything that is no weapon.
pub(super) fn mastery(world: &World, entity: Entity, id: &ItemId) -> Option<FeatureLine> {
    let ItemInstance::Weapon(weapon) = ItemsRegistry::get(id)? else {
        return None;
    };
    let mastery = weapon.mastery()?;
    if !systems::mastery::mastered(world, entity).contains(id) {
        return None;
    }
    let name = format!("{mastery:?}");
    let id = name.to_lowercase();
    Some(FeatureLine {
        summary: lines().masteries.get(&id).cloned(),
        name: title(&id),
        id,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use nat20_core::{
        components::id::EffectId,
        registry::registry::{
            ClassesRegistry, FeatsRegistry, SpeciesRegistry, SubclassesRegistry, SubspeciesRegistry,
        },
    };

    use super::*;

    /// The highest level a hero reaches at the table (decision 0153).
    const TOP_LEVEL: u8 = 4;

    /// What the levels up to [`TOP_LEVEL`] grant.
    fn granted<T: Clone>(by_level: &HashMap<u8, Vec<T>>) -> Vec<T> {
        by_level
            .iter()
            .filter(|(level, _)| **level <= TOP_LEVEL)
            .flat_map(|(_, ids)| ids.clone())
            .collect()
    }

    /// Every action and lasting effect a class, subclass, species or subspecies puts on a sheet.
    fn grants() -> (Vec<ActionId>, Vec<EffectId>) {
        let (mut actions, mut effects) = (Vec::new(), Vec::new());
        let bases = ClassesRegistry::keys()
            .filter_map(|id| Some(&ClassesRegistry::get(id)?.base))
            .chain(
                SubclassesRegistry::keys()
                    .filter_map(|id| Some(&SubclassesRegistry::get(id)?.base)),
            )
            .map(|base| (&base.actions_by_level, &base.effects_by_level));
        let kinds = SpeciesRegistry::keys()
            .filter_map(|id| Some(&SpeciesRegistry::get(id)?.base))
            .chain(
                SubspeciesRegistry::keys()
                    .filter_map(|id| Some(&SubspeciesRegistry::get(id)?.base)),
            )
            .map(|base| (&base.actions_by_level, &base.effects_by_level));
        for (by_action, by_effect) in bases.chain(kinds) {
            actions.extend(granted(by_action));
            effects.extend(granted(by_effect));
        }
        (actions, effects)
    }

    fn word(id: &str, prefix: &str) -> String {
        super::super::sheet::tail(id, prefix)
    }

    /// Every feature a hero can have up to level 4 says what it does, briefly, and without a
    /// number the reader would have to look up.
    #[test]
    fn every_feature_on_a_sheet_says_what_it_does() {
        let (actions, effects) = grants();
        let told: Vec<(String, Option<String>)> = actions
            .iter()
            .map(|id| (word(id.id(), "action."), id))
            .map(|(word, id)| (word.clone(), action(&word, id)))
            .chain(effects.iter().map(|id| {
                let word = word(id.id(), "effect.");
                (word.clone(), feature(&word))
            }))
            .chain(FeatsRegistry::keys().map(|id| {
                let word = word(id.id(), "feat.");
                (word.clone(), feat(&word, id))
            }))
            .collect();
        assert!(told.len() > 150, "only {} features found", told.len());
        // An action and an effect of one name are one feature, told by the action.
        let by_action: Vec<&str> = told
            .iter()
            .filter(|(_, line)| line.is_some())
            .map(|(word, _)| word.as_str())
            .collect();
        let mut silent: Vec<&str> = told
            .iter()
            .map(|(word, _)| word.as_str())
            .filter(|word| !by_action.contains(word))
            .collect();
        silent.sort_unstable();
        assert!(silent.is_empty(), "no line: {silent:?}");
        for (word, line) in &told {
            let Some(line) = line else { continue };
            assert!(line.chars().count() <= 240, "{word}: {line}");
            for banned in ["DC", "%", "average", "chance"] {
                assert!(!line.contains(banned), "{word}: {line}");
            }
        }
    }

    /// No line is for a feature that nothing grants, and every mastery has one.
    #[test]
    fn every_line_is_for_something_core_has() {
        let (actions, effects) = grants();
        let mut known: Vec<String> = actions.iter().map(|id| word(id.id(), "action.")).collect();
        known.extend(effects.iter().map(|id| word(id.id(), "effect.")));
        known.extend(FeatsRegistry::keys().map(|id| word(id.id(), "feat.")));
        let mut stray: Vec<&String> = lines()
            .features
            .keys()
            .filter(|word| !known.contains(word))
            .collect();
        stray.sort();
        assert!(stray.is_empty(), "nothing grants {stray:?}");
        for id in ItemsRegistry::keys() {
            if let Some(ItemInstance::Weapon(weapon)) = ItemsRegistry::get(id)
                && let Some(mastery) = weapon.mastery()
            {
                let mastery = format!("{mastery:?}").to_lowercase();
                assert!(lines().masteries.contains_key(&mastery), "{mastery}");
            }
        }
    }
}
