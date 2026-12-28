// DEPRECATED(AGT-178): drop: who speaks next in talk goes into the agents' prompts (F34, Stas,
// 2026-12-11; decision 0123).
//! Who takes the floor in a talk round out of combat (party talk §4.2 to §4.4, decisions 0039,
//! 0040 and 0049; TS `game/src/table/floor.ts`, CON-53). Pure functions: the loop reads the
//! human's and the DM's lines, wakes the players, and asks these who goes first, what each raised
//! hand says, in which order the speakers go, and whom a line spoken to a companion hands the
//! floor to. The patterns are `regex`'s, with its Unicode `\s` and simple case
//! folding.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

use nat20_api_contract::Handle;
use regex::Regex;
use serde::{Deserialize, Serialize};

/// A line as its character says it, finished in the hand wake: the table hears it as written, with
/// no floor wake (decision 0167).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandLine {
    /// Whom it is spoken to, as the player wrote it after the word: a companion's handle, or a name.
    pub to: Option<String>,
    /// The words.
    pub text: String,
}

/// What a player answers a hand wake with: speak, speak and act, act without a word, or pass.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Hand {
    /// Speak.
    Speak {
        /// The line. None when the player raised a hand without one, and says it on the floor.
        line: Option<HandLine>,
    },
    /// Speak and act.
    Both {
        /// The line. None when it or the deed is missing, and the player says both on the floor.
        line: Option<HandLine>,
        /// What the character does, or what the player wrote in place of the two.
        deed: String,
    },
    /// Act without a word.
    Act {
        /// What the character does: the first sentence after the word.
        intent: String,
        /// The rest, which is never declared.
        why: String,
    },
    /// Pass.
    Pass {
        /// Half a sentence of why.
        why: String,
    },
    /// An answer that isn't one of the four: the player passes.
    Unread {
        /// The answer, trimmed.
        text: String,
    },
}

impl Hand {
    /// Whether the hand is raised to speak: SPEAK or BOTH.
    pub fn speaks(&self) -> bool {
        matches!(self, Hand::Speak { .. } | Hand::Both { .. })
    }

    /// The line it came with and the deed beside it, when the table can hear it without a floor
    /// wake.
    pub fn ready(&self) -> Option<(&HandLine, Option<&str>)> {
        match self {
            Hand::Speak { line } => line.as_ref().map(|l| (l, None)),
            Hand::Both { line, deed } => line.as_ref().map(|l| (l, Some(deed.as_str()))),
            _ => None,
        }
    }
}

/// Reads a hand wake's answer: `SPEAK: <the line>`, `BOTH: <the line>` with the deed on the next
/// line, `ACT: <what the character does>` or `PASS`, in Latin letters. A line spoken to someone
/// names them before the colon (`SPEAK to ilsa: …`). For ACT the intent is the first sentence after
/// the word, and the rest is the why, which is never declared («ACT: Марен перевязывает Снитта. —
/// Пусть будет должен.»); for PASS everything after the word is the why.
pub fn hand_answer(text: &str) -> Hand {
    let unread = || Hand::Unread {
        text: str::trim(text).to_owned(),
    };
    let Some((word, rest)) = answer(text, &["SPEAK", "BOTH", "ACT", "PASS"]) else {
        return unread();
    };
    if word == "SPEAK" || word == "BOTH" {
        let (line, deed) = spoken(rest);
        return match (word, line) {
            ("SPEAK", line) => Hand::Speak { line },
            // A deed run into the line would be said aloud, so such an answer goes to the floor.
            (_, Some(line)) if deed.is_empty() => Hand::Both {
                line: None,
                deed: line.text,
            },
            (_, line) => Hand::Both { line, deed },
        };
    }
    let rest = str::trim(closing_quotes_cut(rest));
    if word == "ACT" {
        let mut lines = rest.split('\n');
        let first = str::trim(lines.next().unwrap_or(""));
        let (intent, said) = match first_sentence(first) {
            Some((sentence, said)) => (sentence, Some(said)),
            None => (first, None),
        };
        let intent = str::trim(intent);
        let why: Vec<&str> = said
            .into_iter()
            .chain(lines)
            .filter(|s| !s.is_empty())
            .collect();
        let why = str::trim(&crate::text::one_space(&why.join(" "))).to_owned();
        return if intent.is_empty() {
            unread()
        } else {
            Hand::Act {
                intent: intent.to_owned(),
                why,
            }
        };
    }
    Hand::Pass {
        why: crate::text::one_space(rest),
    }
}

/// The line of a SPEAK or BOTH answer and what the player wrote after it. The line ends with its
/// quotes when it stands in quotes («Стой!» Марен поднимает руку.), else with its row.
fn spoken(rest: &str) -> (Option<HandLine>, String) {
    let (to, rest) = addressee(rest);
    let (row, after) = rest.split_once('\n').unwrap_or((rest, ""));
    let row = str::trim(row);
    let quoted = in_quotes(row);
    let (text, beside) = quoted.unwrap_or((row, ""));
    let text = text.trim_end_matches('*');
    // The closing quote of an answer that stood in quotes whole, not of a word in the line.
    let unpaired =
        text.matches('"').count() % 2 == 1 || (text.ends_with('”') && !text.contains('“'));
    let text = if unpaired {
        closing_quotes_cut(text)
    } else {
        text
    };
    // Russian puts the full stop after the quotes («Колесо не убежит».): it comes back in.
    let stop = quoted.is_some() && text.ends_with(char::is_alphanumeric);
    let text = format!("{text}{}", if stop { "." } else { "" });
    let line = Some(crate::text::one_space(str::trim(&text)))
        .filter(|t| t.contains(char::is_alphanumeric))
        .map(|text| HandLine { to, text });
    let after = crate::text::one_space(&format!("{beside} {after}"));
    let after = after.trim_matches(|c: char| c.is_whitespace() || "—–-*|".contains(c));
    (line, after.to_owned())
}

/// Whom the line is spoken to, `to <up to three words>:` before it, and the line.
fn addressee(rest: &str) -> (Option<String>, &str) {
    let named = rest.strip_prefix("to ").and_then(|r| r.split_once(':'));
    match named {
        Some((to, line))
            if !to.contains(['.', '!', '?', ',', '\n']) && to.split_whitespace().count() <= 3 =>
        {
            let to = to.trim_matches(|c: char| c.is_whitespace() || "*\"“”«»".contains(c));
            (
                Some(to.to_owned()).filter(|t| !t.is_empty()),
                line.trim_start_matches(['*', ' ']),
            )
        }
        _ => (None, rest),
    }
}

/// A row that opens with a quoted line: the words inside the quotes, and what stands after them.
/// None when the quotes only hold a word of the line («Указание» тут не поможет).
fn in_quotes(row: &str) -> Option<(&str, &str)> {
    let open = row.chars().next()?;
    let close = match open {
        '«' => '»',
        '“' => '”',
        '"' => '"',
        _ => return None,
    };
    let mut depth = 0_u32;
    let end = row.char_indices().find_map(|(at, c)| {
        if c == close && depth == 1 {
            return Some(at);
        }
        if c == open {
            depth += 1;
        } else if c == close {
            depth = depth.saturating_sub(1);
        }
        None
    })?;
    let stop = |c: char| matches!(c, '.' | '!' | '?' | '…');
    let inside = &row[open.len_utf8()..end];
    let after = &row[end + close.len_utf8()..];
    let beside = after.trim_start_matches(|c: char| stop(c) || c == ',' || c.is_whitespace());
    let whole = beside.is_empty() || inside.ends_with(stop) || after.starts_with(stop);
    whole.then_some((inside, beside))
}

/// What a companion answers when a surrender is left to it (decision 0162): `SPARE` accepts it,
/// `FIGHT` fights on, and anything else leaves it where it was.
pub fn surrender_answer(text: &str) -> Option<bool> {
    answer(text, &["SPARE", "FIGHT"]).map(|(word, _)| word == "SPARE")
}

/// TS `ANSWER`, `/^\s*["“*]*\s*(SPEAK|BOTH|ACT|PASS)\b["”*]*\s*[:.,\-–—]?\s*(.*)$/is`: the word
/// and what follows it. Every part before `(.*)` is greedy and nothing after it can fail, so the
/// first way through is the match.
fn answer<'a>(text: &'a str, words: &[&'static str]) -> Option<(&'static str, &'a str)> {
    let s = text.trim_start_matches(char::is_whitespace);
    let s = s.trim_start_matches(['"', '“', '*']);
    let s = s.trim_start_matches(char::is_whitespace);
    let word = words
        .iter()
        .copied()
        .find(|w| s.get(..w.len()).is_some_and(|h| h.eq_ignore_ascii_case(w)))?;
    let after = &s[word.len()..];
    // `\b` with no `u` flag: an ASCII word character may not follow.
    if after
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return None;
    }
    let after = after.trim_start_matches(['"', '”', '*']);
    let after = after.trim_start_matches(char::is_whitespace);
    let after = after
        .strip_prefix([':', '.', ',', '-', '–', '—'])
        .unwrap_or(after);
    Some((word, after.trim_start_matches(char::is_whitespace)))
}

/// TS `.replace(/["”*]+\s*$/, "")`: closing quotes or stars at the end, and the space after them, cut.
fn closing_quotes_cut(s: &str) -> &str {
    let spaced = s.trim_end_matches(char::is_whitespace);
    let cut = spaced.trim_end_matches(['"', '”', '*']);
    if cut.len() < spaced.len() { cut } else { s }
}

/// TS `/^(.+?[.!?…]+)\s+(.+)$/s` on a trimmed line: the shortest start that ends a sentence and is
/// followed by space and more, and that more.
fn first_sentence(s: &str) -> Option<(&str, &str)> {
    let stop = |c: char| matches!(c, '.' | '!' | '?' | '…');
    for (at, c) in s.char_indices().skip(1) {
        if !stop(c) {
            continue;
        }
        let end = s[at..].find(|c| !stop(c)).map_or(s.len(), |n| at + n);
        let after = &s[end..];
        let more = after.trim_start_matches(char::is_whitespace);
        if more.len() < after.len() && !more.is_empty() {
            return Some((&s[..end], more));
        }
    }
    None
}

/// A line the loop reads for names: the human's names anyone it mentions; the DM's only those it
/// speaks to.
#[derive(Debug, Clone, Default)]
pub struct NamingLine {
    /// The line.
    pub text: String,
    /// Only a name the line speaks to counts («Ильса, что скажешь?»), not one it tells about
    /// («Ильса читает»).
    pub address_only: bool,
}

/// JavaScript's `[\p{L}\p{N}_]` (TS `NOT_WORD`, which names what may not stand beside a name).
const WORD: &str = r"\p{L}\p{N}_";

/// A sentence that speaks to someone: a question or an exclamation, a second-person word (ты,
/// твой, вы, you), or a Russian verb in the second person singular («скажешь», «видишь»). The
/// verb needs two letters before its ending, so «лишь» and «тишь» don't count (TS `SPOKEN_TO`;
/// only whether it matches is asked, so a lookaround can become a character or an end).
static SPOKEN_TO: LazyLock<Regex> = LazyLock::new(|| {
    let pronouns = "ты|тебе|тебя|тобой|твой|твоя|твоё|твое|твои|твоего|твоей|твоих|вы|вам|вас|ваш|ваша|ваши|you|your|yours";
    Regex::new(&format!(
        r"(?i)[?!]|(?:^|[^{WORD}])(?:{pronouns})(?:[^{WORD}]|$)|\p{{L}}{{2}}(?:ешь|ёшь|ишь)(?:[^{WORD}]|$)"
    ))
    .expect("SPOKEN_TO compiles")
});

/// One character of `WORD`, under `i` as the TS's `iu` reads a class: any character whose case
/// fold is in it.
static WORD_CHAR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("(?i)^[{WORD}]$")).expect("WORD_CHAR compiles"));

/// A sentence: TS `/[^.!?…]+[.!?…]*["»”]*/gu`.
static SENTENCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"[^.!?…]+[.!?…]*["»”]*"#).expect("SENTENCE compiles"));

/// Where `form` first stands in `text` as a whole word, ignoring case («Торве» in «скажи Торве»,
/// not inside «Торвеля»), or `None`. With `address_only`, only where it is spoken to: after the
/// start of a sentence, a quote, a dash or a comma and followed by a comma, `!` or `?` («Ильса,
/// твой ход», «Брен, Торва, за мной!»), or closing a sentence after a comma («Что скажешь,
/// Ильса.»), and only in a sentence that speaks to someone (`SPOKEN_TO`). The place is a byte
/// offset, which orders as the TS's UTF-16 index does (TS `findName`).
fn find_name(text: &str, form: &str, address_only: bool) -> Option<usize> {
    let pattern = name_pattern(form, address_only)?;
    if !address_only {
        let find = |from| pattern.find_at(text, from).map(|m| (m.start(), m.end()));
        return crate::text::find_whole(text, find, |c| crate::text::is_in(&WORD_CHAR, c));
    }
    SENTENCE.find_iter(text).find_map(|sentence| {
        if !SPOKEN_TO.is_match(sentence.as_str()) {
            return None;
        }
        pattern
            .find(sentence.as_str())
            .map(|m| sentence.start() + m.start())
    })
}

/// A name's pattern: the form alone, or as spoken to. Each is made once per form and kept, since
/// the loop asks for the same few names every talk round; past `KEPT` patterns the kept ones are
/// dropped and made again as asked, so a server that hosts many packs over weeks stays small.
fn name_pattern(form: &str, address_only: bool) -> Option<Regex> {
    const KEPT: usize = 4096;
    static MADE: LazyLock<Mutex<HashMap<(String, bool), Regex>>> = LazyLock::new(Mutex::default);
    // A panic elsewhere while the lock was held leaves the patterns as good as they were.
    let made = || MADE.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (form.to_owned(), address_only);
    if let Some(pattern) = made().get(&key) {
        return Some(pattern.clone());
    }
    let name = regex::escape(form);
    let s = r"\s";
    let pattern = if address_only {
        format!(
            r#"(?:^|[,.!?…:;—–«"“(]){s}*(?i:{name}){s}*[,!?]|,{s}*(?i:{name}){s}*(?:[.!?…»”"]|$)"#
        )
    } else {
        format!("(?i:{name})")
    };
    let pattern = Regex::new(&pattern).ok()?;
    let mut kept = made();
    if kept.len() >= KEPT {
        kept.clear();
    }
    kept.insert(key, pattern.clone());
    Some(pattern)
}

/// The question a narration closes on, and what stands before it: the last sentence, when it is
/// the Narrator's own and asks. A question inside a person's words («Кит, ты идёшь?») ends with its
/// quote, so it is not one.
pub fn closing_question(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_end();
    let last = SENTENCE.find_iter(text).last()?;
    (last.end() == text.len() && text.ends_with('?')).then(|| text.split_at(last.start()))
}

/// The AI players named in `lines` (the human's line, then the DM's last narration), in the order
/// they are first named: earlier lines first, then by position. `names` gives each player's forms
/// (its handle, its card's name, and the pack's `names`, Russian cases included); a player missing
/// from `names` is matched by its handle (TS `namedIn`).
pub fn named_in(
    lines: &[NamingLine],
    players: &[Handle],
    names: &HashMap<Handle, Vec<String>>,
) -> Vec<Handle> {
    let mut found: Vec<(usize, usize, &Handle)> = Vec::new();
    for handle in players {
        let own = [handle.0.clone()];
        let forms = names.get(handle).map_or(&own[..], Vec::as_slice);
        for (i, line) in lines.iter().enumerate() {
            let at = forms
                .iter()
                .filter_map(|form| find_name(&line.text, form, line.address_only))
                .min();
            if let Some(at) = at {
                found.push((i, at, handle));
                break;
            }
        }
    }
    found.sort_by_key(|&(line, at, _)| (line, at));
    found.into_iter().map(|(_, _, h)| h.clone()).collect()
}

/// The players who raised a hand to speak (SPEAK or BOTH), in seat order shifted by one each talk
/// round: the shift only breaks ties, it never decides who talks (party talk §4.2.6; TS
/// `speakingOrder`).
pub fn speaking_order(hands: &HashMap<Handle, Hand>, seats: &[Handle], round: i64) -> Vec<Handle> {
    let n = seats.len();
    let shift = if n == 0 {
        0
    } else {
        round.rem_euclid(n as i64) as usize
    };
    seats[shift..]
        .iter()
        .chain(&seats[..shift])
        .filter(|h| hands.get(*h).is_some_and(Hand::speaks))
        .cloned()
        .collect()
}

/// A line an AI player spoke to a companion with `say`'s `to` (party talk §4.4, decision 0040).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    /// Who spoke.
    pub from: Handle,
    /// To whom.
    pub to: Handle,
}

/// The address that made a round's hand-off; `raised` when its addressee still had a hand up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HandedOff {
    /// Who spoke.
    pub from: Handle,
    /// To whom.
    pub to: Handle,
    /// Whether the addressee still had a hand up.
    pub raised: bool,
}

/// The rest of a talk round after a floor wake's addresses ([`hand_off`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AfterAddresses {
    /// The raised hands still to speak, in order; a moved addressee is first.
    pub queue: Vec<Handle>,
    /// The round's one hand-off, when these addresses made it: its addressee has the floor next.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handed_to: Option<HandedOff>,
    /// Addressees the hand-off didn't reach and who don't speak this round: they have the floor
    /// first next round.
    pub carried: Vec<Handle>,
}

/// What the addresses made in one floor wake do to the rest of the round (party talk §4.4,
/// decision 0040). Only an AI player in `players` is ever handed the floor; the human's character
/// hears its line and nobody waits for it. The round has one hand-off, made by its first address,
/// whatever its form: an addressee whose hand is still up moves to the front of `queue`, and one
/// with no hand up goes to the front for a floor wake of its own. An address after the hand-off is
/// used is carried to the next round, unless its addressee still speaks in this one (TS
/// `handOff`).
pub fn hand_off(
    addresses: &[Address],
    queue: &[Handle],
    players: &[Handle],
    mut used: bool,
) -> AfterAddresses {
    let mut rest = queue.to_vec();
    let mut carried: Vec<Handle> = Vec::new();
    let mut handed_to = None;
    for address in addresses {
        if !players.contains(&address.to) || address.to == address.from {
            continue;
        }
        let raised = rest.contains(&address.to);
        if !used {
            used = true;
            handed_to = Some(HandedOff {
                from: address.from.clone(),
                to: address.to.clone(),
                raised,
            });
            if let Some(at) = rest.iter().position(|h| h == &address.to) {
                rest.remove(at);
            }
            rest.insert(0, address.to.clone());
        } else if !raised && !carried.contains(&address.to) {
            carried.push(address.to.clone());
        }
    }
    AfterAddresses {
        queue: rest,
        handed_to,
        carried,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(s: &str) -> Handle {
        Handle(s.into())
    }

    #[test]
    fn hands_read_as_the_ts_does() {
        assert_eq!(
            hand_answer("ACT: Марен перевязывает Снитта. — Пусть будет должен."),
            Hand::Act {
                intent: "Марен перевязывает Снитта.".into(),
                why: "— Пусть будет должен.".into()
            }
        );
        assert_eq!(
            hand_answer("PASSED"),
            Hand::Unread {
                text: "PASSED".into()
            }
        );
    }

    /// A raised hand as (to, line, deed), or None when it goes to the floor for its words.
    fn ready(answer: &str) -> Option<(Option<String>, String, Option<String>)> {
        let hand = hand_answer(answer);
        assert!(hand.speaks(), "{answer}");
        hand.ready()
            .map(|(l, deed)| (l.to.clone(), l.text.clone(), deed.map(str::to_owned)))
    }

    #[test]
    fn a_raised_hand_comes_with_its_line() {
        let cases = [
            ("SPEAK: Кто видел её утром?", None, "Кто видел её утром?"),
            ("  **SPEAK** — Кто  видел её?", None, "Кто видел её?"),
            (
                "SPEAK to ilsa: Пишешь опять?",
                Some("ilsa"),
                "Пишешь опять?",
            ),
            (
                "SPEAK to Бертил Пелл: «Где она?»",
                Some("Бертил Пелл"),
                "Где она?",
            ),
            (
                "**SPEAK to kit:** Hold the light.",
                Some("kit"),
                "Hold the light.",
            ),
            ("SPEAK: To the mill: now.", None, "To the mill: now."),
            ("SPEAK: «Передохнуть бы».", None, "Передохнуть бы."),
            (
                "SPEAK: «Указание» тут не поможет.",
                None,
                "«Указание» тут не поможет.",
            ),
            (
                "SPEAK: Он сказал «нет» и ушёл.\nХочу поддразнить Торву.",
                None,
                "Он сказал «нет» и ушёл.",
            ),
            ("\"SPEAK: Hold.\"", None, "Hold."),
            ("SPEAK: He said \"no\"", None, "He said \"no\""),
        ];
        for (answer, to, line) in cases {
            let want = Some((to.map(str::to_owned), line.to_owned(), None));
            assert_eq!(ready(answer), want, "{answer}");
        }
    }

    #[test]
    fn a_line_and_a_deed_come_apart() {
        let kit = Some("Кит встаёт у двери.".to_owned());
        let line = "Дай мне вывести Венну.".to_owned();
        for answer in [
            "BOTH: Дай мне вывести Венну.\nКит встаёт у двери.",
            "BOTH: «Дай мне вывести Венну.» Кит встаёт у двери.",
            "BOTH: «Дай мне вывести Венну.»\n— Кит встаёт у двери.",
        ] {
            assert_eq!(ready(answer), Some((None, line.clone(), kit.clone())));
        }
        let to = "BOTH to torva: Дай мне вывести Венну.\nКит встаёт у двери.";
        assert_eq!(ready(to), Some((Some("torva".into()), line, kit)));
    }

    /// A hand with no line of its own, and a deed run into the line, are said on the floor.
    #[test]
    fn a_hand_without_its_line_takes_the_floor() {
        for answer in [
            "SPEAK",
            "BOTH",
            "SPEAK: …",
            "BOTH: Отвечу торговке и расплачусь за хлеб.",
        ] {
            assert_eq!(ready(answer), None, "{answer}");
        }
    }

    #[test]
    fn a_name_counts_when_spoken_to() {
        let names = HashMap::from([(h("ilsa"), vec!["Ильса".to_owned()])]);
        let dm = |text: &str| NamingLine {
            text: text.into(),
            address_only: true,
        };
        let players = [h("ilsa")];
        assert_eq!(
            named_in(&[dm("Ильса, твой ход.")], &players, &names),
            [h("ilsa")]
        );
        assert!(named_in(&[dm("Ильса читает табличку.")], &players, &names).is_empty());
        assert!(
            named_in(
                &[dm("Ильса, присев у двери, читает табличку.")],
                &players,
                &names
            )
            .is_empty()
        );
    }

    /// The Mill of 2026-12-25: the Narrator's own last question, not one a person in the story asks.
    #[test]
    fn a_narration_closes_on_the_narrators_own_question() {
        let line = "Венна кивает Киту: «Крестики ставь с краю, со стороны дороги». Брен, сколько ты отсчитываешь Киту и Ильзе?";
        let (before, question) = closing_question(line).expect("a question");
        assert!(before.ends_with("дороги». ") || before.ends_with("дороги»."));
        assert_eq!(
            question.trim(),
            "Брен, сколько ты отсчитываешь Киту и Ильзе?"
        );
        for line in [
            "Гоблин смотрит на Кита: «Кит, ты скажешь ей, чтоб не била?»",
            "Кит, сколько ты отдаёшь? Бертил ждёт.",
            "Бертил ждёт.",
            "",
        ] {
            assert_eq!(closing_question(line), None, "{line}");
        }
    }

    #[test]
    fn a_surrender_answer_is_one_of_two_words() {
        assert_eq!(surrender_answer("SPARE"), Some(true));
        assert_eq!(surrender_answer("**Fight** — он врёт"), Some(false));
        assert_eq!(surrender_answer("SPARED"), None);
        assert_eq!(surrender_answer("Кит опускает меч."), None);
    }

    #[test]
    fn the_first_address_hands_the_floor_off() {
        let after = hand_off(
            &[
                Address {
                    from: h("a"),
                    to: h("c"),
                },
                Address {
                    from: h("a"),
                    to: h("b"),
                },
            ],
            &[h("b")],
            &[h("a"), h("b"), h("c")],
            false,
        );
        assert_eq!(after.queue, [h("c"), h("b")]);
        assert!(after.handed_to.is_some_and(|t| !t.raised));
        assert!(after.carried.is_empty());
    }
}
