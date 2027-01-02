//! What the lobby and a game's Machine say to each other (CON-77, decision 0141). The lobby starts
//! the Machine with a [`GameOrder`] in its environment; the Machine calls the lobby back. Nothing
//! calls the Machine.
//!
//! | Route of the lobby | Body | Answer |
//! |---|---|---|
//! | `POST /games/{table}/store` | none | [`GameStore`] |
//! | `POST /games/{table}/ready` | [`GameReady`] | [`GameHeard`] |
//! | `POST /games/{table}/hero` | [`GameHero`] | [`GameHeard`] |
//! | `POST /games/{table}/left` | [`GameLeft`] | [`GameHeard`] |
//!
//! Each carries `Authorization: Bearer <pass>`, the one this table's Machine was started with; any
//! other gets 401 and `LobbyError`. A Machine outlives the lobby's deploys, so both ways only
//! grow by optional fields, and a reader passes over what it does not know.
//!
//! A host of many games (CON-168, decision 0191) is a Machine the lobby calls. It runs each
//! [`HostedGame`] as a process of its own, which calls the lobby as above.
//!
//! | Route of the host | Body | Answer |
//! |---|---|---|
//! | `POST /games` | [`HostedGame`] | [`HostGames`] |
//! | `GET /games` | none | [`HostGames`] |
//! | `DELETE /games/{table}` | none | [`HostGames`], once the game's process is gone |
//!
//! Each carries `Authorization: Bearer <pass>`, the one the host was started with. A refusal is a
//! [`HostError`].

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{seat::Language, table::SeatThemed};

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
    },
    /// A visit to the arrivals book.
    Arrivals {},
}

/// Where the story's record and its save lie, and the leave to add to them. Asked for before the
/// table opens, and again when the leave is over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GameStore {
    /// What this table writes with.
    pub write: UploadForm,
    /// A link to each piece of the story's newest opening before this one, in their order; none for
    /// a story that is new.
    #[serde(default)]
    pub read: Vec<String>,
    /// The player's own hero, when they brought one: as they were when this story began.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hero: Option<HeroFiles>,
}

/// A made hero's folder, as the table server keeps it in its characters folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HeroFiles {
    /// The folder's name, which is the hero's id at a table. Two heroes of one account may have
    /// the same.
    pub id: String,
    /// What each file holds, by its name.
    pub files: BTreeMap<String, String>,
}

/// A made hero, as the arrivals book wrote them or as their story, now over, leaves them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GameHero {
    /// The hero's name.
    pub name: String,
    /// The species, in plain English (`hill dwarf`).
    pub species: String,
    /// The trade, in plain English (`fighter`).
    pub trade: String,
    /// The level they have reached.
    pub level: u32,
    /// Their pencil figure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doodle: Option<SeatThemed>,
    /// Whether an adventure is behind them.
    #[serde(default)]
    pub travelled: bool,
    /// Whether they died: they begin no other story.
    #[serde(default)]
    pub dead: bool,
    /// Their folder.
    pub files: HeroFiles,
}

/// A form that uploads to one folder and no other, for a while (an S3 POST policy).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UploadForm {
    /// Where it is posted, as `multipart/form-data`.
    pub url: String,
    /// What the name of every upload (the field `key`) begins with; it ends in a slash.
    pub folder: String,
    /// The form's other fields, which come before its `file`.
    pub fields: BTreeMap<String, String>,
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
    /// The player's own hero as the story left them, when it is over: they are kept with its end, or not at all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hero: Option<GameHero>,
}

/// The lobby heard it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GameHeard {
    /// Whether the lobby still wants this table. When not, its Machine puts the story away and goes.
    pub wanted: bool,
}

/// A game for a host to start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HostedGame {
    /// What it plays.
    pub order: GameOrder,
    /// What the game shows at the lobby, good for its own table only.
    pub pass: String,
}

/// The games of a host.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HostGames {
    /// The tables whose process lives, in no order that says anything.
    pub tables: Vec<String>,
}

/// Why a host refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HostErrorCode {
    /// The body is no game this host reads.
    BadRequest,
    /// The pass is not this host's.
    NotTheLobby,
    /// It has as many games as it may.
    Full,
    /// It takes no more games, and is about to go.
    Leaving,
    /// The table was here and is over, or was told to stop before it came: a table plays once.
    Over,
    /// The game's process did not start.
    Failed,
}

/// A host's refusal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HostError {
    /// Why.
    pub code: HostErrorCode,
    /// The same for a log.
    pub message: String,
}
