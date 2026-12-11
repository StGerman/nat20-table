// DEPRECATED(CON-56): replace with plain Rust and serde_json: JavaScript's number, trim, regex and
// sort rules only kept output byte-equal to TS (N02 dropped by Stas, 2026-12-11).
//! What JavaScript means by a few things the ported TS relies on, where Rust means something else:
//! `\s` and `trim()`, a word standing whole between lookarounds, `Math.round`, the number
//! `JSON.parse` reads for an `f32` the engine wrote, and `localeCompare` on ids.

use regex::Regex;

/// JavaScript's `\s` as a regex class: its WhiteSpace and LineTerminator, which has U+FEFF and
/// not U+0085, unlike Rust's `\s`.
pub(crate) const SPACE: &str = r"[\t\n\x0B\x0C\r \x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]";

/// Whether `c` is in JavaScript's `\s`.
pub(crate) fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\x0B' | '\x0C' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// JavaScript's `String.prototype.trim`.
pub(crate) fn trim(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// JavaScript's `s.replace(/\s+/g, " ")`: every run of white space as one space.
pub(crate) fn one_space(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for c in s.chars() {
        if is_space(c) {
            if !space {
                out.push(' ');
            }
            space = true;
        } else {
            out.push(c);
            space = false;
        }
    }
    out
}

/// Where a word first stands in `text` with no character on either side for which `inside` is
/// true: JavaScript's `(?<!X)word(?!X)`, which `regex` has no lookarounds for. `find(from)` gives
/// the word's first match at or after byte `from`, as `(start, end)`; every match start is tried,
/// so an overlapping later one is found when an earlier one fails its sides.
pub(crate) fn find_whole(
    text: &str,
    find: impl Fn(usize) -> Option<(usize, usize)>,
    inside: impl Fn(char) -> bool,
) -> Option<usize> {
    let mut from = 0;
    while from <= text.len() {
        let (start, end) = find(from)?;
        let before = text[..start].chars().next_back();
        let after = text[end..].chars().next();
        if !before.is_some_and(&inside) && !after.is_some_and(&inside) {
            return Some(start);
        }
        from = start + text[start..].chars().next().map_or(1, char::len_utf8);
    }
    None
}

/// Whether `c` is in `class`, a regex that matches one character.
pub(crate) fn is_in(class: &Regex, c: char) -> bool {
    class.is_match(c.encode_utf8(&mut [0; 4]))
}

/// JavaScript's `Math.round`: halves go up, toward +∞.
pub(crate) fn round(x: f64) -> f64 {
    let floor = x.floor();
    if x - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// JavaScript's `Number(s)` for a string: white space trimmed, empty as 0, `0x`/`0o`/`0b`
/// integers, `Infinity`; NaN for anything else. Rust's own `inf` and `nan` spellings are NaN here.
pub(crate) fn number_of(s: &str) -> f64 {
    let t = trim(s);
    if t.is_empty() {
        return 0.0;
    }
    let radix = |prefix: [&str; 2], radix: u32| {
        prefix.iter().find_map(|p| t.strip_prefix(p)).map(|digits| {
            // Digits only, no sign; past u64 the value stays a (large) finite number, as in JS.
            let values: Option<Vec<u32>> = digits.chars().map(|c| c.to_digit(radix)).collect();
            match values {
                Some(values) if !values.is_empty() => values
                    .iter()
                    .fold(0.0, |n, d| n * f64::from(radix) + f64::from(*d)),
                _ => f64::NAN,
            }
        })
    };
    if let Some(n) = radix(["0x", "0X"], 16)
        .or_else(|| radix(["0o", "0O"], 8))
        .or_else(|| radix(["0b", "0B"], 2))
    {
        return n;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let decimal = t
        .bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'));
    if decimal {
        t.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// The number the TS table reads for an `f32` the engine wrote: `serde_json` writes an `f32` as
/// its shortest decimal, and `JSON.parse` reads that decimal as an `f64`, which is not
/// `f64::from` of the `f32` (`0.1f32` is `0.100000001490116…` as an `f64`).
pub(crate) fn number(f: f32) -> f64 {
    f.to_string().parse().unwrap_or(f64::from(f))
}

/// Printable ASCII in the order Node's `localeCompare` (ICU, root collation) puts it, a letter's
/// two cases together. The order holds for printable ASCII only, which is what ids are: a control
/// character or a non-ASCII letter (`é`) sorts after `z` here, where ICU puts it elsewhere.
const COLLATED: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$0123456789aAbBcCdDeEfFgGhHiIjJkKlLmMnNoOpPqQrRsStTuUvVwWxXyYzZ";

/// A character's place in the collation, and whether it is an upper-case letter. A character
/// outside ASCII comes after them all, by code point: ids are ASCII.
fn collation_key(c: char) -> (u32, bool) {
    match COLLATED.find(c.to_ascii_lowercase()) {
        Some(at) => (at as u32, c.is_ascii_uppercase()),
        None => (COLLATED.len() as u32 + u32::from(c), false),
    }
}

/// JavaScript's `a.localeCompare(b)` for ids: punctuation before digits before letters, a letter's
/// cases equal until all else is, then lower case first.
pub(crate) fn locale_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let primary = |s: &str| s.chars().map(|c| collation_key(c).0).collect::<Vec<_>>();
    let tertiary = |s: &str| s.chars().map(|c| collation_key(c).1).collect::<Vec<_>>();
    primary(a)
        .cmp(&primary(b))
        .then_with(|| tertiary(a).cmp(&tertiary(b)))
        .then_with(|| a.cmp(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_of_reads_a_string_as_javascripts_number_does() {
        let cases = [
            (" 12 ", 12.0),
            ("", 0.0),
            ("1e3", 1000.0),
            ("0x10", 16.0),
            ("-2.5", -2.5),
            (".5", 0.5),
        ];
        for (text, n) in cases {
            assert_eq!(number_of(text), n, "{text:?}");
        }
        assert_eq!(number_of("Infinity"), f64::INFINITY);
        assert_eq!(
            number_of("0x10000000000000000"),
            18_446_744_073_709_551_616.0
        );
        for nan in ["inf", "nan", "soon", "1_0", "-0x10", "1e", "0x+10", "0x"] {
            assert!(number_of(nan).is_nan(), "{nan:?}");
        }
    }

    #[test]
    fn javascript_semantics() {
        assert!(is_space('\u{FEFF}') && !is_space('\u{85}'));
        assert_eq!(trim("\u{FEFF} a \u{3000}"), "a");
        assert_eq!(one_space("a \n\t b  c"), "a b c");
        assert_eq!(
            (round(2.5), round(-2.5), round(0.49999999999999994)),
            (3.0, -2.0, 0.0)
        );
        assert_eq!(number(0.1), 0.1);
        let mut ids = [
            "a1", "a_b", "a-b", "ab", "aB", "Ab", "a", "a10", "a2", "goblin1", "goblin_2",
        ];
        ids.sort_by(|a, b| locale_cmp(a, b));
        assert_eq!(
            ids,
            [
                "a", "a_b", "a-b", "a1", "a10", "a2", "ab", "aB", "Ab", "goblin_2", "goblin1"
            ]
        );
    }
}

/// A value as JavaScript's `JSON.stringify` writes it once read from the engine's JSON: an `f32`
/// in its short form, and a whole number without `.0` (`43`, not `43.0`; `-0.0` is `0`). Keys keep
/// their order.
pub fn stringify<T: serde::Serialize>(t: &T) -> String {
    let text = serde_json::to_string(t).unwrap_or_default();
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let (mut in_string, mut escaped) = (false, false);
    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => in_string = false,
                _ => {}
            }
            continue;
        }
        if c == '"' {
            in_string = true;
            out.push(c);
            continue;
        }
        if c == '-' || c.is_ascii_digit() {
            let mut number = String::from(c);
            while let Some(&n) = chars.peek() {
                if n.is_ascii_digit() || matches!(n, '.' | 'e' | 'E' | '+' | '-') {
                    number.push(n);
                    chars.next();
                } else {
                    break;
                }
            }
            match number.strip_suffix(".0") {
                Some("-0") => out.push('0'),
                Some(whole) if !whole.contains(['e', 'E', '.']) => out.push_str(whole),
                _ => out.push_str(&number),
            }
            continue;
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod stringify_tests {
    use super::stringify;

    #[test]
    fn whole_numbers_lose_their_point_and_strings_stay() {
        let v = serde_json::json!({"b": 43.0_f64, "a": [7.3, -0.0, 2], "s": "1.0 \"2.0\""});
        assert_eq!(stringify(&v), r#"{"a":[7.3,0,2],"b":43,"s":"1.0 \"2.0\""}"#);
    }
}
