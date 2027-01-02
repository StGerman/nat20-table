//! The lobby's routes (`nat20-seat-contract::lobby`; `contract/protocol.md` §10). There is no
//! `/admin` among them: what Stas asks is asked on the lobby's own machine.

use std::{
    io,
    net::{IpAddr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use axum::{
    Json, Router,
    body::Bytes,
    extract::{ConnectInfo, DefaultBodyLimit, Path, Query, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use nat20_seat_contract::{
    AccountDeleted, GameHeard, GameHero, GameLeft, GameReady, GameStore, Language, LobbyError,
    LobbyErrorCode, OfferList, OpenQuery, OpenStory, OwnHeroList, SignUp, SignUpNonce, SignedUp,
    StoryDeleted, StoryList, StoryOpened,
};
use nat20_table::{art, token};
use serde::Deserialize;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use crate::{
    Lobby,
    book::{Hero, NONCE_LIFE},
    now,
    open::NotOpened,
    sign_in::NoSignIn,
};

/// The largest body: an ID token is a few KB.
const BODY: usize = 32 * 1024;

/// The same for a hero with their party, which a Machine of ours sends.
const HERO: usize = 2 * 1024 * 1024;

/// How often a lobby that is awake goes on with the deletions it could not finish and looks for
/// tables that are nobody's.
const FINISH: Duration = Duration::from_secs(10 * 60);

/// A refusal, as it is answered.
#[derive(Debug)]
struct Refusal(LobbyErrorCode, String);

type Answer<T> = Result<Json<T>, Refusal>;

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        let Refusal(code, message) = self;
        let status = match code {
            LobbyErrorCode::BadRequest => StatusCode::BAD_REQUEST,
            LobbyErrorCode::BadSignIn | LobbyErrorCode::NoAccount => StatusCode::UNAUTHORIZED,
            LobbyErrorCode::NoStory | LobbyErrorCode::NotFound => StatusCode::NOT_FOUND,
            LobbyErrorCode::HeroBusy | LobbyErrorCode::OtherBuild => StatusCode::CONFLICT,
            LobbyErrorCode::TooMany => StatusCode::TOO_MANY_REQUESTS,
            LobbyErrorCode::HostBusy | LobbyErrorCode::Unavailable => {
                StatusCode::SERVICE_UNAVAILABLE
            }
        };
        (status, Json(LobbyError { code, message })).into_response()
    }
}

/// Something of ours failed: why is for the log, and the caller hears only that it did.
impl From<String> for Refusal {
    fn from(why: String) -> Self {
        eprintln!("nat20-lobby: {why}");
        let message = "The lobby could not do that just now; try again in a few minutes.";
        Refusal(LobbyErrorCode::Unavailable, message.into())
    }
}

fn refuse(code: LobbyErrorCode, message: &str) -> Refusal {
    Refusal(code, message.to_owned())
}

/// The lobby's routes.
pub fn routes(lobby: Arc<Lobby>) -> Router {
    let with_hero = DefaultBodyLimit::max(HERO);
    Router::new()
        .route("/nonce", get(nonce))
        .route("/signup", post(sign_up))
        .route("/adventures", get(adventures))
        .route("/heroes", get(heroes))
        .route("/art/{*path}", get(picture))
        .route("/stories", get(stories))
        .route("/stories/{id}", delete(delete_story))
        .route("/open", post(open))
        .route("/account", delete(delete_account))
        .layer(middleware::from_fn_with_state(lobby.clone(), limited))
        // The tables' Machines may share one address, and a table that can't say how it left is a
        // story lost: they are not counted.
        .route("/games/{table}/store", post(store))
        .route("/games/{table}/ready", post(ready))
        .layer(DefaultBodyLimit::max(BODY))
        .route("/games/{table}/left", post(left).layer(with_hero))
        .route("/games/{table}/hero", post(hero).layer(with_hero))
        .with_state(lobby)
}

/// Serves the lobby on `listener` until `stop`.
pub async fn serve(
    lobby: Arc<Lobby>,
    listener: TcpListener,
    stop: CancellationToken,
) -> io::Result<()> {
    let (finishing, ended) = (lobby.clone(), stop.clone());
    tokio::spawn(ended.run_until_cancelled_owned(async move {
        loop {
            for done in [
                finishing.finish_deletions().await,
                finishing.tidy().await,
                finishing.keep_builds().await,
            ] {
                if let Err(why) = done {
                    eprintln!("nat20-lobby: {why}");
                }
            }
            tokio::time::sleep(FINISH).await;
        }
    }));
    let service = routes(lobby).into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, service)
        .with_graceful_shutdown(stop.cancelled_owned())
        .await
}

/// Refuses an address that asks too often.
async fn limited(
    State(lobby): State<Arc<Lobby>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    // Fly's proxy writes this header itself, over any the caller sent.
    let told = request.headers().get("fly-client-ip");
    let told = told.and_then(|v| v.to_str().ok()?.parse::<IpAddr>().ok());
    let from = told.filter(|_| lobby.config.behind_fly);
    if lobby.limit.lets(from.unwrap_or(peer.ip()), now()) {
        next.run(request).await
    } else {
        refuse(LobbyErrorCode::TooMany, "Too many requests; wait a minute.").into_response()
    }
}

/// The body as `T`. Its faults are said without its words, which may be a token's.
fn read<T: for<'a> Deserialize<'a>>(body: &Bytes) -> Result<T, Refusal> {
    serde_json::from_slice(body).map_err(|_| {
        refuse(
            LobbyErrorCode::BadRequest,
            "Not a request this lobby reads.",
        )
    })
}

/// What the caller shows to be let in.
fn bearer(headers: &HeaderMap) -> Option<&str> {
    let given = headers.get(header::AUTHORIZATION)?;
    given.to_str().ok()?.strip_prefix("Bearer ")
}

/// The account that asks.
fn account(lobby: &Lobby, headers: &HeaderMap) -> Result<String, Refusal> {
    let found = match bearer(headers) {
        Some(token) => lobby.book.account(token, now())?,
        None => None,
    };
    found.ok_or_else(|| refuse(LobbyErrorCode::NoAccount, "No account has this token."))
}

async fn nonce(State(lobby): State<Arc<Lobby>>) -> Answer<SignUpNonce> {
    let nonce = token::fresh();
    lobby.book.keep_nonce(&nonce, now())?;
    Ok(Json(SignUpNonce {
        nonce,
        expires_in_s: NONCE_LIFE,
    }))
}

async fn sign_up(State(lobby): State<Arc<Lobby>>, body: Bytes) -> Answer<SignedUp> {
    let asked: SignUp = read(&body)?;
    let bad = |why: &str| {
        let message = format!("This sign-in is not good here: {why}.");
        Refusal(LobbyErrorCode::BadSignIn, message)
    };
    let who = lobby
        .sign_ins
        .read(&asked.id_token, &asked.client_id, now());
    let who = who.await.map_err(|no| match no {
        NoSignIn::Bad(why) => bad(why),
        NoSignIn::NoKeys(why) => why.into(),
    })?;
    let account_token = token::fresh();
    if !lobby.book.sign_up(&who, &account_token, now())? {
        return Err(bad("its nonce is not ours, or is spent"));
    }
    Ok(Json(SignedUp { account_token }))
}

#[derive(Deserialize)]
struct InLanguage {
    language: Option<Language>,
}

async fn adventures(
    State(lobby): State<Arc<Lobby>>,
    Query(asked): Query<InLanguage>,
    headers: HeaderMap,
) -> Answer<OfferList> {
    account(&lobby, &headers)?;
    let studio = lobby.config.studio.clone();
    let language = asked.language.unwrap_or(Language::En);
    let offers =
        tokio::task::spawn_blocking(move || nat20_table::offers::offers(&studio, language));
    Ok(Json(offers.await.map_err(|e| e.to_string())?))
}

async fn heroes(State(lobby): State<Arc<Lobby>>, headers: HeaderMap) -> Answer<OwnHeroList> {
    let account = account(&lobby, &headers)?;
    let heroes = lobby.book.heroes(&account)?;
    Ok(Json(OwnHeroList {
        heroes: heroes.into_iter().map(Hero::listed).collect(),
    }))
}

/// A character's face or pencil figure, for a screen that has no table yet.
async fn picture(
    State(lobby): State<Arc<Lobby>>,
    Path(path): Path<String>,
    headers: HeaderMap,
) -> Result<Response, Refusal> {
    account(&lobby, &headers)?;
    let (studio, asked) = (lobby.config.studio.clone(), path.clone());
    let read = tokio::task::spawn_blocking(move || {
        // A place's picture waits until its story has come there, at the table.
        let of_someone = asked.starts_with("portraits/") || asked.starts_with("heroes/");
        let file = art::file_of(&asked, &art::ArtRoots::of_studio(&studio));
        std::fs::read(file.filter(|_| of_someone)?).ok()
    });
    let body = read.await.map_err(|e| e.to_string())?;
    let body = body.ok_or_else(|| refuse(LobbyErrorCode::NotFound, "No such picture."))?;
    let kind = match path.ends_with(".webp") {
        true => "image/webp",
        false => "image/jpeg",
    };
    let headers = [
        (header::CONTENT_TYPE, HeaderValue::from_static(kind)),
        (
            header::CACHE_CONTROL,
            HeaderValue::from_static("private, max-age=86400"),
        ),
    ];
    Ok((headers, body).into_response())
}

async fn stories(State(lobby): State<Arc<Lobby>>, headers: HeaderMap) -> Answer<StoryList> {
    let account = account(&lobby, &headers)?;
    let stories = lobby.book.stories(&account)?;
    Ok(Json(StoryList { stories }))
}

/// Whether the app may have made up `request`.
fn well_formed(request: &str) -> bool {
    let plain = |c: u8| c.is_ascii_alphanumeric() || c == b'-';
    (1..=64).contains(&request.len()) && request.bytes().all(plain)
}

/// Runs `what` to its end, also when the phone that asked is gone meanwhile.
async fn whole<T: Send + 'static>(
    what: impl Future<Output = T> + Send + 'static,
) -> Result<T, String> {
    tokio::spawn(what).await.map_err(|e| e.to_string())
}

async fn open(
    State(lobby): State<Arc<Lobby>>,
    Query(app): Query<OpenQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Answer<StoryOpened> {
    let account = account(&lobby, &headers)?;
    let ask: OpenStory = read(&body)?;
    if let OpenStory::New { request, .. } = &ask
        && !well_formed(request)
    {
        let why = "A request's id is 1 to 64 letters, digits and dashes.";
        return Err(refuse(LobbyErrorCode::BadRequest, why));
    }
    let opened =
        whole(async move { lobby.open(&account, ask, app.wires.as_deref()).await }).await?;
    opened.map(Json).map_err(|why| match why {
        NotOpened::NoAccount => refuse(LobbyErrorCode::NoAccount, "No account has this token."),
        NotOpened::NoStory => refuse(LobbyErrorCode::NoStory, "No such story goes on."),
        NotOpened::NotFound(what) => {
            Refusal(LobbyErrorCode::NotFound, format!("It can't begin: {what}."))
        }
        NotOpened::HeroBusy => {
            let why = "The hero is in a story that has not ended.";
            refuse(LobbyErrorCode::HeroBusy, why)
        }
        NotOpened::OtherBuild => {
            let why = "No table here speaks this app's wires and can open it.";
            refuse(LobbyErrorCode::OtherBuild, why)
        }
        NotOpened::Busy => {
            let why = "As many tables run as may; try again later.";
            refuse(LobbyErrorCode::HostBusy, why)
        }
        NotOpened::Failed(why) => format!("a table did not open: {why}").into(),
    })
}

async fn delete_story(
    State(lobby): State<Arc<Lobby>>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Answer<StoryDeleted> {
    let account = account(&lobby, &headers)?;
    let story = id.clone();
    if whole(async move { lobby.delete_story(&account, &story).await }).await?? {
        Ok(Json(StoryDeleted { id }))
    } else {
        Err(refuse(LobbyErrorCode::NoStory, "No such story."))
    }
}

async fn delete_account(
    State(lobby): State<Arc<Lobby>>,
    headers: HeaderMap,
) -> Answer<AccountDeleted> {
    let account = account(&lobby, &headers)?;
    let done = whole(async move { lobby.delete_account(&account).await }).await??;
    Ok(Json(AccountDeleted { done }))
}

/// Refuses whoever is not the Machine of `table`.
fn its_machine(lobby: &Lobby, table: &str, headers: &HeaderMap) -> Result<(), Refusal> {
    let known = bearer(headers).is_some_and(|given| lobby.config.passes.is(table, given));
    let why = "Not the Machine of this table.";
    known
        .then_some(())
        .ok_or_else(|| refuse(LobbyErrorCode::NoAccount, why))
}

async fn store(
    State(lobby): State<Arc<Lobby>>,
    Path(table): Path<String>,
    headers: HeaderMap,
) -> Answer<GameStore> {
    its_machine(&lobby, &table, &headers)?;
    let opening = lobby.book.opening(&table)?;
    let opening =
        opening.ok_or_else(|| refuse(LobbyErrorCode::NoStory, "This table plays no story now."))?;
    let store = lobby.records.store(&opening).await?;
    let hero = lobby.book.hero_at(&table)?;
    Ok(Json(GameStore { hero, ..store }))
}

async fn hero(
    State(lobby): State<Arc<Lobby>>,
    Path(table): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Answer<GameHeard> {
    its_machine(&lobby, &table, &headers)?;
    let hero: GameHero = read(&body)?;
    lobby.book.keep_hero(&table, &hero)?;
    Ok(Json(GameHeard { wanted: true }))
}

async fn ready(
    State(lobby): State<Arc<Lobby>>,
    Path(table): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Answer<GameHeard> {
    its_machine(&lobby, &table, &headers)?;
    let GameReady { link } = read(&body)?;
    let wanted = lobby.games.ready(&table, link);
    if wanted {
        // Before it is told so: whatever becomes of `/open`, it may save from here on.
        lobby.book.may_save(&table)?;
    }
    Ok(Json(GameHeard { wanted }))
}

async fn left(
    State(lobby): State<Arc<Lobby>>,
    Path(table): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Answer<GameHeard> {
    its_machine(&lobby, &table, &headers)?;
    let said: GameLeft = read(&body)?;
    lobby.left(&table, &said)?;
    // Its Machine goes once it is answered, and only then is its place free.
    tokio::spawn(async move {
        if let Err(why) = lobby.clear(&table).await {
            eprintln!("nat20-lobby: table {table} is not gone yet: {why}");
        }
    });
    Ok(Json(GameHeard { wanted: false }))
}
