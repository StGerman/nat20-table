//! The narration and speech guards (M6 spec §3.5, AGT-20, AGT-95; TS `game/src/table/guards.ts`,
//! CON-53): checks on free text one seat writes for others, run before anyone else sees it. DM
//! text may give no number for a game statistic (Armor Class, a DC, Hit Points, a bonus), show no
//! roll's modifiers, name no DM-only id of the pack, and cite no roll the log doesn't have. An AI
//! player's lines may give no number for a game statistic either. Other numbers and game words
//! are fine (decision 0064): coin, days, distances, a roll's total. Ids every player is shown
//! (scenes, places, creature handles such as goblin_1) are names. What a filter can't catch, a
//! secret told in plain prose, is the prompt's job and the leak scan's.
//!
//! The patterns were written for JavaScript's regex, with lookarounds, which `regex` has none of:
//! a lookahead is matched as a group after the term and left out of the match, a lookbehind is a
//! check on the character before it, `\d` is `[0-9]`, `\s` is `regex`'s Unicode white space, and
//! an English term folds case with `(?i-u)`.

use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde::Deserialize;

use crate::pack::read::skeleton_file;
use crate::pack::read_json;

/// A text guard: why a line is refused, or `None` when it passes.
pub type TextGuard = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// A guard pattern: `\d` is `[0-9]`, and `\s` also takes U+FEFF, which `regex`'s Unicode white
/// space leaves out, so an invisible byte-order mark can't split a modifier from its roll.
fn re(pattern: &str) -> Regex {
    let pattern = pattern
        .replace(r"\d", "[0-9]")
        .replace(r"\s", r"[\s\x{FEFF}]");
    Regex::new(&pattern).unwrap_or_else(|e| panic!("{pattern}: {e}"))
}

/// A roll citation, `[r12]`: it must name a roll the log has.
static CITATION: LazyLock<Regex> = LazyLock::new(|| re(r"\[r(\d+)\]"));

/// Numbers in words: a game statistic's value said in prose ("AC fifteen", "three hit points
/// left"). They count only beside a game statistic (`hidden_number_in`).
static NUMBER_WORDS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i-u)^(?:one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety|hundred|thousand)$",
    )
});

/// The same in Russian, in every case form (decision 0038), matched against one whole word.
static RUSSIAN_NUMBER_WORDS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)^(?:\p{L}*(?:надцат|десят|двадцат|тридцат|девяност|тысяч)\p{L}*|сорока?|сто|ста|сотн\p{L}*|сотен|двести|триста|четыреста|(?:двух|двум|двумя|тр[её]х|трем|тремя|четыр[её]х|четыр[её]м|четырьмя|пят[ьи]|пятью|шест[ьи]|шестью|сем[ьи]|семью|восемь|восьми|восемью|восьмью|девят[ьи]|девятью)(?:сот|стам|стами|стах)|од(?:ин|на|но|ну|ной|ного|ному|ним|ном)|дв(?:а|е|ух|ум|умя)|тр(?:и|[её]х|[её]м|емя)|четыр(?:е|[её]х|[её]м|ьмя)|пят(?:ь|и|ью)|шест(?:ь|и|ью)|сем(?:ь|и|ью)|вос(?:емь|ьми|емью|ьмью)|девят(?:ь|и|ью))$",
    )
});

/// Which characters a term's lookbehind or lookahead refuses on its side.
#[derive(Clone, Copy)]
enum Side {
    /// Nothing: the term has no lookaround there.
    Any,
    /// `[A-Za-z]`.
    AsciiLetter,
    /// `[A-Z]`.
    AsciiUpper,
    /// `\p{L}`.
    Letter,
}

impl Side {
    /// The lookahead as a group matched after the term.
    fn ahead(self) -> &'static str {
        match self {
            Side::Any => "",
            Side::AsciiLetter => "(?:[^A-Za-z]|$)",
            Side::AsciiUpper => "(?:[^A-Z]|$)",
            Side::Letter => r"(?:\P{L}|$)",
        }
    }

    /// Whether `c` before a term fails its lookbehind.
    fn refuses(self, c: char) -> bool {
        match self {
            Side::Any => false,
            Side::AsciiLetter => c.is_ascii_alphabetic(),
            Side::AsciiUpper => c.is_ascii_uppercase(),
            Side::Letter => crate::text::is_in(&LETTER, c),
        }
    }
}

static LETTER: LazyLock<Regex> = LazyLock::new(|| re(r"^\p{L}$"));
static LETTER_OR_NUMBER: LazyLock<Regex> = LazyLock::new(|| re(r"^[\p{L}\p{N}]$"));

/// A game statistic whose value the table never hears from an agent (Rule 3, spec §3.5). The
/// word alone is fine; a number beside it is refused. A `signed` term counts only a signed number
/// (+4, −1), so "a bonus for the bridge" or "two to hit" is prose.
struct StatTerm {
    /// `(term)` then its lookahead.
    term: Regex,
    behind: Side,
    signed: bool,
}

fn stat(term: &str, behind: Side, ahead: Side, signed: bool) -> StatTerm {
    StatTerm {
        term: re(&format!("({term}){}", ahead.ahead())),
        behind,
        signed,
    }
}

static STAT_TERMS: LazyLock<Vec<StatTerm>> = LazyLock::new(|| {
    use Side::{Any, AsciiLetter as A, AsciiUpper, Letter as L};
    vec![
        stat("(?i-u:armou?r class)", A, A, false),
        stat("(?i-u:ACs?)", A, A, false),
        stat("(?i-u:DCs?)", A, A, false),
        stat("(?i-u:difficulty class)", A, A, false),
        stat("(?i-u:hit points?)", A, A, false),
        stat("(?i-u:HPs?)", A, A, false),
        stat("(?i-u:health)", A, A, false),
        stat("(?i-u:saving throw bonus)", A, A, false),
        stat("(?i-u:save bonus(?:es)?)", A, A, false),
        stat("(?i-u:attack bonus)", A, A, false),
        stat("(?i-u:challenge rating)", A, A, false),
        stat("CRs?", AsciiUpper, A, false),
        stat("(?i-u:bonus(?:es)?)", A, A, true),
        stat("(?i-u:to[- ]hit)", A, A, true),
        // Russian (decision 0038): Armor Class, DC, Hit Points, health, bonuses, challenge rating.
        stat(r"(?i:класс\p{L}* (?:доспех|брон)\p{L}*)", Any, Any, false),
        stat("(?i:КД)", L, L, false),
        stat("(?i:СЛ)", L, L, false),
        stat(r"(?i:класс\p{L}* сложност\p{L}*)", Any, Any, false),
        stat("(?i:хит(?:|а|у|ом|е|ы|ов|ам|ами|ах))", L, L, false),
        stat(r"(?i:хит-?поинт\p{L}*)", L, Any, false),
        stat(r"(?i:очк\p{L}* (?:здоровья|жизни))", Any, Any, false),
        stat(r"(?i:здоровь\p{L}*)", L, Any, false),
        stat("ОЗ", L, L, false),
        stat(
            r"(?i:бонус\p{L}* (?:к )?(?:атак|спас)\p{L}*)",
            Any,
            Any,
            false,
        ),
        stat(
            r"(?i:(?:показател|урове?н)\p{L}* опасности)",
            Any,
            Any,
            false,
        ),
        stat(r"(?i:бонус\p{L}*)", L, Any, true),
        stat("(?i:к попаданию)", L, L, true),
    ]
});

/// Every match of `pattern`, whose group 1 is the match and whose rest is its lookahead, as
/// JavaScript's `matchAll` finds `(?<!behind)match(?=…)`: a start that fails the lookbehind is
/// passed over for the next one.
fn match_all(text: &str, pattern: &Regex, behind: Side) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut from = 0;
    while from <= text.len() {
        let Some(m) = pattern.captures_at(text, from).and_then(|c| c.get(1)) else {
            break;
        };
        let next = m.start() + text[m.start()..].chars().next().map_or(1, char::len_utf8);
        if text[..m.start()]
            .chars()
            .next_back()
            .is_some_and(|c| behind.refuses(c))
        {
            from = next;
            continue;
        }
        found.push((m.start(), m.end()));
        from = if m.end() == m.start() { next } else { m.end() };
    }
    found
}

/// How many words either side of a game statistic a number counts as its value, inside one
/// clause; decision 0064 records the trade.
const STAT_REACH: usize = 10;

/// Where a clause ends: a number past it is about something else. A colon or dash doesn't end
/// one ("AC: 15", «КД — 13»).
fn clause_end(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | ';' | ',')
}

/// A die, `d20` or `2d6`: the dice of a roll are public (protocol §5), not a statistic's value.
static DIE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^\d*[dк]\d+$"));

/// A roll citation as a word (r12): a reference, not a number.
static CITED: LazyLock<Regex> = LazyLock::new(|| re(r"^r\d+$"));

/// The word without the punctuation around it ("15," is 15, "(+4)" is +4, a sign stays): JS
/// `word.replace(/^[^\p{L}\p{N}+−-]+|[^\p{L}\p{N}]+$/gu, "")`.
fn bare_word(word: &str) -> &str {
    let ln = |c: char| crate::text::is_in(&LETTER_OR_NUMBER, c);
    let start = word
        .char_indices()
        .find(|&(_, c)| ln(c) || matches!(c, '+' | '−' | '-'))
        .map_or(word.len(), |(i, _)| i);
    let rest = &word[start..];
    let end = rest
        .char_indices()
        .rfind(|&(_, c)| ln(c))
        .map_or(0, |(i, c)| i + c.len_utf8());
    &rest[..end]
}

/// The words of `text`, bare, empty ones left out.
fn words(text: &str) -> Vec<&str> {
    text.split(char::is_whitespace)
        .map(bare_word)
        .filter(|w| !w.is_empty())
        .collect()
}

/// A number in words, English or Russian, hyphenated ones included ("twenty-two").
fn is_number_word(word: &str) -> bool {
    word.split(['-', '‑'])
        .all(|part| NUMBER_WORDS.is_match(part) || RUSSIAN_NUMBER_WORDS.is_match(part))
}

/// A word that is a number: digits in it (15, 7/10), or a number in words. A die or a citation
/// is not one.
fn is_number(word: &str) -> bool {
    (word.bytes().any(|b| b.is_ascii_digit()) && !DIE.is_match(word) && !CITED.is_match(word))
        || is_number_word(word)
}

/// Whether any word of `text` is a number, in digits or in words (rule N10's check, AGT-127; TS
/// `hasNumber`).
pub fn has_number(text: &str) -> bool {
    words(text).into_iter().any(is_number)
}

/// A signed number: +4, -1, −1.
fn is_signed(word: &str) -> bool {
    let mut chars = word.chars();
    matches!(chars.next(), Some('+' | '−' | '-'))
        && chars.next().is_some_and(|c| c.is_ascii_digit())
}

/// Words before which "one" is a pronoun, not a count: "no one", "which one".
static PRONOUN_ONE: LazyLock<Regex> =
    LazyLock::new(|| re("(?i-u)^(?:no|any|every|each|some|which|the|this|that)$"));
static ONE: LazyLock<Regex> = LazyLock::new(|| re("(?i-u)^one$"));

/// A number beside a game statistic in the same clause (AGT-95, decision 0064): "AC 15", "DC
/// twelve", "has 3 HP", "+4 to hit", «КД 15», «осталось три хита». Numbers elsewhere pass; so do
/// the statistics' names alone.
fn hidden_number_in(text: &str) -> Option<String> {
    let mut nearest: Option<(&str, &str, usize)> = None;
    for term in STAT_TERMS.iter() {
        for (at, end) in match_all(text, &term.term, term.behind) {
            let before = words(text[..at].rsplit(clause_end).next().unwrap_or(""));
            let after = words(text[end..].split(clause_end).next().unwrap_or(""));
            let near_before: Vec<&str> = before.iter().rev().take(STAT_REACH).copied().collect();
            let near_after: Vec<&str> = after.iter().take(STAT_REACH).copied().collect();
            for (index, side) in [near_before, near_after].iter().enumerate() {
                // The word just before side[i] in the text, to tell "no one" from a count.
                let previous = |i: usize| -> &str {
                    if index == 0 {
                        before.len().checked_sub(2 + i).map_or("", |k| before[k])
                    } else {
                        i.checked_sub(1).map_or("", |k| after[k])
                    }
                };
                let distance = side.iter().enumerate().position(|(i, word)| {
                    if term.signed {
                        is_signed(word)
                    } else {
                        is_number(word)
                            && !(ONE.is_match(word) && PRONOUN_ONE.is_match(previous(i)))
                    }
                });
                if let Some(d) = distance
                    && nearest.is_none_or(|(_, _, n)| d < n)
                {
                    nearest = Some((&text[at..end], side[d], d));
                }
            }
        }
    }
    nearest.map(|(term, number, _)| {
        format!(
            "it gives a number for a game statistic ({term}, {number}): the table never hears those"
        )
    })
}

/// A roll written with its modifiers, as the DM's full view shows it: players get a roll's dice,
/// total and outcome only (protocol §5). Group 1 or 2 is the match; what follows group 2 is its
/// lookahead.
static ROLL_MODIFIERS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    vec![
        re(r"((?:\)|\[r\d+\]|\d+)\s*[+\-–−]\s*\d+\s*=\s*\d+)"),
        re(r"(\(\s*\d+\s*[+−]\s*\d+\s*\))"),
        // After a total, an ASCII minus too, as the engine writes a negative modifier.
        re(r"((?:\d+|\[r\d+\])\s*\(\s*\d+\s*-\s*\d+\s*\))"),
        // A roll cited and then modified: a sign glued to its number or a minus sign anywhere, a
        // spaced sign when the number ends the clause (JS `$` under `m`: before a line end).
        re(
            r"(\[r\d+\](?:\s*[+\-–]\d+|\s*−\s*\d+))|(\[r\d+\]\s*[+\-–]\s*\d+)\s*(?:[.!?;:,)—–]|[\n\r\x{2028}\x{2029}]|$)",
        ),
        re(r"((?i)\d*[dк]\d+\s*[+\-−]\s*\d+)"),
    ]
});

fn roll_modifiers_in(text: &str) -> Option<String> {
    ROLL_MODIFIERS.iter().find_map(|pattern| {
        let caps = pattern.captures(text)?;
        let found = caps.get(1).or_else(|| caps.get(2))?;
        Some(format!(
            "it shows a roll's modifiers ({}): give the total only",
            str::trim(found.as_str())
        ))
    })
}

/// Kinds of DM-only data that are no player's business by name (protocol §5).
const DM_ONLY_KINDS: [&str; 9] = [
    "check_resolved",
    "flag_set",
    "hazard_triggered",
    "spawned",
    "creature_placed",
    "hp_fraction_at_most",
    "standing_at_most",
    "leader_down",
    "any_party_bloodied",
];

static LETTERS_THEN_CYRILLIC: LazyLock<Regex> = LazyLock::new(|| re(r"^\p{L}*\p{Script=Cyrillic}"));
static LETTERS_THEN_LATIN: LazyLock<Regex> = LazyLock::new(|| re(r"^\p{L}*\p{Script=Latin}"));
static CYRILLIC: LazyLock<Regex> = LazyLock::new(|| re(r"\p{Script=Cyrillic}"));
static ANY_LETTER: LazyLock<Regex> = LazyLock::new(|| re(r"\p{L}"));
static LATIN: LazyLock<Regex> = LazyLock::new(|| re(r"^\p{Script=Latin}$"));
static LETTER_DIGIT_MARK: LazyLock<Regex> = LazyLock::new(|| re(r"^[\p{L}0-9_:]$"));

// DEPRECATED(CON-56): drop: a guard for a second language (F08 dropped by Stas, 2026-12-11).
/// A word that mixes Cyrillic and Latin letters, such as «Бранnок» (AGT-38): a model's slip
/// between scripts. JS `(?<!\p{L})(?=\p{L}*Cyrillic)(?=\p{L}*Latin)\p{L}+(?!\p{L})`: the first
/// run of letters whose letters, or the character after them, reach both scripts.
fn mixed_script_in(text: &str) -> Option<String> {
    let letter = |c: char| crate::text::is_in(&LETTER, c);
    let mut prev: Option<char> = None;
    for (i, c) in text.char_indices() {
        let starts = letter(c) && !prev.is_some_and(letter);
        prev = Some(c);
        if !starts {
            continue;
        }
        let rest = &text[i..];
        if LETTERS_THEN_CYRILLIC.is_match(rest) && LETTERS_THEN_LATIN.is_match(rest) {
            let end = rest.find(|c: char| !letter(c)).unwrap_or(rest.len());
            return Some(format!(
                "it mixes Russian and Latin letters in one word ({}): write it in one alphabet",
                &rest[..end]
            ));
        }
    }
    None
}

/// A run of letters, digits, `_` and `:`: an id, a handle or a word, as the leak scan reads them.
static TOKEN: LazyLock<Regex> = LazyLock::new(|| re("[A-Za-z0-9_:]+"));

/// A token without the colons around it ("goblin_1:" names goblin_1).
fn bare_token(token: &str) -> &str {
    token.trim_matches(':')
}

/// The text's tokens, and each part of a token with a colon in it.
fn tokens(text: &str) -> Vec<&str> {
    TOKEN
        .find_iter(text)
        .map(|m| bare_token(m.as_str()))
        .flat_map(|token| {
            let mut out = vec![token];
            if token.contains(':') {
                out.extend(token.split(':'));
            }
            out
        })
        .filter(|t| !t.is_empty())
        .collect()
}

/// `text` with each token for which `drop` holds taken out as a space.
fn without(text: &str, drop: impl Fn(&str) -> bool) -> String {
    TOKEN
        .replace_all(text, |c: &regex::Captures<'_>| {
            let token = &c[0];
            if drop(token) {
                " ".to_owned()
            } else {
                token.to_owned()
            }
        })
        .into_owned()
}

/// The text with every shown id taken out, so the digits in goblin_1 don't count as numbers.
fn without_shown(text: &str, shown: &HashSet<String>) -> String {
    without(text, |t| shown.contains(bare_token(t)))
}

/// A pack's ids, split by who may hear them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackIds {
    /// Checks, hazards, encounters, spawns, flags, stat blocks and DM-only kinds.
    pub dm_only: HashSet<String>,
    /// What every player is shown: scene ids, places and creature handles.
    pub shown: HashSet<String>,
}

/// The DM's text guard: refuses a number given for a game statistic, a roll's modifiers,
/// mixed-script words, DM-only ids and unknown roll ids, and in a Russian run a word in Latin
/// letters (AGT-73; TS `narrationGuard`).
pub fn narration_guard(
    ids: PackIds,
    known_roll: impl Fn(&str) -> bool + Send + Sync + 'static,
    russian: bool,
) -> TextGuard {
    Box::new(move |text| {
        for cited in CITATION.captures_iter(text) {
            let id = format!("r{}", &cited[1]);
            if !known_roll(&id) {
                return Some(format!("it cites [{id}], a roll the log doesn't have"));
            }
        }
        let bare = CITATION.replace_all(text, "");
        let secret = tokens(&bare).into_iter().find(|t| ids.dm_only.contains(*t));
        hidden_number_in(&without_shown(&bare, &ids.shown))
            .or_else(|| roll_modifiers_in(text))
            .or_else(|| mixed_script_in(&bare))
            .or_else(|| secret.map(|s| format!("it names {s}, which only the DM knows")))
            .or_else(|| russian.then(|| latin_word_in(&bare, &ids.shown)).flatten())
    })
}

// DEPRECATED(CON-56): drop with `latin_word_in`: guards for a second language (F08 dropped by Stas,
// 2026-12-11).
/// In a Russian run, a line with letters and not one Cyrillic letter (AGT-38): an AI player
/// slipped into English. Shown ids (goblin_1) don't count.
fn english_in(text: &str, shown: &HashSet<String>) -> Option<String> {
    let words = without_shown(text, shown);
    (ANY_LETTER.is_match(&words) && !CYRILLIC.is_match(&words))
        .then(|| "it is in English: say it in Russian".to_owned())
}

/// An id (with an `_`, a digit or a `:`) every player is shown, such as goblin_1: a name, in any
/// alphabet.
fn shown_id(token: &str, shown: &HashSet<String>) -> bool {
    token.contains(|c: char| c == '_' || c == ':' || c.is_ascii_digit()) && shown.contains(token)
}

/// The answer words a player writes in Latin letters by its prompt (party talk §4.3).
const HAND_WORDS: [&str; 4] = ["SPEAK", "BOTH", "ACT", "PASS"];

/// In a Russian run, a word in Latin letters beside Russian ones (AGT-73, decision 0060 F7). Ids
/// every player is shown are names and pass. JS
/// `(?<![\p{L}\d_:])\p{Script=Latin}{2,}(?![\p{L}\d_:])`: the first start not after a letter,
/// digit, `_` or `:`, whose run of Latin-script characters, cut back as far as two, is not
/// followed by one.
fn latin_word_in(text: &str, shown: &HashSet<String>) -> Option<String> {
    let words = without(text, |t| {
        shown_id(bare_token(t), shown) || HAND_WORDS.contains(&t)
    });
    let edge = |c: char| crate::text::is_in(&LETTER_DIGIT_MARK, c);
    let latin = |c: char| crate::text::is_in(&LATIN, c);
    let chars: Vec<(usize, char)> = words.char_indices().collect();
    for (k, &(start, c)) in chars.iter().enumerate() {
        if !latin(c) || (k > 0 && edge(chars[k - 1].1)) {
            continue;
        }
        let run = chars[k..].iter().take_while(|(_, c)| latin(*c)).count();
        for len in (2..=run).rev() {
            let after = chars.get(k + len).map(|&(_, c)| c);
            if !after.is_some_and(edge) {
                let end = chars.get(k + len).map_or(words.len(), |&(i, _)| i);
                return Some(format!(
                    "it has a word in Latin letters ({}): write it in Russian",
                    &words[start..end]
                ));
            }
        }
    }
    None
}

/// A handle as the engine and the pack write one: lowercase letters, digits and `_`, starting
/// with a letter.
fn is_handle(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// An AI player's text guard: refuses a number given for a game statistic, a roll's modifiers
/// and mixed-script words, and in a Russian run a line with no Russian in it or a word in Latin
/// letters (TS `speechGuard`).
pub fn speech_guard(
    shown: HashSet<String>,
    russian: bool,
    dm_only: Option<HashSet<String>>,
) -> TextGuard {
    Box::new(move |text| {
        // A lone handle is whom a line is said to (AGT-84), not words: it passes unless it is an
        // id only the DM knows.
        if is_handle(text) {
            return dm_only
                .as_ref()
                .is_some_and(|d| d.contains(text))
                .then(|| format!("it names {text}, which only the DM knows"));
        }
        hidden_number_in(&without_shown(&CITATION.replace_all(text, ""), &shown))
            .or_else(|| roll_modifiers_in(text))
            .or_else(|| mixed_script_in(text))
            .or_else(|| {
                if russian {
                    english_in(text, &shown).or_else(|| latin_word_in(text, &shown))
                } else {
                    None
                }
            })
    })
}

#[derive(Deserialize)]
struct Creature {
    handle: String,
    #[serde(default)]
    monster: Option<String>,
}

#[derive(Deserialize)]
struct Consequence {
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    flag: Option<String>,
}

#[derive(Deserialize)]
struct Test {
    id: String,
    #[serde(default, deserialize_with = "list")]
    on_success: Vec<Consequence>,
    #[serde(default, deserialize_with = "list")]
    on_failure: Vec<Consequence>,
}

#[derive(Deserialize)]
struct Surprise {
    #[serde(default)]
    when_flag: Option<String>,
}

#[derive(Deserialize)]
struct Encounter {
    id: String,
    #[serde(default)]
    surprise: Option<Surprise>,
}

#[derive(Deserialize)]
struct SpawnWhen {
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    flag: Option<String>,
    #[serde(default)]
    unless: Option<String>,
}

#[derive(Deserialize)]
struct Spawn {
    id: String,
    #[serde(default)]
    when: Option<SpawnWhen>,
    #[serde(default, deserialize_with = "list")]
    creatures: Vec<Creature>,
}

#[derive(Deserialize)]
struct Anchor {
    id: String,
}

#[derive(Deserialize)]
struct SceneIds {
    id: String,
    #[serde(default, deserialize_with = "list")]
    anchors: Vec<Anchor>,
    #[serde(default, deserialize_with = "list")]
    creatures: Vec<Creature>,
    #[serde(default, deserialize_with = "list")]
    checks: Vec<Test>,
    #[serde(default, deserialize_with = "list")]
    hazards: Vec<Test>,
    #[serde(default, deserialize_with = "list")]
    encounters: Vec<Encounter>,
    #[serde(default, deserialize_with = "list")]
    spawns: Vec<Spawn>,
}

#[derive(Deserialize)]
struct StatBlock {
    id: String,
    monster: String,
}

#[derive(Deserialize)]
struct Skeleton {
    #[serde(default, deserialize_with = "list")]
    stat_blocks: Vec<StatBlock>,
}

/// A list as the TS reads it with `?? []`: left out or `null` is empty.
fn list<'de, D, T>(de: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(de)?.unwrap_or_default())
}

/// The last part of a monster id, after its last `.` or `:`.
fn monster_id(monster: &str) -> &str {
    monster.rsplit(['.', ':']).next().unwrap_or(monster)
}

/// The ids of the scenes in `pack/scenes/`. DM-only: checks, hazards, encounters, spawns, flags
/// and monster stat blocks, less any id a player is shown anyway (a scene, anchor or creature
/// handle). As in the leak scan, only ids with an `_`, a digit or a `:` are kept: a plain-word id
/// can't be told from prose. The surrender trigger kinds and DM-only event kinds are added (TS
/// `packIds`).
pub fn pack_ids(pack: &Path) -> Result<PackIds, String> {
    let dir = pack.join("scenes");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .map(|entry| {
            let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
            entry
                .file_name()
                .into_string()
                .map_err(|name| format!("{}: {name:?} is not UTF-8", dir.display()))
        })
        .collect::<Result<Vec<String>, String>>()?
        .into_iter()
        .filter(|f| f.ends_with(".json"))
        .collect();
    files.sort();
    let mut hidden: HashSet<String> = DM_ONLY_KINDS.iter().map(|k| (*k).to_owned()).collect();
    let mut shown: HashSet<String> = HashSet::new();
    let creature = |c: &Creature, shown: &mut HashSet<String>, hidden: &mut HashSet<String>| {
        shown.insert(c.handle.clone());
        if let Some(m) = &c.monster {
            hidden.insert(monster_id(m).to_owned());
        }
    };
    for file in files {
        let scene: SceneIds = read_json(&dir.join(&file))?;
        shown.insert(scene.id.clone());
        shown.extend(scene.anchors.iter().map(|a| a.id.clone()));
        for c in &scene.creatures {
            creature(c, &mut shown, &mut hidden);
        }
        for test in scene.checks.iter().chain(&scene.hazards) {
            hidden.insert(test.id.clone());
            for c in test.on_success.iter().chain(&test.on_failure) {
                if c.kind.as_deref() == Some("flag")
                    && let Some(flag) = c.flag.as_ref().filter(|f| !f.is_empty())
                {
                    hidden.insert(flag.clone());
                }
            }
        }
        for e in &scene.encounters {
            hidden.insert(e.id.clone());
            if let Some(flag) = e
                .surprise
                .as_ref()
                .and_then(|s| s.when_flag.as_ref())
                .filter(|f| !f.is_empty())
            {
                hidden.insert(flag.clone());
            }
        }
        for s in &scene.spawns {
            hidden.insert(s.id.clone());
            if let Some(when) = &s.when {
                if when.kind.as_deref() == Some("flag")
                    && let Some(flag) = when.flag.as_ref().filter(|f| !f.is_empty())
                {
                    hidden.insert(flag.clone());
                }
                if let Some(unless) = when.unless.as_ref().filter(|u| !u.is_empty()) {
                    hidden.insert(unless.clone());
                }
            }
            for c in &s.creatures {
                creature(c, &mut shown, &mut hidden);
            }
        }
    }
    // The adventure's creature list (AGT-24): its entry ids and stat blocks are DM-only too.
    let skeleton = skeleton_file(pack);
    if skeleton.exists() {
        let file: Skeleton = read_json(&skeleton)?;
        for entry in &file.stat_blocks {
            hidden.insert(entry.id.clone());
            hidden.insert(monster_id(&entry.monster).to_owned());
        }
    }
    let dm_only = hidden
        .into_iter()
        .filter(|id| {
            !shown.contains(id) && id.contains(|c: char| c == '_' || c == ':' || c.is_ascii_digit())
        })
        .collect();
    Ok(PackIds { dm_only, shown })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_order_mark_does_not_hide_a_roll_modifier() {
        assert!(roll_modifiers_in("[r1] +5.").is_some());
        assert!(roll_modifiers_in("[r1]\u{FEFF}+5.").is_some());
    }
}
