//! What a run's record must never carry off the machine it was played on: credentials, known by how
//! they look (spec R8). The runs' upload refuses a record that has one; a story in the cloud is
//! kept with it masked.

use std::{borrow::Cow, sync::LazyLock};

use regex::{Captures, Regex};

/// What would leak a credential: Anthropic, OpenAI and GitHub tokens, AWS keys, private keys, an
/// API key assignment.
static SECRETS: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    [
        ("an Anthropic API key", r"sk-ant-[A-Za-z0-9_-]{20,}"),
        // Not inside a longer token: an encrypted reasoning blob can hold `…x-sk-…`.
        (
            "an OpenAI API key",
            r"(?:^|[^A-Za-z0-9_-])sk-(?:proj-|svcacct-|admin-)?[A-Za-z0-9_-]{20,}",
        ),
        (
            "a GitHub token",
            r"\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,})",
        ),
        ("an AWS access key", r"\bAKIA[0-9A-Z]{16}\b"),
        (
            "a private key",
            r"-----BEGIN [A-Z ]*PRIVATE KEY-----[A-Za-z0-9+/=\\\s]*",
        ),
        // Quotes around the name or the value may be JSON-escaped, once or more.
        (
            "an API key assignment",
            r#"\b[A-Z_]*API_KEY(?:\\*["'])?\s*[=:]\s*(?:\\*["'])?[A-Za-z0-9_-]{16,}"#,
        ),
        // A ChatGPT sign-in's tokens are JWTs; one in a run folder is the token file's.
        (
            "a sign-in token",
            r"\beyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}",
        ),
    ]
    .into_iter()
    .map(|(what, re)| (what, Regex::new(re).expect("a secret pattern")))
    .collect()
});

/// The first credential in `text`, if any: what it looks like.
pub fn find(text: &str) -> Option<&'static str> {
    SECRETS
        .iter()
        .find(|(_, re)| re.is_match(text))
        .map(|(what, _)| *what)
}

/// `text` with an `x` for every letter and digit of each credential in it. Nothing moves: as long
/// as before, and still JSON where it was, so what counts its bytes still reads it.
pub fn mask(text: &str) -> Cow<'_, str> {
    let mut text = Cow::Borrowed(text);
    for (what, re) in SECRETS.iter() {
        if !re.is_match(&text) {
            continue;
        }
        eprintln!("nat20: {what} was masked in a record");
        let masked = re.replace_all(&text, |found: &Captures<'_>| {
            let mut before = ' ';
            let hide = |c: char| {
                // What a backslash escapes stays, or the line would be no JSON.
                let plain = c.is_ascii_alphanumeric() && before != '\\';
                before = c;
                if plain { 'x' } else { c }
            };
            found[0].chars().map(hide).collect::<String>()
        });
        text = Cow::Owned(masked.into_owned());
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_credential_is_masked_where_it_stands() {
        let line = concat!(
            r#"{"say":"my key is sk-"#,
            r#"proj-abcdefghij0123456789, is it bad?\n"}"#
        );
        let masked = mask(line);
        assert_eq!(
            masked,
            r#"{"say":"my key is xx-xxxx-xxxxxxxxxxxxxxxxxxxx, is it bad?\n"}"#
        );
        assert_eq!(masked.len(), line.len());
        assert_eq!(find(&masked), None);
        let key = concat!("-----BEGIN PRIVATE", r" KEY-----\nMIIEvQ==\n-----END");
        let masked =
            concat!("-----BEGIN PRIVATE", " KEY-----").replace(|c: char| c.is_alphabetic(), "x");
        assert_eq!(mask(key), format!(r"{masked}\nxxxxxx==\n-----END"));
        assert!(matches!(mask("a quiet evening"), Cow::Borrowed(_)));
    }
}
