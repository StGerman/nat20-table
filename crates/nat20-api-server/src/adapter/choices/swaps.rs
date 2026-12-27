//! The spell a new level lets some classes swap (API-100, SRD 5.2.1 "Changing Your Prepared
//! Spells"): asked as what to trade, with "keep them all" first, and then what to learn for it,
//! with the spell itself first, so a slip gives nothing away. A class that may also swap a cantrip
//! is asked the same two about its cantrips next. A feat that may change one of its spells
//! (Magic Initiate, Druidic Warrior, Blessed Warrior; ENG-92) is asked by its name, once for its
//! spells and cantrips together. After a Long Rest (API-111) a class's two are asked the same way,
//! by ids of their own, and again until as many are traded as the rest allows or the rest is kept.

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

/// When a new level's swap comes again.
pub const EVERY_LEVEL: &str = "You can trade one at every new level.";

/// The first part of the ids that ask what to trade: a feat's own id follows it.
const GIVES: [&str; 2] = ["choice.spell_swap", "choice.cantrip_swap"];

/// What a morning asks once a spell is changed and another may be.
const ONE_MORE: &str = "One more to swap, if you like";

/// The same after a Long Rest. A roster keeps each trade under this id, as what was given up and
/// what was taken.
pub const MORNING: [&str; 2] = ["choice.morning_spells", "choice.morning_cantrip"];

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
fn kinds(prompt: &LevelUpPrompt, after_a_rest: bool) -> Vec<Kind> {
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
    let [spell, cantrip] = if after_a_rest { MORNING } else { GIVES };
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
    let label = |what: &str, allowed: u8| match (after_a_rest, allowed) {
        (true, 2..) => format!("{}s to swap for others, one at a time", names::title(what)),
        (true, _) => format!("A {what} to swap for another"),
        (false, _) => format!("A {what} to trade for another"),
    };
    let levelled = label("spell", *replacements);
    vec![
        kind(Some(false), *replacements, spell, "", levelled),
        kind(
            Some(true),
            *cantrips,
            cantrip,
            "",
            label("cantrip", *cantrips),
        ),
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
    let (_, kind) = open_kind(prompt, steps)?;
    let (id, label, kept, from): (_, _, _, Vec<_>) = match &steps.giving {
        None => {
            let given = tradable(prompt, steps, kind.cantrip).collect();
            if steps.traded(kind.cantrip) == 0 {
                (kind.gives, kind.label, "them all".into(), given)
            } else {
                (kind.gives, ONE_MORE.into(), "the rest".into(), given)
            }
        }
        Some(old) => {
            let old_name = name(old);
            let label = if steps.after_a_rest {
                format!("What to have ready instead of {old_name}")
            } else {
                format!("What to learn instead of {old_name}")
            };
            (
                kind.takes,
                label,
                old_name,
                taken_for(prompt, steps, old).collect(),
            )
        }
    };
    let mut listed: Vec<_> = from
        .into_iter()
        .map(|id| (option(id), Item::Spell(id.clone())))
        .collect();
    listed.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    // A morning says once, at its first step, how long it stands open.
    let first = steps.giving.is_none() && steps.swaps.is_empty() && steps.settled == 0;
    let again = match (steps.after_a_rest, first) {
        (false, _) => Some(EVERY_LEVEL),
        (true, true) => Some("You can still change them until you set off."),
        (true, false) => None,
    };
    let keep = LevelUpOption {
        summary: again.map(str::to_owned),
        ..keep(&kept, EVERY_LEVEL)
    };
    listed.insert(0, (keep, Item::Keep));
    Some(Offer {
        id,
        label,
        picks: 1,
        options: listed,
    })
}

/// Core's decision once every kind is settled; `None` while a step is left to ask. A kind is
/// settled once everything of it is kept or as many are traded as the prompt allows. Where more
/// than one may be traded, keeping the one just named only goes back to what else to trade.
pub fn decision(
    prompt: &LevelUpPrompt,
    chosen: &[Item],
    steps: &mut Steps,
) -> Option<LevelUpDecision> {
    match (chosen, steps.giving.take()) {
        ([Item::Spell(old)], None) => steps.giving = Some(old.clone()),
        ([Item::Spell(new)], Some(old)) => steps.swaps.push((old, new.clone())),
        (_, named) => {
            if let Some((at, kind)) = open_kind(prompt, steps)
                && (named.is_none() || kind.allowed == 1)
            {
                steps.settled = at + 1;
            }
        }
    }
    if open_kind(prompt, steps).is_some() {
        return None;
    }
    let spells = std::mem::take(&mut steps.swaps);
    steps.settled = 0;
    Some(LevelUpDecision::ReplaceSpells { spells })
}

/// The first kind not settled yet that has a trade left, with one to give up and one to take.
fn open_kind(prompt: &LevelUpPrompt, steps: &Steps) -> Option<(usize, Kind)> {
    let kinds = kinds(prompt, steps.after_a_rest);
    let mut left = kinds.into_iter().enumerate().skip(steps.settled);
    left.find(|(_, kind)| {
        steps.traded(kind.cantrip) < usize::from(kind.allowed)
            && tradable(prompt, steps, kind.cantrip).next().is_some()
    })
}

impl Steps {
    /// How many spells of a kind are traded so far.
    fn traded(&self, cantrip: Option<bool>) -> usize {
        let of_the_kind = |id: &SpellId| cantrip.is_none_or(|c| is_cantrip(id) == c);
        let trades = self.swaps.iter();
        trades.filter(|(old, _)| of_the_kind(old)).count()
    }
}

/// The spells of a kind not traded yet that have another of theirs to be traded for.
fn tradable<'a>(
    prompt: &'a LevelUpPrompt,
    steps: &'a Steps,
    cantrip: Option<bool>,
) -> impl Iterator<Item = &'a SpellId> {
    let spells: &[SpellId] = match prompt {
        LevelUpPrompt::ReplaceSpells { spells, .. } => spells,
        _ => &[],
    };
    spells
        .iter()
        .filter(move |id| cantrip.is_none_or(|cantrip| is_cantrip(id) == cantrip))
        .filter(|id| !steps.swaps.iter().any(|(old, _)| old == *id))
        .filter(move |old| taken_for(prompt, steps, old).next().is_some())
}

/// What a spell can be traded for: of its kind, and not taken for another already.
fn taken_for<'a>(
    prompt: &'a LevelUpPrompt,
    steps: &'a Steps,
    old: &'a SpellId,
) -> impl Iterator<Item = &'a SpellId> {
    let options: &[SpellId] = match prompt {
        LevelUpPrompt::ReplaceSpells { options, .. } => options,
        _ => &[],
    };
    options
        .iter()
        .filter(move |id| of_a_kind(old, id))
        .filter(|id| !steps.swaps.iter().any(|(_, new)| new == *id))
}

/// A finished change of ready spells as the roster keeps it: the prompt id and the picks of each
/// trade.
pub fn trades(decision: &LevelUpDecision) -> Vec<(&'static str, Vec<String>)> {
    let LevelUpDecision::ReplaceSpells { spells } = decision else {
        return Vec::new();
    };
    let trade = |(old, new): &(SpellId, SpellId)| {
        let id = MORNING[usize::from(is_cantrip(old))];
        (id, vec![last(old), last(new)])
    };
    spells.iter().map(trade).collect()
}

/// The decision that makes a trade the roster kept, if the prompt allows it.
pub fn trade(prompt: &LevelUpPrompt, picks: &[String]) -> Option<LevelUpDecision> {
    let LevelUpPrompt::ReplaceSpells {
        spells, options, ..
    } = prompt
    else {
        return None;
    };
    let [old, new] = picks else { return None };
    let find = |ids: &[SpellId], id: &str| ids.iter().find(|spell| last(spell) == id).cloned();
    let pair = (find(spells, old)?, find(options, new)?);
    Some(LevelUpDecision::ReplaceSpells { spells: vec![pair] })
}

/// A cantrip is traded for a cantrip, and a spell of level 1 or higher for another.
fn of_a_kind(old: &SpellId, new: &SpellId) -> bool {
    is_cantrip(old) == is_cantrip(new)
}

/// The option that swaps nothing, by what it keeps.
/// `again` says when the next chance comes.
pub fn keep(what: &str, again: &str) -> LevelUpOption {
    LevelUpOption {
        id: KEEP.to_owned(),
        name: format!("Keep {what}"),
        summary: Some(again.to_owned()),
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
