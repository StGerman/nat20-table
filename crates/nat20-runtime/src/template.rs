//! The prompt pack's template language (CON-97): a file split into parts by `# <part>` headings,
//! whose `{{variables}}` the code fills. Nothing else: a sentence that reads another way in another
//! case is another part.

use indexmap::IndexMap;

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
