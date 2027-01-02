//! The lobby (CON-73, decision 0175; design `docs/design/your-stories-design.md` §5 and
//! `docs/design/cloud-host-fly-design.md`): the one server of the cloud the app asks first. It signs
//! a player up with their ChatGPT sign-in, keeps the list of their stories, and has a table started
//! for the one they open. It plays nothing itself and never sees a game.
//!
//! - [`sign_in`]: whether an ID token is good for a sign-up here (decision 0139).
//! - [`book`]: the accounts, their heroes and stories and the tables that run, in one SQLite file.
//! - [`open`]: how a table is opened, put away and deleted.
//! - [`routes`]: the HTTP routes, with the wire types of `nat20-seat-contract`'s `lobby`.
//!
//! Where a table runs and where its record lies are behind two traits, [`Games`] and [`Records`]:
//! Fly ([`fly`]) and S3 ([`s3`]) in the cloud, a pretended host in the tests. [`machine`] is the
//! other side: what runs on the Machine of one game, and how its story leaves it ([`pieces`]).
//! [`host`] keeps many such games on one Machine; the lobby does not ask for one yet (CON-170).

pub mod book;
pub mod builds;
pub mod fly;
pub mod host;
mod limit;
pub mod machine;
pub mod open;
pub mod pass;
pub mod pieces;
pub mod routes;
pub mod s3;
pub mod sign_in;

use std::{
    collections::HashMap,
    path::PathBuf,
    pin::Pin,
    sync::{Arc, Mutex},
};

use nat20_seat_contract::{GameOrder, GameStore};

use book::{Book, Opening};
use sign_in::SignIns;

/// What a [`Games`] or a [`Records`] promises.
pub type Later<'a, T> = Pin<Box<dyn Future<Output = Result<T, String>> + Send + 'a>>;

/// Where tables run.
pub trait Games: Send + Sync {
    /// Starts `game` from `image` and gives its link once a phone can sit down at it. When it fails nothing is
    /// left running, or [`Games::stop`] finds it.
    fn start<'a>(&'a self, game: &'a GameOrder, image: &'a str) -> Later<'a, String>;
    /// `table` says that it is ready at `link`. False when nobody waits for it any more.
    fn ready(&self, table: &str, link: String) -> bool {
        let _ = (table, link);
        false
    }
    /// Keeps `image`, and no other, for the apps that speak `wires`; without one, none.
    fn keep<'a>(&'a self, wires: &'a str, image: Option<&'a str>) -> Later<'a, ()> {
        let _ = (wires, image);
        Box::pin(async { Ok(()) })
    }
    /// Whether `table` still runs.
    fn runs<'a>(&'a self, table: &'a str) -> Later<'a, bool>;
    /// The tables that are there, running or not.
    fn all(&self) -> Later<'_, Vec<String>>;
    /// Has `table` put its story away and waits until it is gone; one that is gone already is fine.
    fn stop<'a>(&'a self, table: &'a str) -> Later<'a, ()>;
}

/// Where the records and the saves of the tables lie.
pub trait Records: Send + Sync {
    /// What the table of `opening` reads the story from, and what it writes with. The player's own
    /// hero is the book's ([`Book::hero_at`]).
    fn store<'a>(&'a self, opening: &'a Opening) -> Later<'a, GameStore>;
    /// Deletes everything kept for `story` of `account`, or for all of the account. What is gone
    /// already is fine.
    fn delete<'a>(&'a self, account: &'a str, story: Option<&'a str>) -> Later<'a, ()>;
}

/// How a lobby is set up.
pub struct LobbyConfig {
    /// The file the accounts are in.
    pub book: PathBuf,
    /// The writers' content, whose offered packs a player may begin.
    pub studio: PathBuf,
    /// Tables that may run at once, over all accounts.
    pub max_tables: u32,
    /// Where the ID tokens' keys are: [`sign_in::KEYS`].
    pub keys: String,
    /// Whether every request comes through Fly's proxy, which says the caller's address in a
    /// header; without it the address is the connection's.
    pub behind_fly: bool,
    /// The image the lobby itself runs, which new games start from.
    pub image: String,
    /// The wires that image speaks (`nat20_runtime::wires::cloud`).
    pub wires: String,
    /// How a table's Machine is known by.
    pub passes: pass::Passes,
}

/// The lobby.
pub struct Lobby {
    config: LobbyConfig,
    book: Book,
    sign_ins: SignIns,
    games: Arc<dyn Games>,
    records: Arc<dyn Records>,
    /// One lock an account: its tables are opened, put away and deleted one after another.
    turns: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    limit: limit::Limit,
}

impl Lobby {
    /// The lobby over the file `config` names, made when it is not there.
    pub fn new(
        config: LobbyConfig,
        games: Arc<dyn Games>,
        records: Arc<dyn Records>,
    ) -> Result<Arc<Self>, String> {
        let book = Book::open(&config.book)?;
        book.deployed(&config.wires, &config.image)?;
        Ok(Arc::new(Self {
            book,
            sign_ins: SignIns::new(config.keys.clone())?,
            config,
            games,
            records,
            turns: Mutex::new(HashMap::new()),
            limit: limit::Limit::default(),
        }))
    }

    /// The accounts and their stories.
    pub fn book(&self) -> &Book {
        &self.book
    }
}

/// Now, in seconds since 1970.
fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}
