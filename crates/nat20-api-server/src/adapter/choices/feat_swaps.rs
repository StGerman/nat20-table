//! The feat a new level of its class lets a hero change (ENG-97, SRD 5.2.1): a Fighter's Fighting
//! Style, one of a Sorcerer's Metamagic options. A hero with one such feat is asked what to take
//! instead of it; one with more is asked first which to give up. Every step lists "keep" first, so
//! a slip gives nothing away.

use nat20_api_contract::LevelUpOption;
use nat20_core::{
    components::{
        id::FeatId,
        level_up::{ChoiceItem, LevelUpPrompt},
    },
    systems::level_up::LevelUpDecision,
};

use super::{Item, Offer, Steps, choice_option, keep_feat, swaps};

/// What the first step's id adds to the id of the choice the feats were picked in; the second
/// step's adds `_for` to that.
const SWAP: &str = "_swap";

/// Whether the prompt id is the first one of a feat's swap.
pub fn asks_first(prompt_id: &str) -> bool {
    prompt_id.ends_with(SWAP)
}

/// The step to ask now; `None` for another prompt.
pub fn offer(prompt: &LevelUpPrompt, steps: &Steps) -> Option<Offer> {
    let LevelUpPrompt::ReplaceFeat {
        choice,
        label,
        feats,
        options,
    } = prompt
    else {
        return None;
    };
    let first = format!("{choice}{SWAP}");
    let (id, label, keep, from) = match given_up(feats, steps) {
        None => (
            first,
            format!("{label}: one of yours to give up for another"),
            swaps::keep("them all"),
            feats,
        ),
        Some(old) => {
            let old = option(old).0;
            // The line tells what the feat does: the player weighs it against the others.
            let keep = LevelUpOption {
                summary: old.summary,
                ..swaps::keep(&old.name)
            };
            let id = if steps.feat.is_some() {
                format!("{first}_for")
            } else {
                first
            };
            let label = format!("What to take instead of {}", old.name);
            (id, label, keep, options)
        }
    };
    let mut listed: Vec<_> = from.iter().map(option).collect();
    listed.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    listed.insert(0, (keep, Item::Keep));
    Some(Offer {
        id,
        label,
        picks: 1,
        options: listed,
    })
}

/// Core's decision once a feat is kept or its replacement named; `None` while a step is left.
pub fn decision(
    prompt: &LevelUpPrompt,
    chosen: &[Item],
    steps: &mut Steps,
) -> Option<LevelUpDecision> {
    let LevelUpPrompt::ReplaceFeat { choice, feats, .. } = prompt else {
        return None;
    };
    let old = given_up(feats, steps).cloned();
    steps.feat = None;
    match (chosen, old) {
        ([Item::Choice(ChoiceItem::Feat(old))], None) => {
            steps.feat = Some(old.clone());
            None
        }
        ([Item::Choice(ChoiceItem::Feat(new))], Some(old)) => Some(LevelUpDecision::ReplaceFeat {
            choice: choice.clone(),
            feat: Some((old, new.clone())),
        }),
        _ => Some(keep_feat(choice)),
    }
}

/// The feat to be replaced: the one named, or the only one there is.
fn given_up<'a>(feats: &'a [FeatId], steps: &'a Steps) -> Option<&'a FeatId> {
    steps.feat.as_ref().or(match feats {
        [only] => Some(only),
        _ => None,
    })
}

/// A feat on the wire, as the choice it was picked in lists it.
fn option(feat: &FeatId) -> (LevelUpOption, Item) {
    let item = ChoiceItem::Feat(feat.clone());
    (choice_option(&item), Item::Choice(item))
}
