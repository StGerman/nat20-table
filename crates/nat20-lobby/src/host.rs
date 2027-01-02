//! A host of many games (CON-169, decision 0191; design
//! `docs/design/many-games-one-machine-design.md`): the program on a Machine that starts a process
//! for each game the lobby sends, so that a game that falls over falls alone. The games are
//! [`crate::machine`], each with its own user and folder; the host knows nothing of what they play.
//! It goes when it has had no game for a while, and the Machine with it.

use std::{
    collections::HashMap,
    fs, io,
    os::unix::fs::{DirBuilderExt, chown},
    path::{Path, PathBuf},
    process::Stdio,
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};

use axum::{
    Json, Router,
    body::Bytes,
    extract::{Path as UrlPath, Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get},
};
use nat20_seat_contract::{HostError, HostErrorCode, HostGames, HostedGame};
use ring::digest;
use rustix::process::{Pid, Signal, kill_process_group};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, BufReader},
    net::TcpListener,
    process::{Child, Command},
};
use tokio_util::sync::CancellationToken;

use crate::machine::{LOBBY_VAR, ORDER_VAR, PASS_VAR};

/// The variable that holds what the lobby shows a host.
pub const HOST_PASS_VAR: &str = "NAT20_HOST_PASS";

/// The user of a host's first game; the next one has the next number, and none is used twice.
pub const FIRST_USER: u32 = 10_001;

/// How often a host looks whether it is still needed.
const LOOK: Duration = Duration::from_secs(1);

/// How long a process may take to be gone once it was killed.
const KILLED: Duration = Duration::from_secs(10);

/// How much sooner than the host the kernel ends a game when memory runs out.
const OOM_SCORE: &str = "500";

/// How a host is set up.
pub struct HostConfig {
    /// What plays a game, with its arguments: this program's own `game`.
    pub game: (PathBuf, Vec<String>),
    /// What the lobby shows.
    pub pass: String,
    /// The lobby's address, which the games call.
    pub lobby: String,
    /// The folder the games' folders are made in.
    pub home: PathBuf,
    /// Games at once.
    pub most: usize,
    /// How long it stays with no game.
    pub empty: Duration,
    /// How long a game may take to put its story away before it is ended by force.
    pub grace: Duration,
    /// The first game's user; without one the games run as the host does.
    pub first_user: Option<u32>,
}

/// The host.
struct Host {
    config: HostConfig,
    games: Mutex<Games>,
}

/// What a host knows of its games.
struct Games {
    /// Every table that was ever here, by its id.
    seen: HashMap<String, Game>,
    /// Games started so far.
    started: u32,
    /// Since when there is none.
    empty: Instant,
    /// It takes no more games.
    leaving: bool,
}

/// One table here.
enum Game {
    /// Its process, the first of a group of its own, and what is cancelled once that is gone.
    Runs(Pid, CancellationToken),
    /// It ended, or never may begin.
    Over,
}

impl Games {
    fn living(&self) -> impl Iterator<Item = (&String, Pid, &CancellationToken)> {
        self.seen.iter().filter_map(|(table, game)| match game {
            Game::Runs(pid, gone) => Some((table, *pid, gone)),
            Game::Over => None,
        })
    }

    fn listed(&self) -> HostGames {
        let mut tables: Vec<String> = self.living().map(|(table, ..)| table.clone()).collect();
        tables.sort();
        HostGames { tables }
    }
}

/// A refusal, as it is answered.
struct Refusal(HostErrorCode, String);

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        let Refusal(code, message) = self;
        let status = match code {
            HostErrorCode::BadRequest => StatusCode::BAD_REQUEST,
            HostErrorCode::NotTheLobby => StatusCode::UNAUTHORIZED,
            HostErrorCode::Full | HostErrorCode::Leaving | HostErrorCode::Over => {
                StatusCode::CONFLICT
            }
            HostErrorCode::Failed => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, Json(HostError { code, message })).into_response()
    }
}

/// Keeps games on `listener` until it has had none for a while, or until `stop`, which puts them
/// all away first.
pub async fn run(
    config: HostConfig,
    listener: TcpListener,
    stop: CancellationToken,
) -> io::Result<()> {
    fs::create_dir_all(&config.home)?;
    let host = Arc::new(Host {
        config,
        games: Mutex::new(Games {
            seen: HashMap::new(),
            started: 0,
            empty: Instant::now(),
            leaving: false,
        }),
    });
    let lobby_only = middleware::from_fn_with_state(host.clone(), lobby_only);
    let routes = Router::new()
        .route("/games", get(list).post(start))
        .route("/games/{table}", delete(end))
        .layer(lobby_only)
        .with_state(host.clone());
    tokio::select! {
        served = axum::serve(listener, routes) => served,
        () = host.stays(&stop) => Ok(()),
    }
}

async fn lobby_only(State(host): State<Arc<Host>>, asked: Request, next: Next) -> Response {
    let given = asked.headers().get(header::AUTHORIZATION);
    let given = given.and_then(|value| value.as_bytes().strip_prefix(b"Bearer "));
    // As hashes, so the time it takes says nothing of where the two differ.
    let hash = |pass: &[u8]| digest::digest(&digest::SHA256, pass);
    let own = hash(host.config.pass.as_bytes());
    if given.is_some_and(|given| hash(given).as_ref() == own.as_ref()) {
        return next.run(asked).await;
    }
    Refusal(HostErrorCode::NotTheLobby, "Not this host's pass.".into()).into_response()
}

async fn list(State(host): State<Arc<Host>>) -> Json<HostGames> {
    Json(host.games().listed())
}

async fn start(State(host): State<Arc<Host>>, body: Bytes) -> Result<Json<HostGames>, Refusal> {
    let game: HostedGame = serde_json::from_slice(&body).map_err(|_| {
        Refusal(
            HostErrorCode::BadRequest,
            "Not a game this host reads.".into(),
        )
    })?;
    host.start(&game).map(Json)
}

async fn end(State(host): State<Arc<Host>>, UrlPath(table): UrlPath<String>) -> Json<HostGames> {
    // On its own: a lobby that hangs up still has its game ended by force.
    let (ends, of) = (host.clone(), table);
    let _ = tokio::spawn(async move { ends.end(&of).await }).await;
    list(State(host)).await
}

impl Host {
    fn games(&self) -> MutexGuard<'_, Games> {
        self.games.lock().expect("games lock")
    }

    /// Starts `game`, unless it is here already, and lists what runs.
    fn start(self: &Arc<Self>, game: &HostedGame) -> Result<HostGames, Refusal> {
        let table = &game.order.table;
        let mut games = self.games();
        match games.seen.get(table) {
            Some(Game::Runs(..)) => return Ok(games.listed()),
            Some(Game::Over) => {
                let why = format!("Table {table} has been here.");
                return Err(Refusal(HostErrorCode::Over, why));
            }
            None if games.leaving => {
                let why = "This host is about to go.".into();
                return Err(Refusal(HostErrorCode::Leaving, why));
            }
            None if games.living().count() >= self.config.most => {
                let why = "This host has as many games as it may.".into();
                return Err(Refusal(HostErrorCode::Full, why));
            }
            None => {}
        }
        let number = games.started;
        games.started += 1;
        let home = self.config.home.join(number.to_string());
        let failed =
            |e: io::Error| Refusal(HostErrorCode::Failed, format!("It did not start: {e}"));
        let mut child = self.spawn(game, &home, number).map_err(failed)?;
        let pid = child.id().and_then(|id| Pid::from_raw(id.cast_signed()));
        let pid = pid.ok_or_else(|| failed(io::Error::other("it has no id")))?;
        // Linux's; elsewhere, and where it is refused, the kernel chooses by size alone.
        let _ = fs::write(
            format!("/proc/{}/oom_score_adj", pid.as_raw_nonzero()),
            OOM_SCORE,
        );
        println!("Game {number} is table {table}.");
        tokio::spawn(says(number, child.stdout.take()));
        tokio::spawn(says(number, child.stderr.take()));
        let gone = CancellationToken::new();
        games
            .seen
            .insert(table.clone(), Game::Runs(pid, gone.clone()));
        let (host, table) = (self.clone(), table.clone());
        tokio::spawn(async move {
            let how = child.wait().await;
            // What it may have left behind.
            let _ = kill_process_group(pid, Signal::KILL);
            match how {
                Ok(how) => println!("Game {number} ended: {how}."),
                Err(why) => eprintln!("nat20 host: game {number}: {why}"),
            }
            if let Err(why) = fs::remove_dir_all(&home) {
                eprintln!("nat20 host: the folder of game {number} stays: {why}");
            }
            let mut games = host.games();
            games.seen.insert(table, Game::Over);
            games.empty = Instant::now();
            gone.cancel();
        });
        Ok(games.listed())
    }

    /// The process of `game` in a folder of its own, `home`, which only its user may enter.
    fn spawn(&self, game: &HostedGame, home: &Path, number: u32) -> io::Result<Child> {
        let (program, args) = &self.config.game;
        let order = serde_json::to_string(&game.order).expect("an order serializes");
        fs::DirBuilder::new().mode(0o700).create(home)?;
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir("/")
            .env_remove(HOST_PASS_VAR)
            .env(ORDER_VAR, order)
            .env(LOBBY_VAR, &self.config.lobby)
            .env(PASS_VAR, &game.pass)
            .env("NAT20_HOME", home)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        if let Some(first) = self.config.first_user {
            let user = first + number;
            chown(home, Some(user), Some(user))?;
            // It leaves the host's groups too.
            command.uid(user).gid(user);
        }
        command.spawn()
    }

    /// Has `table` put its story away, and waits until its process is gone. A table that is not here
    /// never will be: the order for it may still be on its way.
    async fn end(&self, table: &str) {
        let (pid, gone) = {
            let mut games = self.games();
            match games.seen.get(table) {
                Some(Game::Runs(pid, gone)) => (*pid, gone.clone()),
                Some(Game::Over) => return,
                None => {
                    games.seen.insert(table.to_owned(), Game::Over);
                    return;
                }
            }
        };
        let _ = kill_process_group(pid, Signal::TERM);
        if tokio::time::timeout(self.config.grace, gone.cancelled())
            .await
            .is_ok()
        {
            return;
        }
        eprintln!("nat20 host: table {table} does not go and is ended");
        let _ = kill_process_group(pid, Signal::KILL);
        let _ = tokio::time::timeout(KILLED, gone.cancelled()).await;
    }

    /// Until the host is needed no more, or `stop`; then every game is gone.
    async fn stays(self: &Arc<Self>, stop: &CancellationToken) {
        loop {
            tokio::select! {
                () = stop.cancelled() => {}
                () = tokio::time::sleep(LOOK.min(self.config.empty)) => {}
            }
            let mut games = self.games();
            let none = games.living().next().is_none();
            if stop.is_cancelled() || none && games.empty.elapsed() >= self.config.empty {
                // In the same breath, so no order comes between.
                games.leaving = true;
                break;
            }
        }
        let tables = self.games().listed().tables;
        println!("The host goes, and puts {} games away.", tables.len());
        let mut ending = tokio::task::JoinSet::new();
        for table in tables {
            let host = self.clone();
            ending.spawn(async move { host.end(&table).await });
        }
        while ending.join_next().await.is_some() {}
    }
}

/// Passes on what a game prints, under its number.
async fn says(number: u32, from: Option<impl AsyncRead + Unpin>) {
    let Some(from) = from else { return };
    let mut lines = BufReader::new(from).split(b'\n');
    while let Ok(Some(line)) = lines.next_segment().await {
        println!("game {number}: {}", String::from_utf8_lossy(&line));
    }
}
