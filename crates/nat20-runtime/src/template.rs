//! The prompt pack's template language (CON-97): a file split into parts by `# <part>` headings,
//! whose `{{variables}}` the code fills. Nothing else: a sentence that reads another way in another
//! case is another part.

use std::collections::BTreeMap;

use indexmap::IndexMap;
use nat20_seat_contract::{PieceJoin, PromptPiece};

/// A heading line `# <part>`: the part's name. A line may end in `\r`.
fn heading(line: &str) -> Option<&str> {
    let line = line.strip_suffix('\r').unwrap_or(line);
    let rest = line.strip_prefix("# ")?;
    let name = rest.trim_end_matches([' ', '\t']);
    (!name.is_empty() && !name.contains(char::is_whitespace)).then_some(name)
}

/// A prompt's parts by name, in file order, each trimmed. A part named twice is an error: the
/// second would drop the first.
pub fn prompt_parts(text: &str) -> Result<IndexMap<String, String>, String> {
    let mut heads: Vec<(usize, usize, &str)> = Vec::new();
    let mut at = 0;
    for line in text.split('\n') {
        if let Some(name) = heading(line) {
            heads.push((at, at + line.len(), name));
        }
        at += line.len() + 1;
    }
    let mut parts = IndexMap::new();
    for (i, (_, end, name)) in heads.iter().enumerate() {
        if parts.contains_key(*name) {
            return Err(format!("a prompt has two parts \"# {name}\""));
        }
        let next = heads.get(i + 1).map_or(text.len(), |h| h.0);
        parts.insert(name.to_string(), text[*end..next].trim().to_string());
    }
    Ok(parts)
}

/// Every `{{key}}` in a part, a key being letters, digits and `_`: where it starts, where it ends
/// and the key.
pub fn variables(body: &str) -> Vec<(usize, usize, &str)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(open) = body[from..].find("{{").map(|i| from + i) {
        let key_start = open + 2;
        let key_len = body[key_start..]
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        if key_len > 0 && body[key_start + key_len..].starts_with("}}") {
            found.push((
                open,
                key_start + key_len + 2,
                &body[key_start..key_start + key_len],
            ));
            from = key_start + key_len + 2;
        } else {
            from = open + 1;
        }
    }
    found
}

/// `body` with every variable filled by `value`; the first key it has no value for is the error. A
/// value is written as it is: a `{{key}}` inside one stays.
pub fn fill(body: &str, value: impl Fn(&str) -> Option<String>) -> Result<String, String> {
    let mut out = String::new();
    let mut last = 0;
    for (start, end, key) in variables(body) {
        out.push_str(&body[last..start]);
        out.push_str(&value(key).ok_or(key)?);
        last = end;
    }
    out.push_str(&body[last..]);
    Ok(out)
}

/// A pack's prompt files, split into their parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptFiles {
    files: BTreeMap<String, IndexMap<String, String>>,
}

impl PromptFiles {
    /// The files by name.
    pub fn parse(files: &BTreeMap<String, String>) -> Result<Self, String> {
        let files = files
            .iter()
            .map(|(name, text)| Ok((name.clone(), prompt_parts(text)?)))
            .collect::<Result<_, String>>()?;
        Ok(Self { files })
    }

    /// The prompt these pieces make.
    pub fn write(&self, pieces: &[PromptPiece]) -> Result<String, String> {
        let mut out = String::new();
        for piece in pieces {
            let text = self.piece(piece)?;
            if text.is_empty() {
                continue;
            }
            if !out.is_empty() {
                out.push_str(match piece.join {
                    PieceJoin::Paragraph => "\n\n",
                    PieceJoin::Line => "\n",
                    PieceJoin::Space => " ",
                });
            }
            out.push_str(&text);
        }
        Ok(out)
    }

    fn piece(&self, piece: &PromptPiece) -> Result<String, String> {
        let PromptPiece { file, part, .. } = piece;
        let body = self
            .files
            .get(file)
            .ok_or_else(|| format!("the pack has no prompt file {file}"))?
            .get(part)
            .ok_or_else(|| format!("prompt {file} has no part \"# {part}\""))?;
        fill(body, |key| piece.values.get(key).cloned())
            .map_err(|key| format!("prompt {file}, part {part}: no value for {{{{{key}}}}}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(part: &str, join: PieceJoin, values: &[(&str, &str)]) -> PromptPiece {
        PromptPiece {
            file: "dm".into(),
            part: part.into(),
            join,
            values: values
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    #[test]
    fn a_prompt_is_its_pieces_joined() {
        let text = "# hail\n\nYou play {{who}}.\n\n# none\n\n# rule\n\n- One.\n";
        let files = BTreeMap::from([("dm".to_string(), text.to_string())]);
        let files = PromptFiles::parse(&files).expect("the files");
        let pieces = [
            piece("hail", PieceJoin::Paragraph, &[("who", "{{Bren}}")]),
            piece("none", PieceJoin::Paragraph, &[]),
            piece("hail", PieceJoin::Space, &[("who", "Kit")]),
            piece("rule", PieceJoin::Paragraph, &[]),
            piece("rule", PieceJoin::Line, &[]),
        ];
        assert_eq!(
            files.write(&pieces).expect("a prompt"),
            "You play {{Bren}}. You play Kit.\n\n- One.\n- One."
        );
        let unfilled = files.write(&[piece("hail", PieceJoin::Line, &[])]);
        assert!(unfilled.is_err_and(|e| e.contains("{{who}}")));
        let missing = files.write(&[piece("fare", PieceJoin::Line, &[])]);
        assert!(missing.is_err_and(|e| e.contains("# fare")));
    }
}
