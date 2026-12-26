//! The spell a new level lets some classes swap (API-100, SRD 5.2.1 "Changing Your Prepared
//! Spells"): asked as what to trade, with "keep them all" first, and then what to learn for it,
//! with the spell itself first, so a slip gives nothing away. A class that may also swap a cantrip
//! is asked the same two about its cantrips next. A feat that may change one of its spells
//! (Magic Initiate, Druidic Warrior, Blessed Warrior; ENG-92) is asked by its name, once for its
//! spells and cantrips together.

use nat20_api_contract::LevelUpOption;
use nat20_core::{
    components::{
        id::SpellId,
        level_up::LevelUpPrompt,
        spells::spellbook::{GrantedSpellSource, SpellSource},
    },
    registry::registry::SpellsRegistry,
    systems::level_up::LevelUpDecision,
};

use super::{Item, Offer, Steps};
use crate::adapter::names;

/// The option that swaps nothing.
pub const KEEP: &str = "keep";

/// The first part of the ids that ask what to trade: a feat's own id follows it.
const GIVES: [&str; 2] = ["choice.spell_swap", "choice.cantrip_swap"];

/// One swap a prompt allows: the ids its two steps go by, and what the first one asks.
struct Kind {
    /// Cantrips alone or levelled spells alone; `None` for a feat, which trades one of either.
    cantrip: Option<bool>,
    allowed: u8,
    gives: String,
    takes: String,
    label: String,
}

/// The swaps of a prompt, in the order they are asked: a class's spell and then its cantrip, or
/// the one of a feat.
fn kinds(prompt: &LevelUpPrompt) -> Vec<Kind> {
    let LevelUpPrompt::ReplaceSpells {
        spells,
        source,
        replacements,
        cantrips,
        ..
    } = prompt
    else {
        return Vec::new();
    };
    let kind = |cantrip, allowed, id: &str, of: &str, label| Kind {
        cantrip,
        allowed,
        gives: format!("{id}{of}"),
        takes: format!("{id}_for{of}"),
        label,
    };
    let [spell, cantrip] = GIVES;
    if let SpellSource::Granted {
        source: GrantedSpellSource::Feat(feat),
        ..
    } = source
    {
        let (id, feat) = feat_names(&feat.to_string());
        let what = if spells.iter().all(is_cantrip) {
            "cantrip"
        } else {
            "spell"
        };
        let label = format!("{feat}: a {what} to trade for another");
        let allowed = (*replacements).max(*cantrips);
        return vec![kind(None, allowed, spell, &format!(".{id}"), label)];
    }
    let label = |what: &str| format!("A {what} to trade for another");
    vec![
        kind(Some(false), *replacements, spell, "", label("spell")),
        kind(Some(true), *cantrips, cantrip, "", label("cantrip")),
    ]
}

/// A feat's id in a prompt's and its name in a label, as the choice of its spells has it:
/// "Magic Initiate (Cleric)".
fn feat_names(full: &str) -> (String, String) {
    let last = full.rsplit(['.', ':']).next().unwrap_or(full);
    let title = names::title(&last.replace('_', " "));
    if full.contains(".magic_initiate.") {
        (
            format!("magic_initiate_{last}"),
            format!("Magic Initiate ({title})"),
        )
    } else {
        (last.to_owned(), title)
    }
}

/// Whether the prompt id is one that asks what to trade.
pub fn asks_what_to_trade(prompt_id: &str) -> bool {
    GIVES.iter().any(|gives| {
        prompt_id
            .strip_prefix(gives)
            .is_some_and(|of| of.is_empty() || of.starts_with('.'))
    })
}

/// The step of a swap to ask now; `None` when nothing is left to swap, or for another prompt.
pub fn offer(prompt: &LevelUpPrompt, steps: &Steps) -> Option<Offer> {
    let LevelUpPrompt::ReplaceSpells {
        spells, options, ..
    } = prompt
    else {
        return None;
    };
    let (_, kind) = open_kind(prompt, steps)?;
    let (id, label, kept, from): (_, _, _, Vec<_>) = match &steps.giving {
        None => {
            let given = tradable(spells, options, kind.cantrip).collect();
            (kind.gives, kind.label, "them all".into(), given)
        }
        Some(old) => {
            let label = format!("What to learn instead of {}", name(old));
            let taken = options.iter().filter(|new| of_a_kind(old, new)).collect();
            (kind.takes, label, name(old), taken)
        }
    };
    let mut listed: Vec<_> = from
        .into_iter()
        .map(|id| (option(id), Item::Spell(id.clone())))
        .collect();
    listed.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    listed.insert(0, (keep(&kept), Item::Keep));
    Some(Offer {
        id,
        label,
        picks: 1,
        options: listed,
    })
}

/// Core's decision once every kind is settled; `None` while a step is left to ask.
pub fn decision(
    prompt: &LevelUpPrompt,
    chosen: &[Item],
    steps: &mut Steps,
) -> Option<LevelUpDecision> {
    let settled = open_kind(prompt, steps).map_or(steps.settled, |(at, _)| at + 1);
    match (chosen, steps.giving.take()) {
        ([Item::Spell(old)], None) => steps.giving = Some(old.clone()),
        ([Item::Spell(new)], Some(old)) => {
            steps.swaps.push((old, new.clone()));
            steps.settled = settled;
        }
        _ => steps.settled = settled,
    }
    if open_kind(prompt, steps).is_some() {
        return None;
    }
    let spells = std::mem::take(steps).swaps;
    Some(LevelUpDecision::ReplaceSpells { spells })
}

/// The first kind not settled yet that the level allows to swap, with one to give up and one to
/// take.
fn open_kind(prompt: &LevelUpPrompt, steps: &Steps) -> Option<(usize, Kind)> {
    let LevelUpPrompt::ReplaceSpells {
        spells, options, ..
    } = prompt
    else {
        return None;
    };
    let mut left = kinds(prompt).into_iter().enumerate().skip(steps.settled);
    left.find(|(_, kind)| {
        kind.allowed > 0 && tradable(spells, options, kind.cantrip).next().is_some()
    })
}

/// The spells of a kind that have another of theirs to be traded for.
fn tradable<'a>(
    spells: &'a [SpellId],
    options: &'a [SpellId],
    cantrip: Option<bool>,
) -> impl Iterator<Item = &'a SpellId> {
    spells
        .iter()
        .filter(move |old| cantrip.is_none_or(|cantrip| is_cantrip(old) == cantrip))
        .filter(|old| options.iter().any(|new| of_a_kind(old, new)))
}

/// A cantrip is traded for a cantrip, and a spell of level 1 or higher for another.
fn of_a_kind(old: &SpellId, new: &SpellId) -> bool {
    is_cantrip(old) == is_cantrip(new)
}

/// The option that swaps nothing, by what it keeps.
pub fn keep(what: &str) -> LevelUpOption {
    LevelUpOption {
        id: KEEP.to_owned(),
        name: format!("Keep {what}"),
        summary: Some("You can trade one at every new level.".to_owned()),
    }
}

fn is_cantrip(id: &SpellId) -> bool {
    SpellsRegistry::get(id).is_some_and(|spell| spell.is_cantrip())
}

/// A spell on the wire, as the spell choice of the same level lists it.
fn option(id: &SpellId) -> LevelUpOption {
    LevelUpOption {
        id: last(id),
        name: name(id),
        summary: SpellsRegistry::get(id).and_then(|s| s.action().summary.clone()),
    }
}

fn name(id: &SpellId) -> String {
    names::title(&last(id).replace('_', " "))
}

fn last(id: &SpellId) -> String {
    let full = id.to_string();
    full.rsplit(['.', ':']).next().unwrap_or(&full).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_feat_is_asked_by_the_name_its_spells_were_chosen_under() {
        assert_eq!(
            feat_names("nat20_core::feat.magic_initiate.wizard"),
            (
                "magic_initiate_wizard".to_owned(),
                "Magic Initiate (Wizard)".to_owned()
            )
        );
        assert_eq!(
            feat_names("nat20_core::feat.fighting_style.druidic_warrior"),
            ("druidic_warrior".to_owned(), "Druidic Warrior".to_owned())
        );
    }

    #[test]
    fn only_the_first_step_can_keep_everything() {
        assert!(asks_what_to_trade("choice.spell_swap"));
        assert!(asks_what_to_trade("choice.cantrip_swap"));
        assert!(asks_what_to_trade("choice.spell_swap.druidic_warrior"));
        assert!(!asks_what_to_trade("choice.spell_swap_for"));
        assert!(!asks_what_to_trade("choice.spell_swap_for.druidic_warrior"));
    }
}
