//! What runs on the Machine of one game (CON-77, CON-104): the table server with one table, which a
//! phone reaches over iroh only. It tells the lobby when a phone can sit down, puts the story away
//! when the player has gone, and tells the lobby where the story stopped. Then the Machine is gone.

use std::{
    net::Ipv4Addr,
    path::PathBuf,
    time::{Duration, Instant},
};

use nat20_seat_contract::{
    GameHeard, GameLeft, GameOrder, GamePlay, GameReady, TableSeat, TableSource,
};
use nat20_table::{
    art::ArtRoots,
    remote::RemoteConfig,
    server::{self, ServerConfig, Standing, Tables},
    token,
};
use reqwest::StatusCode;
use serde::Serialize;
use tokio_util::sync::CancellationToken;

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
    let source = source(&config.order)?;
    let lobby = Calls {
        http,
        at: format!("{}/games/{}", config.lobby, config.order.table),
        pass: config.pass,
    };
    let running = server::start(ServerConfig {
        // No phone comes this way; the address is also where iroh listens, for a phone that can
        // be reached without the relay.
        bind: Ipv4Addr::UNSPECIFIED.into(),
        port: 0,
        link_host: NO_HOST.into(),
        admin_token: token::fresh(),
        art: config.art,
        repo: config.repo,
        runs: config.home.join("runs"),
        token_file: None,
        // A stranger's game is traced nowhere (spec §10).
        traces: None,
        remote: Some(config.remote),
        stories: Some(config.home.join("stories")),
        account: Some(config.order.account),
        stall_rounds: None,
    });
    let running = running
        .await
        .map_err(|e| format!("the table did not start: {e}"))?;
    let tables = running.tables.clone();
    let played = async {
        let opened = tables.open(source).await?;
        let link = opened.link;
        if !tables.reachable(RELAY).await {
            return Err("the relay does not take this Machine".into());
        }
        let wanted = lobby.call("ready", &GameReady { link }).await?;
        let (id, title) = (opened.table.id, opened.table.title);
        let last = match wanted {
            true => watch(&tables, &id, config.idle, &stop).await,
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
    let left = GameLeft {
        place: last.place,
        title: (last.title != title).then_some(last.title),
        ended: now.over && !now.waits,
    };
    lobby.call("left", &left).await.map(|_| ())
}

/// What the table plays for `order`.
fn source(order: &GameOrder) -> Result<TableSource, String> {
    match &order.play {
        GamePlay::Story {
            adventure, hero, ..
        } => Ok(TableSource::Adventure {
            adventure: adventure.clone(),
            seat: Some(TableSeat::Phone),
            party: None,
            table: None,
            hero: hero.clone(),
            language: Some(order.language),
        }),
        GamePlay::Arrivals {} => Err("no arrivals book in the cloud yet".into()),
    }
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
        // A game that failed waits for its phone like any other: it opens again from its save.
        self.over = (table.over && !table.waits).then(|| self.over.unwrap_or(now));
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
        if stop.is_cancelled() || alone.goes(&table, Instant::now()) {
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

impl Calls {
    /// Tells the lobby `what`, and gives whether it still wants the table. A lobby that is asleep
    /// or being deployed takes a moment, so it is tried for a while.
    async fn call(&self, what: &str, said: &impl Serialize) -> Result<bool, String> {
        let since = Instant::now();
        let mut pause = Duration::from_millis(250);
        loop {
            let asked = self.http.post(format!("{}/{what}", self.at));
            let asked = asked.bearer_auth(&self.pass).json(said);
            let why = match asked.timeout(Duration::from_secs(20)).send().await {
                Ok(answer) if answer.status().is_success() => match answer.bytes().await {
                    Ok(said) => {
                        let heard = serde_json::from_slice::<GameHeard>(&said);
                        return heard
                            .map(|heard| heard.wanted)
                            .map_err(|e| format!("the lobby's answer: {e}"));
                    }
                    // It may have heard, and hears the same again.
                    Err(e) => format!("the lobby's answer broke off: {e}"),
                },
                Ok(answer) if answer.status() == StatusCode::UNAUTHORIZED => {
                    return Err("the lobby does not know this Machine".into());
                }
                Ok(answer) => format!("the lobby answered {}", answer.status()),
                Err(e) => format!("the lobby does not answer: {e}"),
            };
            if since.elapsed() > CALLS {
                return Err(why);
            }
            tokio::time::sleep(pause).await;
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
