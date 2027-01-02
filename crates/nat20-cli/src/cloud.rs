//! The cloud's two servers and what Stas asks of them (CON-77; design
//! `docs/design/cloud-host-fly-design.md`). Everything they need is in the environment, where Fly
//! puts a Machine's settings and the app's secrets; no secret is ever printed.

use std::{
    net::{Ipv4Addr, Ipv6Addr},
    sync::Arc,
    time::Duration,
};

use nat20_lobby::{
    Lobby, LobbyConfig,
    book::Book,
    fly::{self, Fly, FlyConfig},
    host::{self, FIRST_USER, HOST_PASS_VAR, HostConfig},
    machine::{self, LOBBY_VAR, MachineConfig, ORDER_VAR, PASS_VAR},
    pass::Passes,
    routes,
    s3::{Bucket, Kept},
    sign_in,
};
use nat20_table::{art::ArtRoots, home, remote::RemoteConfig};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

/// The ChatGPT sign-in an all-AI table on a Mac uses. Nobody's may be in the cloud (spec R9).
const SIGN_IN_VAR: &str = "NAT20_CHATGPT_TOKEN_FILE";

/// How long a new table may take until a phone can sit down at it: the image may have to come to
/// its host first. `deploy/fly/lobby/fly.toml` lets a request wait longer.
const PATIENCE: Duration = Duration::from_secs(100);

/// How long a table may take to write its end: as long as the table server gives its games, and
/// the call to the lobby after it.
const GRACE: Duration = Duration::from_secs(90);

/// A setting, or an error that names it and not its value.
fn need(name: &str) -> Result<String, String> {
    let set = std::env::var(name).ok().filter(|value| !value.is_empty());
    set.ok_or_else(|| format!("{name} is not set"))
}

fn or(name: &str, otherwise: &str) -> String {
    need(name).unwrap_or_else(|_| otherwise.to_owned())
}

/// Refuses to start beside a ChatGPT sign-in.
fn no_sign_in() -> Result<(), String> {
    match std::env::var_os(SIGN_IN_VAR) {
        None => Ok(()),
        Some(_) => Err(format!(
            "{SIGN_IN_VAR} is set: the cloud makes no model call with anybody's sign-in."
        )),
    }
}

/// Cancelled by Ctrl+C or by Fly as it stops the Machine.
fn stopped() -> Result<CancellationToken, String> {
    use tokio::signal::unix::{SignalKind, signal};
    let stop = CancellationToken::new();
    let hears = |kind| signal(kind).map_err(|e| format!("no signal can be heard: {e}"));
    let (mut term, mut int) = (
        hears(SignalKind::terminate())?,
        hears(SignalKind::interrupt())?,
    );
    let heard = stop.clone();
    tokio::spawn(async move {
        tokio::select! {
            _ = term.recv() => {}
            _ = int.recv() => {}
        }
        heard.cancel();
    });
    Ok(stop)
}

fn http() -> Result<reqwest::Client, String> {
    let client = nat20_table::http::builder().build();
    client.map_err(|e| format!("the HTTPS client did not start: {e}"))
}

/// The bucket the stories are kept in, and the lobby's key to it.
fn bucket() -> Result<Bucket, String> {
    Ok(Bucket::aws(
        need("NAT20_BUCKET")?,
        or("NAT20_BUCKET_REGION", "us-east-1"),
        need("AWS_ACCESS_KEY_ID")?,
        need("AWS_SECRET_ACCESS_KEY")?,
    ))
}

fn book() -> Result<std::path::PathBuf, String> {
    Ok(home::dir().map_err(|e| e.to_string())?.join("lobby.sqlite"))
}

/// `nat20 lobby`.
pub async fn lobby(port: u16, max_tables: u32) -> Result<(), String> {
    no_sign_in()?;
    let passes = Passes::new(&need("NAT20_LOBBY_KEY")?)?;
    let fly = FlyConfig {
        api: or("NAT20_FLY_API", fly::API),
        app: or("NAT20_GAMES_APP", "nat20-tables"),
        token: need("NAT20_FLY_TOKEN")?,
        region: or("FLY_REGION", "iad"),
        memory_mb: 512,
        lobby: need(LOBBY_VAR)?,
        passes: passes.clone(),
        patience: PATIENCE,
        grace: GRACE,
    };
    let config = LobbyConfig {
        book: book()?,
        studio: nat20_table::pack::studio(),
        max_tables,
        keys: or("NAT20_SIGN_IN_KEYS", sign_in::KEYS),
        // Every deploy makes one, under a label of its own.
        image: need("NAT20_GAME_IMAGE").or_else(|_| need("FLY_IMAGE_REF"))?,
        wires: nat20_runtime::wires::cloud().into(),
        behind_fly: std::env::var_os("FLY_APP_NAME").is_some(),
        passes,
    };
    println!("New games start from {}.", config.image);
    let stop = stopped()?;
    let lobby = Lobby::new(
        config,
        Arc::new(Fly::new(fly, http()?)),
        Arc::new(Kept {
            bucket: bucket()?,
            http: http()?,
        }),
    )?;
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port));
    let listener = listener.await.map_err(|e| format!("cannot listen: {e}"))?;
    println!("The lobby listens on port {port}.");
    let served = routes::serve(lobby, listener, stop).await;
    served.map_err(|e| format!("the lobby stopped: {e}"))
}

/// `nat20 packs`.
pub fn packs() -> Result<(), String> {
    let scenarios = nat20_table::pack::studio().join("scenarios");
    let read = std::fs::read_dir(&scenarios);
    let read = read.map_err(|e| format!("{}: {e}", scenarios.display()))?;
    let mut packs: Vec<_> = read.filter_map(|entry| Some(entry.ok()?.path())).collect();
    packs.retain(|pack| pack.join("adventure.json").exists());
    packs.sort();
    if packs.is_empty() {
        return Err(format!("{} holds no adventure", scenarios.display()));
    }
    for pack in packs {
        let problems = nat20_table::pack::load::load_pack(&pack).problems;
        if !problems.is_empty() {
            return Err(format!("{}: {}", pack.display(), problems.join("; ")));
        }
        println!("{}: loads", pack.display());
    }
    Ok(())
}

/// `nat20 game`.
pub async fn game(idle: Duration) -> Result<(), String> {
    no_sign_in()?;
    let order = serde_json::from_str(&need(ORDER_VAR)?);
    let order = order.map_err(|e| format!("{ORDER_VAR} is no order: {e}"))?;
    let config = MachineConfig {
        order,
        lobby: need(LOBBY_VAR)?,
        pass: need(PASS_VAR)?,
        remote: RemoteConfig::new_key(need("NAT20_RELAY_TOKEN")?),
        repo: crate::checkout(),
        art: ArtRoots::of_studio(&nat20_table::pack::studio()),
        home: home::dir().map_err(|e| e.to_string())?,
        idle,
    };
    println!("Table {} starts.", config.order.table);
    machine::run(config, http()?, stopped()?).await?;
    println!("The table is put away.");
    Ok(())
}

/// `nat20 host`. A game is this program again, as `nat20 game`.
pub async fn host(port: u16, games: usize, empty: Duration, idle: f64) -> Result<(), String> {
    no_sign_in()?;
    need("NAT20_RELAY_TOKEN")?;
    let program = std::env::current_exe().map_err(|e| format!("where am I: {e}"))?;
    let args = vec!["game".into(), "--idle".into(), idle.to_string()];
    let config = HostConfig {
        game: (program, args),
        pass: need(HOST_PASS_VAR)?,
        lobby: need(LOBBY_VAR)?,
        home: home::dir().map_err(|e| e.to_string())?,
        most: games,
        empty,
        grace: GRACE,
        // Only root gives its games users of their own; on a developer's machine they are theirs.
        first_user: rustix::process::geteuid().is_root().then_some(FIRST_USER),
    };
    // Fly's private network is IPv6.
    let listener = match TcpListener::bind((Ipv6Addr::UNSPECIFIED, port)).await {
        Ok(listener) => Ok(listener),
        Err(_) => TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await,
    };
    let listener = listener.map_err(|e| format!("cannot listen: {e}"))?;
    let at = listener.local_addr().map_err(|e| e.to_string())?;
    println!("The host listens on port {}.", at.port());
    let kept = host::run(config, listener, stopped()?).await;
    kept.map_err(|e| format!("the host stopped: {e}"))
}

/// `nat20 accounts`.
pub fn accounts() -> Result<(), String> {
    let file = book()?;
    if !file.exists() {
        return Err("no lobby keeps its book here.".into());
    }
    let book = Book::open(&file)?;
    let day = |at: i64| {
        jiff::Timestamp::from_second(at)
            .unwrap_or_default()
            .to_string()
    };
    for account in book.accounts()? {
        println!(
            "{}\t{}\t{}\tsince {}\tseen {}\t{} tables{}",
            account.id,
            account.name.unwrap_or_else(|| "-".into()),
            account.email.unwrap_or_else(|| "-".into()),
            day(account.created),
            day(account.last_seen),
            account.tables_opened,
            if account.deleting { "\tdeleting" } else { "" }
        );
    }
    for table in book.tables()? {
        println!("table {}\tof {}", table.id, table.account);
    }
    Ok(())
}
