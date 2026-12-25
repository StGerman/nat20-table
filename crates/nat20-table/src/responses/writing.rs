//! What a call is writing: the arguments of the functions its reply calls, read off the payloads as
//! they come. The reply itself is read whole once the call has ended (`wire`); this only lets a tool
//! see its own arguments early, so the Narrator's line reaches the page while he writes it (CON-124).

use serde_json::Value;

/// A function call as far as it is written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Written<'a> {
    /// The function.
    pub name: &'a str,
    /// The functions the same reply called before it; none of them has run yet.
    pub after: &'a [String],
    /// Its arguments so far: JSON cut anywhere.
    pub args: &'a str,
}

/// The function calls of one reply, as its payloads come.
#[derive(Default)]
pub(crate) struct Writing {
    before: Vec<String>,
    name: String,
    /// The place in the reply's output of the call being written.
    at: Option<u64>,
    args: String,
}

impl Writing {
    /// Takes the next payload; the call it adds arguments to, if it does.
    pub(crate) fn take(&mut self, payload: &str) -> Option<Written<'_>> {
        // Most payloads say nothing of a function: they are not parsed.
        if !payload.contains("function_call") {
            return None;
        }
        let event: Value = serde_json::from_str(payload).ok()?;
        let at = event["output_index"].as_u64();
        match event["type"].as_str()? {
            "response.output_item.added" if event["item"]["type"] == "function_call" => {
                if self.at.is_some() {
                    self.before.push(std::mem::take(&mut self.name));
                }
                self.name = event["item"]["name"].as_str()?.into();
                (self.at, self.args) = (at, String::new());
                None
            }
            "response.function_call_arguments.delta" if at.is_some() && at == self.at => {
                self.args.push_str(event["delta"].as_str()?);
                Some(Written {
                    name: &self.name,
                    after: &self.before,
                    args: &self.args,
                })
            }
            _ => None,
        }
    }
}

/// The longest escape a cut can split: a character written as a surrogate pair, less its last digit.
const LONGEST_ESCAPE: usize = 11;

/// Arguments cut anywhere, as the object they are so far: a string being written ends where it
/// stands, an escape cut in the middle left out. None where the cut falls outside a value.
pub fn so_far(args: &str) -> Option<Value> {
    (0..=LONGEST_ESCAPE)
        .filter_map(|cut| args.get(..args.len().checked_sub(cut)?))
        .flat_map(|args| [format!("{args}\"}}"), format!("{args}}}")])
        .find_map(|json| serde_json::from_str(&json).ok())
}

/// The whole sentences `text` starts with: up to the last mark that ends one and is followed by
/// space, its closing quotes included. Empty while the first is being written.
pub fn whole_sentences(text: &str) -> &str {
    let mut end = 0;
    let mut stopped = false;
    for (at, c) in text.char_indices() {
        if stopped && c.is_whitespace() {
            end = at;
        }
        stopped = match c {
            '.' | '!' | '?' | '…' => true,
            '»' | '”' | '"' | '’' | '\'' | ')' | '*' => stopped,
            _ => false,
        };
    }
    &text[..end]
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn added(at: u64, name: &str) -> String {
        let item = json!({"type": "function_call", "id": "fc_1", "call_id": "c_1", "name": name, "arguments": ""});
        json!({"type": "response.output_item.added", "output_index": at, "item": item}).to_string()
    }

    fn delta(at: u64, text: &str) -> String {
        json!({"type": "response.function_call_arguments.delta", "item_id": "fc_1", "output_index": at, "delta": text})
            .to_string()
    }

    /// Each call's arguments grow with their own deltas, and a call knows which came before it.
    #[test]
    fn a_reply_shows_its_calls_as_they_are_written() {
        let mut writing = Writing::default();
        assert_eq!(writing.take(r#"{"type":"response.created"}"#), None);
        assert_eq!(writing.take(&added(1, "remember")), None);
        let first = writing.take(&delta(1, r#"{"fact":"#)).expect("a call");
        assert_eq!((first.name, first.after.len()), ("remember", 0));
        assert_eq!(writing.take(&added(2, "narrate")), None);
        // A payload of a call that is over adds nothing to the one being written.
        assert_eq!(writing.take(&delta(1, "late")), None);
        writing.take(&delta(2, r#"{"audience":"ta"#));
        let second = writing.take(&delta(2, r#"ble""#)).expect("a call");
        assert_eq!(second.name, "narrate");
        assert_eq!(second.after, ["remember"]);
        assert_eq!(second.args, r#"{"audience":"table""#);
    }

    /// Wherever the arguments are cut, what reads is a start of what they say in the end.
    #[test]
    fn arguments_cut_anywhere_read_as_far_as_they_go() {
        let text = "Он сказал: \"Стой!\"\nИ ушёл \u{1f43a} \\ прочь.";
        // `json!` sorts its keys, and the model writes them in the schema's order.
        let whole = format!(r#"{{"audience":"table","text":{}}}"#, json!(text));
        // The model may write any character as an escape.
        let escaped: String = whole
            .chars()
            .flat_map(|c| {
                let mut units = [0; 2];
                if c.is_ascii() {
                    vec![c.to_string()]
                } else {
                    c.encode_utf16(&mut units)
                        .iter()
                        .map(|u| format!("\\u{u:04x}"))
                        .collect()
                }
            })
            .collect();
        for args in [whole, escaped] {
            let mut longest = 0;
            for end in (0..=args.len()).filter(|end| args.is_char_boundary(*end)) {
                let Some(value) = so_far(&args[..end]) else {
                    continue;
                };
                if let Some(read) = value["text"].as_str() {
                    assert_eq!(value["audience"], "table");
                    assert!(text.starts_with(read), "{read:?}");
                    assert!(read.len() >= longest, "{read:?} is shorter than before");
                    longest = read.len();
                }
            }
            assert_eq!(longest, text.len());
        }
        assert_eq!(so_far(""), None);
    }

    #[test]
    fn only_whole_sentences_count() {
        for (text, whole) in [
            ("", ""),
            ("The wheel turns", ""),
            // The last mark may still be followed by another, or by a closing quote.
            ("The wheel turns.", ""),
            ("The wheel turns. A wolf", "The wheel turns."),
            ("«Стой!» Он ждёт… Потом бьёт", "«Стой!» Он ждёт…"),
            ("Dawn.\n\nThe mill", "Dawn."),
            ("It costs 3.5 gold", ""),
        ] {
            assert_eq!(whole_sentences(text), whole, "{text:?}");
        }
    }
}
