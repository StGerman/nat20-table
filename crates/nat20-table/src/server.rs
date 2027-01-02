//! The table server (design §5.3, §5.4): one `axum` server that routes by table id to each table's
//! actors, through a registry of their handles.
//!
//! - `GET /table/{id}/seat?token=…`: the seat wire, with the table's seat token.
//! - `GET /table/{id}/relay?relay=…`: the relay wire, with the table's relay token.
//! - `GET /table/{id}/agents?relay=…`: the agent wire, with the same token.
//! - `GET /table/{id}/pack/{pack}`: the agents' prompt pack, with that token as the bearer's.
//! - `GET /table/{id}/art/<path>`: a picture the seat was told of, with the seat token in an
//!   `Authorization: Bearer` header (never in the URL).
//!
//! A phone's live game is a story ([`crate::stories`], saves design §7): a server that knows its
//! link and has no table for it opens one from the story's save when the phone comes.
//!
//! With a [`RemoteConfig`], the seat, the agents and the art answer over iroh too
//! ([`crate::remote`], CON-101), for a phone on any network. The relay wire and `/admin` answer only on the TCP listener.
//!
//! - `/admin/tables[/{id}]`: what `nat20` asks; only from `127.0.0.1` with the admin token.
//!
//! Every WebSocket refuses a request that carries an `Origin` header: every browser sends one, the
//! Fine Print app sends none, and this server serves no page (the frozen page stays on the TS
//! table). A table's tokens are its own, so a link for one table opens no other.

use std::{
    collections::BTreeMap,
    io,
    net::{IpAddr, SocketAddr},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use axum::{
    Extension, Json, Router,
    extract::{
        ConnectInfo, DefaultBodyLimit, Path as UrlPath, Query, State,
        ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, HeaderValue, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::get,
};
use futures_util::{SinkExt, StreamExt};
use iroh::Endpoint;
use nat20_seat_contract::{
    AdminError, AdminErrorCode, AdventureList, ArrivalsClerk, HeroList, Language, NewTable,
    PartyStart, StoryLeft, TableEvent, TableInfo, TableKind, TableList, TableOpened, TableSeat,
    TableSource, TableState, TableStopped,
};
use serde::Deserialize;
use tokio::{net::TcpListener, sync::mpsc, task::JoinHandle};
use tokio_util::sync::CancellationToken;

use crate::agent_wire::{self, AgentWire};
use crate::agents::clerk::ModelClerk;
use crate::hero_party;
use crate::langfuse::LangfuseKeys;
use crate::prompts::Prompts;
use crate::roster::{Party, PartyChoice};
use crate::save::{SAVE_JSON, SCENE_SAVE_JSON, Save, SavedBy, SceneSave, SceneStart};
use crate::stories::{self, Hold, Shelf, Story};
use crate::table_loop::RunReport;
use crate::tracing::{TraceRun, Tracer};
use crate::{
    admin_lists, arrivals,
    art::{self, ArtRoots, Etags},
    awake, link, live,
    remote::{self, RemoteConfig},
    replay::{self, Tape},
    responses::{DirectTransport, RelayTransport, SharedTransport, read_token_file},
    seat::{self, Past, SeatConfig, SeatHandle, SeatStatus},
    token, words,
};
use nat20_runtime::{OUTBOX, Outbox, Outgoing, RelayHandle};

/// The largest `/admin` body.
const ADMIN_BODY: usize = 16 * 1024;

/// The largest frame of the relay wire: a completed response with its reasoning can be large.
const RELAY_FRAME: usize = 8 * 1024 * 1024;

/// How the server is started.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// The address to listen on: `0.0.0.0` for phones on the home network, `127.0.0.1` for this
    /// machine only.
    pub bind: IpAddr,
    /// The port; 0 takes a free one.
    pub port: u16,
    /// The host a table's link names: this machine's address on the home network.
    pub link_host: String,
    /// The admin token `/admin` asks for.
    pub admin_token: String,
    /// Where `/art/` finds the pictures.
    pub art: ArtRoots,
    /// The nat20-table checkout a live game reads its adventure (`scenarios/<id>`), prompts and
    /// pregens from.
    pub repo: PathBuf,
    /// Where a live game writes its run folder, `<adventure>-<time>/`: the checkout's `runs/`.
    pub runs: PathBuf,
    /// The ChatGPT sign-in an all-AI table makes its model calls with
    /// (`NAT20_CHATGPT_TOKEN_FILE`); a phone's table calls through the phone.
    pub token_file: Option<PathBuf>,
    /// The Langfuse project every live game's agent turns are traced to (decision 0072), read by
    /// the command that starts the server ([`crate::langfuse::trace_keys`]); `None` traces nothing,
    /// as in a test.
    pub traces: Option<LangfuseKeys>,
    /// The iroh endpoint a phone off this network dials (CON-101); `None` listens on `bind` only.
    pub remote: Option<RemoteConfig>,
    /// The folder that says which stories a phone can come back to (saves design §7),
    /// `~/.nat20/stories`; `None` keeps none past this server, as in a test.
    pub stories: Option<PathBuf>,
    /// The player's account in the cloud, which every run's record names; `None` at home.
    pub account: Option<String>,
    /// Quiet rounds before an all-AI table stops as stalled ([`live::LiveOptions::stall_rounds`]),
    /// for a run that plays scenes of talk (`nat20-dev play --stall-rounds`); `None` keeps the
    /// table's own limit.
    pub stall_rounds: Option<u32>,
}

/// A server that is running.
pub struct Running {
    /// Where it listens.
    pub addr: SocketAddr,
    /// Cancel to stop the server and every table.
    pub stop: CancellationToken,
    /// Ends when the server has stopped.
    pub done: JoinHandle<io::Result<()>>,
    /// Its tables, for the process it runs in.
    pub tables: Tables,
}

/// A server's tables, as `/admin` has them, for the process the server runs in. They can be asked
/// about after the server has stopped too.
#[derive(Clone)]
pub struct Tables(Arc<Shared>);

/// How a table stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Standing {
    /// What plays there: the adventure's title, or the next one's once another has followed it.
    pub title: String,
    /// A phone is at it now.
    pub seated: bool,
    /// How many times one has come.
    pub visits: u64,
    /// The place the player's page is at.
    pub place: Option<String>,
    /// Its game is over.
    pub over: bool,
    /// Its story can be opened again.
    pub waits: bool,
    /// The hero its arrivals book made, by their id in the characters folder.
    pub hero: Option<String>,
}

impl Tables {
    /// Opens a table that plays `source`.
    pub async fn open(&self, source: TableSource) -> Result<TableOpened, String> {
        let opened = open_table(&self.0, source).await;
        opened.map_err(|(_, Json(error))| error.message)
    }

    /// Opens the story that was here when the server started, as its phone does by coming back.
    pub async fn open_again(&self) -> Result<TableOpened, String> {
        let kept = {
            let registry = self.0.tables.lock().expect("registry lock");
            registry.stories.values().next().cloned()
        };
        let story = kept.ok_or("no story is kept here")?;
        let id = format!("t{}", story.table);
        {
            let _one = self.0.waking.lock().await;
            open_story(&self.0, story).await?;
        }
        let table = shown(&self.0, &id).await;
        table.ok_or_else(|| "its table is gone already".into())
    }

    /// Waits until the relay has this server, `patience` at most: before that a phone that dials its
    /// key finds nobody. False when it has not, or the server was given no such way.
    pub async fn reachable(&self, patience: Duration) -> bool {
        let Some(away) = &self.0.away else {
            return false;
        };
        tokio::time::timeout(patience, away.online()).await.is_ok()
    }

    /// How table `id` stands; `None` when there is no such table.
    pub async fn standing(&self, id: &str) -> Option<Standing> {
        let (seat, title, over, waits, hero) = {
            let registry = self.0.tables.lock().expect("registry lock");
            let table = registry.get(id)?;
            let waits = number(id).is_some_and(|n| registry.stories.contains_key(&n));
            let over = table.game.is_finished();
            let hero = table.saved.get().cloned();
            (table.seat.clone(), table.title.clone(), over, waits, hero)
        };
        let SeatStatus {
            seated,
            visits,
            place,
        } = seat.status().await;
        Some(Standing {
            title,
            seated,
            visits,
            place,
            over,
            waits,
            hero,
        })
    }
}

/// One table in the registry.
struct Table {
    id: String,
    title: String,
    kind: TableKind,
    seat: SeatHandle,
    relay: RelayHandle,
    /// Where the player's device takes the table's agents over; none at a table without them.
    agents: Option<AgentWire>,
    seat_token: String,
    /// The relay's and the agents' token, in the link only when a phone makes the table's model
    /// calls.
    relay_token: String,
    /// Whether a phone sits at the human's seat: a replay's or a phone game's. An all-AI game
    /// plays with nobody seated.
    phone: bool,
    /// Whether the phone makes the model calls, so the link carries the relay's token.
    calls: bool,
    stop: CancellationToken,
    game: tokio::task::AbortHandle,
    /// The hero an arrivals table saved, once it has (CON-106).
    saved: Saved,
}

/// The id of the hero an arrivals game saved, set once by the game and read by `/admin`.
type Saved = Arc<std::sync::OnceLock<String>>;

/// The number of the table a game was put at, set once it is: the game's own task reads it when
/// the adventure that follows opens in its place (CON-155).
type Placed = Arc<std::sync::OnceLock<u64>>;

/// The registry and what every route needs.
struct Shared {
    config: ServerConfig,
    port: u16,
    stop: CancellationToken,
    tables: Mutex<Registry>,
    connections: AtomicU64,
    etags: Etags,
    /// The one transport every all-AI table calls with, so the tables share its token refresh.
    direct: Option<SharedTransport>,
    /// The HTTP client every game's traces go out with, when they do.
    langfuse: Option<reqwest::Client>,
    /// Every game's task, a stopped table's too: the server waits for them as it stops, so each
    /// live game writes its run folder.
    games: Mutex<Vec<JoinHandle<()>>>,
    /// Where the stories are kept, when they are.
    shelf: Option<Shelf>,
    /// Held while a story is opened: its phone's sockets come together, and it opens once.
    waking: tokio::sync::Mutex<()>,
    /// The way in from any network, when there is one.
    away: Option<Endpoint>,
}

/// How long a stopping server waits for its games to write their run folders.
const GAMES_GRACE: Duration = Duration::from_secs(60);

/// How long a game that is over waits for its last traces to go out.
const TRACES_GRACE: Duration = Duration::from_secs(15);

impl Shared {
    /// Where the turns of the run `session_id` are traced, if this server traces.
    fn tracer(&self, session_id: &str, tags: &[&str]) -> Option<Tracer> {
        let (keys, client) = (self.config.traces.clone()?, self.langfuse.clone()?);
        let run = TraceRun {
            session_id: session_id.to_string(),
            tags: tags.iter().map(ToString::to_string).collect(),
        };
        Some(Tracer::langfuse(run, keys, client))
    }

    /// Whether `token` is the seat's of a story that has no table now. A picture opens none: the
    /// app asks for one to learn whether the server still knows the story.
    fn knows_asleep(&self, id: &str, token: &str) -> bool {
        let registry = self.tables.lock().expect("registry lock");
        let story = registry.asleep(id);
        story.is_some_and(|story| token::same(token, &story.seat_token))
    }

    /// Writes `story` down, and knows it from now on. A disk that refuses changes nothing.
    fn keep_story(&self, story: Story) -> Result<(), String> {
        let mut registry = self.tables.lock().expect("registry lock");
        self.keep_story_in(&mut registry, story)
    }

    /// [`Shared::keep_story`] for whoever holds the registry already.
    fn keep_story_in(&self, registry: &mut Registry, story: Story) -> Result<(), String> {
        let Some(shelf) = &self.shelf else {
            return Ok(());
        };
        shelf.write(&story)?;
        registry.stories.insert(story.table, story);
        Ok(())
    }

    /// The last beat of the story played in `run_dir` no longer opens: it goes on from its scene's
    /// start.
    fn outdated(&self, run_dir: &Path) {
        let story = {
            let registry = self.tables.lock().expect("registry lock");
            let mut stories = registry.stories.values();
            stories.find(|story| story.run_dir == run_dir).cloned()
        };
        if let Some(story) = story {
            let kept = self.keep_story(Story {
                outdated: true,
                ..story
            });
            if let Err(why) = kept {
                eprintln!("nat20: {}: {why}", run_dir.display());
            }
        }
    }

    /// The story played in `run_dir` is over.
    fn story_over(&self, run_dir: &Path) {
        if let Some(shelf) = &self.shelf {
            shelf.forget(run_dir);
        }
        let mut registry = self.tables.lock().expect("registry lock");
        registry.stories.retain(|_, story| story.run_dir != run_dir);
    }
}

/// Waits until a game's last traces are out, at most [`TRACES_GRACE`]: a server that stops waits
/// for its games, and takes nothing with it.
async fn traces_out(tracer: Option<Tracer>) {
    if let Some(tracer) = tracer {
        tracer.flush(TRACES_GRACE).await;
    }
}

#[derive(Default)]
struct Registry {
    next: u64,
    tables: BTreeMap<u64, Table>,
    /// The stories a phone can come back to, by their table's number, those being played too.
    stories: BTreeMap<u64, Story>,
}

impl Registry {
    /// The registry of a server that starts with `stories`: their tables' numbers are taken.
    fn with(stories: Vec<Story>) -> Self {
        let stories: BTreeMap<u64, Story> = stories.into_iter().map(|s| (s.table, s)).collect();
        Registry {
            next: stories.keys().next_back().copied().unwrap_or(0),
            tables: BTreeMap::new(),
            stories,
        }
    }

    /// The story of table `id` that no game plays now. A stopped table plays none, though its game
    /// may still write its end: its phone waits for that ([`look_back`]) and is not let go again.
    fn asleep(&self, id: &str) -> Option<&Story> {
        let story = self.stories.get(&number(id)?)?;
        let played = |t: &Table| !t.game.is_finished() && !t.stop.is_cancelled();
        (!self.get(id).is_some_and(played)).then_some(story)
    }

    fn get(&self, id: &str) -> Option<&Table> {
        number(id).and_then(|n| self.tables.get(&n))
    }
}

/// `t7` → 7; only the id as the server spells it (`t07`, `t+7` are no table).
fn number(id: &str) -> Option<u64> {
    let n = id.strip_prefix('t')?.parse().ok()?;
    (format!("t{n}") == id).then_some(n)
}

/// Starts the server.
pub async fn start(config: ServerConfig) -> io::Result<Running> {
    let shelf = config.stories.clone().map(Shelf::new);
    // Before the port is taken: a server that is leaving still writes its games' ends.
    let kept = match &shelf {
        Some(shelf) => Some(shelf.keep(GAMES_GRACE).await.map_err(io::Error::other)?),
        None => None,
    };
    let listener = TcpListener::bind((config.bind, config.port)).await?;
    let addr = listener.local_addr()?;
    let stop = CancellationToken::new();
    let direct = config
        .token_file
        .as_ref()
        .map(|file| DirectTransport::new(file).map(|t| Arc::new(t) as SharedTransport))
        .transpose()
        .map_err(io::Error::other)?;
    let langfuse = config.traces.as_ref().map(|_| crate::http::client());
    let langfuse = langfuse.transpose().map_err(io::Error::other)?;
    // Before anything runs, so a server that can't open it leaves nothing behind.
    let endpoint = match &config.remote {
        Some(remote) => Some(remote::bind(remote, addr).await?),
        None => None,
    };
    let stories = shelf.as_ref().map(Shelf::stories).unwrap_or_default();
    let shared = Arc::new(Shared {
        shelf,
        waking: tokio::sync::Mutex::new(()),
        config,
        langfuse,
        port: addr.port(),
        stop: stop.clone(),
        tables: Mutex::new(Registry::with(stories)),
        connections: AtomicU64::new(0),
        etags: Etags::default(),
        direct,
        games: Mutex::new(Vec::new()),
        away: endpoint.clone(),
    });
    let watched = shared.clone();
    tokio::spawn(awake::hold(move || phones(watched.clone()), stop.clone()));
    let away = endpoint.map(|endpoint| serve_remote(&shared, endpoint));
    let app = home_routes().with_state(shared.clone());
    let (shutdown, ending) = (stop.clone(), shared.clone());
    let done = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(shutdown.cancelled_owned())
        .await?;
        if let Some(away) = away {
            let _ = away.await;
        }
        // Every table's token is a child of the server's, so each game is ending now.
        let games = std::mem::take(&mut *ending.games.lock().expect("games lock"));
        for game in games {
            let _ = tokio::time::timeout(GAMES_GRACE, game).await;
        }
        drop(kept);
        Ok(())
    });
    let tables = Tables(shared);
    Ok(Running {
        addr,
        stop,
        done,
        tables,
    })
}

/// Which way a request came.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Carrier {
    /// The TCP listener: this machine or its network.
    Network,
    /// The iroh endpoint.
    Remote,
}

impl Carrier {
    /// Whether a phone that came this way may sit at a table. One whose model calls this server
    /// makes with its own sign-in, no phone at it, is never played from outside (design §5, the
    /// sign-in's terms §3.1).
    fn seats(self, phone_table: bool) -> bool {
        self == Carrier::Network || phone_table
    }
}

/// What a phone at a table asks for, the same on both carriers.
fn table_routes(carrier: Carrier) -> Router<Arc<Shared>> {
    Router::new()
        .route("/table/{id}/seat", get(seat_socket))
        .route("/table/{id}/agents", get(agents_socket))
        .route("/table/{id}/pack/{pack}", get(prompt_pack))
        .route("/table/{id}/art/{*art}", get(art_file))
        .layer(Extension(carrier))
}

/// What the TCP listener answers: the table's routes, the relay wire, and `/admin`.
fn home_routes() -> Router<Arc<Shared>> {
    table_routes(Carrier::Network)
        .route("/table/{id}/relay", get(relay_socket))
        .route("/admin/tables", get(list_tables).post(new_table))
        .route("/admin/tables/{id}", get(show_table).delete(stop_table))
        .route("/admin/adventures", get(list_adventures))
        .route("/admin/heroes", get(list_heroes))
        .route("/admin/heroes/{id}/face", get(hero_face))
        .route("/admin/heroes/{id}/doodle", get(hero_doodle))
        // An admin body is a few hundred bytes; read before its token is checked, it stays small.
        .layer(DefaultBodyLimit::max(ADMIN_BODY))
}

/// Serves the table's routes, and nothing else, over iroh until the server stops.
fn serve_remote(shared: &Arc<Shared>, endpoint: Endpoint) -> JoinHandle<()> {
    let stop = shared.stop.clone();
    tokio::spawn(remote::warn_without_relay(endpoint.clone()));
    let streams = remote::listen(endpoint, stop.clone());
    let app = table_routes(Carrier::Remote).with_state(shared.clone());
    tokio::spawn(async move {
        let _ = axum::serve(streams, app)
            .with_graceful_shutdown(stop.cancelled_owned())
            .await;
    })
}

/// Every game a phone has sat down to that is not over, and whether a phone is there now.
async fn phones(shared: Arc<Shared>) -> Vec<bool> {
    let seats: Vec<SeatHandle> = {
        let registry = shared.tables.lock().expect("registry lock");
        let playing = |t: &&Table| t.phone && !t.game.is_finished();
        let tables = registry.tables.values().filter(playing);
        tables.map(|t| t.seat.clone()).collect()
    };
    let mut there = Vec::new();
    for seat in seats {
        let status = seat.status().await;
        if status.visits > 0 {
            there.push(status.seated);
        }
    }
    there
}

// --- The sockets ----------------------------------------------------------------------------

#[derive(Deserialize)]
struct SeatQuery {
    #[serde(default)]
    token: String,
}

#[derive(Deserialize)]
struct RelayQuery {
    #[serde(default)]
    relay: String,
}

/// Where a socket's frames go.
#[derive(Clone)]
enum Door {
    Seat(SeatHandle),
    Relay(RelayHandle),
    Agents(AgentWire),
}

impl Door {
    async fn connect(&self, conn: u64, out: Outbox) {
        match self {
            Door::Seat(seat) => seat.connect(conn, out).await,
            Door::Relay(relay) => relay.connect(conn, out).await,
            Door::Agents(agents) => agents.connect(conn, out).await,
        }
    }

    async fn frame(&self, conn: u64, text: String) {
        match self {
            Door::Seat(seat) => seat.frame(conn, text).await,
            Door::Relay(relay) => relay.frame(conn, text).await,
            Door::Agents(agents) => agents.frame(conn, text).await,
        }
    }

    async fn gone(&self, conn: u64) {
        match self {
            Door::Seat(seat) => seat.gone(conn).await,
            Door::Relay(relay) => relay.gone(conn).await,
            Door::Agents(agents) => agents.gone(conn).await,
        }
    }
}

async fn seat_socket(
    State(shared): State<Arc<Shared>>,
    Extension(carrier): Extension<Carrier>,
    UrlPath(id): UrlPath<String>,
    Query(query): Query<SeatQuery>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let door = |t: &Table| {
        (token::same(&query.token, &t.seat_token) && carrier.seats(t.phone))
            .then(|| Door::Seat(t.seat.clone()))
    };
    let opens = |story: &Story| token::same(&query.token, &story.seat_token);
    if let Err(status) = wake(&shared, &id, &headers, opens).await {
        return status.into_response();
    }
    open_socket(&shared, &id, door, &headers, ws, seat::MAX_FRAME)
}

async fn relay_socket(
    State(shared): State<Arc<Shared>>,
    UrlPath(id): UrlPath<String>,
    Query(query): Query<RelayQuery>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let door =
        |t: &Table| token::same(&query.relay, &t.relay_token).then(|| Door::Relay(t.relay.clone()));
    let opens = |story: &Story| token::same(&query.relay, &story.relay_token);
    if let Err(status) = wake(&shared, &id, &headers, opens).await {
        return status.into_response();
    }
    open_socket(&shared, &id, door, &headers, ws, RELAY_FRAME)
}

/// The agent wire (protocol §10): the player's device takes the table's agents over with the relay's
/// token, which is the leave to make the table's model calls. No model call crosses it, so it is
/// served on both carriers.
async fn agents_socket(
    State(shared): State<Arc<Shared>>,
    UrlPath(id): UrlPath<String>,
    Query(query): Query<RelayQuery>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let door = |t: &Table| {
        let agents = t.agents.clone()?;
        token::same(&query.relay, &t.relay_token).then_some(Door::Agents(agents))
    };
    let opens = |story: &Story| token::same(&query.relay, &story.relay_token);
    if let Err(status) = wake(&shared, &id, &headers, opens).await {
        return status.into_response();
    }
    open_socket(&shared, &id, door, &headers, ws, agent_wire::MAX_FRAME)
}

/// The table's prompt pack (CON-97, protocol §10), by the id `welcome` named: every prompt, tool and
/// rule the device's runtime writes the agents' model calls from. It opens with the token that runs
/// the agents. The adventure is in it, so the seat's own token does not.
async fn prompt_pack(
    State(shared): State<Arc<Shared>>,
    UrlPath((id, pack)): UrlPath<(String, String)>,
    headers: HeaderMap,
) -> Response {
    let agents = {
        let tables = shared.tables.lock().expect("registry lock");
        let table = tables.get(&id);
        table
            .filter(|t| token::same(bearer(&headers), &t.relay_token))
            .and_then(|t| t.agents.clone())
    };
    let Some(agents) = agents.filter(|_| !headers.contains_key(header::ORIGIN)) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    match agents.pack(&pack) {
        Some(body) => ([(header::CONTENT_TYPE, "application/json")], body).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Opens the story of table `id` when a phone with its link comes (`opens`) and no game plays it.
/// An error when the story did not open: 503, since a 401 tells the app that its story is gone, and
/// a table whose game is over is no place to sit down at.
async fn wake(
    shared: &Arc<Shared>,
    id: &str,
    headers: &HeaderMap,
    opens: impl Fn(&Story) -> bool,
) -> Result<(), StatusCode> {
    let asleep = || {
        let registry = shared.tables.lock().expect("registry lock");
        registry.asleep(id).filter(|story| opens(story)).cloned()
    };
    if headers.contains_key(header::ORIGIN) || asleep().is_none() {
        return Ok(());
    }
    let _one = shared.waking.lock().await;
    // The server's own stop ends every table: its stories wait for the next server.
    if shared.stop.is_cancelled() {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    // The phone's other socket may have opened it meanwhile.
    if let Some(story) = asleep()
        && let Err(why) = open_story(shared, story).await
    {
        eprintln!("nat20: the story of {id} did not open: {why}");
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    Ok(())
}

/// Upgrades a socket for table `id` when `door` finds a good token and there is no `Origin`; else
/// 401, the same for an unknown table as for a wrong token, so the route says nothing a caller was
/// not told.
fn open_socket(
    shared: &Shared,
    id: &str,
    door: impl FnOnce(&Table) -> Option<Door>,
    headers: &HeaderMap,
    ws: WebSocketUpgrade,
    max_frame: usize,
) -> Response {
    let found = {
        let tables = shared.tables.lock().expect("registry lock");
        tables
            .get(id)
            .and_then(|t| Some((door(t)?, t.stop.clone())))
    };
    let Some((door, stop)) = found.filter(|_| !headers.contains_key(header::ORIGIN)) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let conn = shared.connections.fetch_add(1, Ordering::Relaxed) + 1;
    ws.max_message_size(max_frame)
        .max_frame_size(max_frame)
        .on_upgrade(move |socket| pump(socket, door, conn, stop))
}

/// How long one socket write may wait before its window counts as gone.
const WRITE_DEADLINE: Duration = Duration::from_secs(10);

/// Carries one socket: frames in to the actor, what the actor writes out to the socket. Once the
/// actor closed the socket (a window replaced, a relay refused), a peer that never answers the
/// close (a sleeping laptop, a locked phone) is cut after a second.
async fn pump(socket: WebSocket, door: Door, conn: u64, stop: CancellationToken) {
    let (mut sink, mut stream) = socket.split();
    let (out, mut outbox) = mpsc::channel::<Outgoing>(OUTBOX);
    door.connect(conn, out).await;
    let mut writer = tokio::spawn(async move {
        while let Some(item) = outbox.recv().await {
            let (texts, close) = match item {
                Outgoing::Text(text) => (vec![text], None),
                Outgoing::Batch(texts) => (texts, None),
                Outgoing::Close(code, reason) => (Vec::new(), Some((code, reason))),
            };
            let messages = texts
                .into_iter()
                .map(|text| Message::Text(text.into()))
                .chain(close.map(|(code, reason)| {
                    Message::Close(Some(CloseFrame {
                        code,
                        reason: reason.into(),
                    }))
                }));
            for message in messages {
                // A window that takes nothing for WRITE_DEADLINE is gone (a locked phone with a
                // full socket buffer); it comes back with `resume`.
                match tokio::time::timeout(WRITE_DEADLINE, sink.send(message)).await {
                    Ok(Ok(())) => {}
                    _ => return,
                }
            }
            if close.is_some() {
                break;
            }
        }
        let _ = tokio::time::timeout(WRITE_DEADLINE, sink.close()).await;
    });
    let mut written = false;
    // Set once when the writer ends: a peer that keeps sending frames is still cut a second later.
    let cut = tokio::time::sleep(Duration::MAX);
    tokio::pin!(cut);
    loop {
        let frame = tokio::select! {
            () = stop.cancelled() => break,
            _ = &mut writer, if !written => {
                written = true;
                cut.as_mut().reset(tokio::time::Instant::now() + Duration::from_secs(1));
                continue;
            }
            () = &mut cut, if written => break,
            frame = stream.next() => frame,
        };
        match frame {
            Some(Ok(Message::Text(text))) => door.frame(conn, text.to_string()).await,
            Some(Ok(Message::Binary(_) | Message::Ping(_) | Message::Pong(_))) => {}
            // A close, an oversized or broken frame, or the end: this window goes, never the table.
            Some(Ok(Message::Close(_)) | Err(_)) | None => break,
        }
    }
    door.gone(conn).await;
    if !written
        && tokio::time::timeout(Duration::from_secs(1), &mut writer)
            .await
            .is_err()
    {
        writer.abort();
    }
}

// --- /art ------------------------------------------------------------------------------------

/// Answers one `/art/` request: one stderr line per request (path, status, why), never the token.
/// The path is written escaped, so a decoded newline cannot start a second line, and not at all
/// when it carried the token.
async fn art_file(
    State(shared): State<Arc<Shared>>,
    UrlPath((id, art)): UrlPath<(String, String)>,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let (status, why, response) = art_answer(&shared, &id, &art, &uri, &headers).await;
    if why == TOKEN_IN_URL {
        eprintln!("art {} (path withheld) {why}", status.as_u16());
    } else {
        eprintln!(
            "art {} {}/{} {why}",
            status.as_u16(),
            id.escape_debug(),
            art.escape_debug()
        );
    }
    response.unwrap_or_else(|| status.into_response())
}

/// Why an `/art/` request that put the seat token in its address was refused.
const TOKEN_IN_URL: &str = "token-in-url";

async fn art_answer(
    shared: &Shared,
    id: &str,
    art: &str,
    uri: &Uri,
    headers: &HeaderMap,
) -> (StatusCode, &'static str, Option<Response>) {
    let table = {
        let tables = shared.tables.lock().expect("registry lock");
        tables
            .get(id)
            .map(|t| (t.seat_token.clone(), t.seat.gate().clone()))
    };
    // The token goes in a header only: a URL that carries one, in its query or its path, is refused,
    // so no address holds it. Names and values are read decoded, as TS `searchParams` reads them.
    let query = uri.query().unwrap_or("");
    let carries = |text: &str| {
        table
            .as_ref()
            .is_some_and(|(token, _)| text.contains(token.as_str()))
    };
    let in_url = carries(query)
        || carries(uri.path())
        || carries(art)
        || form_urlencoded::parse(query.as_bytes())
            .any(|(name, value)| name == "token" || carries(&name) || carries(&value));
    if in_url {
        return (StatusCode::BAD_REQUEST, TOKEN_IN_URL, None);
    }
    let given = bearer(headers);
    if table.is_none() && shared.knows_asleep(id, given) {
        return (StatusCode::NOT_FOUND, "asleep", None);
    }
    // An unknown table answers as a wrong token does.
    let Some((_, gate)) = table.filter(|(token, _)| token::same(given, token)) else {
        let mut response = StatusCode::UNAUTHORIZED.into_response();
        response
            .headers_mut()
            .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        return (StatusCode::UNAUTHORIZED, "token", Some(response));
    };
    // The gate first: a name the seat was not told costs no look at the disk.
    if !gate.has(art) {
        return (StatusCode::NOT_FOUND, "gate", None);
    }
    let (roots, owned) = (shared.config.art.clone(), art.to_owned());
    // A face may be looked for in each world's folder: off the runtime's threads.
    let found = tokio::task::spawn_blocking(move || art::file_of(&owned, &roots))
        .await
        .ok()
        .flatten();
    let Some(file) = found else {
        return (StatusCode::NOT_FOUND, "kind", None);
    };
    let Some((modified, size)) = tokio::fs::metadata(&file)
        .await
        .ok()
        .filter(std::fs::Metadata::is_file)
        .and_then(|meta| Some((meta.modified().ok()?, meta.len())))
    else {
        return (StatusCode::NOT_FOUND, "missing", None);
    };
    let kind = if art.ends_with(".webp") {
        "image/webp"
    } else {
        "image/jpeg"
    };
    let fixed = |etag: String| {
        [
            (header::ETAG, etag),
            (header::CACHE_CONTROL, "private, no-cache".to_owned()),
            (header::CONTENT_TYPE, kind.to_owned()),
        ]
    };
    let asked = headers.get(header::IF_NONE_MATCH);
    let unchanged = |etag: &str| asked.is_some_and(|v| v.as_bytes() == etag.as_bytes());
    // A window that has this file, at this time and size, is answered without reading it.
    let known = shared.etags.known(&file, modified, size);
    let (etag, body) = match known {
        Some(etag) if unchanged(&etag) => (etag, None),
        _ => {
            let Ok(body) = tokio::fs::read(&file).await else {
                return (StatusCode::NOT_FOUND, "missing", None);
            };
            (shared.etags.of(&file, &body, modified), Some(body))
        }
    };
    match body {
        Some(body) if !unchanged(&etag) => {
            // axum answers HEAD from this GET without the body.
            (
                StatusCode::OK,
                "ok",
                Some((fixed(etag), body).into_response()),
            )
        }
        _ => {
            let response = (StatusCode::NOT_MODIFIED, fixed(etag)).into_response();
            (StatusCode::NOT_MODIFIED, "unchanged", Some(response))
        }
    }
}

// --- /admin ---------------------------------------------------------------------------------

type AdminReply<T> = Result<(StatusCode, Json<T>), (StatusCode, Json<AdminError>)>;

fn refusal(
    status: StatusCode,
    code: AdminErrorCode,
    message: impl Into<String>,
) -> (StatusCode, Json<AdminError>) {
    (
        status,
        Json(AdminError {
            code,
            message: message.into(),
        }),
    )
}

/// The token in an `Authorization: Bearer` header; empty without one.
fn bearer(headers: &HeaderMap) -> &str {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("")
}

/// `/admin` answers only this machine, with the admin token.
fn authorize(
    shared: &Shared,
    from: SocketAddr,
    headers: &HeaderMap,
) -> Result<(), (StatusCode, Json<AdminError>)> {
    let given = bearer(headers);
    if from.ip().is_loopback() && token::same(given, &shared.config.admin_token) {
        Ok(())
    } else {
        Err(refusal(
            StatusCode::UNAUTHORIZED,
            AdminErrorCode::Unauthorized,
            "The admin routes answer only this machine, with the token in ~/.nat20/server.json.",
        ))
    }
}

/// What the registry knows of a table; the seat's part is filled by [`described`], which asks the
/// seat actor and so cannot run under the registry's lock.
fn info(table: &Table) -> TableInfo {
    TableInfo {
        id: table.id.clone(),
        title: table.title.clone(),
        kind: table.kind,
        state: if table.game.is_finished() {
            TableState::Ended
        } else {
            TableState::Waiting
        },
        seated: false,
        hero: table.saved.get().cloned(),
    }
}

/// A table's info with its seat's state, read from the seat actor. A table with no phone plays
/// from its start.
async fn described(info: TableInfo, seat: &SeatHandle, phone: bool) -> TableInfo {
    let status = seat.status().await;
    TableInfo {
        seated: status.seated,
        state: match info.state {
            TableState::Ended => TableState::Ended,
            _ if status.visits > 0 || !phone => TableState::Playing,
            _ => TableState::Waiting,
        },
        ..info
    }
}

/// The table's link. The way from any network is left out where a phone would make model calls that
/// are not its agents': only the relay route brings those, and iroh carries none (decision 0142).
fn opened(shared: &Shared, table: &Table) -> String {
    let anywhere = table.agents.is_some() || !table.calls;
    let relay = table.calls.then_some(table.relay_token.as_str());
    link_to(shared, &table.id, &table.seat_token, relay, anywhere)
}

/// The link of table `id`; `anywhere` when it can be played from another network.
fn link_to(shared: &Shared, id: &str, token: &str, relay: Option<&str>, anywhere: bool) -> String {
    link::TableLink {
        host: &shared.config.link_host,
        port: shared.port,
        token,
        relay,
        table: id,
        dial: shared
            .config
            .remote
            .as_ref()
            .filter(|_| anywhere)
            .map(RemoteConfig::dial)
            .as_ref(),
    }
    .to_string()
}

fn not_found(id: &str) -> (StatusCode, Json<AdminError>) {
    refusal(
        StatusCode::NOT_FOUND,
        AdminErrorCode::NotFound,
        format!("No table {id} on this server; `nat20 ls` lists them."),
    )
}

async fn new_table(
    State(shared): State<Arc<Shared>>,
    ConnectInfo(from): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: String,
) -> AdminReply<TableOpened> {
    authorize(&shared, from, &headers)?;
    let request: NewTable = serde_json::from_str(&body).map_err(|error| {
        refusal(
            StatusCode::BAD_REQUEST,
            AdminErrorCode::BadRequest,
            format!("Not a new-table request: {error}."),
        )
    })?;
    let opened = open_table(&shared, request.source).await?;
    Ok((StatusCode::CREATED, Json(opened)))
}

/// Opens a new table that plays `asked`, and keeps its story when a phone can come back to it.
async fn open_table(
    shared: &Arc<Shared>,
    asked: TableSource,
) -> Result<TableOpened, (StatusCode, Json<AdminError>)> {
    let stop = shared.stop.child_token();
    // Cancelled unless the table opens: a refusal, or a request dropped while the party is
    // checked, ends the relay with it.
    let unopened = stop.clone().drop_guard();
    let relay = RelayHandle::spawn(stop.clone());
    let source = asked.clone();
    let opened_game = match asked {
        TableSource::Replay {
            tape,
            pace_ms,
            language,
        } => replay_game(&tape, pace_ms, language, &stop),
        TableSource::Adventure { .. } => live_game(shared, &source, None, &relay, &stop).await,
        TableSource::Arrivals { language, clerk } => {
            arrivals_game(shared, language, clerk, &relay, &stop)
        }
    };
    let game = opened_game?;
    unopened.disarm();
    let (seat, phone) = (game.seat.clone(), game.phone);
    let tokens = (token::fresh(), token::fresh());
    let story = game.story.clone().map(|run_dir| Story {
        table: 0,
        seat_token: tokens.0.clone(),
        relay_token: tokens.1.clone(),
        run_dir,
        openings: 0,
        outdated: false,
        title: game.title.clone(),
        source,
    });
    let (n, info, link) = register(shared, None, tokens, game, relay, stop);
    if let Some(story) = story
        && let Err(why) = shared.keep_story(Story { table: n, ..story })
    {
        eprintln!("nat20: t{n} will not outlive the server: {why}");
    }
    Ok(TableOpened {
        table: described(info, &seat, phone).await,
        link,
    })
}

/// Puts a started game at table `number`, or at the next free one, and gives that number with what
/// `/admin` says of the table. The table that was there, whose game is over, is put away.
fn register(
    shared: &Shared,
    number: Option<u64>,
    (seat_token, relay_token): (String, String),
    game: Game,
    relay: RelayHandle,
    stop: CancellationToken,
) -> (u64, TableInfo, String) {
    let mut registry = shared.tables.lock().expect("registry lock");
    let tokens = (seat_token, relay_token);
    put(shared, &mut registry, number, tokens, game, relay, stop)
}

/// [`register`] for whoever holds the registry already: what it checked there still holds when
/// the table is put in.
fn put(
    shared: &Shared,
    registry: &mut Registry,
    number: Option<u64>,
    (seat_token, relay_token): (String, String),
    game: Game,
    relay: RelayHandle,
    stop: CancellationToken,
) -> (u64, TableInfo, String) {
    let n = number.unwrap_or_else(|| {
        registry.next += 1;
        registry.next
    });
    let table = Table {
        id: format!("t{n}"),
        title: game.title,
        kind: game.kind,
        seat: game.seat,
        relay,
        agents: game.agents,
        seat_token,
        relay_token,
        phone: game.phone,
        calls: game.calls,
        stop,
        game: game.task.abort_handle(),
        saved: game.saved,
    };
    let (info, link) = (info(&table), opened(shared, &table));
    let _ = game.at.set(n);
    if let Some(before) = registry.tables.insert(n, table) {
        before.stop.cancel();
    }
    let mut games = shared.games.lock().expect("games lock");
    games.retain(|g| !g.is_finished());
    games.push(game.task);
    (n, info, link)
}

/// Opens the table of a story its phone came back to. Its page is there at once, and its game goes
/// on once the engine stands where it stood.
async fn open_story(shared: &Arc<Shared>, mut story: Story) -> Result<(), String> {
    let said = |(_, Json(error)): (StatusCode, Json<AdminError>)| error.message;
    story.openings += 1;
    // Written first: an opening's number is never used twice, whatever becomes of it.
    shared.keep_story(story.clone())?;
    let stop = shared.stop.child_token();
    let unopened = stop.clone().drop_guard();
    let relay = RelayHandle::spawn(stop.clone());
    let game = live_game(shared, &story.source, Some(&story), &relay, &stop)
        .await
        .map_err(said)?;
    if let Some(run_dir) = game.story.clone().filter(|now| *now != story.run_dir) {
        let before = std::mem::replace(&mut story.run_dir, run_dir);
        story.outdated = false;
        // The game stops when its new folder can't be written down: the old one is still known.
        shared.keep_story(story.clone())?;
        if let Some(shelf) = &shared.shelf {
            shelf.forget(&before);
        }
    }
    unopened.disarm();
    let tokens = (story.seat_token, story.relay_token);
    register(shared, Some(story.table), tokens, game, relay, stop);
    Ok(())
}

/// A table's game, started.
struct Game {
    title: String,
    kind: TableKind,
    seat: SeatHandle,
    agents: Option<AgentWire>,
    phone: bool,
    calls: bool,
    task: JoinHandle<()>,
    /// Where an arrivals game puts the id of the hero it saved; never set by another game.
    saved: Saved,
    /// The run's folder of a game its player can come back to.
    story: Option<PathBuf>,
    /// The table it is put at.
    at: Placed,
}

/// A recorded tape played to the phone.
fn replay_game(
    tape: &str,
    pace_ms: Option<u64>,
    language: Option<Language>,
    stop: &CancellationToken,
) -> Result<Game, (StatusCode, Json<AdminError>)> {
    let mut tape = Tape::read(Path::new(tape)).map_err(|why| {
        refusal(
            StatusCode::UNPROCESSABLE_ENTITY,
            AdminErrorCode::BadTape,
            why,
        )
    })?;
    if let Some(language) = language {
        tape.config.language = language;
    }
    let pace = Duration::from_millis(pace_ms.unwrap_or(replay::DEFAULT_PACE_MS));
    let title = tape.title();
    let seat = SeatHandle::spawn(tape.config, stop.clone());
    let task = tokio::spawn({
        let (seat, stop) = (seat.clone(), stop.clone());
        async move {
            // A stopped table's tape stops too, mid-pause or mid-ask.
            tokio::select! {
                () = replay::play(seat, tape.steps, pace) => {}
                () = stop.cancelled() => {}
            }
        }
    });
    Ok(Game {
        title,
        kind: TableKind::Replay,
        seat,
        agents: None,
        phone: true,
        calls: false,
        task,
        saved: Saved::default(),
        story: None,
        at: Placed::default(),
    })
}

/// A visit to the arrivals book (CON-90): the clerk asks, the phone answers. No model yet: own
/// words get his pen word ([`arrivals::ByTheBook`]).
fn arrivals_game(
    shared: &Arc<Shared>,
    language: Option<Language>,
    clerk: Option<ArrivalsClerk>,
    relay: &RelayHandle,
    stop: &CancellationToken,
) -> Result<Game, (StatusCode, Json<AdminError>)> {
    let bad = |why: String| {
        refusal(
            StatusCode::UNPROCESSABLE_ENTITY,
            AdminErrorCode::BadAdventure,
            why,
        )
    };
    let book = arrivals::Book::read(&shared.config.repo).map_err(bad)?;
    // The model's clerk: his prompt read now, so a bad checkout is refused before the table
    // opens. He thinks where the Narrator does (CON-129): on the phone, or here over its relay.
    let model = match clerk.unwrap_or(ArrivalsClerk::Model) {
        ArrivalsClerk::Book => None,
        ArrivalsClerk::Model => {
            let prompts = Prompts::from_files(&shared.config.repo.join("prompts")).map_err(bad)?;
            let pack = ModelClerk::pack(&prompts, live::MODEL, "medium");
            let run = format!("arrivals-{}", run_time());
            let tracer = shared.tracer(&run, &["arrivals"]);
            let traces = tracer.as_ref().map(|t| t.traces(prompts));
            let transport = Arc::new(RelayTransport::new(relay.clone()));
            let wire = AgentWire::here_traced(transport, traces);
            wire.carry(&pack).map_err(bad)?;
            Some((wire, tracer))
        }
    };
    let calls = model.is_some();
    let agents = model.as_ref().map(|(wire, _)| wire.clone());
    // A test table (`book`) keeps nothing; a real one saves the hero the book made.
    let save = model.is_some();
    let language = language.unwrap_or(Language::En);
    let title = match language {
        Language::En => "The arrivals book",
        Language::Ru => "Книга прибытий",
    }
    .to_string();
    let saved = Saved::default();
    let seat = SeatHandle::spawn(
        SeatConfig {
            run: "arrivals".into(),
            language,
            handle: "hero".into(),
            title: title.clone(),
            names: None,
            tape: None,
        },
        stop.clone(),
    );
    let task = tokio::spawn({
        let (seat, stop, saved) = (seat.clone(), stop.clone(), saved.clone());
        async move {
            // He opens the book when the phone sits down, as a tape starts.
            tokio::select! {
                () = seat.seated() => {}
                () = stop.cancelled() => return,
            }
            let lang = language.into();
            match model {
                Some((wire, tracer)) => {
                    let mut clerk = ModelClerk::new(wire);
                    // A quit while his call waits on the relay ends the visit too, not only one
                    // that answers an ask.
                    let made = tokio::select! {
                        made = arrivals::run(&seat, &book, lang, &mut clerk) => made,
                        () = seat.quit_asked() => None,
                        () = stop.cancelled() => None,
                    };
                    clerk.close().await;
                    keep(made.as_ref(), save, &saved);
                    traces_out(tracer).await;
                }
                None => {
                    let mut clerk = arrivals::ByTheBook;
                    let made = tokio::select! {
                        made = arrivals::run(&seat, &book, lang, &mut clerk) => made,
                        () = stop.cancelled() => None,
                    };
                    keep(made.as_ref(), save, &saved);
                }
            }
        }
    });
    Ok(Game {
        title,
        kind: TableKind::Arrivals,
        seat,
        agents,
        phone: true,
        calls,
        task,
        saved,
        story: None,
        at: Placed::default(),
    })
}

/// Saves the hero a closed book made, when `save`, says on the server's console where and how
/// to play them (CON-92), and puts the hero's id in `saved` for `/admin` (CON-106).
fn keep(made: Option<&arrivals::Made>, save: bool, saved: &Saved) {
    let Some(made) = made.filter(|_| save) else {
        return;
    };
    let kept = saved;
    match crate::made_hero::save_made(made) {
        Ok(saved) => {
            eprintln!(
                "nat20: {} is saved as {} ({}). Play them: nat20 new the_silent_mill --hero {}",
                made.name,
                saved.id,
                saved.dir.display(),
                saved.id
            );
            for r in &saved.refused {
                eprintln!("nat20:   the template's pick was kept: {r}");
            }
            let _ = kept.set(saved.id);
        }
        Err(why) => eprintln!("nat20: the hero {} was not saved: {why}", made.name),
    }
}

/// What a story opened again goes on from.
enum Back {
    /// Its last beat.
    Beat { save: Box<Save>, past: Box<Past> },
    /// The start of the scene it was in.
    Scene(Box<SceneSave>),
    /// Nothing: its save is of another format, by the build that wrote it.
    Another(SavedBy),
}

/// Looks at what `story` left, once no table writes there any more; `None` when it stopped before
/// its first save, and starts anew. An error deletes nothing: the phone may come again.
async fn look_back(
    shelf: &Shelf,
    story: &Story,
    stop: &CancellationToken,
) -> Result<(Hold, Option<Back>), String> {
    let run_dir = &story.run_dir;
    let hold = shelf.hold(run_dir, GAMES_GRACE).await?;
    // The wait for the folder can be long, and the server may have stopped meanwhile.
    if stop.is_cancelled() {
        return Err("the server is stopping".into());
    }
    if !run_dir.is_dir() {
        return Err(format!("its folder {} is not there", run_dir.display()));
    }
    let there = |name: &str| run_dir.join(name).exists();
    if there(SAVE_JSON) && !story.outdated {
        match last_beat(run_dir)? {
            Ok(back) => return Ok((hold, Some(back))),
            Err(why) => eprintln!("{}: the last beat does not open: {why}", run_dir.display()),
        }
    } else if !there(SAVE_JSON) && !there(SCENE_SAVE_JSON) {
        return Ok((hold, None));
    }
    let back = match SceneSave::read(run_dir)? {
        SceneStart::Save(save) => Back::Scene(save),
        SceneStart::Another(by) => Back::Another(by),
    };
    Ok((hold, Some(back)))
}

/// The save of the last beat in `run_dir`. The inner error says that it is damaged or another
/// build's, the outer that a file it stands on is not there now.
fn last_beat(run_dir: &Path) -> Result<Result<Back, String>, String> {
    let save = match Save::read(run_dir) {
        Ok(save) => Box::new(save),
        Err(why) => return Ok(Err(why)),
    };
    save.arrived(run_dir)?;
    let past = Past::read(run_dir, &save).map(Box::new);
    Ok(past.map(|past| Back::Beat { save, past }))
}

/// How a table's agents reach the model: through its phone, or with this server's ChatGPT sign-in.
fn way_to_the_model(
    shared: &Shared,
    phone: bool,
    relay: &RelayHandle,
) -> Result<SharedTransport, String> {
    if phone {
        return Ok(Arc::new(RelayTransport::new(relay.clone())));
    }
    let (Some(file), Some(direct)) = (&shared.config.token_file, &shared.direct) else {
        return Err("An all-AI table makes its model calls with this server's ChatGPT sign-in: start `nat20 serve` with NAT20_CHATGPT_TOKEN_FILE set, or sit at the table with a phone.".into());
    };
    // Read now, so a bad sign-in is refused before anything starts; the file is never quoted.
    read_token_file(file).map_err(|why| format!("NAT20_CHATGPT_TOKEN_FILE: {why}"))?;
    Ok(direct.clone())
}

/// A made hero's own saved party at this table (CON-155): where it is kept, the pack that plays
/// it and the hero's seat. It holds the party from the choice of how it starts until the
/// table's record of the run is written, so no other game reads that record half made.
struct OwnParty {
    dir: PathBuf,
    pack: String,
    seat: String,
    /// Whether the pack seats its company by role, and so starts the party.
    by_role: bool,
    /// The party, held until [`OwnParty::over`].
    held: Option<Party>,
}

impl OwnParty {
    /// The run is over, `played` to its report or failed: the table's record beside the party
    /// says whether it ended in play and whether the hero died in it. Only then is the party
    /// let go.
    fn over(self, played: Option<&RunReport>) {
        let ended = played.is_some_and(|report| report.stop.is_none());
        if let Err(why) = hero_party::over(&self.dir, &self.pack, ended, &self.seat) {
            eprintln!("{}: the party's record is not written: {why}", self.pack);
        }
        drop(self.held);
    }
}

/// How a live game starts its saved party.
enum PartyStarts {
    /// As asked for, or as a story that goes back has it: with the hero whose own it is.
    As(PartyChoice, Option<OwnParty>),
    /// As the table's record of the hero's own party says, read once the party is taken.
    Own(OwnStart),
}

/// What decides how a made hero's own party starts at a new table.
struct OwnStart {
    own: OwnParty,
    /// The hero's name, the pack's title and the title of the adventure after it, for a refusal.
    name: String,
    title: String,
    next: Option<String>,
    language: Language,
}

impl OwnStart {
    /// How the party starts, read while this game holds it; none for a hero who plays with no
    /// saved party.
    fn choice(&self) -> Result<Option<PartyChoice>, String> {
        let pack = (
            self.own.pack.as_str(),
            self.title.as_str(),
            self.next.as_deref(),
        );
        let (dir, by_role) = (&self.own.dir, self.own.by_role);
        hero_party::start(dir, &self.name, pack, by_role, self.language)
    }
}

/// A saved party's folder, its name there and how the game starts it.
type PartyAt = (PathBuf, String, PartyStarts);

/// Which saved party a live game of `source` plays and how it starts it: the one `party` names
/// in the checkout's `rosters/`, or a made hero's own in their folder (CON-155, prologue party
/// design H2). A story that goes `back` has its party in its save. A hero with no saved party
/// at a pack that starts none plays with none, and nothing is taken or written for them.
fn party_at(
    shared: &Shared,
    source: &TableSource,
    cast: &live::Cast,
    back: bool,
) -> Option<PartyAt> {
    let TableSource::Adventure {
        adventure,
        party,
        hero,
        language,
        ..
    } = source
    else {
        return None;
    };
    if let Some(asked) = party {
        let start = match asked.start.unwrap_or(PartyStart::Continue) {
            _ if back => PartyChoice::Continue,
            PartyStart::Continue => PartyChoice::Continue,
            PartyStart::New => PartyChoice::New,
            PartyStart::Again => PartyChoice::Again,
        };
        let rosters = shared.config.repo.join("rosters");
        return Some((rosters, asked.roster.clone(), PartyStarts::As(start, None)));
    }
    let (hero, seat) = (hero.as_ref()?, cast.hero_seat.as_ref()?);
    let (dir, by_role) = (hero_party::dir(hero), cast.seating.is_some());
    let saved = dir.join(format!("{}.json", hero_party::PARTY)).exists();
    if !saved && (back || !by_role) {
        return None;
    }
    let own = OwnParty {
        dir: dir.clone(),
        pack: adventure.clone(),
        seat: seat.0.clone(),
        by_role,
        held: None,
    };
    let start = if back {
        // The story's own party, which its save holds: only the leave to write it is taken.
        PartyStarts::As(PartyChoice::Continue, Some(own))
    } else {
        let name = cast.seat_names().get(&seat.0).cloned();
        let language = language.unwrap_or(Language::En);
        PartyStarts::Own(OwnStart {
            own,
            name: name.unwrap_or_else(|| hero.clone()),
            title: cast.title_in(language),
            next: cast.then_title_in(language),
            language,
        })
    };
    Some((dir, hero_party::PARTY.to_owned(), start))
}

/// The saved party this game plays, taken for it, read and checked before anything starts: a
/// bad one costs nothing, and one another game plays (in any process) is refused before it is read.
/// A story that goes `back` has its party in its save, and only the leave to write it is taken.
/// With the party come the seats its dead leave empty (API-122): a new story asks the engine
/// whom it builds, and a story opened again has the seats its save names, whoever has died
/// since it began. A made hero's own party comes with its record, begun here: how it starts is
/// read from that record only once the party is taken, and the party stays taken until the
/// record of this run is written.
async fn party_of(
    shared: &Shared,
    source: &TableSource,
    cast: &live::Cast,
    back: Option<&Back>,
) -> Result<(Option<Party>, Vec<String>, Option<OwnParty>), String> {
    let seated = match back {
        Some(Back::Beat { save, .. }) => Some(cast.empty_in(&save.agents)),
        Some(Back::Scene(save)) => Some(cast.empty_in(&save.agents)),
        _ => None,
    };
    let nothing = |seated: Option<Vec<String>>| Ok((None, seated.unwrap_or_default(), None));
    let Some((dir, name, start)) = party_at(shared, source, cast, back.is_some()) else {
        return nothing(seated);
    };
    let taken = Party::take(&dir, &name)?;
    let (start, mut own) = match start {
        PartyStarts::As(start, own) => (start, own),
        PartyStarts::Own(asked) => match asked.choice()? {
            Some(start) => (start, Some(asked.own)),
            None => return nothing(seated),
        },
    };
    let party = taken.read(start)?;
    let empty = match seated {
        Some(empty) => empty,
        // The engine's own checks of the saved party, before the table opens.
        None if back.is_none() => live::check_party(cast, &party).await?,
        None => Vec::new(),
    };
    if let Some(own) = &mut own {
        if back.is_none() {
            hero_party::began(&own.dir, &own.pack, own.by_role, &own.seat)?;
        }
        own.held = Some(party.clone());
    }
    Ok((Some(party), empty, own))
}

/// Who plays a live game of `source`, with nobody at the seats of `dead`: the ones a saved party
/// holds dead (API-122).
fn cast_of(shared: &Shared, source: &TableSource, dead: &[String]) -> Result<live::Cast, String> {
    let TableSource::Adventure {
        adventure,
        seat,
        party,
        table,
        hero,
        language,
    } = source
    else {
        return Err("Only an adventure is a live game.".into());
    };
    let (repo, phone) = (&shared.config.repo, at_a_phone(*seat));
    let dead = (dead, language.unwrap_or(Language::En));
    match hero {
        None => live::cast_without(repo, adventure, phone, table.as_ref(), dead),
        // A made hero sits in the world's table and plays their own saved party when they have
        // one (CON-92, CON-155): the human's at a phone, an AI player's at an all-AI table.
        Some(_) if table.is_some() || party.is_some() => Err(
            "A made hero sits in the world's table with their own party: not with a table or a saved party.".to_string(),
        ),
        Some(hero) => {
            let at = if phone { live::HeroAt::Phone } else { live::HeroAt::AiSeat };
            live::cast_hero_without(repo, adventure, (hero, at), dead)
        }
    }
}

fn at_a_phone(seat: Option<TableSeat>) -> bool {
    seat.unwrap_or(TableSeat::Phone) == TableSeat::Phone
}

/// A live game of an adventure (CON-54): the phone at the human's seat makes the model calls, or
/// nobody sits there and the server makes them with its ChatGPT sign-in. Its run folder is
/// `<adventure>-<time>/` in the server's runs folder, or the one `story` was played in before.
async fn live_game(
    shared: &Arc<Shared>,
    source: &TableSource,
    story: Option<&Story>,
    relay: &RelayHandle,
    stop: &CancellationToken,
) -> Result<Game, (StatusCode, Json<AdminError>)> {
    let bad = |why: String| {
        refusal(
            StatusCode::UNPROCESSABLE_ENTITY,
            AdminErrorCode::BadAdventure,
            why,
        )
    };
    start_live(shared, source, story, relay, stop)
        .await
        .map_err(bad)
}

/// The seat of `cast`'s human as the phone is told of it, in the run called `run`.
fn seat_config(
    cast: &live::Cast,
    language: Language,
    title: &str,
    run: String,
    tape: Option<PathBuf>,
) -> SeatConfig {
    SeatConfig {
        run,
        language,
        handle: cast.human.as_ref().map(|h| h.0.clone()).unwrap_or_default(),
        title: title.to_owned(),
        names: Some(cast.seat_names_in(language)),
        tape,
    }
}

/// A table's options before its own party and language: the seat's, with this server's limit
/// on quiet rounds where it sets one.
fn seats_options(stall_rounds: Option<u32>, phone: bool) -> live::LiveOptions {
    let options = live::LiveOptions::for_seat(phone);
    let stall_rounds = stall_rounds.unwrap_or(options.stall_rounds);
    live::LiveOptions {
        stall_rounds,
        ..options
    }
}

async fn start_live(
    shared: &Arc<Shared>,
    source: &TableSource,
    story: Option<&Story>,
    relay: &RelayHandle,
    stop: &CancellationToken,
) -> Result<Game, String> {
    let mut cast = cast_of(shared, source, &[])?;
    let TableSource::Adventure {
        adventure,
        seat,
        language,
        hero,
        ..
    } = source
    else {
        return Err("Only an adventure is a live game.".into());
    };
    let (phone, language) = (at_a_phone(*seat), language.unwrap_or(Language::En));
    let shelf = shared.shelf.as_ref().filter(|_| phone);
    let (hold, back) = match (shelf, story) {
        (Some(shelf), Some(story)) => {
            let (hold, back) = look_back(shelf, story, stop).await?;
            (Some(hold), back.map(|back| (back, story)))
        }
        _ => (None, None),
    };
    let title = cast.title_in(language);
    let seat_of = |cast: &live::Cast, run, tape| seat_config(cast, language, &title, run, tape);
    if let Some((Back::Another(by), story)) = &back {
        // Another name than the run's, so the phone draws the page from nothing.
        let config = seat_of(&cast, format!("{}.{}", story.name(), story.openings), None);
        return Ok(no_way_back(shared, story, by, config, stop));
    }
    let back_to = back.as_ref().map(|(back, _)| back);
    let (party, empty, own) = party_of(shared, source, &cast, back_to).await?;
    if !empty.is_empty() {
        // A saved party's dead have no seat (API-122).
        cast = cast_of(shared, source, &empty)?;
    }
    let transport = way_to_the_model(shared, phone, relay)?;
    let opening = story.map_or(0, |story| story.openings);
    let Start {
        run_dir,
        run,
        past,
        hold,
        reopen,
        again,
    } = start_of(shared, &cast, adventure, shelf, (hold, back)).await?;
    let config = seat_of(&cast, run, Some(run_dir.join(seat::SEAT_WIRE_JSONL)));
    let seat = SeatHandle::reopen(config, past, stop.clone());
    let options = live::LiveOptions {
        party,
        language,
        reopen,
        again,
        own: own.as_ref().and(hero.clone()),
        account: shared.config.account.clone(),
        ..seats_options(shared.config.stall_rounds, phone)
    };
    let seated = if phone { "phone" } else { "ai" };
    let tracer = shared.tracer(stories::run_name(&run_dir), &[adventure, seated]);
    let traces = tracer.as_ref().map(|t| t.traces(cast.prompts.clone()));
    let agents = AgentWire::here_traced(transport, traces);
    agents.number_from(opening);
    let kept = shelf.map(|_| run_dir.clone());
    let at = Placed::default();
    let after = After {
        shared: shared.clone(),
        own,
        run_dir: run_dir.clone(),
        kept: kept.is_some(),
        stop: stop.clone(),
        then: cast
            .pack
            .adventure
            .then
            .clone()
            .map(|then| (then, at.clone())),
        source: source.clone(),
    };
    let task = tokio::spawn({
        let (seat, stop, agents) = (seat.clone(), stop.clone(), agents.clone());
        async move {
            let at = phone.then_some(seat);
            let played = live::play(cast, options, &run_dir, agents, at.clone(), stop).await;
            after.over(played, at).await;
            drop(hold);
            traces_out(tracer).await;
        }
    });
    Ok(Game {
        title,
        kind: TableKind::Adventure,
        seat,
        agents: Some(agents),
        phone,
        calls: phone,
        task,
        saved: Saved::default(),
        story: kept,
        at,
    })
}

/// What a live game's task does once the game is over.
struct After {
    shared: Arc<Shared>,
    own: Option<OwnParty>,
    run_dir: PathBuf,
    /// Whether the story is kept for its player to come back to.
    kept: bool,
    /// The table's own stop.
    stop: CancellationToken,
    /// The adventure the pack names as the one that follows, and the table this game is at.
    then: Option<(String, Placed)>,
    source: TableSource,
}

impl After {
    /// The game is over, `played` to its report or failed: the hero's party gets its record, the
    /// story is forgotten once it came to its end, and the adventure that follows opens at this
    /// same table when the run said one does (CON-155, prologue party design H3).
    async fn over(mut self, played: Result<RunReport, live::Failed>, seat: Option<SeatHandle>) {
        // The party is let go here, before the adventure that follows takes it.
        if let Some(own) = self.own.take() {
            own.over(played.as_ref().ok());
        }
        let report = match played {
            Ok(report) => report,
            Err(failed) => {
                eprintln!("{}: the run failed: {failed}", self.run_dir.display());
                if failed.outdated {
                    self.shared.outdated(&self.run_dir);
                }
                // The page was told that a game follows, and the run failed after that.
                if let (Some(title), Some(seat)) = (&failed.then, &seat) {
                    let story = self.kept.then_some(StoryLeft::Waits);
                    self.takes_back(seat, title, story).await;
                }
                // No game is left to ask or to say anything: the phone is let go and may
                // come back, to a story that opens again.
                if self.kept {
                    self.stop.cancel();
                }
                return;
            }
        };
        eprintln!(
            "{}: the run ended: {}",
            self.run_dir.display(),
            report.ended
        );
        // Stopped early, by whatever, it goes on when its player comes back.
        if report.stop.is_some() {
            return;
        }
        let Some(title) = &report.then else {
            self.shared.story_over(&self.run_dir);
            return;
        };
        let opened = match self.next() {
            Some((n, source)) => go_on(self.shared.clone(), n, source, self.run_dir.clone()).await,
            None => Err("this table is not in the registry".to_string()),
        };
        if let Err(why) = opened {
            eprintln!("{}: {title} did not open: {why}", self.run_dir.display());
            self.shared.story_over(&self.run_dir);
            if let Some(seat) = &seat {
                self.takes_back(seat, title, None).await;
            }
        }
    }

    /// The page was told that `title` follows at this table, and it does not: one more `end`
    /// line takes that back, and says what becomes of the story that ended.
    async fn takes_back(&self, seat: &SeatHandle, title: &str, story: Option<StoryLeft>) {
        let text = words::Seat(seat_language(&self.source)).next_not_opened(title);
        let then = None;
        seat.show(TableEvent::End { text, story, then }).await;
    }

    /// The table this game is at and the game that follows there: the same seat, hero and
    /// language, in the adventure the pack names, with the hero's own party.
    fn next(&self) -> Option<(u64, TableSource)> {
        let (then, at) = self.then.as_ref()?;
        let TableSource::Adventure {
            seat,
            hero,
            language,
            ..
        } = &self.source
        else {
            return None;
        };
        let source = TableSource::Adventure {
            adventure: then.clone(),
            seat: *seat,
            party: None,
            table: None,
            hero: hero.clone(),
            language: *language,
        };
        Some((*at.get()?, source))
    }
}

/// The language a table of `source` plays in.
fn seat_language(source: &TableSource) -> Language {
    match source {
        TableSource::Adventure { language, .. } => language.unwrap_or(Language::En),
        _ => Language::En,
    }
}

/// Opens the adventure of `source` at table `n`, in place of the one that ended there in the run
/// `before` (CON-155, prologue party design H3): the same link and tokens, a new run. The game
/// is started and its story written down under its new run and adventure before the table is
/// put there, as a story opened again is: a game that can't be written down stops, and the
/// table stays as it was. Boxed: a game's task opens the next game, whose task may open another.
fn go_on(
    shared: Arc<Shared>,
    n: u64,
    source: TableSource,
    before: PathBuf,
) -> futures_util::future::BoxFuture<'static, Result<(), String>> {
    Box::pin(async move {
        let said = |(_, Json(error)): (StatusCode, Json<AdminError>)| error.message;
        // The table that ended, by its own stop: an operator who puts it away cancels that.
        let (tokens, was) = {
            let registry = shared.tables.lock().expect("registry lock");
            let table = registry.tables.get(&n).ok_or("the table is gone")?;
            let tokens = (table.seat_token.clone(), table.relay_token.clone());
            (tokens, table.stop.clone())
        };
        let stop = shared.stop.child_token();
        let unopened = stop.clone().drop_guard();
        let relay = RelayHandle::spawn(stop.clone());
        let game = live_game(&shared, &source, None, &relay, &stop)
            .await
            .map_err(said)?;
        // Whether the table still stands is read, the story written down and the table put in
        // under one hold of the registry: a table put away while the next game was made ready
        // stays away, and nothing falls between the look and the change.
        let mut registry = shared.tables.lock().expect("registry lock");
        if was.is_cancelled() || !registry.tables.contains_key(&n) {
            // The game made ready ends with its stop, which `unopened` cancels; the server
            // still waits for it when it closes.
            shared.games.lock().expect("games lock").push(game.task);
            return Err("the table was put away while the next adventure was made ready".into());
        }
        if let Some(run_dir) = game.story.clone() {
            let story = Story {
                table: n,
                seat_token: tokens.0.clone(),
                relay_token: tokens.1.clone(),
                run_dir,
                openings: 0,
                outdated: false,
                title: game.title.clone(),
                source,
            };
            if let Err(why) = shared.keep_story_in(&mut registry, story) {
                shared.games.lock().expect("games lock").push(game.task);
                return Err(why);
            }
        }
        if let Some(shelf) = &shared.shelf {
            shelf.forget(&before);
        }
        unopened.disarm();
        put(&shared, &mut registry, Some(n), tokens, game, relay, stop);
        Ok(())
    })
}

/// Where a live game starts from.
struct Start {
    run_dir: PathBuf,
    /// The run as the seat names it.
    run: String,
    past: Past,
    hold: Option<Hold>,
    reopen: Option<Box<Save>>,
    again: Option<Box<SceneSave>>,
}

/// A new run, or the one `back` goes on in. A story that goes on from a scene's start does it in
/// a run of its own, which has that save from the first: whatever comes of the opening, the story
/// is there.
async fn start_of(
    shared: &Shared,
    cast: &live::Cast,
    adventure: &str,
    shelf: Option<&Shelf>,
    (hold, back): (Option<Hold>, Option<(Back, &Story)>),
) -> Result<Start, String> {
    let again = match back {
        Some((Back::Beat { save, past }, story)) => {
            return Ok(Start {
                run_dir: story.run_dir.clone(),
                // Another name at each opening, so the phone draws the page from nothing.
                run: format!("{}.{}", story.name(), story.openings),
                past: *past,
                hold,
                reopen: Some(save),
                again: None,
            });
        }
        Some((Back::Scene(save), _)) => {
            live::check_again(cast, &save).await?;
            Some(save)
        }
        _ => None,
    };
    let run_dir = new_run(&shared.config.runs, adventure)?;
    if let Some(save) = &again {
        save.write(&run_dir)?;
    }
    let hold = match shelf {
        Some(shelf) => Some(shelf.hold(&run_dir, Duration::ZERO).await?),
        None => None,
    };
    Ok(Start {
        run: stories::run_name(&run_dir).to_owned(),
        run_dir,
        past: Past::default(),
        hold,
        reopen: None,
        again,
    })
}

/// The last page of a story this build can't open: one line that says so, and once the player has
/// it the story is forgotten.
fn no_way_back(
    shared: &Arc<Shared>,
    story: &Story,
    by: &SavedBy,
    config: SeatConfig,
    stop: &CancellationToken,
) -> Game {
    let (title, now) = (config.title.clone(), SavedBy::here().number);
    let text = words::Seat(config.language).cannot_go_on(&title, &by.number, &now);
    let seat = SeatHandle::spawn(config, stop.clone());
    let task = tokio::spawn({
        let (shared, seat, stop) = (shared.clone(), seat.clone(), stop.clone());
        let run_dir = story.run_dir.clone();
        async move {
            let story = Some(StoryLeft::Lost);
            let then = None;
            seat.show(TableEvent::End { text, story, then }).await;
            tokio::select! {
                sent = seat.page_sent() => if sent {
                    shared.story_over(&run_dir);
                },
                () = stop.cancelled() => {}
            }
        }
    });
    Game {
        title,
        kind: TableKind::Adventure,
        seat,
        agents: None,
        phone: true,
        calls: false,
        task,
        saved: Saved::default(),
        story: Some(story.run_dir.clone()),
        at: Placed::default(),
    }
}

/// A new run's folder, `<adventure>-<time>/` in `runs`.
fn new_run(runs: &Path, adventure: &str) -> Result<PathBuf, String> {
    // In full, since a story's file names it for a server started from another folder.
    let run_dir = std::path::absolute(runs.join(format!("{adventure}-{}", run_time())))
        .map_err(|e| format!("{}: {e}", runs.display()))?;
    std::fs::create_dir_all(&run_dir)
        .map_err(|e| format!("cannot make the run folder {}: {e}", run_dir.display()))?;
    Ok(run_dir)
}

/// Now as a run folder's name takes it: `2026-12-11T15-04-05-123Z`, as TS `runFolder` writes.
fn run_time() -> String {
    format!("{:.3}", jiff::Timestamp::now()).replace([':', '.'], "-")
}

/// `GET /admin/adventures` (CON-106): what the checkout can open, read off the runtime's threads.
async fn list_adventures(
    State(shared): State<Arc<Shared>>,
    ConnectInfo(from): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> AdminReply<AdventureList> {
    authorize(&shared, from, &headers)?;
    let repo = shared.config.repo.clone();
    let list = tokio::task::spawn_blocking(move || admin_lists::adventures(&repo))
        .await
        .unwrap_or(AdventureList { adventures: vec![] });
    Ok((StatusCode::OK, Json(list)))
}

/// `GET /admin/heroes` (CON-106): the heroes the arrivals book saved, newest first.
async fn list_heroes(
    State(shared): State<Arc<Shared>>,
    ConnectInfo(from): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> AdminReply<HeroList> {
    authorize(&shared, from, &headers)?;
    let roots = shared.config.art.clone();
    let list = tokio::task::spawn_blocking(move || admin_lists::heroes(&roots))
        .await
        .unwrap_or(HeroList { heroes: vec![] });
    Ok((StatusCode::OK, Json(list)))
}

/// `GET /admin/heroes/{id}/face` (CON-106): a character's face as `image/jpeg`, or 404.
async fn hero_face(
    State(shared): State<Arc<Shared>>,
    ConnectInfo(from): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    UrlPath(id): UrlPath<String>,
) -> Response {
    if let Err(refused) = authorize(&shared, from, &headers) {
        return refused.into_response();
    }
    hero_picture(&shared, id, "face", "image/jpeg", admin_lists::face).await
}

/// `GET /admin/heroes/{id}/doodle`: a character's pencil figure as `image/webp`, or 404.
async fn hero_doodle(
    State(shared): State<Arc<Shared>>,
    ConnectInfo(from): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    UrlPath(id): UrlPath<String>,
) -> Response {
    if let Err(refused) = authorize(&shared, from, &headers) {
        return refused.into_response();
    }
    hero_picture(&shared, id, "doodle", "image/webp", admin_lists::doodle).await
}

/// The file `find` names for a character, or 404 saying which picture is missing.
async fn hero_picture(
    shared: &Shared,
    id: String,
    what: &str,
    kind: &'static str,
    find: fn(&str, &ArtRoots) -> Option<PathBuf>,
) -> Response {
    let roots = shared.config.art.clone();
    let wanted = id.clone();
    let file = tokio::task::spawn_blocking(move || find(&wanted, &roots))
        .await
        .ok()
        .flatten();
    let bytes = match file {
        Some(file) => tokio::fs::read(file).await.ok(),
        None => None,
    };
    match bytes {
        Some(bytes) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, kind),
                (header::CACHE_CONTROL, "private, no-cache"),
            ],
            bytes,
        )
            .into_response(),
        None => refusal(
            StatusCode::NOT_FOUND,
            AdminErrorCode::NotFound,
            format!("No {what} for {id} on this machine."),
        )
        .into_response(),
    }
}

async fn list_tables(
    State(shared): State<Arc<Shared>>,
    ConnectInfo(from): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> AdminReply<TableList> {
    authorize(&shared, from, &headers)?;
    let rows: Vec<(TableInfo, SeatHandle, bool)> = {
        let registry = shared.tables.lock().expect("registry lock");
        registry
            .tables
            .values()
            .map(|t| (info(t), t.seat.clone(), t.phone))
            .collect()
    };
    let mut tables = Vec::with_capacity(rows.len());
    for (info, seat, phone) in rows {
        tables.push(described(info, &seat, phone).await);
    }
    Ok((StatusCode::OK, Json(TableList { tables })))
}

async fn show_table(
    State(shared): State<Arc<Shared>>,
    ConnectInfo(from): ConnectInfo<SocketAddr>,
    UrlPath(id): UrlPath<String>,
    headers: HeaderMap,
) -> AdminReply<TableOpened> {
    authorize(&shared, from, &headers)?;
    let table = shown(&shared, &id).await;
    let table = table.ok_or_else(|| not_found(&id))?;
    Ok((StatusCode::OK, Json(table)))
}

/// What `/admin` says of table `id`, or of its story while no table plays it.
async fn shown(shared: &Shared, id: &str) -> Option<TableOpened> {
    let (info, seat, phone, link) = {
        let registry = shared.tables.lock().expect("registry lock");
        let Some(table) = registry.get(id) else {
            return Some(asleep(shared, id, registry.asleep(id)?));
        };
        let link = opened(shared, table);
        (info(table), table.seat.clone(), table.phone, link)
    };
    Some(TableOpened {
        table: described(info, &seat, phone).await,
        link,
    })
}

/// What `/admin` says of a story no table plays: it waits for its phone.
fn asleep(shared: &Shared, id: &str, story: &Story) -> TableOpened {
    TableOpened {
        table: TableInfo {
            id: id.to_owned(),
            title: story.title.clone(),
            kind: TableKind::Adventure,
            state: TableState::Waiting,
            seated: false,
            hero: None,
        },
        link: link_to(
            shared,
            id,
            &story.seat_token,
            Some(&story.relay_token),
            true,
        ),
    }
}

/// Puts a table away. Its story, when it has one, stays, and opens again when its phone comes.
async fn stop_table(
    State(shared): State<Arc<Shared>>,
    ConnectInfo(from): ConnectInfo<SocketAddr>,
    UrlPath(id): UrlPath<String>,
    headers: HeaderMap,
) -> AdminReply<TableStopped> {
    authorize(&shared, from, &headers)?;
    let table = {
        let mut registry = shared.tables.lock().expect("registry lock");
        number(&id)
            .and_then(|n| registry.tables.remove(&n))
            .ok_or_else(|| not_found(&id))?
    };
    // The game ends as an operator stop: its actors close their sockets and end, and a live game
    // writes its run folder at its next decision.
    table.stop.cancel();
    Ok((StatusCode::OK, Json(TableStopped { id: table.id })))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hero's party stays taken until the table's record of its run is written (CON-155): a
    /// table that opens for the same hero meanwhile is refused, and never reads a record that
    /// still says the run goes on.
    #[test]
    fn a_heros_party_is_let_go_once_its_record_is_written() {
        let dir = std::env::temp_dir().join(format!("nat20-own-party-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let party = Party::open(&dir, hero_party::PARTY, PartyChoice::New).expect("taken");
        hero_party::began(&dir, "the_first_hour", true, "ilsa").expect("begun");
        let own = OwnParty {
            dir: dir.clone(),
            pack: "the_first_hour".into(),
            seat: "ilsa".into(),
            by_role: true,
            held: Some(party.clone()),
        };
        // The game's own copy goes when its run is over; the record is not written yet.
        drop(party);
        let refused = Party::take(&dir, hero_party::PARTY).expect_err("still taken");
        assert!(
            refused.contains("another table is playing this party"),
            "{refused}"
        );
        own.over(None);
        let record = hero_party::read(&dir).expect("read").expect("the record");
        assert!(!record.ended, "a run that failed did not end in play");
        assert_eq!(record.unfinished.as_deref(), Some("the_first_hour"));
        Party::take(&dir, hero_party::PARTY).expect("free once the record is written");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn story() -> Story {
        serde_json::from_value(serde_json::json!({
            "table": 1, "seat_token": "seat", "relay_token": "relay",
            "run_dir": "runs/the_silent_mill-1", "openings": 0, "title": "The Silent Mill",
            "source": {"kind": "adventure", "adventure": "the_silent_mill"},
        }))
        .expect("a story")
    }

    /// A stopped table's game still has its end to write and its traces to send. A phone that comes
    /// back meanwhile opens the story, and does not sit down at the table that is closing.
    #[tokio::test]
    async fn a_stopped_tables_story_is_asleep_before_its_game_has_ended() {
        let stop = CancellationToken::new();
        let config = SeatConfig {
            run: "the_silent_mill-1".into(),
            language: Language::En,
            handle: "bren".into(),
            title: "The Silent Mill".into(),
            names: None,
            tape: None,
        };
        let game = tokio::spawn(std::future::pending::<()>());
        let table = Table {
            id: "t1".into(),
            title: config.title.clone(),
            kind: TableKind::Adventure,
            seat: SeatHandle::spawn(config, stop.clone()),
            relay: RelayHandle::spawn(stop.clone()),
            agents: None,
            seat_token: "seat".into(),
            relay_token: "relay".into(),
            phone: true,
            calls: true,
            stop: stop.clone(),
            game: game.abort_handle(),
            saved: Saved::default(),
        };
        let mut registry = Registry::with(vec![story()]);
        registry.tables.insert(1, table);
        assert!(registry.asleep("t1").is_none(), "it is being played");
        stop.cancel();
        assert!(registry.asleep("t1").is_some(), "its phone may open it");
        game.abort();
    }

    /// The phone's second socket waits for the first to open the story, and the server stops
    /// meanwhile: the story is not opened again on the way out.
    #[tokio::test]
    async fn a_server_that_stops_opens_no_story() {
        let dir = std::env::temp_dir().join(format!("nat20-stopping-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (stop, nowhere) = (CancellationToken::new(), dir.join("nowhere"));
        let shared = Arc::new(Shared {
            config: ServerConfig {
                bind: IpAddr::from([127, 0, 0, 1]),
                port: 0,
                link_host: "127.0.0.1".into(),
                admin_token: "admin".into(),
                art: ArtRoots::of_studio(&nowhere),
                repo: nowhere.clone(),
                runs: nowhere,
                token_file: None,
                traces: None,
                remote: None,
                stories: Some(dir.clone()),
                account: None,
                stall_rounds: None,
            },
            port: 0,
            stop: stop.clone(),
            tables: Mutex::new(Registry::with(vec![story()])),
            connections: AtomicU64::new(0),
            etags: Etags::default(),
            direct: None,
            langfuse: None,
            games: Mutex::new(Vec::new()),
            shelf: Some(Shelf::new(dir.clone())),
            waking: tokio::sync::Mutex::new(()),
            away: None,
        });
        let first = shared.waking.lock().await;
        let headers = HeaderMap::new();
        let mut second = std::pin::pin!(wake(&shared, "t1", &headers, |_| true));
        assert!(futures_util::poll!(&mut second).is_pending(), "it waits");
        stop.cancel();
        drop(first);
        assert_eq!(second.await, Err(StatusCode::SERVICE_UNAVAILABLE));
        assert!(!dir.exists(), "no opening is written down");
    }

    /// A run's own limit on quiet rounds replaces the table's twelve, none at all included, and
    /// changes nothing else of the seat's options.
    #[test]
    fn a_servers_stall_limit_replaces_the_tables_own() {
        assert_eq!(seats_options(None, false).stall_rounds, 12);
        assert_eq!(seats_options(Some(40), false).stall_rounds, 40);
        assert_eq!(seats_options(Some(0), false).stall_rounds, 0);
        let (set, own) = (
            seats_options(Some(40), true),
            live::LiveOptions::for_seat(true),
        );
        assert_eq!(
            (set.dm, set.players, set.suggest),
            (own.dm, own.players, own.suggest)
        );
    }

    #[test]
    fn an_all_ai_table_takes_no_phone_from_outside() {
        assert!(Carrier::Remote.seats(true));
        assert!(!Carrier::Remote.seats(false));
        assert!(Carrier::Network.seats(false));
    }
}
