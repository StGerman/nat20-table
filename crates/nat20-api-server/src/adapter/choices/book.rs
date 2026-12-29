//! The choices of a class that readies its spells from a book of its own (the Wizard, API-110,
//! rules B2, B3 and S1 of the spellbook design): a level asks what to write into the book, and
//! then what of it to have ready. A hero file, a saved hero and a template from before the book
//! have no answer to the first, so [`fill`] finds one.

use nat20_api_contract::{PregenFile, PregenRecommendation};
use nat20_core::{components::level_up::ChoiceItem, systems::spellbook};

pub use nat20_core::systems::spellbook::{BOOK_CHOICE, SPELLS_CHOICE};

/// What a choice asks of the book.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Asks {
    /// Which spells to write into it: the level's own, or a subclass's gift.
    Write,
    /// Which of its spells to have ready.
    Ready,
}

/// What the choice `id` with these options asks of the hero's book; `None` for a choice of
/// anything else, and for a class that has no book.
pub fn asks(id: &str, options: &[ChoiceItem]) -> Option<Asks> {
    let ChoiceItem::Spell(spell, source) = options.first()? else {
        return None;
    };
    // Core writes a spell of a class with a book into it, whatever the choice but one.
    spellbook::written_for(BOOK_CHOICE, spell, source)?;
    Some(if id == SPELLS_CHOICE {
        Asks::Ready
    } else {
        Asks::Write
    })
}

/// The question as the player reads it, where core's label would not say book or ready.
pub fn label(id: &str, options: &[ChoiceItem]) -> Option<&'static str> {
    Some(match asks(id, options)? {
        Asks::Ready => "What to have ready from your spellbook",
        Asks::Write if id == BOOK_CHOICE => "What to write into your spellbook",
        Asks::Write => "What else to write into your spellbook",
    })
}

/// `picks` of the options: those wished for that are on the list, in order, and then the first
/// of the list. A wish may leave out the namespace and the kind (`ice_knife`), as a level-up's
/// options do.
pub fn fill(
    options: &[String],
    picks: u8,
    wishes: impl IntoIterator<Item = String>,
) -> Vec<String> {
    let last = |id: &str| id.rsplit(['.', ':']).next().unwrap_or(id).to_owned();
    let wished = wishes
        .into_iter()
        .filter_map(|wish| options.iter().find(|o| last(o) == last(&wish)));
    let mut filled: Vec<String> = Vec::new();
    for option in wished.chain(options) {
        if filled.len() == usize::from(picks) {
            break;
        }
        if !filled.contains(option) {
            filled.push(option.clone());
        }
    }
    filled
}

/// The spells the file means the hero to have ready from `level` on: the first ones it would want
/// in the book (rule S1).
pub fn readied_from(file: &PregenFile, level: u8) -> Vec<String> {
    let mut later: Vec<&PregenRecommendation> = file
        .recommended
        .iter()
        .filter(|r| r.prompt_id == SPELLS_CHOICE && r.level >= level)
        .collect();
    later.sort_by_key(|r| r.level);
    later.into_iter().flat_map(|r| r.picks.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wish_comes_before_the_list_and_only_once() {
        let options: Vec<String> = ["alarm", "ice_knife", "shield", "sleep"]
            .map(|s| format!("nat20_core::spell.{s}"))
            .into();
        let wishes = ["shield", "fireball", "nat20_core::spell.shield"].map(String::from);
        assert_eq!(
            fill(&options, 2, wishes),
            ["nat20_core::spell.shield", "nat20_core::spell.alarm"]
        );
        assert_eq!(fill(&options, 9, []), options);
    }
}
