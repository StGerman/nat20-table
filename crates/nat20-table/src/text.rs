//! Two text searches the `regex` crate has no syntax for: a word standing whole between
//! lookarounds, and a single character tested against a class.

use regex::Regex;

/// Every run of white space as one space.
pub(crate) fn one_space(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for c in s.chars() {
        if c.is_whitespace() {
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
/// true: `(?<!X)word(?!X)`, which `regex` has no lookarounds for. `find(from)` gives the word's
/// first match at or after byte `from`, as `(start, end)`; every match start is tried, so an
/// overlapping later one is found when an earlier one fails its sides.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_found_only_where_it_stands_whole() {
        let letter = Regex::new(r"^\p{L}$").expect("class");
        let text = "Brenna and Bren";
        let find = |from: usize| {
            text[from..]
                .find("Bren")
                .map(|at| (from + at, from + at + 4))
        };
        assert_eq!(find_whole(text, find, |c| is_in(&letter, c)), Some(11));
        assert_eq!(one_space(" a \n\t b  c"), " a b c");
    }
}
