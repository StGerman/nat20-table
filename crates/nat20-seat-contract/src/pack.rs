//! The prompt pack (CON-97, design `docs/design/agents-on-device-design.md` §6): everything the
//! agent runtime needs to write a table's model requests itself. The table picks the parts and
//! their values; the runtime writes the text.
//!
//! `GET /table/{id}/pack/{pack}` answers with one [`AgentPack`] as JSON. `{pack}` is the sha256 of
//! those bytes, which `welcome` names: it says the pack came whole, and nothing about whether a
//! runtime can read it, which is what [`PackVersions`] says.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The versions of the pack a table built with this contract writes, and a runtime built with it
/// reads. Each axis goes up by itself, when a runtime of the version before could not use the pack.
pub const PACK_VERSIONS: PackVersions = PackVersions {
    templates: 1,
    variables: 1,
    tools: 1,
    results: 1,
};

/// What a runtime must know to use a pack, on four axes. In a pack: the versions it needs. In a
/// `hello`: the newest versions the runtime can use, and it can use every one before them. A
/// prompt, a tool or a wake's limit that changes within these versions needs no new app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PackVersions {
    /// The template language: `# <part>` headings, `{{variables}}` and how pieces join.
    pub templates: u32,
    /// The variables a wake's lines carry: the kinds of `BriefingLine`.
    pub variables: u32,
    /// How a tool is defined.
    pub tools: u32,
    /// How a tool's result settles a move and ends a run.
    pub results: u32,
}

/// One table's pack: the same for the game's whole life.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AgentPack {
    /// What a runtime must know to use it.
    pub versions: PackVersions,
    /// The prompt files by name, each split into parts by `# <part>` headings. `briefing` has the
    /// sentence of every kind of `BriefingLine`.
    pub files: BTreeMap<String, String>,
    /// The table's agents: the Narrator, the AI players, and at a table with a human the suggester;
    /// at the arrivals book, its clerk alone.
    pub agents: Vec<PackAgent>,
}

/// What one agent's sessions are opened with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PackAgent {
    /// Who: `dm` for the Narrator, an AI player's handle, `suggest:` and the human's handle, or
    /// `clerk`.
    pub agent: String,
    /// What it is, for the run's records: `dm`, `player`, `suggest` or `clerk`.
    pub role: String,
    /// Its model.
    pub model: String,
    /// How hard the model thinks: the table's name for it.
    pub effort: String,
    /// Its own prompt, the instructions of every request.
    pub prompt: Vec<PromptPiece>,
    /// Its tools, in the order the request lists them.
    pub tools: Vec<PackTool>,
    /// Per wake kind, the settlements that also end the run, with no further model call. Which
    /// call settles is the table's word, said with its result.
    pub ends_on: BTreeMap<String, Vec<String>>,
}

/// A tool as the model is told of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PackTool {
    /// Its name.
    pub name: String,
    /// What it does.
    pub description: String,
    /// Its arguments: a JSON Schema of an object.
    pub parameters: Value,
    /// The table reads its call while the model writes it (`writing`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub read_early: bool,
}

/// One piece of an agent's own prompt: a part of one of the pack's prompt files with its
/// `{{variables}}` filled. The prompt is its pieces in order; a piece that comes out empty is left
/// out with its join.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PromptPiece {
    /// The file: a key of the pack's `files`.
    pub file: String,
    /// The part under its `# <part>` heading.
    pub part: String,
    /// How it follows the piece before it.
    pub join: PieceJoin,
    /// The variables' values by name: names, lists and texts of the adventure, written as they are.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, String>,
}

/// How a piece of a prompt follows the one before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PieceJoin {
    /// After a blank line.
    Paragraph,
    /// On the next line.
    Line,
    /// After a space.
    Space,
}
