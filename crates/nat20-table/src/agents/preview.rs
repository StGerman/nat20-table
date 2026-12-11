//! The DM's narration as it is written (TS `agents/preview.ts`; M10 S4, AGT-66): a preview for the
//! human's seat while the model streams its `narrate` call, replaced by the guarded line when the
//! tool runs. Read from the call's partial input JSON with a tolerant scan, not a JSON parse: the
//! JSON is incomplete until the call ends. Nothing here is recorded.

use std::sync::LazyLock;

use regex::Regex;

use crate::js;

/// What the partial `narrate` input says so far.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PartialNarration {
    /// The first key written: `to` comes first in the tool's schema.
    pub first: Option<String>,
    /// The recipient, once its value is complete.
    pub to: Option<String>,
    /// Whether a `to` key has started at all.
    pub has_to: bool,
    /// The text so far, unescaped; none before its value starts.
    pub text: Option<String>,
    /// Whether the text's closing quote has arrived.
    pub text_done: bool,
}

/// The leading hex digits of `hex` as a number, as JS `parseInt(hex, 16)` reads them (0 for none,
/// where JS gives NaN and `fromCharCode` makes it 0).
fn hex_value(hex: &[char]) -> u32 {
    hex.iter()
        .map_while(|c| c.to_digit(16))
        .fold(0, |n, d| n * 16 + d)
}

/// Reads a JSON string value starting just after its opening quote; stops at the end of input.
fn read_string(json: &[char], from: usize) -> (String, bool) {
    let mut units: Vec<u16> = Vec::new();
    let mut i = from;
    while i < json.len() {
        let c = json[i];
        if c == '"' {
            return (String::from_utf16_lossy(&units), true);
        }
        if c != '\\' {
            let mut buf = [0u16; 2];
            units.extend_from_slice(c.encode_utf16(&mut buf));
            i += 1;
            continue;
        }
        let Some(&next) = json.get(i + 1) else {
            break;
        };
        if next == 'u' {
            let hex = &json[(i + 2).min(json.len())..(i + 6).min(json.len())];
            if hex.len() < 4 {
                break;
            }
            units.push(hex_value(hex) as u16);
            i += 6;
            continue;
        }
        let simple = match next {
            'n' => Some('\n'),
            't' => Some('\t'),
            'r' | 'b' | 'f' => None,
            other => Some(other),
        };
        if let Some(c) = simple {
            let mut buf = [0u16; 2];
            units.extend_from_slice(c.encode_utf16(&mut buf));
        }
        i += 2;
    }
    (String::from_utf16_lossy(&units), false)
}

static FIRST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r#"^{s}*\{{{s}*"([A-Za-z0-9_]+)""#, s = js::SPACE)).expect("pattern")
});
static TO_KEY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r#""to"{s}*:{s}*""#, s = js::SPACE)).expect("pattern"));
static TEXT_KEY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r#""text"{s}*:{s}*""#, s = js::SPACE)).expect("pattern"));

/// Reads what a partial `narrate` input says so far.
pub fn partial_narration(json: &str) -> PartialNarration {
    let chars: Vec<char> = json.chars().collect();
    let at = |m: regex::Match<'_>| json[..m.end()].chars().count();
    let to = TO_KEY.find(json).map(|m| read_string(&chars, at(m)));
    let text = TEXT_KEY.find(json).map(|m| read_string(&chars, at(m)));
    PartialNarration {
        first: FIRST.captures(json).map(|c| c[1].to_string()),
        has_to: to.is_some(),
        to: to.and_then(|(value, done)| done.then_some(value)),
        text_done: text.as_ref().is_some_and(|(_, done)| *done),
        text: text.map(|(value, _)| value),
    }
}

/// The complete sentences of `text` so far: up to its last sentence end, or all of it once done.
pub fn complete_sentences(text: &str, done: bool) -> String {
    if done {
        return js::trim(text).to_string();
    }
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut end = 0;
    for (k, &(_, c)) in chars.iter().enumerate() {
        if !matches!(c, '.' | '!' | '?' | '…') {
            continue;
        }
        let mut j = k + 1;
        while j < chars.len() && matches!(chars[j].1, '"' | '»' | '”' | ')') {
            j += 1;
        }
        if j < chars.len() && js::is_space(chars[j].1) {
            end = chars[j].0;
        }
    }
    if end > 0 {
        js::trim(&text[..end]).to_string()
    } else {
        String::new()
    }
}

/// What the human's seat may show of a partial narration: its complete sentences, only once `to`
/// has streamed in full, first, and is "table" or `human`. Anything else shows nothing (Rule 3).
pub fn preview_for(json: &str, human: Option<&str>) -> Option<String> {
    let p = partial_narration(json);
    if p.first.as_deref() != Some("to") {
        return None;
    }
    let to = p.to?;
    if to != "table" && Some(to.as_str()) != human {
        return None;
    }
    let shown = p
        .text
        .map(|t| complete_sentences(&t, p.text_done))
        .unwrap_or_default();
    (!shown.is_empty()).then_some(shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preview_waits_for_its_recipient_and_whole_sentences() {
        assert_eq!(
            preview_for(r#"{"to":"table","text":"The door opens. A wo"#, None),
            Some("The door opens.".into())
        );
        assert_eq!(
            preview_for(r#"{"to":"ilsa","text":"Psst. You"#, Some("bren")),
            None
        );
        assert_eq!(
            preview_for(r#"{"to":"bren","text":"Psst. You"#, Some("bren")),
            Some("Psst.".into())
        );
        assert_eq!(
            preview_for(r#"{"text":"Hi. There","to":"table"}"#, None),
            None
        );
        assert_eq!(preview_for(r#"{"to":"tab"#, None), None);
        assert_eq!(
            preview_for(r#"{"to":"table","text":"«Стой!» С"#, None),
            Some("«Стой!»".into())
        );
        assert_eq!(
            preview_for(r#"{"to":"table","text":"Done\n"}"#, None),
            Some("Done".into())
        );
    }
}
