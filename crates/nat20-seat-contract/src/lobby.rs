//! The lobby's routes (CON-73, decisions 0139, 0141 and 0175): what the Fine Print app asks the
//! server it signs up with, before it sits at any table in the cloud. Plain HTTPS, JSON both ways.
//!
//! | Route | Body | Answer |
//! |---|---|---|
//! | `GET /nonce` | none | [`SignUpNonce`] |
//! | `POST /signup` | [`SignUp`] | [`SignedUp`] |
//! | `GET /adventures?language=en` | none | [`OfferList`] |
//! | `GET /heroes` | none | [`OwnHeroList`] |
//! | `GET /art/{path}` | none | the picture |
//! | `GET /stories` | none | [`StoryList`] |
//! | `POST /open?wires=<id>` ([`OpenQuery`]) | [`OpenStory`] | [`StoryOpened`] |
//! | `DELETE /stories/{id}` | none | [`StoryDeleted`] |
//! | `DELETE /account` | none | [`AccountDeleted`] |
//!
//! All but the first two carry `Authorization: Bearer <account token>`. Any refusal answers
//! [`LobbyError`] with an HTTP status of 4xx or 503. Nothing here says what a player view could
//! not (Rule 3): a story is known by its title, its hero and the name of the place it stopped at.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{seat::Language, table::SeatThemed};

/// What the app puts in its ChatGPT sign-in, so the token that comes back is good for one sign-up
/// here and for nobody who copied it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SignUpNonce {
    /// The sign-in request's `nonce`.
    pub nonce: String,
    /// How long it is good for, in seconds.
    pub expires_in_s: u32,
}

/// Trades the ID token of a ChatGPT sign-in for an account token (decision 0139). The access
/// token never comes here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SignUp {
    /// The ID token the token exchange gave, as it came.
    pub id_token: String,
    /// The client id the sign-in issued to this install, which the token's audience must name.
    pub client_id: String,
}

/// The player has an account: a new one, or theirs again on another device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SignedUp {
    /// What opens the account from now on. Said once: the lobby keeps only its hash, so the app
    /// keeps it in the Keychain.
    pub account_token: String,
}

/// The adventures a player may begin, in the order they are offered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OfferList {
    /// The adventures.
    pub adventures: Vec<Offer>,
}

/// One adventure a player may begin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Offer {
    /// What [`OpenStory::New`] takes.
    pub id: String,
    /// Its title, in the language asked for.
    pub title: String,
    /// One sentence about it, in the language asked for.
    pub line: String,
    /// Who the player is there when they bring no hero; absent when only a made hero may begin it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hero: Option<OfferedHero>,
}

/// The character an adventure gives a player who brings no hero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OfferedHero {
    /// The character's id, which names their portrait.
    pub id: String,
    /// The character's name, in the language asked for.
    pub name: String,
}

/// The heroes the account made in the arrivals book, the newest first; the dead are not among
/// them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OwnHeroList {
    /// The heroes.
    pub heroes: Vec<OwnHero>,
}

/// One made hero, as their player sees them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OwnHero {
    /// What [`OpenStory::New`] takes.
    pub id: String,
    /// The hero's name.
    pub name: String,
    /// The species, in plain English (`hill dwarf`).
    pub species: String,
    /// The trade, in plain English (`fighter`).
    pub trade: String,
    /// The level they have reached.
    pub level: u32,
    /// Their pencil figure, as paths of `GET /art/`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doodle: Option<SeatThemed>,
    /// Whether an adventure is behind them. One that names no hero ([`Offer::hero`]) begins only
    /// with a hero who has none.
    pub travelled: bool,
    /// The story they are in, by id, while it has not ended: they begin no other until then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<String>,
}

/// The account's stories that have not ended, the last played first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StoryList {
    /// The stories.
    pub stories: Vec<StoryInfo>,
}

/// One story as the player's own list shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StoryInfo {
    /// What [`OpenStory::Continue`] takes. Every opening has a new link, so the app knows a story
    /// by this and never by its link.
    pub id: String,
    /// The adventure's title, in the story's language.
    pub title: String,
    /// The name of the player's hero in it.
    pub hero: String,
    /// The name of the place it was left at; absent before its first scene was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The language it is told in.
    pub language: Language,
    /// When it was last opened or left: RFC 3339, in UTC.
    pub last_played: String,
}

/// What `POST /open` says beside its body, as the URL's query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OpenQuery {
    /// Which table the app can talk to: the id of the wires it was built with, `cloud` in
    /// `generated/nat20-seat.wires.json`. Without it, the lobby starts its newest table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wires: Option<String>,
}

/// Asks for a table. An account has one running at a time: asking for another saves the one that
/// runs and puts it away first, and asking for the same one gives its link again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum OpenStory {
    /// A story from the list, where it was left.
    Continue {
        /// The story's id.
        story: String,
    },
    /// A new story.
    New {
        /// Made up by the app for this story, 1 to 64 letters, digits and dashes: asked twice with
        /// the same one, as after an answer that got lost, the lobby gives the same story.
        request: String,
        /// The adventure, an [`Offer`]'s id.
        adventure: String,
        /// A hero the player made, by id; the adventure's own character when absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        hero: Option<String>,
        /// The language it is told in, from its first line to its last.
        language: Language,
    },
    /// A visit to the arrivals book, to make a hero. It is no story, and is on no list.
    Arrivals {
        /// The language the clerk speaks.
        language: Language,
    },
}

/// The table is ready.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StoryOpened {
    /// The story's id; absent for a visit to the arrivals book.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<String>,
    /// The table's link, as a code on a Mac's screen carries it: `fineprint://table?…`, with the
    /// table's key and our relay. Good while this table runs.
    pub link: String,
}

/// The story is off the list for good, its save with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StoryDeleted {
    /// Its id.
    pub id: String,
}

/// The account is closed and its token opens nothing any more.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AccountDeleted {
    /// Whether everything kept for it is gone already; when not, the lobby goes on deleting by
    /// itself, and the app has nothing to ask again.
    pub done: bool,
}

/// Why the lobby refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LobbyError {
    /// What kind of refusal.
    pub code: LobbyErrorCode,
    /// What went wrong, in plain words for a log; the app has its own words for the player.
    pub message: String,
}

/// The kinds of refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LobbyErrorCode {
    /// The request is not one this lobby reads (HTTP 400).
    BadRequest,
    /// The ID token is not good for a sign-up here: forged, old, another client's, or its nonce is
    /// spent (HTTP 401). The app signs in again with a new nonce.
    BadSignIn,
    /// No account has this token, or the account is being deleted (HTTP 401).
    NoAccount,
    /// The account has no such story: it ended, or was deleted (HTTP 404).
    NoStory,
    /// No such adventure is offered, the account has no such hero, or the two don't go together; or
    /// no such picture (HTTP 404).
    NotFound,
    /// The hero is in a story that has not ended (HTTP 409).
    HeroBusy,
    /// No table this app can talk to opens the story: the app is older than the one that played it
    /// last, or newer than any table here (HTTP 409). Nothing is lost: another build of the app
    /// opens it.
    OtherBuild,
    /// Too many requests from one address; a minute later it is fine (HTTP 429).
    TooMany,
    /// As many tables run as the lobby may start (HTTP 503). Nothing is lost: try again later.
    HostBusy,
    /// Something the lobby needs did not answer, and the table did not open or the sign-in could
    /// not be checked (HTTP 503). Nothing is lost: try again in a few minutes.
    Unavailable,
}
