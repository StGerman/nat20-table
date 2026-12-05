//! Margin notes on the party's map (decision 0104, MAP-40): the Dead Man's pencil and the
//! company's ink.
//!
//! A world's `margin-notes.json` lists every note and drawing. A stranger's note shows from the
//! start or with its place's discovery; a company line shows when its deed is remembered and the
//! note it is written beneath shows. A note is struck when a showing note is written over it.
//! Nothing is stored: what shows is worked out from the discoveries and the deeds (0104 rule 7).
//! The file also carries the bake's layout fields (`at`, `offset`, ...), which this crate skips.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::WorldMap;

/// A world's `margin-notes.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarginFile {
    /// The notes and drawings, in file order: the order the sheet draws them in
    pub notes: Vec<MarginNote>,
}

/// Whose hand wrote a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hand {
    /// The map's previous owner, the Dead Man, in pencil
    Stranger,
    /// The Undersigned, the party's company, in ink (decision 0092)
    Company,
}

/// The sheet a note sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sheet {
    /// The valley around Wendford
    Area,
    /// The whole road to the sea
    Region,
}

/// One note or drawing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarginNote {
    /// The id, in snake_case
    pub id: String,
    /// Whose hand
    pub hand: Hand,
    /// The sheet it is on
    pub sheet: Sheet,
    /// A drawing rather than words; its lines are its caption
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drawing: bool,
    /// A stranger's trigger: `always`, or the place whose discovery shows it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show: Option<String>,
    /// A company line's trigger: the deed that shows it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// The note it is written beneath; it shows only while that one does, and strikes it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over: Option<String>,
    /// The card, scene or place that shows whether it holds: the DM's, never a player's
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<String>,
    /// The lines in English; a drawing's caption, empty for none
    #[serde(default)]
    pub en: Vec<String>,
    /// The lines in Russian
    #[serde(default)]
    pub ru: Vec<String>,
}

/// A note with whether it shows and whether it is struck, for one state of the world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteShown<'a> {
    /// The note
    pub note: &'a MarginNote,
    /// Whether it is on the sheet
    pub shows: bool,
    /// Whether a showing note is written over it
    pub struck: bool,
}

/// `show` for a note that is on the sheet from the start.
pub const SHOW_ALWAYS: &str = "always";

/// The most entries one place's stack can hold, a drawing counting as one (0104 rule 2).
const STACK_CAP: usize = 3;

/// The most drawings on one sheet (0104, the doodles' cap).
const DRAWINGS_PER_SHEET: usize = 6;

/// Why a margin notes file is unusable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarginError(pub String);

impl std::fmt::Display for MarginError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for MarginError {}

/// Whether a deed is one the engine writes from a death, or an own move's, which says nothing
/// of what the party did, so no line may wait on it (0104 rule 1).
pub fn deed_carries_no_line(deed: &str) -> bool {
    deed.starts_with("killed_") || deed.ends_with("_dead") || deed.starts_with("own_move_")
}

impl MarginFile {
    /// The note with this id.
    pub fn get(&self, id: &str) -> Option<&MarginNote> {
        self.notes.iter().find(|n| n.id == id)
    }

    /// Checks 0104's rules that need no pack: ids once, each hand with its own trigger, `over`
    /// resolving with no loop, `show` a place on `map`, no line with a digit, no line waiting
    /// on a death or own-move deed, a stack of at most three, one drawing per hand in a stack
    /// six drawings on a sheet, and words in both languages.
    pub fn validate(&self, map: &WorldMap) -> Result<(), MarginError> {
        let err = |s: String| Err(MarginError(s));
        let mut ids = BTreeSet::new();
        for n in &self.notes {
            if !ids.insert(n.id.as_str()) {
                return err(format!("two notes with id {}", n.id));
            }
        }
        for n in &self.notes {
            match (n.hand, &n.show, &n.when) {
                (Hand::Stranger, Some(show), None) => {
                    if show != SHOW_ALWAYS && map.place(show).is_none() {
                        return err(format!(
                            "note {} shows with {show}, which is no place",
                            n.id
                        ));
                    }
                }
                (Hand::Company, None, Some(deed)) => {
                    if deed_carries_no_line(deed) {
                        return err(format!(
                            "company line {} waits on {deed}, a death or own-move deed",
                            n.id
                        ));
                    }
                }
                (Hand::Stranger, _, _) => {
                    return err(format!("stranger note {} needs a show and no when", n.id));
                }
                (Hand::Company, _, _) => {
                    return err(format!("company line {} needs a when and no show", n.id));
                }
            }
            if let Some(over) = &n.over
                && self.get(over).is_none()
            {
                return err(format!("note {} is over {over}, which is no note", n.id));
            }
            let stack = self.stack(&n.id);
            if stack.last().is_some_and(|root| root.over.is_some()) {
                return err(format!(
                    "note {} is written over itself, by way of over",
                    n.id
                ));
            }
            if stack
                .iter()
                .filter(|m| m.drawing)
                .enumerate()
                .any(|(i, a)| {
                    stack
                        .iter()
                        .filter(|m| m.drawing)
                        .skip(i + 1)
                        .any(|b| b.hand == a.hand)
                })
            {
                return err(format!(
                    "note {} stands in a stack with two drawings in one hand",
                    n.id
                ));
            }
            if stack.len() > STACK_CAP {
                return err(format!(
                    "note {} stands in a stack deeper than {STACK_CAP}",
                    n.id
                ));
            }
            if !n.drawing && (n.en.is_empty() || n.ru.is_empty()) {
                return err(format!(
                    "note {} needs its lines in English and Russian",
                    n.id
                ));
            }
            if n.en.is_empty() != n.ru.is_empty() {
                return err(format!(
                    "drawing {}'s caption is in one language only",
                    n.id
                ));
            }
            if let Some(line) =
                n.en.iter()
                    .chain(&n.ru)
                    .find(|l| l.chars().any(|c| c.is_ascii_digit()))
            {
                return err(format!("note {}'s line holds a digit: {line}", n.id));
            }
        }
        let mut per_sheet = BTreeMap::new();
        for n in self.notes.iter().filter(|n| n.drawing) {
            *per_sheet.entry(n.sheet as u8).or_insert(0usize) += 1;
        }
        if per_sheet.values().any(|&count| count > DRAWINGS_PER_SHEET) {
            return err(format!(
                "a sheet holds more than {DRAWINGS_PER_SHEET} drawings"
            ));
        }
        Ok(())
    }

    /// The note and the notes it is written beneath, down to the stack's root. Stops at a loop
    /// or a missing note.
    fn stack(&self, id: &str) -> Vec<&MarginNote> {
        let mut out: Vec<&MarginNote> = Vec::new();
        let mut at = self.get(id);
        while let Some(n) = at {
            if out.iter().any(|o| o.id == n.id) {
                break;
            }
            out.push(n);
            at = n.over.as_deref().and_then(|o| self.get(o));
        }
        out
    }

    /// Every note, in file order, with whether it shows and whether it is struck, for a party
    /// that has discovered the places `discovered` says and whose world remembers the deeds
    /// `remembered` says (0104 rules 1 and 2).
    pub fn shown(
        &self,
        discovered: impl Fn(&str) -> bool,
        remembered: impl Fn(&str) -> bool,
    ) -> Vec<NoteShown<'_>> {
        let own = |n: &MarginNote| match (&n.show, &n.when) {
            (Some(show), _) => show == SHOW_ALWAYS || discovered(show),
            (None, Some(deed)) => remembered(deed),
            (None, None) => false,
        };
        let shows: BTreeSet<&str> = self
            .notes
            .iter()
            .filter(|n| self.stack(&n.id).into_iter().all(own))
            .map(|n| n.id.as_str())
            .collect();
        self.notes
            .iter()
            .map(|note| NoteShown {
                note,
                shows: shows.contains(note.id.as_str()),
                struck: self.notes.iter().any(|o| {
                    o.over.as_deref() == Some(note.id.as_str()) && shows.contains(o.id.as_str())
                }),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> WorldMap {
        serde_json::from_str(
            r#"{"places":[{"id":"bridge","name":"Bridge","kind":"crossing"},{"id":"hills","name":"Hills","kind":"village","discovered":false}],"roads":[]}"#,
        )
        .unwrap()
    }

    fn file(json: &str) -> MarginFile {
        serde_json::from_str(json).unwrap()
    }

    fn bridge() -> MarginFile {
        file(
            r#"{"notes":[
            {"id":"bridge","hand":"stranger","sheet":"region","show":"always","check":"b8","en":["Bridge is free."],"ru":["Мост бесплатный."],"at":[1,2]},
            {"id":"paid","hand":"company","sheet":"region","when":"paid_the_toll","over":"bridge","en":["We paid."],"ru":["Заплатили."]},
            {"id":"quill","hand":"company","sheet":"region","drawing":true,"when":"saw_board","over":"paid","en":["Same toll."],"ru":["Та же."]},
            {"id":"farm","hand":"stranger","sheet":"area","show":"hills","en":["Lambs cheap."],"ru":["Ягнята дёшево."]}
          ]}"#,
        )
    }

    fn shows(f: &MarginFile, places: &[&str], deeds: &[&str]) -> Vec<(String, bool, bool)> {
        f.shown(|p| places.contains(&p), |d| deeds.contains(&d))
            .into_iter()
            .map(|s| (s.note.id.clone(), s.shows, s.struck))
            .collect()
    }

    #[test]
    fn a_stranger_note_shows_from_the_start_or_with_its_place() {
        let f = bridge();
        f.validate(&map()).unwrap();
        let start = shows(&f, &[], &[]);
        assert_eq!(start[0], ("bridge".into(), true, false));
        assert_eq!(start[3], ("farm".into(), false, false));
        assert!(shows(&f, &["hills"], &[])[3].1);
    }

    #[test]
    fn a_company_line_shows_by_deed_and_strikes_the_note_beneath() {
        let f = bridge();
        let after = shows(&f, &[], &["paid_the_toll"]);
        assert_eq!(after[0], ("bridge".into(), true, true));
        assert_eq!(after[1], ("paid".into(), true, false));
        // The board's drawing needs the line it is drawn over.
        assert!(!shows(&f, &[], &["saw_board"])[2].1);
        let both = shows(&f, &[], &["paid_the_toll", "saw_board"]);
        assert_eq!(both[1], ("paid".into(), true, true));
        assert_eq!(both[2], ("quill".into(), true, false));
    }

    #[test]
    fn the_rules_refuse_what_0104_rules_out() {
        let m = map();
        let refuse = |json: &str, says: &str| {
            let e = file(json).validate(&m).unwrap_err().0;
            assert!(e.contains(says), "{e}");
        };
        refuse(
            r#"{"notes":[{"id":"a","hand":"company","sheet":"area","when":"killed_col","en":["x"],"ru":["x"]}]}"#,
            "death or own-move",
        );
        refuse(
            r#"{"notes":[{"id":"a","hand":"stranger","sheet":"area","show":"always","en":["Two days"],"ru":["x"]},{"id":"b","hand":"stranger","sheet":"area","show":"always","en":["2 days"],"ru":["x"]}]}"#,
            "digit",
        );
        refuse(
            r#"{"notes":[{"id":"a","hand":"stranger","sheet":"area","when":"x","en":["x"],"ru":["x"]}]}"#,
            "needs a show",
        );
        refuse(
            r#"{"notes":[{"id":"a","hand":"stranger","sheet":"area","show":"nowhere","en":["x"],"ru":["x"]}]}"#,
            "no place",
        );
        refuse(
            r#"{"notes":[{"id":"a","hand":"stranger","sheet":"area","show":"always","drawing":true,"en":[],"ru":[]},{"id":"b","hand":"stranger","sheet":"area","show":"always","drawing":true,"over":"a","en":[],"ru":[]}]}"#,
            "two drawings in one hand",
        );
        refuse(
            r#"{"notes":[{"id":"a","hand":"company","sheet":"area","when":"d","over":"z","en":["x"],"ru":["x"]}]}"#,
            "no note",
        );
        refuse(
            r#"{"notes":[
              {"id":"a","hand":"stranger","sheet":"area","show":"always","en":["x"],"ru":["x"]},
              {"id":"b","hand":"company","sheet":"area","when":"d","over":"a","en":["x"],"ru":["x"]},
              {"id":"c","hand":"company","sheet":"area","when":"d","over":"b","en":["x"],"ru":["x"]},
              {"id":"e","hand":"company","sheet":"area","when":"d","over":"c","en":["x"],"ru":["x"]}]}"#,
            "deeper",
        );
        refuse(
            r#"{"notes":[
              {"id":"a","hand":"company","sheet":"area","when":"d","over":"b","en":["x"],"ru":["x"]},
              {"id":"b","hand":"company","sheet":"area","when":"d","over":"a","en":["x"],"ru":["x"]}]}"#,
            "over itself",
        );
    }
}
