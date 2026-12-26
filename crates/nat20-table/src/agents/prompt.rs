//! An agent's own prompt as the pack has it (CON-97): the parts of the prompt files the table picks
//! for the agent, each with its values. The agent's runtime writes the text from them.

pub use nat20_seat_contract::{PieceJoin, PromptPiece};

use nat20_runtime::FunctionTool;
use nat20_seat_contract::PackTool;

use PieceJoin::{Line, Paragraph, Space};

fn piece(join: PieceJoin, file: &str, part: &str, values: &[(&str, &str)]) -> PromptPiece {
    PromptPiece {
        file: file.into(),
        part: part.into(),
        join,
        values: values
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect(),
    }
}

/// A part that opens a paragraph.
pub fn paragraph(file: &str, part: &str, values: &[(&str, &str)]) -> PromptPiece {
    piece(Paragraph, file, part, values)
}

/// A part on the next line.
pub fn line(file: &str, part: &str, values: &[(&str, &str)]) -> PromptPiece {
    piece(Line, file, part, values)
}

/// A part that goes on in the same paragraph.
pub fn sentence(file: &str, part: &str, values: &[(&str, &str)]) -> PromptPiece {
    piece(Space, file, part, values)
}

/// An agent's tools as the pack has them; the table reads the calls of `early` while the model
/// writes them.
pub fn pack_tools(tools: Vec<FunctionTool>, early: &[&str]) -> Vec<PackTool> {
    tools
        .into_iter()
        .map(|tool| PackTool {
            read_early: early.contains(&tool.name.as_str()),
            name: tool.name,
            description: tool.description,
            parameters: tool.parameters,
        })
        .collect()
}
