//! The briefing of a wake (CON-97, design §2): the table sends facts, line by line, and the
//! runtime writes the sentences here from the pack's templates, on the device the agent thinks on.

use indexmap::IndexMap;
use nat20_seat_contract::BriefingLine;
use serde_json::Value;

use crate::template::{fill, prompt_parts};

/// The briefing templates, one per kind of [`BriefingLine`] but `text`, by its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BriefingTemplates {
    parts: IndexMap<String, String>,
}

impl BriefingTemplates {
    /// The templates in the pack's `briefing.md`.
    pub fn parse(text: &str) -> Result<Self, String> {
        Ok(Self {
            parts: prompt_parts(text)?,
        })
    }

    /// The briefing the model reads: each line written from its template, one under another.
    pub fn render(&self, lines: &[BriefingLine]) -> Result<String, String> {
        let written: Vec<String> = lines
            .iter()
            .map(|line| self.line(line))
            .collect::<Result<_, _>>()?;
        Ok(written.join("\n"))
    }

    /// One line.
    fn line(&self, line: &BriefingLine) -> Result<String, String> {
        if let BriefingLine::Text { text } = line {
            return Ok(text.clone());
        }
        let vars = serde_json::to_value(line).map_err(|e| e.to_string())?;
        let name = vars["line"].as_str().unwrap_or_default();
        let body = self
            .parts
            .get(name)
            .ok_or_else(|| format!("the briefing has no template \"# {name}\""))?;
        fill(body, |key| vars.get(key).map(written))
            .map_err(|key| format!("briefing template {name}: no value for {{{{{key}}}}}"))
    }
}

/// A variable as a sentence has it: a list with commas between its items.
fn written(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Array(items) => items.iter().map(written).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;
    use crate::template::variables;

    const FILE: &str = include_str!("../../../prompts/briefing.md");

    /// Every kind of line the wire has, with its variables.
    fn kinds() -> BTreeMap<String, BTreeSet<String>> {
        let schema = schemars::schema_for!(BriefingLine).to_value();
        let mut kinds = BTreeMap::new();
        for kind in schema["oneOf"].as_array().expect("kinds") {
            let mut fields: BTreeSet<String> = kind["properties"]
                .as_object()
                .expect("fields")
                .keys()
                .cloned()
                .collect();
            fields.remove("line");
            let name = kind["properties"]["line"]["const"].as_str().expect("name");
            kinds.insert(name.to_string(), fields);
        }
        kinds
    }

    /// The file holds one sentence for each kind of line, and each uses all its line's variables
    /// and no other, so no wake can fail to be written.
    #[test]
    fn every_line_has_its_template_and_every_template_its_line() {
        let templates = BriefingTemplates::parse(FILE).expect("templates");
        let used: BTreeMap<String, BTreeSet<String>> = templates
            .parts
            .iter()
            .map(|(name, body)| {
                assert!(!body.is_empty(), "{name}");
                let keys = variables(body).into_iter().map(|v| v.2.to_string());
                (name.clone(), keys.collect())
            })
            .collect();
        let mut kinds = kinds();
        assert!(kinds.remove("text").is_some());
        assert_eq!(used, kinds);
    }

    #[test]
    fn a_briefing_is_its_lines_one_under_another() {
        let templates = BriefingTemplates::parse(FILE).expect("templates");
        let lines = [
            BriefingLine::Happened,
            BriefingLine::Text {
                text: "Bren says {{who}}.".into(),
            },
            BriefingLine::Moved {
                movers: vec!["bren".into(), "goblin".into()],
            },
            BriefingLine::MovesFell { moves: 2 },
        ];
        let told = templates.render(&lines).expect("a briefing");
        let told: Vec<&str> = told.split('\n').collect();
        assert_eq!(told[..2], ["What happened:", "Bren says {{who}}."]);
        assert!(told[2].starts_with("Moved in these lines: bren, goblin. Nobody else"));
        assert!(told[3].starts_with("2 own moves"));
        let empty = BriefingTemplates::parse("").expect("no templates");
        assert!(
            empty
                .render(&lines)
                .is_err_and(|e| e.contains("# happened"))
        );
    }
}
