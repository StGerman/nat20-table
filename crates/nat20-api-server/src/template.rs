//! Hero templates (CHR-16, own-hero design §4.9 and §7 E2): one per trade, the default for
//! every pick SRD 5.2.1 leaves open at level 1, the sets of arms the trade can start with, the
//! class pack with its light, and the `recommended` picks for levels 2 and 3.
//!
//! The files live in `characters/templates/`: `<trade>.json` (a [`HeroTemplate`]) and
//! `species.json` (the [`SpeciesDefaults`] every trade shares). A template is not a pregen and
//! not on the wire: [`compose`] turns one, a species and a set of arms into the [`PregenFile`]
//! the engine builds. The clerk's build (AGT-183) overrides picks; the template is its default
//! and its fallback.

use std::path::PathBuf;

use nat20_api_contract::{PregenChoice, PregenFile, PregenItem, PregenSkillChoice};
use serde::{Deserialize, Serialize};

/// The four trades a made hero can follow, in the arrivals book's order.
pub const TRADES: [&str; 4] = ["fighter", "barbarian", "cleric", "wizard"];

/// One trade's template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroTemplate {
    /// Notes for humans reading the file.
    #[serde(default, rename = "_comment", skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The trade, as in [`TRADES`]; the file's name.
    pub trade: String,
    /// The hero at level 1 with every default: a pregen file whose species, subspecies, species
    /// choices and arms [`compose`] fills in. Its `equipment` is the class pack (its light, a
    /// Potion of Healing); its `recommended` holds the picks for levels 2 and 3.
    pub hero: PregenFile,
    /// The sets of arms and armour the trade can start with, the default first. Every item is
    /// SRD and in core; the clerk picks one and never adds a thing (design §4.9).
    pub arms: Vec<ArmsSet>,
}

/// One set of arms and armour.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmsSet {
    /// Notes for humans reading the file.
    #[serde(default, rename = "_comment", skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// A plain id, unique in the template, e.g. `sword_and_shield`.
    pub id: String,
    /// The items, put on in order before the pack.
    pub items: Vec<PregenItem>,
}

/// What a species asks at level 1 beyond its id, answered the same for every trade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeciesDefaults {
    /// Notes for humans reading the file.
    #[serde(default, rename = "_comment", skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The species' registry id, e.g. `nat20_core::species.elf`.
    pub species: String,
    /// The default subspecies, when the species asks for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subspecies: Option<String>,
    /// Answers to the species' and subspecies' own choice prompts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<PregenChoice>,
    /// Skill picks the species or a feat it grants asks for. They avoid every trade's and
    /// background's default skills, so they never repeat one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skill_choices: Vec<PregenSkillChoice>,
}

/// The shared species file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeciesFile {
    /// Notes for humans reading the file.
    #[serde(default, rename = "_comment", skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// One entry per species a made hero can be.
    pub species: Vec<SpeciesDefaults>,
}

/// `characters/templates/`, in the shipped characters' directory (no build there, so no character).
pub fn dir() -> PathBuf {
    crate::paths::pregens_dir().join("templates")
}

/// Reads `characters/templates/<trade>.json`.
pub fn read(trade: &str) -> Result<HeroTemplate, String> {
    if !TRADES.contains(&trade) {
        return Err(format!(
            "There is no template {trade}; trades: {}.",
            TRADES.join(", ")
        ));
    }
    let path = dir().join(format!("{trade}.json"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Template {trade}: {e}."))?;
    let template: HeroTemplate =
        serde_json::from_str(&text).map_err(|e| format!("Template {trade}: {e}."))?;
    if template.trade != trade {
        return Err(format!(
            "Template {trade}: the file's trade is {}, not its file name.",
            template.trade
        ));
    }
    Ok(template)
}

/// Reads `characters/templates/species.json`.
pub fn read_species() -> Result<SpeciesFile, String> {
    let path = dir().join("species.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Species defaults: {e}."))?;
    serde_json::from_str(&text).map_err(|e| format!("Species defaults: {e}."))
}

/// The pregen file of a hero made from `template` with `species` and the set of arms `arms`
/// (`None` takes the first), given the pregen id `id` and the name `name`.
pub fn compose(
    template: &HeroTemplate,
    species: &SpeciesDefaults,
    arms: Option<&str>,
    id: &str,
    name: &str,
) -> Result<PregenFile, String> {
    let set = match arms {
        None => template.arms.first(),
        Some(want) => template.arms.iter().find(|a| a.id == want),
    }
    .ok_or_else(|| {
        format!(
            "Template {} has no set of arms {}.",
            template.trade,
            arms.unwrap_or("at all")
        )
    })?;
    let mut hero = template.hero.clone();
    hero.comment = None;
    hero.id = id.to_owned();
    hero.name = name.to_owned();
    hero.species = species.species.clone();
    hero.subspecies = species.subspecies.clone();
    // Species prompts come first in core's level 1, but the builder matches answers by prompt
    // id, so their order in the file does not matter.
    hero.choices.extend(species.choices.iter().cloned());
    hero.skill_choices
        .extend(species.skill_choices.iter().cloned());
    let pack = std::mem::take(&mut hero.equipment);
    hero.equipment = set.items.iter().cloned().chain(pack).collect();
    Ok(hero)
}
