//! What a skeleton scene says of its place (TS `game/src/pack/place-records.ts`, MAP-39): the
//! place anchors it shows and the start points of its own. The place records themselves are read
//! by the pack check.

use serde::{Deserialize, Serialize};

/// A point in feet, in a place's frame.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feet {
    /// East.
    pub x_ft: f64,
    /// North.
    pub y_ft: f64,
    /// Up.
    pub z_ft: f64,
}

/// A place anchor a scene shows: a scene filters and renames, it never moves one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnchorUsed {
    /// The place anchor's id.
    pub anchor: String,
    /// The id this scene knows it by, when that differs.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub id: Option<String>,
    /// The scene's own name for it.
    #[serde(
        default,
        deserialize_with = "super::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
}

/// A start point of one scene's own, not a thing of the place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spot {
    /// Its id.
    pub id: String,
    /// Its name: never a single letter.
    pub name: String,
    /// Where it is.
    pub position_ft: Feet,
}

/// Whether `text` is a plain snake_case id, as a place's ids are.
pub fn snake_id(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Whether `text` is one line and not empty.
pub fn one_line(text: &str) -> bool {
    !text.is_empty() && !text.contains(['\n', '\r', '\u{2028}', '\u{2029}'])
}

impl AnchorUsed {
    /// What is wrong with it, each fault under `at`.
    pub fn problems(&self, at: &str) -> Vec<String> {
        let mut out = Vec::new();
        if !snake_id(&self.anchor) {
            out.push(format!("{at}.anchor: a plain snake_case id"));
        }
        if self.id.as_deref().is_some_and(|id| !snake_id(id)) {
            out.push(format!("{at}.id: a plain snake_case id"));
        }
        if self.name.as_deref().is_some_and(|name| !one_line(name)) {
            out.push(format!("{at}.name: one line"));
        }
        out
    }
}

impl Spot {
    /// What is wrong with it, each fault under `at`.
    pub fn problems(&self, at: &str) -> Vec<String> {
        let mut out = Vec::new();
        if !snake_id(&self.id) {
            out.push(format!("{at}.id: a plain snake_case id"));
        }
        if !one_line(&self.name) {
            out.push(format!("{at}.name: one line"));
        } else if self.name.trim().chars().count() == 1
            && self.name.trim().chars().all(char::is_alphabetic)
        {
            out.push(format!("{at}.name: a spot is named, never lettered"));
        }
        out
    }
}
