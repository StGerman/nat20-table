//! What the lobby and a game's Machine say to each other (CON-77, decision 0141). The lobby starts
//! the Machine with a [`GameOrder`] in its environment; the Machine calls the lobby back. Nothing
//! calls the Machine.
//!
//! | Route of the lobby | Body | Answer |
//! |---|---|---|
//! | `POST /games/{table}/ready` | [`GameReady`] | [`GameHeard`] |
//! | `POST /games/{table}/left` | [`GameLeft`] | [`GameHeard`] |
//!
//! Each carries `Authorization: Bearer <pass>`, the one this table's Machine was started with; any
//! other gets 401 and `LobbyError`. A Machine outlives the lobby's deploys, so both ways only
//! grow by optional fields, and a reader passes over what it does not know.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::seat::Language;

/// One table to start: everything its host needs to know. It says nothing of who the player is but
/// our own id for the account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GameOrder {
    /// The table's id at the lobby, new at every opening. Its record lies under it.
    pub table: String,
    /// The account's id, which goes into the run's record.
    pub account: String,
    /// What it plays.
    pub play: GamePlay,
    /// The language it is told in.
    pub language: Language,
}

/// What a table in the cloud plays.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GamePlay {
    /// A story.
    Story {
        /// The story's id.
        story: String,
        /// The adventure's folder.
        adventure: String,
        /// The player's own hero, when they brought one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        hero: Option<String>,
        /// The table that played it last, whose save it goes on from; absent for a new story.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<String>,
    },
    /// A visit to the arrivals book.
    Arrivals {},
}

/// A phone can sit down at the table now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GameReady {
    /// The table's link.
    pub link: String,
}

/// The table has put its story away, and its Machine is about to go.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GameLeft {
    /// The name of the place the story stopped at, as the player's page has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The title of the adventure it stopped in, when another followed the one it began with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Whether the story is over, and leaves the player's list.
    #[serde(default)]
    pub ended: bool,
}

/// The lobby heard it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GameHeard {
    /// Whether the lobby still wants this table. When not, its Machine puts the story away and goes.
    pub wanted: bool,
}
