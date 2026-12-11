// DEPRECATED(CON-56): drop with the parity commands that pass names this way (N02 dropped by Stas,
// 2026-12-11).
//! The seat's names as a parity test passes them: `language` (`"ru"` when left out), the Russian
//! names `ru`, the people book's `lines` (`[person, English, run language]`), `party` and `npcs`,
//! the creatures `standing` in sight and the names the DM taught (`learn`).

use std::collections::HashMap;

use indexmap::IndexMap;
use nat20_api_contract::Handle;
use nat20_seat_contract::Language;
use nat20_table::seat_lines::{PackPerson, PartyPerson, PeopleBook, SeatNames, line_key};
use serde::Deserialize;

/// The seat's names, as JSON.
#[derive(Deserialize)]
pub struct Names {
    #[serde(default)]
    language: Option<Language>,
    #[serde(default)]
    ru: IndexMap<String, String>,
    #[serde(default)]
    lines: Vec<(String, String, String)>,
    #[serde(default)]
    party: Vec<PartyPerson>,
    #[serde(default)]
    npcs: Vec<PackPerson>,
    #[serde(default)]
    standing: Vec<Handle>,
    #[serde(default)]
    learn: Vec<(String, String)>,
}

impl Names {
    /// The `SeatNames` these make.
    pub fn seat(self) -> SeatNames {
        let lines: HashMap<String, String> = self
            .lines
            .iter()
            .map(|(id, en, run)| (line_key(id, en), run.clone()))
            .collect();
        let people = PeopleBook {
            lines,
            party: self.party,
            npcs: self.npcs,
        };
        let mut names = SeatNames::new(self.language.unwrap_or(Language::Ru), self.ru, people);
        names.seeing(&self.standing);
        for (handle, name) in &self.learn {
            names.learn(handle, name);
        }
        names
    }
}
