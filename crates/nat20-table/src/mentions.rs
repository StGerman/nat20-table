//! Who a DM line names (allies-in-fights design §6.1 rule N4, API-58; TS
//! `game/src/table/mentions.ts`, CON-53): the roster people one of whose listed forms stands in
//! the line as a whole word. The loop sends them to the engine as a `mention`, which places a
//! person who is with the party.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

/// A letter or a digit, which may not stand beside a form: TS `[\p{L}\p{N}]`.
static LETTER_OR_DIGIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\p{L}\p{N}]$").expect("compiles"));

/// A roster person and every form the world file lists for their name.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RosterNames {
    /// The person's id.
    pub id: String,
    /// Every form of their name.
    pub names: Vec<String>,
}

/// The ids of the roster people `text` names, in roster order. A form matches only as a whole
/// word, in its own case: no letter or digit beside it (TS `namedIn`).
pub fn named_in(text: &str, roster: &[RosterNames]) -> Vec<String> {
    roster
        .iter()
        .filter(|p| {
            p.names
                .iter()
                .any(|form| !form.is_empty() && whole_word(form, text))
        })
        .map(|p| p.id.clone())
        .collect()
}

/// TS `wholeWord(form).test(text)`: the form is a literal in its own case, so a plain search
/// finds it.
pub(crate) fn whole_word(form: &str, text: &str) -> bool {
    let find = |from: usize| {
        text[from..]
            .find(form)
            .map(|at| (from + at, from + at + form.len()))
    };
    crate::text::find_whole(text, find, |c| crate::text::is_in(&LETTER_OR_DIGIT, c)).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_counts_as_a_whole_word_in_its_case() {
        let roster = [RosterNames {
            id: "osric".into(),
            names: vec!["Осрик".into(), "Осрика".into()],
        }];
        assert_eq!(named_in("Рядом стоит Осрик.", &roster), ["osric"]);
        assert_eq!(named_in("Нет Осрика.", &roster), ["osric"]);
        assert!(named_in("Осрикович и осрик", &roster).is_empty());
    }
}
