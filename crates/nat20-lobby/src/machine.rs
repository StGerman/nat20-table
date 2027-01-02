//! What runs on the Machine of one game (CON-77, CON-104): the table server with one table, which a
//! phone reaches over iroh only. It tells the lobby when a phone can sit down, puts the story away
//! when the player has gone, and tells the lobby where the story stopped. Then the Machine is gone.
//! A visit to the arrivals book is such a table too, and leaves the hero it made.

use std::{
    convert::Infallible,
    net::Ipv4Addr,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use nat20_seat_contract::{
    GameHeard, GameLeft, GameOrder, GamePlay, GameReady, GameStore, TableSeat, TableSource,
    UploadForm,
};
use nat20_table::{
    art::ArtRoots,
    hero_files,
    remote::RemoteConfig,
    server::{self, ServerConfig, Standing, Tables},
    token,
};
use reqwest::StatusCode;
use serde::{Serialize, de::DeserializeOwned};
use tokio_util::sync::CancellationToken;

use crate::pieces::{self, Laid, Pieces};

/// The variable that holds the [`GameOrder`].
pub const ORDER_VAR: &str = "NAT20_ORDER";
/// The variable that holds the lobby's address.
pub const LOBBY_VAR: &str = "NAT20_LOBBY_URL";
/// The variable that holds what the Machine shows at the lobby.
pub const PASS_VAR: &str = "NAT20_GAME_PASS";

/// How often the table is looked at.
const LOOK: Duration = Duration::from_secs(5);

/// How long the last page of a story stays open for a phone that lost its way for a moment.
const LAST_PAGE: Duration = Duration::from_secs(30);

/// How long the relay may take to know the Machine.
const RELAY: Duration = Duration::from_secs(30);

/// How long the Machine tries to reach the lobby.
const CALLS: Duration = Duration::from_secs(40);

/// How often the Machine looks whether the story was saved, or a hero made.
const SAVES: Duration = Duration::from_secs(1);

/// How long it tries to send the last piece of a story whose player has gone.
const LAST_PIECE: Duration = Duration::from_secs(3600);

/// The same once it was told to stop: Fly waits for it no longer than `grace` in all.
const LAST_PIECE_STOPPED: Duration = Duration::from_secs(20);

/// How long one Machine plays at most. A story goes on from its save on another.
const LIFE: Duration = Duration::from_secs(12 * 3600);

/// After this the process ends whatever it is doing, and the Machine with it: [`LIFE`], and time to
/// send the last piece.
const AT_MOST: Duration = Duration::from_secs(14 * 3600);

/// A link has to name a host, and this one is no address: a phone tries none but the key's.
const NO_HOST: &str = "cloud";

/// What one game's Machine needs.
pub struct MachineConfig {
    /// What to play.
    pub order: GameOrder,
    /// The lobby's address.
    pub lobby: String,
    /// What it shows there.
    pub pass: String,
    /// How a phone reaches it.
    pub remote: RemoteConfig,
    /// The table's own files: its prompts.
    pub repo: PathBuf,
    /// The pictures.
    pub art: ArtRoots,
    /// Where the run is written, and the story's file.
    pub home: PathBuf,
    /// How long the table waits with no phone at it (spec R6).
    pub idle: Duration,
}

/// Plays one game to the moment its player is gone, or until `stop`.
pub async fn run(
    config: MachineConfig,
    http: reqwest::Client,
    stop: CancellationToken,
) -> Result<(), String> {
    // A thread of its own, so a game that hangs costs no more than these hours.
    std::thread::spawn(|| {
        std::thread::sleep(AT_MOST);
        eprintln!("nat20 game: this Machine is too old");
        std::process::exit(1);
    });
    let lobby = Calls {
        http: http.clone(),
        at: format!("{}/games/{}", config.lobby, config.order.table),
        pass: config.pass,
    };
    // What the story left is laid down first: the table server knows it as it starts.
    let (mut keeper, laid) = match &config.order.play {
        GamePlay::Story { .. } => {
            let (story, laid) = Story::lay(&lobby, &config.home).await?;
            if laid == Laid::Over {
                return story.ended_unheard().await;
            }
            (Keeper::Story(Box::new(story)), laid)
        }
        GamePlay::Arrivals {} => {
            let made = Made::new(&lobby, &config.home);
            (Keeper::Book(made), Laid::Nothing)
        }
    };
    let source = source(&config.order, keeper.hero());
    let running = server::start(ServerConfig {
        // No phone comes this way; the address is also where iroh listens, for a phone that can
        // be reached without the relay.
        bind: Ipv4Addr::UNSPECIFIED.into(),
        port: 0,
        link_host: NO_HOST.into(),
        admin_token: token::fresh(),
        art: config.art,
        repo: config.repo,
        runs: config.home.join(pieces::RUNS),
        token_file: None,
        // A stranger's game is traced nowhere (spec §10).
        traces: None,
        remote: Some(config.remote),
        stories: Some(config.home.join(pieces::STORIES)),
        account: Some(config.order.account),
    });
    let running = running
        .await
        .map_err(|e| format!("the table did not start: {e}"))?;
    let tables = running.tables.clone();
    let played = async {
        let opened = match laid {
            Laid::Waits => tables.open_again().await?,
            Laid::Nothing | Laid::Over => tables.open(source).await?,
        };
        let link = opened.link;
        if !tables.reachable(RELAY).await {
            return Err("the relay does not take this Machine".into());
        }
        let GameHeard { wanted } = lobby.call("ready", &GameReady { link }).await?;
        let (id, title) = (opened.table.id, opened.table.title);
        let last = match wanted {
            true => tokio::select! {
                last = watch(&tables, &id, config.idle, &stop) => last,
                never = keeper.keep(&tables, &id) => match never {},
            },
            false => None,
        };
        Ok::<_, String>((id, title, last))
    };
    let played = played.await;
    // The game writes its end, and the story's save with it.
    running.stop.cancel();
    let _ = running.done.await;
    let (id, title, last) = played?;
    let Some(last) = last else {
        return Ok(());
    };
    let now = tables.standing(&id).await.unwrap_or_default();
    // Before the lobby hears that the story is over: until then the hero is in it.
    keeper.finish(&now, &stop).await?;
    let left = GameLeft {
        place: last.place,
        title: (last.title != title).then_some(last.title),
        ended: ended(&now),
    };
    let GameHeard { .. } = lobby.call("left", &left).await?;
    Ok(())
}

/// What must outlive the Machine, and how it leaves.
enum Keeper<'a> {
    Story(Box<Story<'a>>),
    Book(Made<'a>),
}

impl Keeper<'_> {
    /// The player's own hero a story begins with, by their folder's name.
    fn hero(&self) -> Option<String> {
        match self {
            Keeper::Story(story) => story.hero.clone(),
            Keeper::Book(_) => None,
        }
    }

    /// Sends it while the table plays.
    async fn keep(&mut self, tables: &Tables, table: &str) -> Infallible {
        match self {
            Keeper::Story(story) => story.keep().await,
            Keeper::Book(made) => made.keep(tables, table).await,
        }
    }

    /// Sends what is not sent yet, once the game has ended and the table stands as `now`.
    async fn finish(&mut self, now: &Standing, stop: &CancellationToken) -> Result<(), String> {
        match self {
            Keeper::Story(story) => story.finish(now, stop).await,
            Keeper::Book(made) => made.send(now).await,
        }
    }
}

/// Puts the story into S3 while it is played. The game never waits for it: what S3 does not take
/// goes with the next piece, and a Machine that is lost costs what was played since the last one.
struct Story<'a> {
    pieces: Pieces,
    form: UploadForm,
    hero: Option<String>,
    characters: PathBuf,
    lobby: &'a Calls,
}

impl<'a> Story<'a> {
    /// Lays down what the lobby has of the story, and says what that is.
    async fn lay(lobby: &'a Calls, home: &Path) -> Result<(Self, Laid), String> {
        let GameStore { write, read, hero } = lobby.call("store", &()).await?;
        let characters = home.join(pieces::CHARACTERS);
        // The hero as the story found them; its pieces know them as it left them.
        if let Some(hero) = &hero {
            hero_files::lay(&characters, hero)?;
        }
        let laid = pieces::lay(pieces::fetch(&lobby.http, &read).await?, home)?;
        let story = Story {
            pieces: Pieces::new(home.to_owned()),
            form: write,
            hero: hero.map(|hero| hero.id),
            characters,
            lobby,
        };
        Ok((story, laid))
    }

    /// Says that the story is over: the Machine it ended on was lost before the lobby heard of it.
    async fn ended_unheard(&self) -> Result<(), String> {
        self.give_hero().await?;
        let (place, title, ended) = (None, None, true);
        let left = GameLeft {
            place,
            title,
            ended,
        };
        self.lobby.call::<GameHeard>("left", &left).await.map(drop)
    }

    /// Gives the lobby the player's own hero, as the story left them.
    async fn give_hero(&self) -> Result<(), String> {
        let Some(hero) = &self.hero else {
            return Ok(());
        };
        let hero = hero_files::read(&self.characters, hero)?;
        self.lobby.call::<GameHeard>("hero", &hero).await.map(drop)
    }

    /// Sends a piece after every save.
    async fn keep(&mut self) -> Infallible {
        let mut pause = SAVES;
        loop {
            tokio::time::sleep(pause).await;
            if !self.pieces.due() {
                continue;
            }
            pause = match self.send().await {
                true => SAVES,
                false => (pause * 2).min(Duration::from_secs(60)),
            };
        }
    }

    /// Sends the last piece, for as long as [`LAST_PIECE`] says, or until Fly is about to take the
    /// Machine; and the hero, when the story is over.
    async fn finish(&mut self, now: &Standing, stop: &CancellationToken) -> Result<(), String> {
        let since = Instant::now();
        while !self.send().await {
            let limit = match stop.is_cancelled() {
                true => LAST_PIECE_STOPPED,
                false => LAST_PIECE,
            };
            if since.elapsed() > limit {
                eprintln!("nat20 game: the last piece is lost with this Machine");
                break;
            }
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
        match ended(now) {
            true => self.give_hero().await,
            false => Ok(()),
        }
    }

    /// Whether S3 has everything now. When it does not, the next try has a new form: this one may
    /// be over.
    async fn send(&mut self) -> bool {
        let Err(why) = self.pieces.send(&self.lobby.http, &self.form).await else {
            return true;
        };
        eprintln!("nat20 game: a piece waits: {why}");
        match self.lobby.ask::<GameStore>("store", &()).await {
            Ok(store) => self.form = store.write,
            Err(Unheard::Again(why) | Unheard::Never(why)) => {
                eprintln!("nat20 game: no new form: {why}");
            }
        }
        false
    }
}

/// Gives the lobby the hero the arrivals book makes, as soon as they are made: their player sees
/// them on the list while the book's last page is still open.
struct Made<'a> {
    characters: PathBuf,
    sent: bool,
    lobby: &'a Calls,
}

impl<'a> Made<'a> {
    fn new(lobby: &'a Calls, home: &Path) -> Self {
        Self {
            characters: home.join(pieces::CHARACTERS),
            sent: false,
            lobby,
        }
    }

    async fn keep(&mut self, tables: &Tables, table: &str) -> Infallible {
        loop {
            tokio::time::sleep(SAVES).await;
            if let Some(now) = tables.standing(table).await
                && let Err(why) = self.send(&now).await
            {
                eprintln!("nat20 game: the hero waits: {why}");
            }
        }
    }

    /// Sends the hero, when there is one and the lobby does not have them yet.
    async fn send(&mut self, now: &Standing) -> Result<(), String> {
        if let Some(hero) = now.hero.as_ref().filter(|_| !self.sent) {
            let hero = hero_files::read(&self.characters, hero)?;
            let GameHeard { .. } = self.lobby.call("hero", &hero).await?;
            self.sent = true;
        }
        Ok(())
    }
}

/// What the table plays for `order`, with the player's own `hero` when they brought one.
fn source(order: &GameOrder, hero: Option<String>) -> TableSource {
    let language = Some(order.language);
    match &order.play {
        GamePlay::Story { adventure, .. } => TableSource::Adventure {
            adventure: adventure.clone(),
            seat: Some(TableSeat::Phone),
            party: None,
            table: None,
            hero,
            language,
        },
        GamePlay::Arrivals {} => TableSource::Arrivals {
            language,
            clerk: None,
        },
    }
}

/// Whether the story is over, and not only its game: one that failed opens again from its save.
fn ended(table: &Standing) -> bool {
    table.over && !table.waits
}

/// When a table's player is gone.
struct Alone {
    idle: Duration,
    /// Since when no phone is there.
    since: Option<Instant>,
    /// How many times one had come by the last look: it may come and go between two.
    visits: u64,
    /// Since when the story is over.
    over: Option<Instant>,
}

impl Alone {
    /// Whether the table may go: nobody was there for the whole idle limit, or the story is over
    /// and its reader has left the last page, or never does.
    fn goes(&mut self, table: &Standing, now: Instant) -> bool {
        let since = self.since.filter(|_| table.visits == self.visits);
        self.since = (!table.seated).then(|| since.unwrap_or(now));
        self.visits = table.visits;
        // A game that failed waits for its phone like any other.
        self.over = ended(table).then(|| self.over.unwrap_or(now));
        let past = |since: Option<Instant>, limit| {
            since.is_some_and(|since| now.duration_since(since) >= limit)
        };
        past(self.since, self.idle)
            || past(self.over, self.idle)
            || self.over.is_some() && past(self.since, LAST_PAGE)
    }
}

/// Waits until the player is gone, or `stop`, and gives how the table stood then.
async fn watch(
    tables: &Tables,
    id: &str,
    idle: Duration,
    stop: &CancellationToken,
) -> Option<Standing> {
    let start = Instant::now();
    let (since, over) = (None, None);
    let visits = 0;
    let mut alone = Alone {
        idle,
        since,
        visits,
        over,
    };
    loop {
        let table = tables.standing(id).await?;
        let now = Instant::now();
        if stop.is_cancelled() || alone.goes(&table, now) || now.duration_since(start) > LIFE {
            return Some(table);
        }
        tokio::select! {
            () = stop.cancelled() => {}
            () = tokio::time::sleep(LOOK.min(idle)) => {}
        }
    }
}

/// The Machine's calls to the lobby.
struct Calls {
    http: reqwest::Client,
    at: String,
    pass: String,
}

/// Why a call came to nothing.
enum Unheard {
    /// The lobby may hear it later.
    Again(String),
    /// It never will.
    Never(String),
}

impl Calls {
    /// Tells the lobby `said` at `what`, once.
    async fn ask<T: DeserializeOwned>(
        &self,
        what: &str,
        said: &impl Serialize,
    ) -> Result<T, Unheard> {
        let asked = self.http.post(format!("{}/{what}", self.at));
        let asked = asked.bearer_auth(&self.pass).json(said);
        let answer = asked.timeout(Duration::from_secs(20)).send().await;
        let answer = answer.map_err(|e| Unheard::Again(format!("the lobby is silent: {e}")))?;
        match answer.status() {
            status if status.is_success() => {
                // Broken off, it may have been heard, and the lobby hears the same again.
                let read = answer.bytes().await;
                let read =
                    read.map_err(|e| Unheard::Again(format!("the lobby's answer broke off: {e}")))?;
                serde_json::from_slice(&read)
                    .map_err(|e| Unheard::Never(format!("the lobby's answer: {e}")))
            }
            status if status.is_client_error() && status != StatusCode::REQUEST_TIMEOUT => {
                let why = format!("the lobby does not take this Machine's {what}: {status}");
                Err(Unheard::Never(why))
            }
            status => Err(Unheard::Again(format!("the lobby answered {status}"))),
        }
    }

    /// [`Calls::ask`], for a while: a lobby that is asleep or being deployed takes a moment.
    async fn call<T: DeserializeOwned>(
        &self,
        what: &str,
        said: &impl Serialize,
    ) -> Result<T, String> {
        let since = Instant::now();
        let mut pause = Duration::from_millis(250);
        loop {
            match self.ask(what, said).await {
                Ok(heard) => return Ok(heard),
                Err(Unheard::Never(why)) => return Err(why),
                Err(Unheard::Again(why)) if since.elapsed() > CALLS => return Err(why),
                Err(Unheard::Again(_)) => tokio::time::sleep(pause).await,
            }
            pause = (pause * 2).min(Duration::from_secs(5));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_goes_when_its_player_is_gone() {
        let start = Instant::now();
        let after = |seconds: u64| start + Duration::from_secs(seconds);
        let table = |seated, over, waits| Standing {
            seated,
            over,
            waits,
            ..Standing::default()
        };
        let new = || Alone {
            idle: Duration::from_secs(1800),
            since: None,
            visits: 0,
            over: None,
        };
        // Locked for a while and back again, then gone.
        let mut alone = new();
        assert!(!alone.goes(&table(false, false, true), after(0)));
        assert!(!alone.goes(&table(false, false, true), after(1799)));
        assert!(!alone.goes(&table(true, false, true), after(1800)));
        assert!(!alone.goes(&table(false, false, true), after(1801)));
        assert!(alone.goes(&table(false, false, true), after(3601)));
        // Here for a moment between two looks.
        let mut alone = new();
        assert!(!alone.goes(&table(false, false, true), after(0)));
        let came = Standing {
            visits: 1,
            ..table(false, false, true)
        };
        assert!(!alone.goes(&came, after(1800)));
        assert!(!alone.goes(&came, after(3599)));
        assert!(alone.goes(&came, after(3600)));
        // The story is over: its last page may be read, for as long.
        let mut alone = new();
        assert!(!alone.goes(&table(true, true, false), after(0)));
        assert!(!alone.goes(&table(false, true, false), after(60)));
        assert!(alone.goes(&table(false, true, false), after(90)));
        let mut alone = new();
        assert!(!alone.goes(&table(true, true, false), after(0)));
        assert!(alone.goes(&table(true, true, false), after(1800)));
        // A game that failed is no story that is over.
        let mut alone = new();
        assert!(!alone.goes(&table(false, true, true), after(0)));
        assert!(!alone.goes(&table(false, true, true), after(90)));
    }
}
