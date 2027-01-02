//! A scene that is text (TS `game/src/pack/text-scene.ts`; MAP-45, decision 0115): one file
//! `scenes/<id>.md`, a short YAML header and then the prose the Narrator reads. The skeleton lists
//! such a scene by its id alone; [`expand`] fills the rest of its entry in from the header, so the
//! game reads one shape.

use std::path::Path;

use indexmap::IndexMap;
use nat20_api_contract::{EndRule, EndWhen, Light, SceneEnding};
use nat20_seat_contract::SeatHour;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::adventure::{Beat, Rest, plain_id};
use super::company::Role;
use super::json::Json;
use super::place::snake_id;

/// One rule of the scene's fight: the first that holds writes its deed and no other does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OnEnd {
    /// Which end of the fight.
    pub when: OnEndWhen,
    /// The deed the engine writes.
    pub remember: String,
}

/// One thing that lies in the scene (MAP-73). It is data so that the load can check it and the
/// tier 1 coverage check can count it; the Narrator lays it with `place_item` once somebody could
/// see it, since what lies on the ground is public.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Find {
    /// The item id, as on a sheet.
    pub item: String,
    /// The place anchor it lies at.
    pub at: String,
}

/// Which end of a fight an `on_end` rule answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnEndWhen {
    /// A foe gave up, however the rest of the fight ended.
    Surrender,
    /// A foe ran and got away (API-131).
    Ran,
    /// The two sides came to terms (API-131).
    Agreed,
    /// The party won, and nobody gave up or ran.
    Won,
}

/// The header of a text scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    /// The scene's place: a record in `worlds/<world>/places/<id>.json`.
    pub place: String,
    /// Its title.
    pub title: String,
    /// The title a Russian run's seat shows.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub title_ru: Option<String>,
    /// Its beat; `narrative` when left out.
    #[serde(default)]
    pub beat: Beat,
    /// The scene's share of the run, for the run report.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_minutes: Option<i64>,
    /// What in the scene is worth having, and for whom (AGT-219): the Narrator's alone, one
    /// sentence.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub matters: Option<String>,
    /// The Narrator offers a Short Rest here.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub rest: Option<Rest>,
    /// The place anchor the party comes in by.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub enter: Option<String>,
    /// People who stand in the scene at its opening.
    #[serde(default)]
    pub here: Vec<String>,
    /// People who may come, or whom a creature may come to be.
    #[serde(default)]
    pub later: Vec<String>,
    /// The scene's variants (API-98; rules V1 and V2 of
    /// `docs/design/tier-one-in-the-world-design.md`): each variant's id, and the entries of the
    /// pack's `stat_blocks` it stands, two at most. The engine rolls which one a visit has, and
    /// the Narrator is given that one's block of the prose ([`Blocks`]) and no other.
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub stands: IndexMap<String, Vec<String>>,
    /// Things that lie here, for the Narrator to lay when somebody comes on them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub finds: Vec<Find>,
    /// What the world remembers when the scene's fight ends.
    #[serde(default)]
    pub on_end: Vec<OnEnd>,
    /// Checks a deed or coin hangs on, in the engine's scene-file type, as written.
    #[serde(default)]
    pub checks: Vec<IndexMap<String, Json>>,
    /// The light over the place (API-80): `bright`, `dim` or `darkness`; absent is Bright
    /// Light. Said by the header, never by the Narrator.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub light: Option<Light>,
    /// The hour the scene plays at, for a run with no world clock (CON-159): `morning`, `day`,
    /// `evening` or `night`; absent is day. Where a clock runs, the clock says it.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub hour: Option<SeatHour>,
    /// The written endings that give story XP (API-79), in the engine's scene-file type.
    #[serde(default)]
    pub endings: Vec<SceneEnding>,
    /// A drawn scene's draw, in the card's own type.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub draw: Option<IndexMap<String, Json>>,
    /// A drawn scene's choices and their effects.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub decision: Option<IndexMap<String, Json>>,
    /// Who of the company stands in the scene beside the hero (CON-153; rule S1 of
    /// `docs/design/prologue-party-and-handoff-design.md`): `saltmouth`, `halfway`, both or
    /// neither. A pack one of whose headers has it is seated by role, and then every header has.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub company: Option<Vec<Role>>,
    /// The endings of this scene after which the pack's `then` still follows when the whole
    /// party is down (rule H3 of that design).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closes: Vec<String>,
}

/// A text scene as read: its header, and the prose after it, trimmed.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TextScene {
    /// The scene id.
    pub id: String,
    /// Its header.
    pub header: Header,
    /// The prose the Narrator reads.
    pub prose: String,
}

/// The scene's file, relative to the pack folder.
pub fn file_of(scene: &str) -> String {
    format!("scenes/{scene}.md")
}

/// The header `head` of the scene file `at`, by its shape alone.
fn read_header(at: &str, head: &str) -> Result<Header, Vec<String>> {
    let raw = match yaml_rust2::YamlLoader::load_from_str(head) {
        Ok(docs) => docs.first().map_or(Json::Null, Json::from_yaml),
        Err(error) => {
            let first = error.to_string();
            let first = first.lines().next().unwrap_or_default().to_string();
            return Err(vec![format!("{at}: its header is not YAML: {first}")]);
        }
    };
    let raw = match raw {
        Json::Null => Json::Object(IndexMap::new()),
        other => other,
    };
    let mut header: Header =
        super::from_json(&raw, "(header)").map_err(|fault| vec![format!("{at} {fault}")])?;
    // A check is read as its schema's shape (`id`) and then the rest as written, as zod's loose
    // object gives it back: the generated scene file is written in that order.
    for check in &mut header.checks {
        if let Some(id) = check.shift_remove("id") {
            check.shift_insert(0, "id".into(), id);
        }
    }
    Ok(header)
}

/// A text scene's header and prose, or what is wrong with the file.
pub fn parse(scene: &str, text: &str) -> Result<TextScene, Vec<String>> {
    let at = file_of(scene);
    let Some((head, prose)) = split(text) else {
        return Err(vec![format!(
            "{at} has no header: it starts with --- and the header ends with ---"
        )]);
    };
    let header = read_header(&at, head)?;
    let mut faults = problems(&header);
    if !header.stands.is_empty() {
        // YAML spells a key in more ways than [`without_stands`] takes out. A header it does not
        // take `stands` out of, and nothing else, would tell the Narrator every variant.
        let rest = Header {
            stands: IndexMap::new(),
            ..header.clone()
        };
        if read_header(&at, &without_stands(head)) != Ok(rest) {
            faults.push(
                "stands: every key of this header starts its line, without quotes or indent".into(),
            );
        }
    }
    faults.extend(stands_problems(&header.stands, &Blocks::of(prose)));
    if !faults.is_empty() {
        return Err(faults.into_iter().map(|f| format!("{at} {f}")).collect());
    }
    Ok(TextScene {
        id: scene.into(),
        header,
        prose: prose.trim().into(),
    })
}

/// The header and the rest, split as `^---\r?\n([\s\S]*?)\r?\n---\r?\n?([\s\S]*)$` splits them.
pub(crate) fn split(text: &str) -> Option<(&str, &str)> {
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))?;
    let end = rest.find("\n---")?;
    let head = rest[..end].strip_suffix('\r').unwrap_or(&rest[..end]);
    let after = &rest[end + "\n---".len()..];
    let after = after.strip_prefix('\r').unwrap_or(after);
    Some((head, after.strip_prefix('\n').unwrap_or(after)))
}

/// The rules the header adds to its shape, each `path: message`.
fn problems(h: &Header) -> Vec<String> {
    let mut out = Vec::new();
    let snake = "a plain snake_case id";
    let mut ids: Vec<(String, Option<&str>)> = vec![("place".into(), Some(&h.place))];
    ids.extend(h.enter.as_deref().map(|e| ("enter".into(), Some(e))));
    ids.extend(
        h.here
            .iter()
            .enumerate()
            .map(|(i, w)| (format!("here.{i}"), Some(w.as_str()))),
    );
    ids.extend(
        h.later
            .iter()
            .enumerate()
            .map(|(i, w)| (format!("later.{i}"), Some(w.as_str()))),
    );
    for (i, find) in h.finds.iter().enumerate() {
        ids.push((format!("finds.{i}.item"), Some(&find.item)));
        ids.push((format!("finds.{i}.at"), Some(&find.at)));
    }
    ids.extend(
        h.on_end
            .iter()
            .enumerate()
            .map(|(i, r)| (format!("on_end.{i}.remember"), Some(r.remember.as_str()))),
    );
    ids.extend(
        h.checks
            .iter()
            .enumerate()
            .map(|(i, c)| (format!("checks.{i}.id"), c.get("id").and_then(Json::as_str))),
    );
    ids.extend(
        h.closes
            .iter()
            .enumerate()
            .map(|(i, e)| (format!("closes.{i}"), Some(e.as_str()))),
    );
    for (at, text) in ids {
        if !text.is_some_and(snake_id) {
            out.push(format!("{at}: {snake}"));
        }
    }
    if h.title.is_empty() {
        out.push("title: empty".into());
    }
    if h.title_ru.as_deref() == Some("") {
        out.push("title_ru: empty".into());
    }
    if h.matters.as_deref().is_some_and(|m| m.trim().is_empty()) {
        out.push("matters: empty".into());
    }
    if h.target_minutes.is_some_and(|m| m < 1) {
        out.push("target_minutes: a whole number from 1".into());
    }
    let deeds: Vec<&str> = h.on_end.iter().map(|r| r.remember.as_str()).collect();
    if unique(&deeds) != deeds.len() {
        out.push("on_end: on_end names a deed twice".into());
    }
    let people: Vec<&str> = h.here.iter().chain(&h.later).map(String::as_str).collect();
    if unique(&people) != people.len() {
        out.push("here: a person is listed twice in here and later".into());
    }
    let company: Vec<&str> = h.company.iter().flatten().map(|r| r.word()).collect();
    if unique(&company) != company.len() {
        out.push("company: a role is listed twice".into());
    }
    out
}

/// The most variants a scene may have: the engine's own limit.
pub const MAX_VARIANTS: usize = nat20_api_server::scene::MAX_VARIANTS;
/// The most creature entries a variant may stand.
pub const MAX_KINDS: usize = 2;

/// Rule V1 on a header and its prose: three variants at most, two kinds each at most, and one
/// block of prose for each.
fn stands_problems(stands: &IndexMap<String, Vec<String>>, blocks: &Blocks) -> Vec<String> {
    let mut out = Vec::new();
    if stands.len() > MAX_VARIANTS {
        out.push(format!(
            "stands: {} variants, and {MAX_VARIANTS} is the most",
            stands.len()
        ));
    }
    for (variant, entries) in stands {
        if !snake_id(variant) {
            out.push(format!("stands.{variant}: a plain snake_case id"));
        }
        if entries.len() > MAX_KINDS {
            out.push(format!(
                "stands.{variant}: {} kinds of creature, and {MAX_KINDS} is the most",
                entries.len()
            ));
        }
        let named: Vec<&str> = entries.iter().map(String::as_str).collect();
        if unique(&named) != named.len() {
            out.push(format!("stands.{variant}: names a creature twice"));
        }
        match blocks.of_variant(variant).as_slice() {
            [] => out.push(format!(
                "stands.{variant}: the prose has no part **{WHO}: {variant}**"
            )),
            [""] => out.push(format!("stands.{variant}: its part of the prose is empty")),
            [_] => {}
            _ => out.push(format!("stands.{variant}: the prose has its part twice")),
        }
    }
    out.extend(
        blocks
            .variants
            .iter()
            .filter(|(id, _)| !stands.contains_key(id))
            .map(|(id, _)| format!("the part **{WHO}: {id}** is of no variant in stands")),
    );
    out
}

/// The heading of the part that says who stands in a scene.
const WHO: &str = "Who is here";

/// A text scene's prose with its variants' parts taken out (API-98). A variant's part is headed
/// `**Who is here: <variant>**` on a line of its own and runs to the next line that is a heading:
/// one in bold from end to end, or one that starts with `#`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Blocks {
    /// The prose without those parts; where the first one stood, a line that says so.
    pub rest: String,
    /// Each variant's id with its part, trimmed, the heading left out, in the prose's order.
    pub variants: Vec<(String, String)>,
}

impl Blocks {
    /// Reads `prose`.
    pub fn of(prose: &str) -> Blocks {
        let mut out = Blocks::default();
        let mut inside = false;
        for line in prose.lines() {
            let bold = line
                .trim()
                .strip_prefix("**")
                .and_then(|l| l.strip_suffix("**"));
            let variant = bold.and_then(|b| b.strip_prefix(WHO)?.strip_prefix(':'));
            if let Some(variant) = variant {
                if out.variants.is_empty() {
                    out.rest.push_str(&format!(
                        "**{WHO}**: this scene can be met in more than one way. The table tells you who is here this time when you open it; place nobody before that, and never say it could have been otherwise.\n\n"
                    ));
                }
                out.variants.push((variant.trim().into(), String::new()));
                inside = true;
                continue;
            }
            if bold.is_some() || line.starts_with('#') {
                inside = false;
            }
            let into = match out.variants.last_mut() {
                Some((_, part)) if inside => part,
                _ => &mut out.rest,
            };
            into.push_str(line);
            into.push('\n');
        }
        for (_, part) in &mut out.variants {
            *part = part.trim().into();
        }
        out
    }

    /// Every part headed with `variant`.
    fn of_variant(&self, variant: &str) -> Vec<&str> {
        self.variants
            .iter()
            .filter(|(id, _)| id == variant)
            .map(|(_, part)| part.as_str())
            .collect()
    }
}

/// A scene file as the Narrator's prompt carries it: whole, but for a scene with variants, whose
/// `stands` and whose variants' parts are the table's to know (rule V2).
pub fn told(text: &str) -> String {
    let Some((head, prose)) = split(text) else {
        return text.into();
    };
    let blocks = Blocks::of(prose);
    if blocks.variants.is_empty() {
        return text.into();
    }
    format!("---\n{}\n---\n{}", without_stands(head), blocks.rest)
        .trim_end()
        .into()
}

/// The header's text with its `stands` taken out, line by line: a key of the header's own starts
/// its line, and what is under it is indented or a list. [`parse`] refuses a header with `stands`
/// written any other way.
fn without_stands(head: &str) -> String {
    let mut kept = Vec::new();
    let mut in_stands = false;
    for line in head.lines() {
        if line.starts_with(|c: char| c.is_ascii_alphabetic()) {
            in_stands = line.starts_with("stands:");
        }
        if !in_stands {
            kept.push(line);
        }
    }
    kept.join("\n")
}

fn unique(items: &[&str]) -> usize {
    items
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
        .len()
}

/// A skeleton scene entry that is only an id (and a `_comment`): the scene is `scenes/<id>.md`.
fn bare_entry(entry: &Json) -> Option<&str> {
    let map = entry.as_object()?;
    let keys = map.keys().filter(|k| *k != "_comment").count();
    let id = map.get("id")?.as_str()?;
    (keys == 1 && plain_id(id)).then_some(id)
}

/// The skeleton entry a text scene stands for: what the rest of the game reads of a scene.
fn entry_of(scene: &TextScene) -> Json {
    let json = |value: Value| -> Json { serde_json::from_value(value).unwrap_or(Json::Null) };
    let h = &scene.header;
    let mut entry = IndexMap::new();
    entry.insert("id".into(), json!(scene.id));
    entry.insert("title".into(), json!(h.title));
    if let Some(ru) = h.title_ru.as_deref().filter(|t| !t.is_empty()) {
        entry.insert("title_ru".into(), json!(ru));
    }
    entry.insert("beat".into(), json!(h.beat));
    if let Some(minutes) = h.target_minutes {
        entry.insert("target_minutes".into(), json!(minutes));
    }
    if let Some(matters) = &h.matters {
        entry.insert("matters".into(), json!(matters));
    }
    entry.insert("prose".into(), json!(file_of(&scene.id)));
    let npcs: Vec<&String> = h.here.iter().chain(&h.later).collect();
    entry.insert("npcs".into(), json!(npcs));
    entry.insert("place".into(), json!(h.place));
    if let Some(hour) = h.hour {
        entry.insert("hour".into(), json!(hour));
    }
    if let Some(rest) = h.rest {
        entry.insert("rest".into(), json!(rest));
    }
    // The ways out are sentences in the text, with the next scene's id in backticks.
    entry.insert("exits".into(), json!([]));
    Json::Object(entry.into_iter().map(|(k, v)| (k, json(v))).collect())
}

/// A skeleton with each id-only scene entry filled in from its text file.
#[derive(Debug, Clone)]
pub struct Expanded {
    /// The skeleton, its text scenes' entries filled in.
    pub raw: Json,
    /// The text scenes read, by id.
    pub scenes: IndexMap<String, TextScene>,
    /// What did not read; an entry whose file is missing or bad stays as it is.
    pub problems: Vec<String>,
}

/// Fills in the skeleton's id-only scene entries from `scenes/<id>.md` in `dir`, and its party
/// from the world's table and `characters/` when it lists none (MAP-47).
pub fn expand(dir: &Path, raw: &Json) -> Expanded {
    expand_seated(dir, raw, None)
}

/// [`expand`], the party from `table` instead of the world's when one is named (the play
/// command's table, MAP-47); a skeleton that lists its own party can't take one.
pub fn expand_seated(dir: &Path, raw: &Json, table: Option<&super::characters::Table>) -> Expanded {
    let mut scenes = IndexMap::new();
    let mut problems = Vec::new();
    let Some(Json::Array(list)) = raw.get("scenes") else {
        return Expanded {
            raw: raw.clone(),
            scenes,
            problems,
        };
    };
    let filled: Vec<Json> = list
        .iter()
        .map(|entry| {
            let Some(id) = bare_entry(entry) else {
                return entry.clone();
            };
            let file = dir.join(file_of(id));
            let Ok(text) = std::fs::read_to_string(&file) else {
                problems.push(format!(
                    "scene {id} is listed by its id alone and has no {}",
                    file_of(id)
                ));
                return entry.clone();
            };
            match parse(id, &text) {
                Ok(scene) => {
                    let filled = entry_of(&scene);
                    scenes.insert(id.to_string(), scene);
                    filled
                }
                Err(faults) => {
                    problems.extend(faults);
                    entry.clone()
                }
            }
        })
        .collect();
    let mut raw = raw.clone();
    if let Json::Object(map) = &mut raw {
        map.insert("scenes".into(), Json::Array(filled));
        // The party is the world's table, not the pack's (MAP-47).
        if map.contains_key("party") {
            if table.is_some() {
                problems.push(
                    "this adventure lists its own party, so it can't seat a named table".into(),
                );
            }
        } else {
            let seats = match table {
                Some(t) => Ok(Some(t.clone())),
                None => super::characters::world_table(dir),
            };
            match seats.and_then(|t| t.map(|t| super::characters::party_records(&t)).transpose()) {
                Ok(Some(party)) => {
                    map.insert("party".into(), Json::Array(party));
                }
                Ok(None) => {}
                Err(e) => problems.push(format!("the world's table: {e}")),
            }
        }
    }
    Expanded {
        raw,
        scenes,
        problems,
    }
}

/// The header's `on_end` as the engine's rules: a surrender or flight rule names nobody, so any
/// foe's counts.
pub fn end_rules(header: &Header) -> Vec<EndRule> {
    header
        .on_end
        .iter()
        .map(|rule| EndRule {
            when: match rule.when {
                OnEndWhen::Surrender => EndWhen::Surrender { yielded: vec![] },
                OnEndWhen::Ran => EndWhen::Ran { who: vec![] },
                OnEndWhen::Agreed => EndWhen::Agreed {},
                OnEndWhen::Won => EndWhen::Won {},
            },
            remember: rule.remember.clone(),
        })
        .collect()
}

/// The ids in backticks in a scene's prose, in the skeleton's id syntax, each once, in order.
pub fn backticked(prose: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut rest = prose;
    while let Some(open) = rest.find('`') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('`') else { break };
        let inner = &after[..close];
        if plain_id(inner) {
            if !found.iter().any(|f| f == inner) {
                found.push(inner.into());
            }
            rest = &after[close + 1..];
        } else {
            // Not an id: the closing backtick may open the next one, as the regex retries there.
            rest = after;
        }
    }
    found
}

/// What the table reads of one text scene's header, names in the run's language.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SceneTerms {
    /// Who stands in the scene at its opening.
    pub here: Vec<String>,
    /// Who may come.
    pub later: Vec<String>,
    /// The fight's end rules.
    #[serde(rename = "onEnd")]
    pub on_end: Vec<EndRule>,
    /// Each person's name, by id.
    pub names: IndexMap<String, String>,
    /// The `stat_blocks` entry each of those people has, by id (MAP-71).
    pub blocks: IndexMap<String, String>,
    /// Each variant's part of the prose, by the id the engine names (API-98).
    pub stands: IndexMap<String, String>,
}

/// What the table reads of each text scene's header, with each person's name in `russian` or
/// English: the NPC's `name_ru` or `name`, else the id.
pub fn terms(
    scenes: &IndexMap<String, TextScene>,
    npcs: &[super::adventure::Npc],
    russian: bool,
) -> IndexMap<String, SceneTerms> {
    let called = |id: &str| -> String {
        npcs.iter()
            .find(|n| n.id == id)
            .and_then(|n| {
                russian
                    .then_some(n.name_ru.clone())
                    .flatten()
                    .or_else(|| n.name.clone())
            })
            .unwrap_or_else(|| id.to_string())
    };
    scenes
        .iter()
        .map(|(id, scene)| {
            let h = &scene.header;
            let people = || h.here.iter().chain(&h.later);
            let names = people().map(|p| (p.clone(), called(p))).collect();
            let blocks = people()
                .filter_map(|p| {
                    let npc = npcs.iter().find(|n| n.id == *p)?;
                    Some((p.clone(), npc.stat_block.clone()?))
                })
                .collect();
            (
                id.clone(),
                SceneTerms {
                    here: h.here.clone(),
                    later: h.later.clone(),
                    on_end: end_rules(h),
                    names,
                    blocks,
                    stands: Blocks::of(&scene.prose).variants.into_iter().collect(),
                },
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const YARD: &str = "---\nplace: mill_yard\ntitle: The mill yard\nbeat: fight\nlater: [snitt]\non_end:\n  - when: surrender\n    remember: snitt_yielded\nchecks:\n  - id: sluice\n    kind: flag\n    dc: 12\n---\n\n# The yard\n\nGoblins (`goblin_warrior`) at `woodpile`; `not an id` and `woodpile` again.\n";

    #[test]
    fn a_header_reads_with_its_defaults_and_its_checks_in_order() {
        let scene = parse("s3", YARD).unwrap();
        assert_eq!(scene.header.beat, Beat::Fight);
        assert_eq!(scene.header.later, ["snitt"]);
        assert!(scene.header.here.is_empty());
        let keys: Vec<&String> = scene.header.checks[0].keys().collect();
        assert_eq!(keys, ["id", "kind", "dc"]);
        assert!(scene.prose.starts_with("# The yard"));
        assert_eq!(backticked(&scene.prose), ["goblin_warrior", "woodpile"]);
        assert_eq!(
            serde_json::to_value(end_rules(&scene.header)).unwrap(),
            json!([{"when": {"kind": "surrender"}, "remember": "snitt_yielded"}])
        );
    }

    /// Every way out of a fight may have its deed (API-131); a header names nobody, so any foe's
    /// flight counts.
    #[test]
    fn a_fights_rules_name_a_flight_and_a_deal() {
        let ways = "  - when: ran\n    remember: one_got_away\n  - when: agreed\n    remember: deal_struck\nchecks:";
        let scene = parse("s3", &YARD.replace("checks:", ways)).unwrap();
        assert_eq!(
            serde_json::to_value(&end_rules(&scene.header)[1..]).unwrap(),
            json!([
                {"when": {"kind": "ran"}, "remember": "one_got_away"},
                {"when": {"kind": "agreed"}, "remember": "deal_struck"}
            ])
        );
    }

    #[test]
    fn a_header_says_what_matters_and_the_narrator_reads_it() {
        let quay = "---\nplace: quay\ntitle: T\nmatters: A debt paid late.\n---\n";
        let scene = parse("s1", quay).unwrap();
        assert_eq!(super::told(quay), quay);
        let entry = serde_json::to_value(entry_of(&scene)).unwrap();
        assert_eq!(entry["matters"], "A debt paid late.");
        assert_eq!(
            parse("s1", &quay.replace("A debt paid late.", "' '")).unwrap_err(),
            ["scenes/s1.md matters: empty"]
        );
    }

    #[test]
    fn a_header_lists_what_lies_in_the_scene() {
        let cell =
            "---\nplace: cell\ntitle: T\nfinds:\n  - { item: hat_of_disguise, at: chest }\n---\n";
        let find = Find {
            item: "hat_of_disguise".into(),
            at: "chest".into(),
        };
        assert_eq!(parse("s1", cell).unwrap().header.finds, [find]);
        assert_eq!(super::told(cell), cell, "the Narrator reads the list");
        assert_eq!(
            parse("s1", &cell.replace("chest", "the chest")).unwrap_err(),
            ["scenes/s1.md finds.0.at: a plain snake_case id"]
        );
    }

    #[test]
    fn a_bad_file_says_what_is_wrong() {
        assert_eq!(
            parse("s1", "# no header").unwrap_err(),
            ["scenes/s1.md has no header: it starts with --- and the header ends with ---"]
        );
        let twice = "---\nplace: yard\ntitle: T\nhere: [a]\nlater: [a]\n---\n";
        assert_eq!(
            parse("s1", twice).unwrap_err(),
            ["scenes/s1.md here: a person is listed twice in here and later"]
        );
        let odd = "---\nplace: yard\ntitle: T\nodd: 1\n---\n";
        assert!(
            parse("s1", odd).unwrap_err()[0].starts_with("scenes/s1.md odd: unknown field `odd`")
        );
        // An empty YAML value is null, which zod's `.optional()` refuses: it is not a key left out.
        let empty = "---\nplace: yard\ntitle: T\nrest:\n---\n";
        assert!(
            parse("s1", empty).unwrap_err()[0].starts_with("scenes/s1.md rest: "),
            "{:?}",
            parse("s1", empty)
        );
    }

    const DEN: &str = "---\nplace: den\ntitle: The den\nhere: [gwyn]\nstands:\n  wolves: [grey_wolf]\n  # moved in\n  goblins:\n    - hill_goblin\n    - tame_rat\nlight: dim\n---\n\n# The den\n\nBones.\n\n**Who is here: wolves**\n\n- Two wolves (`grey_wolf`).\n\n**Who is here: goblins**\n\n- **Three** goblins (`hill_goblin`).\n- Their rat (`tame_rat`).\n\n**Running it**\n\nThey sleep.\n";

    /// Rule V2: the Narrator's prompt has neither the variants nor their parts, and the table has
    /// each part by the id the engine names.
    #[test]
    fn a_variants_part_is_the_tables_and_not_the_prompts() {
        let den = parse("den", DEN).unwrap();
        assert_eq!(den.header.stands["goblins"], ["hill_goblin", "tame_rat"]);
        let told = told(DEN);
        for hidden in ["stands", "wolves", "goblins", "tame_rat", "moved in"] {
            assert!(!told.contains(hidden), "{hidden} in {told}");
        }
        assert!(told.starts_with(
            "---\nplace: den\ntitle: The den\nhere: [gwyn]\nlight: dim\n---\n\n# The den\n\nBones.\n\n**Who is here**: this scene can be met in more than one way."
        ));
        assert!(told.ends_with("**Running it**\n\nThey sleep."));
        assert_eq!(told.matches("Who is here").count(), 1);
        let scenes = IndexMap::from([("den".to_string(), den)]);
        let stands = &terms(&scenes, &[], false)["den"].stands;
        assert_eq!(
            stands["goblins"],
            "- **Three** goblins (`hill_goblin`).\n- Their rat (`tame_rat`)."
        );
        assert_eq!(stands["wolves"], "- Two wolves (`grey_wolf`).");
    }

    /// A scene states its hour for a run with no world clock (CON-159), and the Narrator reads it
    /// where the window takes it from.
    #[test]
    fn a_scenes_hour_reaches_its_entry_and_an_unknown_one_is_refused() {
        let text = YARD.replacen("---\n", "---\nhour: evening\n", 1);
        let scene = parse("s3", &text).expect("a scene");
        let entry = entry_of(&scene);
        assert_eq!(entry.get("hour").and_then(Json::as_str), Some("evening"));
        assert!(super::told(&text).contains("hour: evening"));
        let noon = text.replace("evening", "noon");
        assert!(parse("s3", &noon).unwrap_err()[0].contains("noon"));
    }

    /// A scene without `stands` is told whole, byte for byte.
    #[test]
    fn a_scene_with_one_way_to_be_met_is_told_as_written() {
        assert_eq!(super::told(YARD), YARD);
        assert!(
            terms(
                &IndexMap::from([("s3".to_string(), parse("s3", YARD).unwrap())]),
                &[],
                false
            )["s3"]
                .stands
                .is_empty()
        );
    }

    /// Rule V1, as far as the file alone can tell.
    #[test]
    fn a_fourth_variant_a_third_kind_and_a_lost_part_are_refused() {
        let den = |stands: &str, parts: &[&str]| {
            let parts: String = parts
                .iter()
                .map(|p| format!("**Who is here: {p}**\n\nThey.\n\n"))
                .collect();
            parse(
                "den",
                &format!("---\nplace: den\ntitle: T\nstands: {stands}\n---\n\n{parts}"),
            )
        };
        assert!(den("{a: [x, y], b: [z], c: []}", &["a", "b", "c"]).is_ok());
        assert_eq!(
            den("{a: [x], b: [x], c: [x], d: [x]}", &["a", "b", "c", "d"]).unwrap_err(),
            ["scenes/den.md stands: 4 variants, and 3 is the most"]
        );
        assert_eq!(
            den("{a: [x, y, z]}", &["a"]).unwrap_err(),
            ["scenes/den.md stands.a: 3 kinds of creature, and 2 is the most"]
        );
        assert_eq!(
            den("{a: [x, x], b: [y]}", &["a", "a", "c"]).unwrap_err(),
            [
                "scenes/den.md stands.a: names a creature twice",
                "scenes/den.md stands.a: the prose has its part twice",
                "scenes/den.md stands.b: the prose has no part **Who is here: b**",
                "scenes/den.md the part **Who is here: c** is of no variant in stands",
            ]
        );
    }

    /// Every spelling of the header the Narrator's prompt could not take `stands` out of is
    /// refused (Codex on table #985).
    #[test]
    fn a_header_whose_stands_would_reach_the_prompt_is_refused() {
        let den = |head: &str| {
            parse(
                "den",
                &format!("---\n{head}\n---\n\n**Who is here: a**\n\nThey.\n"),
            )
        };
        assert!(den("place: den\ntitle: T\nstands:\n  a: [x]\nlight: dim").is_ok());
        for head in [
            "place: den\ntitle: T\n\"stands\":\n  a: [x]",
            "place: den\ntitle: T\n'stands': {a: [x]}",
            "place: den\ntitle: T\nstands : {a: [x]}",
            "place: den\ntitle: T\n? stands\n: {a: [x]}",
            "  place: den\n  title: T\n  stands: {a: [x]}",
            "{place: den, title: T, stands: {a: [x]}}",
            "place: den\ntitle: T\nstands: {a: [x]}\n\"light\": dim",
        ] {
            assert_eq!(
                den(head).unwrap_err(),
                [
                    "scenes/den.md stands: every key of this header starts its line, without quotes or indent"
                ],
                "{head}"
            );
        }
    }

    #[test]
    fn only_an_id_alone_is_a_text_scene() {
        let entry = |v: Value| -> Json { serde_json::from_value(v).unwrap() };
        assert_eq!(
            bare_entry(&entry(json!({"id": "s1", "_comment": "x"}))),
            Some("s1")
        );
        assert_eq!(bare_entry(&entry(json!({"id": "s1", "title": "T"}))), None);
        assert_eq!(bare_entry(&entry(json!({"id": "s 1"}))), None);
    }
}
