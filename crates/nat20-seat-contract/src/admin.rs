//! The `/admin` routes of the table server (design §5.4): what the `nat20` command line asks the
//! running server. Reached only from this machine (`127.0.0.1`) with the admin token from the
//! server file. Nothing here may say what a player view could not (Rule 3): no scene, no hidden
//! state.
//!
//! | Route | Body | Answer |
//! |---|---|---|
//! | `POST /admin/tables` | [`NewTable`] | [`TableOpened`] |
//! | `GET /admin/tables` | none | [`TableList`] |
//! | `GET /admin/tables/{id}` | none | [`TableOpened`] |
//! | `DELETE /admin/tables/{id}` | none | [`TableStopped`] |
//! | `GET /admin/adventures` | none | [`AdventureList`] |
//! | `GET /admin/heroes` | none | [`HeroList`] |
//! | `GET /admin/heroes/{id}/face` | none | the face, `image/jpeg` |
//! | `GET /admin/heroes/{id}/doodle` | none | the pencil figure, `image/webp` |
//!
//! Any refusal answers [`AdminError`] with an HTTP status of 4xx.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::seat::Language;

/// Asks the server for a new table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewTable {
    /// What the table plays.
    pub source: TableSource,
}

/// What a table plays.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TableSource {
    /// A recorded seat wire played to the phone with no model: each ask waits for any answer.
    Replay {
        /// The tape on the server's machine: a run's `seat-wire.jsonl` or a golden `*.tape.jsonl`.
        tape: String,
        /// The pause between events, in milliseconds; 300 when absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pace_ms: Option<u64>,
        /// The language the window is told the run is in; the tape's own when absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        language: Option<Language>,
    },
    /// A live game of an adventure: the model plays the Narrator and the AI players.
    Adventure {
        /// The adventure's folder under the checkout's `scenarios/`, e.g. `the_silent_mill`.
        adventure: String,
        /// Who sits at the human's seat; `phone` when absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        seat: Option<TableSeat>,
        /// The saved party the game plays and saves on every exit (API-45); the pack's own
        /// characters, saved nowhere, when absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        party: Option<TableParty>,
        /// Who sits, in seat order (MAP-47, characters design §6.3): characters by their folder
        /// under `characters/`; the adventure's world's default table when absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        table: Option<TableSeats>,
        /// A made hero (CON-92, own-hero design §6.2): the id of a hero the arrivals book saved
        /// in the characters folder. The hero takes the seat of the companion who shares the
        /// hero's trade in the world's default table; not with `table` or `party`. At a phone's
        /// seat the hero is the human's; with `seat: ai` an AI player plays the hero from the
        /// book's entry. A hero who has a saved party of their own plays it
        /// (CON-155, prologue party design H2): an adventure seated by role starts that party
        /// new, once for each hero, and any other goes on with it. A hero who died is refused.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        hero: Option<String>,
        /// The run's language (CON-82): the Narrator and the AI players write in it, and the
        /// seat's own words and names follow it; English when absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        language: Option<Language>,
    },
    /// A visit to the arrivals book (CON-90, own-hero design §4.1): the clerk asks, the phone
    /// answers, and the book closes on the hero's entry.
    Arrivals {
        /// The run's language; English when absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        language: Option<Language>,
        /// Who plays the clerk; the model when absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        clerk: Option<ArrivalsClerk>,
    },
}

/// Who sits at a live game's table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TableSeats {
    /// The characters, in seat order: each a folder under `characters/`, each once, each one the
    /// adventure's first scene stands, and every one it stands.
    pub party: Vec<String>,
    /// Whose seat is the human's, one of `party`; the AI plays it at an all-AI table. None: the
    /// table has no human seat, so only an all-AI table can play it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub human: Option<String>,
}

/// The saved party a live game plays: `rosters/<roster>.json` in the server's checkout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TableParty {
    /// The roster's name: lowercase letters, digits and dashes, not starting with a dash.
    pub roster: String,
    /// How the game starts it; `continue` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<PartyStart>,
}

/// How a live game starts its saved party.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PartyStart {
    /// The saved party plays on; with nothing saved yet, the pack's characters start it.
    Continue,
    /// The pack's characters start, and replace the saved party at the end.
    New,
    /// The saved party's last journey again from where it began, with the party and the world
    /// as they stood then (API-51).
    Again,
}

/// Who plays the clerk of the arrivals book.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ArrivalsClerk {
    /// The model, with `prompts/clerk.md`: an agent of the table that thinks on the phone
    /// (decision 0140), so the table's link carries the relay's token.
    Model,
    /// The book alone, no model: he asks in his usual order and answers own words with his pen
    /// word. For tests and a table with no phone signed in.
    Book,
}

/// Who sits at a live game's human seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TableSeat {
    /// A person on the Fine Print app, whose phone also makes the model calls (decision 0105).
    Phone,
    /// Nobody: every character is an AI player, and the server makes the model calls with the
    /// ChatGPT sign-in in its `NAT20_CHATGPT_TOKEN_FILE`.
    Ai,
}

/// What kind of game a table holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TableKind {
    /// A recorded seat wire.
    Replay,
    /// A live game of an adventure.
    Adventure,
    /// A visit to the arrivals book.
    Arrivals,
}

/// Where a table's game is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TableState {
    /// No phone has sat at it yet.
    Waiting,
    /// The game is going.
    Playing,
    /// The game is over; the table stays until it is stopped.
    Ended,
}

/// One table as `nat20 ls` shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TableInfo {
    /// The table's id: `t1`, `t2`, … per server.
    pub id: String,
    /// The adventure's title, or the tape's name.
    pub title: String,
    /// What kind of game it holds.
    pub kind: TableKind,
    /// Where its game is.
    pub state: TableState,
    /// Whether a phone is at the seat now.
    pub seated: bool,
    /// The hero an arrivals table saved, by the id `TableSource::Adventure.hero` takes: set once
    /// the book has closed and the hero is saved in the characters folder (CON-106), absent
    /// before, at any other table, and when the save failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hero: Option<String>,
}

/// A table and the link a phone sits at it with: answers `new` and `qr`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TableOpened {
    /// The table.
    pub table: TableInfo,
    /// `fineprint://table?host=…&port=…&token=…&table=…`, the relay's token added when the table
    /// makes model calls, and `peer=…&via=…&pass=…` when the server is started to be reached from
    /// any network (CON-101). The command line prints it and its QR code as it is.
    pub link: String,
}

/// Every table the server holds, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TableList {
    /// The tables.
    pub tables: Vec<TableInfo>,
}

/// A table was stopped and forgotten.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TableStopped {
    /// Its id.
    pub id: String,
}

/// Every adventure the server's checkout can open (CON-106), in folder order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AdventureList {
    /// The adventures.
    pub adventures: Vec<AdventureInfo>,
}

/// One adventure a table can play.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AdventureInfo {
    /// Its folder under `scenarios/`, as `TableSource::Adventure.adventure` takes it.
    pub id: String,
    /// Its title, in English.
    pub title: String,
    /// The character at the human's seat in its world's default table, by the folder under
    /// `characters/`; absent for an adventure on no world table, and for one seated by role,
    /// which only a made hero opens (`TableSource::Adventure.hero`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hero: Option<String>,
}

/// Every hero the arrivals book saved in the player's characters folder (CON-106), newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HeroList {
    /// The heroes.
    pub heroes: Vec<HeroInfo>,
}

/// One made hero, as the owner sees their own (Rule 3: the owner's view of the human's hero).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HeroInfo {
    /// The hero's folder, as `TableSource::Adventure.hero` takes it.
    pub id: String,
    /// The hero's name.
    pub name: String,
    /// The species, in plain English (`human`, `hill dwarf`).
    pub species: String,
    /// The trade, the class in plain English (`fighter`).
    pub trade: String,
    /// The level the saved build is at.
    pub level: u32,
    /// When the hero was written down: the day, `YYYY-MM-DD`, in UTC.
    pub written: String,
    /// Whether `GET /admin/heroes/{id}/face` has a face for the hero.
    pub face: bool,
}

/// Why the server refused an admin request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AdminError {
    /// What kind of refusal.
    pub code: AdminErrorCode,
    /// What went wrong, in plain words.
    pub message: String,
}

/// The kinds of admin refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AdminErrorCode {
    /// Not from this machine, or without the admin token (HTTP 401).
    Unauthorized,
    /// No table with that id, or no face or doodle for that hero (HTTP 404).
    NotFound,
    /// The body is not a request this server reads (HTTP 400).
    BadRequest,
    /// The tape cannot be read, or holds no seat-wire line (HTTP 422).
    BadTape,
    /// No such adventure, or a game the server cannot play: its pack does not read, its saved
    /// party cannot be read or started, or an all-AI seat with no ChatGPT sign-in (HTTP 422).
    BadAdventure,
}

/// The file `nat20 serve` writes at `~/.nat20/server.json`, readable only by the user (mode
/// 0600), and removes when it stops; the other commands find the server by it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ServerFile {
    /// The port the server listens on; `/admin` answers only on `127.0.0.1`.
    pub port: u16,
    /// The admin token, sent as `Authorization: Bearer <token>`.
    pub token: String,
    /// The server's process id.
    pub pid: u32,
}
