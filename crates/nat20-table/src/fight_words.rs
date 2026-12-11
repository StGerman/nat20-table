// DEPRECATED(CON-56): drop: the no-repeats hint for fight narration goes into the Narrator's prompt
// (F33, Stas, 2026-12-11; decision 0123).
//! What a fight's narration has already said (AGT-166; TS `game/src/table/fight-words.ts`,
//! CON-53). The rule in the Narrator's prompt alone ("no verb, picture or opening twice in a
//! fight") didn't hold over a fight's forty wakes on terra: «падает замертво» six times in one,
//! «кровь» twelve in the next. Each narrate wake in a fight now carries the words its own earlier
//! lines repeat.
//!
//! Lengths and the five-letter cut count UTF-16 units, as the TS's do, so a key is a `Vec<u16>`.

use std::collections::HashSet;
use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;

use crate::js;

/// Words a fight may say any number of times: grammar, not pictures.
const GRAMMAR: [&str; 67] = [
    "который",
    "своей",
    "своим",
    "своего",
    "твоего",
    "твоей",
    "твоим",
    "другой",
    "другого",
    "этого",
    "этот",
    "через",
    "рядом",
    "снова",
    "теперь",
    "после",
    "перед",
    "между",
    "только",
    "когда",
    "сквозь",
    "будто",
    "словно",
    "вместе",
    "прямо",
    "была",
    "было",
    "были",
    "свой",
    "твой",
    "тебя",
    "себя",
    "него",
    "нему",
    "даже",
    "лишь",
    "where",
    "their",
    "there",
    "which",
    "other",
    "again",
    "still",
    "while",
    "about",
    "through",
    "under",
    "before",
    "across",
    "toward",
    "with",
    "from",
    "into",
    "that",
    "this",
    "then",
    "they",
    "have",
    "over",
    "what",
    "when",
    "your",
    "onto",
    "upon",
    "them",
    "were",
    "back",
];

/// Shorter words are left out.
const SHORTEST: usize = 4;

/// A run of letters: TS `/\p{L}+/gu`.
static LETTERS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{L}+").expect("compiles"));

/// A word's key: lower case, its last vowels and soft or hard signs cut, then its first five
/// UTF-16 units, so «кровь», «кровью» and «крови» are one word, and so are «рана» and «раны»,
/// while «перерубает» and «перекатывается» stay two (TS `key`).
fn key(word: &str) -> Vec<u16> {
    let lower = word.to_lowercase();
    let cut = lower.trim_end_matches(|c| "аеёиоуыэюяьъйaeiouy".contains(c));
    cut.encode_utf16().take(5).collect()
}

static PLAIN: LazyLock<HashSet<Vec<u16>>> =
    LazyLock::new(|| GRAMMAR.iter().map(|w| key(w)).collect());

/// A word is a name's when its key starts with the name's key: «волк» covers «волка», «крыса»
/// covers «крысу» (TS `sameWord`).
fn same_word(word: &[u16], name: &[u16]) -> bool {
    if name.len() < 3 {
        word == name
    } else {
        word.starts_with(name)
    }
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Whether a word's first letter is lower case as the TS tests it (`word[0] ===
/// word[0].toLowerCase()`): the first UTF-16 unit, so a letter beyond the BMP always is.
fn starts_lower(word: &str) -> bool {
    word.chars()
        .next()
        .is_none_or(|c| c.len_utf16() == 2 || c.to_lowercase().eq([c]))
}

/// Whether the text before a word ends a sentence: TS `/(^|[.!?…:«"]\s*)$/u`.
fn opens_sentence(before: &str) -> bool {
    before.is_empty()
        || before
            .trim_end_matches(js::is_space)
            .ends_with(['.', '!', '?', '…', ':', '«', '"'])
}

struct Seen {
    word: String,
    lines: usize,
    lower: bool,
}

/// The words that came back across a fight's narration lines (at least two lines each), most
/// repeated first, as each was first written. A name may return: a word only ever written with a
/// capital is left out, and so is every word of `names` (the creatures' names in the run's
/// language, such as «волк», which keeps its word by the voice part's one-thing-one-name rule; TS
/// `repeatedWords`).
pub fn repeated_words(
    lines: &[impl AsRef<str>],
    names: &[impl AsRef<str>],
    limit: usize,
) -> Vec<String> {
    // A name's words, so «волк» also covers «волка», «волку».
    let named: Vec<Vec<u16>> = names
        .iter()
        .flat_map(|n| {
            LETTERS
                .find_iter(n.as_ref())
                .map(|m| m.as_str())
                .collect::<Vec<_>>()
        })
        .filter(|w| utf16_len(w) >= 3)
        .map(key)
        .collect();
    let mut seen: IndexMap<Vec<u16>, Seen> = IndexMap::new();
    for line in lines {
        let line = line.as_ref();
        let mut in_line: HashSet<Vec<u16>> = HashSet::new();
        for found in LETTERS.find_iter(line) {
            let word = found.as_str();
            if utf16_len(word) < SHORTEST {
                continue;
            }
            let stem = key(word);
            if PLAIN.contains(&stem) || named.iter().any(|n| same_word(&stem, n)) {
                continue;
            }
            let entry = seen.entry(stem.clone()).or_insert_with(|| Seen {
                word: word.to_lowercase(),
                lines: 0,
                lower: false,
            });
            // A capital that opens a sentence says nothing about a name: «Клинок …» three times is
            // a repeated opening.
            if opens_sentence(&line[..found.start()]) || starts_lower(word) {
                entry.lower = true;
            }
            if in_line.insert(stem) {
                entry.lines += 1;
            }
        }
    }
    let mut words: Vec<Seen> = seen
        .into_values()
        .filter(|e| e.lines >= 2 && e.lower)
        .collect();
    words.sort_by_key(|e| std::cmp::Reverse(e.lines));
    words.into_iter().take(limit).map(|e| e.word).collect()
}

/// The line a fight's narrate wake carries when its earlier lines repeat words; empty when none do
/// (TS `usedWordsLine`).
pub fn used_words_line(lines: &[impl AsRef<str>], names: &[impl AsRef<str>]) -> Vec<String> {
    let words = repeated_words(lines, names, 15);
    if words.is_empty() {
        return Vec::new();
    }
    vec![format!(
        "Words your lines in this fight have already used more than once: {}. Keep the names of people, places and things; find other verbs and other pictures.",
        words.join(", ")
    )]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_join_a_words_forms() {
        assert_eq!(key("кровью"), key("крови"));
        assert_ne!(key("перерубает"), key("перекатывается"));
    }

    #[test]
    fn repeats_come_back_most_first() {
        let lines = [
            "Кровь на снегу. Волк рычит, кровь капает.",
            "Клинок входит, крови всё больше. Волка шатает.",
            "Клинок звенит.",
        ];
        assert_eq!(repeated_words(&lines, &["волк"], 15), ["кровь", "клинок"]);
        assert!(used_words_line(&lines[..1], &[] as &[&str]).is_empty());
    }
}
