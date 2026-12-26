//! The tunable prompt text (TS `game/src/agents/prompts.ts`; AGT-152, sign-in design §5.6): the
//! Narrator's craft and voice, the AI players' rules primer and table manners, and a `model` part
//! for the lines the model at the table needs. One file per role in `prompts/` (`dm.md`,
//! `player.md`), each one Langfuse text prompt of the same name. A file is split into parts by
//! `# <part>` headings; the code picks the parts and fills `{{variables}}`. A run reads the files;
//! a bench run with `PROMPTS=langfuse:<label>` reads that label's versions instead, and
//! `nat20-dev prompts pull` writes a label back to the files.
//!
//! Where the TS keeps the run's prompts in a module-wide map, here a run holds a [`Prompts`] and
//! hands it to whoever builds a prompt.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::langfuse::LangfuseKeys;

/// The prompts, one per role that has tunable text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PromptName {
    /// The Narrator's.
    Dm,
    /// The AI players'.
    Player,
    /// The clerk's of the arrivals book (CON-90): one text, no parts.
    Clerk,
    /// The suggester's, who writes three moves for the human (AGT-181): one text, no parts.
    Suggest,
}

impl PromptName {
    /// Every prompt, in the TS order.
    pub const ALL: [PromptName; 4] = [
        PromptName::Dm,
        PromptName::Player,
        PromptName::Clerk,
        PromptName::Suggest,
    ];

    /// Its name: the file's stem and the Langfuse prompt's name.
    pub fn as_str(self) -> &'static str {
        match self {
            PromptName::Dm => "dm",
            PromptName::Player => "player",
            PromptName::Clerk => "clerk",
            PromptName::Suggest => "suggest",
        }
    }

    /// The prompt of a session's role, when the role has one.
    pub fn of_role(role: &str) -> Option<PromptName> {
        Self::ALL.into_iter().find(|n| n.as_str() == role)
    }
}

/// The class blocks of the `player` prompt, one per class of the SRD.
pub const CLASS_PARTS: [&str; 12] = [
    "barbarian",
    "bard",
    "cleric",
    "druid",
    "fighter",
    "monk",
    "paladin",
    "ranger",
    "rogue",
    "sorcerer",
    "warlock",
    "wizard",
];

/// What each prompt must hold, checked when a label loads: its parts, its variables, and whether
/// it may have other parts (the `dm` prompt's other parts are craft, in file order).
fn shape(name: PromptName) -> (Vec<&'static str>, &'static [&'static str], bool) {
    match name {
        PromptName::Dm => (vec!["model"], &[], true),
        PromptName::Player => {
            let mut parts = vec!["rules"];
            parts.extend(CLASS_PARTS);
            parts.extend(["character", "team", "model"]);
            (parts, &["name"], false)
        }
        // The clerk's and the suggester's are read whole: their headings are a reader's, not parts.
        PromptName::Clerk | PromptName::Suggest => (Vec::new(), &[], true),
    }
}

/// A prompt as a run uses it: its text, and the Langfuse version and label it came from, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// Which prompt.
    pub name: PromptName,
    /// The text Langfuse holds: the file without its front matter.
    pub text: String,
    /// The Langfuse version: from the file's front matter after a pull, or from Langfuse live.
    pub version: Option<u64>,
    /// The label it came by.
    pub label: Option<String>,
}

impl Prompt {
    /// The text's own mark: the first 16 hex digits of its sha256, as the file's front matter has.
    pub fn digest(&self) -> String {
        digest(&self.text)
    }
}

/// Where the prompt files live: `prompts/` in the repository.
pub fn prompts_dir() -> PathBuf {
    crate::pack::repo().join("prompts")
}

/// The first 16 hex digits of the text's sha256.
fn digest(text: &str) -> String {
    let hash = Sha256::digest(text.as_bytes());
    hash.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// A prompt file's text and the Langfuse version its front matter records. The version holds only
/// while the text is the one pulled or pushed (its `sha256`): a hand edit since then is a text no
/// version has, so it links none.
pub fn parse_prompt_file(name: PromptName, raw: &str) -> Prompt {
    let front = raw.strip_prefix("---\n").and_then(|rest| {
        rest.find("\n---\n")
            .map(|end| (&rest[..end], &rest[end + 5..]))
    });
    let (front, text) = match front {
        Some((front, text)) => (Some(front), text),
        None => (None, raw),
    };
    let field = |key: &str| {
        front?.lines().find_map(|line| {
            let value = line.strip_prefix(key)?.strip_prefix(':')?.trim();
            (!value.is_empty()).then(|| value.to_string())
        })
    };
    let version = field("version")
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|v| *v > 0);
    let same = field("sha256").as_deref() == Some(digest(text).as_str());
    let (version, label) = match version {
        Some(v) if same => (Some(v), field("label")),
        _ => (None, None),
    };
    Prompt {
        name,
        text: text.to_string(),
        version,
        label,
    }
}

/// The file `prompts pull` and `prompts push` write: the front matter records where the text
/// came from.
pub fn prompt_file(text: &str, version: u64, label: &str) -> String {
    format!(
        "---\nversion: {version}\nlabel: {label}\nsha256: {}\n---\n{text}",
        digest(text)
    )
}

/// The prompt file of `name` in `dir`.
pub fn read_prompt_file(name: PromptName, dir: &Path) -> Result<Prompt, String> {
    let file = dir.join(format!("{}.md", name.as_str()));
    let raw = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(parse_prompt_file(name, &raw))
}

/// A heading line `# <part>`: the part's name. A line may end in `\r`, as the TS pattern's `$`
/// matches before one.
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

/// Every `{{key}}` in a part, a key being letters, digits and `_`.
fn variables(body: &str) -> Vec<(usize, usize, &str)> {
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

/// What is wrong with `prompt`: a part missing, a part it may not have, or a variable the code
/// doesn't fill.
pub fn check_prompt(prompt: &Prompt) -> Result<(), String> {
    let name = prompt.name.as_str();
    let (needed, vars, open) = shape(prompt.name);
    let parts = prompt_parts(&prompt.text)?;
    if let Some(part) = needed.iter().find(|p| !parts.contains_key(**p)) {
        return Err(format!("prompt {name} has no part \"# {part}\""));
    }
    for (part, body) in &parts {
        if !open && !needed.contains(&part.as_str()) {
            return Err(format!(
                "prompt {name} has a part \"# {part}\" the table doesn't use"
            ));
        }
        if let Some((_, _, key)) = variables(body).into_iter().find(|v| !vars.contains(&v.2)) {
            return Err(format!(
                "prompt {name}, part {part}: {{{{{key}}}}} is not a variable the table fills"
            ));
        }
    }
    Ok(())
}

/// Where a run reads its prompts: the files, or a Langfuse label (bench runs only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptSource {
    /// `prompts/`.
    Files,
    /// That label's versions in Langfuse.
    Langfuse(String),
}

/// `PROMPTS=langfuse:<label>`; nothing, or `files`, is the files.
pub fn prompt_source(value: Option<&str>) -> Result<PromptSource, String> {
    let value = value.map(str::trim).unwrap_or_default();
    if value.is_empty() || value == "files" {
        return Ok(PromptSource::Files);
    }
    value
        .strip_prefix("langfuse:")
        .filter(|l| {
            !l.is_empty()
                && l.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
        })
        .map(|l| PromptSource::Langfuse(l.to_string()))
        .ok_or_else(|| format!("PROMPTS={value}: expected \"files\" or \"langfuse:<label>\""))
}

/// The run's prompts, by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompts {
    prompts: HashMap<PromptName, Prompt>,
}

impl Prompts {
    /// The prompt files in `dir`.
    pub fn from_files(dir: &Path) -> Result<Self, String> {
        let prompts = PromptName::ALL
            .into_iter()
            .map(|name| Ok((name, read_prompt_file(name, dir)?)))
            .collect::<Result<_, String>>()?;
        Ok(Self { prompts })
    }

    /// These prompts, one of each name, each checked against its shape.
    pub fn checked(list: Vec<Prompt>) -> Result<Self, String> {
        for prompt in &list {
            check_prompt(prompt)?;
        }
        let prompts: HashMap<PromptName, Prompt> = list.into_iter().map(|p| (p.name, p)).collect();
        if let Some(missing) = PromptName::ALL.iter().find(|n| !prompts.contains_key(n)) {
            return Err(format!("no prompt {}", missing.as_str()));
        }
        Ok(Self { prompts })
    }

    /// The prompts a run reads from `source`, before any agent is made. A Langfuse label that
    /// can't be read stops the run: a bench must never quietly fall back to the files.
    pub async fn load(
        source: &PromptSource,
        keys: Option<&LangfuseKeys>,
        client: &reqwest::Client,
        dir: &Path,
    ) -> Result<Self, String> {
        let PromptSource::Langfuse(label) = source else {
            return Self::from_files(dir);
        };
        let keys =
            keys.ok_or_else(|| format!("PROMPTS=langfuse:{label} needs the LANGFUSE_* keys"))?;
        let mut list = Vec::new();
        for name in PromptName::ALL {
            list.push(fetch_prompt(client, name, label, keys).await?);
        }
        Self::checked(list)
    }

    /// One prompt.
    pub fn get(&self, name: PromptName) -> &Prompt {
        &self.prompts[&name]
    }

    /// One part of a prompt with its `{{variables}}` filled. A missing part or variable is an
    /// error, so a renamed part or a typo in Langfuse stops the run before play.
    pub fn part(
        &self,
        name: PromptName,
        part: &str,
        vars: &[(&str, &str)],
    ) -> Result<String, String> {
        let n = name.as_str();
        let parts = prompt_parts(&self.get(name).text)?;
        let body = parts
            .get(part)
            .ok_or_else(|| format!("prompt {n} has no part \"# {part}\""))?;
        let mut out = String::new();
        let mut last = 0;
        for (start, end, key) in variables(body) {
            let value = vars
                .iter()
                .find(|(k, _)| *k == key)
                .ok_or_else(|| format!("prompt {n}, part {part}: no value for {{{{{key}}}}}"))?;
            out.push_str(&body[last..start]);
            out.push_str(value.1);
            last = end;
        }
        out.push_str(&body[last..]);
        Ok(out)
    }

    /// The parts' names in file order.
    pub fn part_names(&self, name: PromptName) -> Result<Vec<String>, String> {
        Ok(prompt_parts(&self.get(name).text)?.into_keys().collect())
    }

    /// What a traced generation of this role links to in Langfuse: name and version; none for a
    /// file never pulled.
    pub fn link(&self, role: Option<&str>) -> Option<(&'static str, u64)> {
        let name = PromptName::of_role(role?)?;
        Some((name.as_str(), self.get(name).version?))
    }

    /// One line for the run's console: which prompt versions it plays.
    pub fn line(&self) -> String {
        let each: Vec<String> = PromptName::ALL
            .iter()
            .map(|name| {
                let p = self.get(*name);
                let version = p.version.map_or_else(
                    || " (files, never pulled)".to_string(),
                    |v| format!(" v{v}"),
                );
                let label = p
                    .label
                    .as_ref()
                    .map(|l| format!(" @{l}"))
                    .unwrap_or_default();
                format!("{}{version}{label}", name.as_str())
            })
            .collect();
        format!("prompts: {}", each.join(", "))
    }
}

/// Langfuse refused a prompt call: its HTTP status (404 means no version carries the label), or
/// none when the call never got an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptError {
    /// The HTTP status.
    pub status: Option<u16>,
    /// What went wrong.
    pub message: String,
}

impl std::fmt::Display for PromptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<PromptError> for String {
    fn from(e: PromptError) -> Self {
        e.message
    }
}

/// Sends a Langfuse prompt call: its status and body when the status is 2xx. `unreached` opens
/// the message when no answer came, `refused` the one for another status, which carries the
/// body's first 200 characters.
async fn send(
    request: reqwest::RequestBuilder,
    unreached: &str,
    refused: &str,
) -> Result<(u16, String), PromptError> {
    let failed = |e: reqwest::Error| PromptError {
        status: None,
        message: format!("{unreached}: {e}"),
    };
    let response = request.send().await.map_err(failed)?;
    let status = response.status().as_u16();
    let text = response.text().await.map_err(failed)?;
    if !(200..300).contains(&status) {
        let head: String = text.chars().take(200).collect();
        return Err(PromptError {
            status: Some(status),
            message: format!("{refused} HTTP {status} {head}"),
        });
    }
    Ok((status, text))
}

/// The version of `name` that carries `label` in Langfuse.
pub async fn fetch_prompt(
    client: &reqwest::Client,
    name: PromptName,
    label: &str,
    keys: &LangfuseKeys,
) -> Result<Prompt, PromptError> {
    let n = name.as_str();
    let label_part: String = form_urlencoded::byte_serialize(label.as_bytes()).collect();
    let url = keys.url(&format!("/api/public/v2/prompts/{n}?label={label_part}"));
    let what = format!("Langfuse prompt {n}@{label}");
    let request = client
        .get(url)
        .header("authorization", keys.authorization());
    let (status, text) = send(request, &what, &format!("{what}:")).await?;
    let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    match (
        body["type"].as_str(),
        body["prompt"].as_str(),
        body["version"].as_u64(),
    ) {
        (Some("text"), Some(prompt), Some(version)) => Ok(Prompt {
            name,
            text: prompt.to_string(),
            version: Some(version),
            label: Some(label.to_string()),
        }),
        _ => Err(PromptError {
            status: Some(status),
            message: format!("Langfuse prompt {n}@{label} is not a text prompt"),
        }),
    }
}

/// Saves `text` as a new version of `name` in Langfuse with `labels`; its version.
pub async fn push_prompt(
    client: &reqwest::Client,
    name: PromptName,
    text: &str,
    labels: &[String],
    keys: &LangfuseKeys,
) -> Result<u64, PromptError> {
    let n = name.as_str();
    let body = json!({
        "name": n,
        "type": "text",
        "prompt": text,
        "labels": labels,
        "commitMessage": "nat20-dev prompts push",
    });
    let request = client
        .post(keys.url("/api/public/v2/prompts"))
        .header("authorization", keys.authorization())
        .header("content-type", "application/json")
        .body(body.to_string());
    let (status, text) = send(
        request,
        &format!("Langfuse prompt {n}: push"),
        &format!("Langfuse prompt {n}: push answered"),
    )
    .await?;
    serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|v| v["version"].as_u64())
        .ok_or_else(|| PromptError {
            status: Some(status),
            message: format!("Langfuse prompt {n}: push answered no version"),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pulled_file_links_its_version_until_its_text_is_edited() {
        let file = prompt_file("# model\nbe brief\n", 7, "production");
        let read = parse_prompt_file(PromptName::Dm, &file);
        assert_eq!(read.text, "# model\nbe brief\n");
        assert_eq!(
            (read.version, read.label.as_deref()),
            (Some(7), Some("production"))
        );
        let edited = parse_prompt_file(PromptName::Dm, &file.replace("brief", "short"));
        assert_eq!((edited.version, edited.label), (None, None));
        let bare = parse_prompt_file(PromptName::Dm, "# model\nx");
        assert_eq!((bare.text.as_str(), bare.version), ("# model\nx", None));
    }

    #[test]
    fn the_repository_files_have_their_shapes() {
        let prompts = Prompts::from_files(&prompts_dir()).unwrap();
        for name in PromptName::ALL {
            check_prompt(prompts.get(name)).unwrap();
        }
        let names = prompts.part_names(PromptName::Player).unwrap();
        assert_eq!(names.first().map(String::as_str), Some("rules"));
        assert!(prompts.line().starts_with("prompts: dm"));
    }

    #[test]
    fn parts_and_variables() {
        let text = "intro\n# rules\nhello {{name}}, {{ name }} {{x\n# team \t\nwe\n";
        let parts = prompt_parts(text).unwrap();
        assert_eq!(parts.keys().collect::<Vec<_>>(), ["rules", "team"]);
        assert_eq!(parts["rules"], "hello {{name}}, {{ name }} {{x");
        let prompts = Prompts {
            prompts: HashMap::from([(
                PromptName::Player,
                Prompt {
                    name: PromptName::Player,
                    text: text.into(),
                    version: Some(3),
                    label: None,
                },
            )]),
        };
        assert_eq!(
            prompts
                .part(PromptName::Player, "rules", &[("name", "Ilsa")])
                .unwrap(),
            "hello Ilsa, {{ name }} {{x"
        );
        assert!(
            prompts
                .part(PromptName::Player, "rules", &[])
                .unwrap_err()
                .contains("no value for {{name}}")
        );
        assert!(prompts.part(PromptName::Player, "dice", &[]).is_err());
        assert_eq!(prompts.link(Some("player")), Some(("player", 3)));
        assert_eq!(prompts.link(Some("judge")), None);
        assert!(
            prompt_parts("# a\nx\n# a\ny")
                .unwrap_err()
                .contains("two parts")
        );
    }

    #[test]
    fn a_shape_check_names_what_is_wrong() {
        let dm = |text: &str| Prompt {
            name: PromptName::Dm,
            text: text.into(),
            version: None,
            label: None,
        };
        assert!(check_prompt(&dm("# craft\na\n# model\nb")).is_ok());
        assert_eq!(
            check_prompt(&dm("# craft\na")).unwrap_err(),
            "prompt dm has no part \"# model\""
        );
        assert_eq!(
            check_prompt(&dm("# model\n{{who}}")).unwrap_err(),
            "prompt dm, part model: {{who}} is not a variable the table fills"
        );
        let player = Prompt {
            name: PromptName::Player,
            ..dm("# rules\n# extra\n")
        };
        assert!(check_prompt(&player).unwrap_err().contains("has no part"));
    }

    #[test]
    fn a_source_is_the_files_or_a_label() {
        assert_eq!(prompt_source(None).unwrap(), PromptSource::Files);
        assert_eq!(prompt_source(Some(" files ")).unwrap(), PromptSource::Files);
        assert_eq!(
            prompt_source(Some("langfuse:staging")).unwrap(),
            PromptSource::Langfuse("staging".into())
        );
        assert!(prompt_source(Some("langfuse:")).is_err());
        assert!(prompt_source(Some("staging")).is_err());
    }
}
