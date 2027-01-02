//! The table's own wires (design `docs/design/rust-table-design.md` §5.1): what the Fine Print app
//! and the `nat20` command line exchange with the table server. Not the engine's wire: nothing here
//! goes to the engine.
//!
//! This crate is the source of truth for these messages in Rust (CLAUDE.md Rule 1). It holds types
//! and their doc comments only, under the engine contract's purity rules (CI job `contract-pure`).
//! `cargo run -p xtask -- gen` exports their JSON Schema from [`Nat20Seat`]
//! to `generated/nat20-seat.schema.json` and each wire's hash to `generated/nat20-seat.wires.json`.
//!
//! Modules:
//! - [`seat`]: the seat wire, one WebSocket per table at `/table/{id}/seat`: the table's events and
//!   asks out, the human's intents in.
//! - [`table`]: what a seat event and a prompt carry (CON-48): the table's events for the human's
//!   viewer and the data a window draws from them.
//! - [`relay`]: the relay wire at `/table/{id}/relay`: the table hands each model call to the
//!   player's device, which posts it with its own ChatGPT sign-in and streams the answer back.
//! - [`agent`]: the agent wire (CON-96, decision 0140): the table wakes the agents that think on
//!   the player's device, and runs the tool calls they send once each, through its journal.
//! - [`pack`]: the prompt pack (CON-97): what the device's runtime writes its requests from.
//! - [`admin`]: the `/admin` routes the `nat20` command line calls on `127.0.0.1` (design §5.4),
//!   and the server file it finds them by.
//! - [`lobby`]: the lobby's routes (CON-73): sign-up, the account's stories and the way to a table
//!   in the cloud.
//! - [`machine`]: what the lobby and the Machine of one game say to each other (CON-77), and the lobby
//!   and a host of many games (CON-168).
//!
//! Ordering, tokens, close codes and who may reach which route are in `contract/protocol.md`
//! §Table server.

use schemars::JsonSchema;

pub mod admin;
pub mod agent;
pub mod briefing;
pub mod lobby;
pub mod machine;
pub mod model;
pub mod pack;
pub mod relay;
pub mod seat;
pub mod table;
pub mod usage;

pub use admin::*;
pub use agent::*;
pub use briefing::*;
pub use lobby::*;
pub use machine::*;
pub use model::*;
pub use pack::*;
pub use relay::*;
pub use seat::*;
pub use table::*;
pub use usage::*;

/// Schema root: every message of the wires. Exported by `xtask gen`; not itself sent.
#[derive(JsonSchema)]
#[allow(dead_code, missing_docs)]
pub struct Nat20Seat {
    pub host: HostMessage,
    pub page: PageMessage,
    pub device: DeviceMessage,
    pub table: TableMessage,
    pub runtime: RuntimeMessage,
    pub referee: RefereeMessage,
    pub agent_pack: AgentPack,
    pub new_table: NewTable,
    pub table_opened: TableOpened,
    pub table_list: TableList,
    pub table_stopped: TableStopped,
    pub admin_error: AdminError,
    pub server_file: ServerFile,
    pub adventure_list: AdventureList,
    pub hero_list: HeroList,
    pub sign_up_nonce: SignUpNonce,
    pub sign_up: SignUp,
    pub signed_up: SignedUp,
    pub offer_list: OfferList,
    pub own_hero_list: OwnHeroList,
    pub story_list: StoryList,
    pub open_query: OpenQuery,
    pub open_story: OpenStory,
    pub story_opened: StoryOpened,
    pub story_deleted: StoryDeleted,
    pub account_deleted: AccountDeleted,
    pub lobby_error: LobbyError,
    pub game_order: GameOrder,
    pub game_store: GameStore,
    pub game_ready: GameReady,
    pub game_hero: GameHero,
    pub game_left: GameLeft,
    pub game_heard: GameHeard,
    pub hosted_game: HostedGame,
    pub host_games: HostGames,
    pub host_error: HostError,
}
