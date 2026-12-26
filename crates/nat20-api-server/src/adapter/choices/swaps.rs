//! The spell a new level lets some classes swap (API-100, SRD 5.2.1 "Changing Your Prepared
//! Spells"): asked as what to trade, with "keep them all" first, and then what to learn for it,
//! with the spell itself first, so a slip gives nothing away. A class that may also swap a cantrip
//! is asked the same two about its cantrips next.

use nat20_api_contract::LevelUpOption;
use nat20_core::{
    components::{id::SpellId, level_up::LevelUpPrompt},
    registry::registry::SpellsRegistry,
    systems::level_up::LevelUpDecision,
};

use super::{Item, Offer, Steps};
use crate::adapter::names;

/// The option that swaps nothing.
pub const KEEP: &str = "keep";

/// The two kinds of a swap, in the order they are asked.
const KINDS: [Kind; 2] = [
    Kind {
        cantrip: false,
        gives: "choice.spell_swap",
        takes: "choice.spell_swap_for",
        label: "A spell to trade for another",
    },
    Kind {
        cantrip: true,
        gives: "choice.cantrip_swap",
        takes: "choice.cantrip_swap_for",
        label: "A cantrip to trade for another",
    },
];

/// A levelled spell or a cantrip: the ids its two steps go by, and what the first one asks.
struct Kind {
    cantrip: bool,
    gives: &'static str,
    takes: &'static str,
    label: &'static str,
}

/// Whether the prompt id is one that asks what to trade.
pub fn asks_what_to_trade(prompt_id: &str) -> bool {
    KINDS.iter().any(|kind| kind.gives == prompt_id)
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
    let (id, label, kept, from) = match &steps.giving {
        None => (kind.gives, kind.label.to_owned(), "them all".into(), spells),
        Some(old) => {
            let label = format!("What to learn instead of {}", name(old));
            (kind.takes, label, name(old), options)
        }
    };
    let mut listed: Vec<_> = of_kind(from, kind.cantrip)
        .map(|id| (option(id), Item::Spell(id.clone())))
        .collect();
    listed.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    listed.insert(0, (keep(&kept), Item::Keep));
    Some(Offer {
        id: id.to_owned(),
        label,
        picks: 1,
        options: listed,
    })
}

/// Core's decision once both kinds are settled; `None` while a step is left to ask.
pub fn decision(
    prompt: &LevelUpPrompt,
    chosen: &[Item],
    steps: &mut Steps,
) -> Option<LevelUpDecision> {
    let settled = open_kind(prompt, steps).map_or(KINDS.len(), |(at, _)| at + 1);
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
fn open_kind(prompt: &LevelUpPrompt, steps: &Steps) -> Option<(usize, &'static Kind)> {
    let LevelUpPrompt::ReplaceSpells {
        spells,
        options,
        replacements,
        cantrips,
        ..
    } = prompt
    else {
        return None;
    };
    let open = |kind: &Kind| {
        let allowed = if kind.cantrip { cantrips } else { replacements };
        *allowed > 0
            && of_kind(spells, kind.cantrip).next().is_some()
            && of_kind(options, kind.cantrip).next().is_some()
    };
    let mut kinds = KINDS.iter().enumerate().skip(steps.settled);
    kinds.find(|(_, kind)| open(kind))
}

/// The option that swaps nothing, by what it keeps.
fn keep(what: &str) -> LevelUpOption {
    LevelUpOption {
        id: KEEP.to_owned(),
        name: format!("Keep {what}"),
        summary: Some("You can trade one at every new level.".to_owned()),
    }
}

fn of_kind(spells: &[SpellId], cantrip: bool) -> impl Iterator<Item = &SpellId> {
    spells.iter().filter(move |id| is_cantrip(id) == cantrip)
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
