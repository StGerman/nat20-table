//! `nat20`: tables from the terminal (design `docs/design/rust-table-design.md` §5.4).
//!
//! `nat20 serve` runs the table server in this terminal; the other commands find it by
//! `~/.nat20/server.json` and ask its `/admin` routes on `127.0.0.1`. The server builds each
//! table's link; `new` and `qr` print it and its QR code as the server returned it.

use std::{
    net::IpAddr,
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};

use clap::{Parser, Subcommand};
use nat20_seat_contract::{
    AdminError, Language, NewTable, PartyStart, ServerFile, TableInfo, TableList, TableOpened,
    TableParty, TableSeat, TableSeats, TableSource, TableStopped,
};
use nat20_table::langfuse::{process_env, trace_keys};
use nat20_table::{
    art::ArtRoots,
    home, link, qr,
    remote::{self, RemoteConfig},
    server,
    stories::Shelf,
    token,
};
use reqwest::{Method, StatusCode};
use serde::de::DeserializeOwned;

mod cloud;

#[derive(Parser)]
#[command(name = "nat20", version, about = "Fine Print tables from the terminal")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Start the table server in this terminal and keep it running (Ctrl+C stops it).
    Serve {
        /// The port; the last server's when not given, or a free one if that is taken.
        #[arg(long, default_value_t = 0)]
        port: u16,
        /// Listen on this machine only: no phone can reach it.
        #[arg(long)]
        local: bool,
        /// The host a table's link names; this machine's address on the home network by default.
        #[arg(long)]
        host: Option<String>,
        /// Do not start unless a phone on any network can sit at a table. It can by default,
        /// through our relay, when the relay's token is in `~/.nat20/relay-token`; the link then
        /// also carries this server's key (CON-101). Without the flag, a server that has no token
        /// says so and serves the home network.
        #[arg(long, conflicts_with = "local")]
        remote: bool,
        /// The nat20-table checkout: its prompts, and `runs/` where each live game writes its run
        /// folder; the one this binary was built from by default. Adventures and the pictures
        /// `/art/` serves are read under its content root: `NAT20_STUDIO`, else its `studio/`
        /// once it has a `content.lock`, else the checkout (CON-60). The engine reads pregens and
        /// shared worlds from the build's content root and maps from the build checkout unless
        /// `NAT20_PREGENS_DIR`, `NAT20_MAPS_DIR` or `NAT20_WORLDS_DIR` say otherwise. An all-AI table calls the model with the ChatGPT sign-in in
        /// `NAT20_CHATGPT_TOKEN_FILE`.
        #[arg(long)]
        repo: Option<PathBuf>,
    },
    /// Open a new table and print its link and QR code.
    New {
        /// The adventure, a folder of the checkout's `scenarios/` (`the_silent_mill`); a live game
        /// whose Narrator and AI players are the model.
        #[arg(required_unless_present_any = ["replay", "arrivals"], conflicts_with_all = ["replay", "arrivals"])]
        adventure: Option<String>,
        /// The table's language, `en` or `ru`: a live game's Narrator and AI players write in it
        /// and the seat's words follow it (CON-82). Left out, a live game and the arrivals book
        /// play in English, and a replay keeps its tape's `hello`; a run folder's
        /// `seat-wire.jsonl` has none and plays in `en`.
        #[arg(long, value_parser = parse_language)]
        lang: Option<Language>,
        /// A visit to the arrivals book: the clerk on the model asks and writes the hero down; the
        /// phone at the table makes his calls (CON-90).
        #[arg(long, conflicts_with_all = ["replay", "seat", "roster", "table"])]
        arrivals: bool,
        /// Who sits at the human's seat: `phone` (the phone also makes the model calls) or `ai`
        /// (every character an AI player, the calls made with the server's ChatGPT sign-in).
        #[arg(long, value_parser = parse_seat, conflicts_with = "replay")]
        seat: Option<TableSeat>,
        /// Play the party saved as `rosters/<NAME>.json` of the server's checkout, and save it
        /// there on every exit.
        #[arg(long, value_name = "NAME", conflicts_with = "replay")]
        roster: Option<String>,
        /// Who sits, by character (`characters/<id>/`): the human's seat first, then the AI
        /// seats in order (`bren,torva,kit,ilsa`); the adventure's world's table when absent.
        #[arg(long, value_name = "HUMAN,AI…", value_parser = parse_table, conflicts_with = "replay")]
        table: Option<TableSeats>,
        /// A hero the arrivals book saved (its id, printed when the book closed), in the seat of
        /// the companion who shares the hero's trade (CON-92): at the phone's seat, or an AI
        /// player's with `--seat ai`.
        #[arg(long, value_name = "ID", conflicts_with_all = ["replay", "arrivals", "roster", "table"])]
        hero: Option<String>,
        /// Start the saved party over with the adventure's own characters.
        #[arg(long, requires = "roster", conflicts_with = "replay_journey")]
        new_party: bool,
        /// Play the saved party's last journey again from where it began.
        #[arg(long, requires = "roster")]
        replay_journey: bool,
        /// Play this recorded seat wire to the phone instead, with no model.
        #[arg(long, value_name = "SEAT-WIRE.JSONL")]
        replay: Option<PathBuf>,
        /// The pause between replayed events, in milliseconds.
        #[arg(long, value_name = "MS")]
        pace: Option<u64>,
    },
    /// List the tables the server holds.
    Ls,
    /// Print a table's link and QR code again.
    Qr {
        /// The table's id, as `nat20 ls` shows it.
        id: String,
    },
    /// Dial a table the way a phone on another network does, through the relay, and say whether it
    /// answers and how fast. Nobody is seated and the game notices nothing.
    Check {
        /// The table's id.
        id: String,
    },
    /// Stop a table. A phone's story stays, and opens again when the phone comes back to it.
    Stop {
        /// The table's id.
        id: String,
    },
    /// The cloud: the lobby, where players sign up and are given their tables (CON-73, CON-77).
    /// Its settings are in the environment (`deploy/fly/`).
    Lobby {
        /// The port Fly's proxy calls.
        #[arg(long, default_value_t = 8080)]
        port: u16,
        /// Tables that may run at once.
        #[arg(long, default_value_t = 8)]
        max_tables: u32,
    },
    /// The cloud: one game on a Machine of its own, started by the lobby and by nobody else.
    Game {
        /// Minutes the table waits with no phone at it before the story is put away.
        #[arg(long, default_value_t = 30.0)]
        idle: f64,
    },
    /// The cloud: a Machine of many games, started by the lobby and by nobody else (CON-169).
    Host {
        /// The port the lobby calls on Fly's private network.
        #[arg(long, default_value_t = 80)]
        port: u16,
        /// Games at once.
        #[arg(long, default_value_t = 16)]
        games: usize,
        /// Minutes it stays with no game.
        #[arg(long, default_value_t = 5.0)]
        empty: f64,
        /// Minutes a game waits with no phone at it.
        #[arg(long, default_value_t = 30.0)]
        idle: f64,
    },
    /// The cloud: load every adventure as a table does, and fail when one does not. The image is built with it (`deploy/fly/lobby/Dockerfile`).
    Packs,
    /// The cloud: list the accounts and the tables that run, on the lobby's own Machine.
    Accounts,
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let outcome = match cli.command {
        Command::Serve {
            port,
            local,
            host,
            remote,
            repo,
        } => serve(port, local, host, remote, repo).await,
        Command::New {
            adventure,
            lang,
            seat,
            roster,
            table,
            hero,
            new_party,
            replay_journey,
            arrivals,
            replay,
            pace,
        } => match (replay, adventure) {
            (Some(tape), _) => new_replay(tape, pace, lang).await,
            (None, _) if arrivals => new_arrivals(lang).await,
            (None, Some(adventure)) => {
                let party = roster.map(|roster| TableParty {
                    roster,
                    start: party_start(new_party, replay_journey),
                });
                new_game(adventure, seat, party, table, hero, lang).await
            }
            (None, None) => {
                Err("name an adventure, a tape with --replay, or --arrivals.".to_owned())
            }
        },
        Command::Ls => ls().await,
        Command::Qr { id } => {
            admin::<TableOpened>(Method::GET, &format!("/admin/tables/{id}"), None)
                .await
                .map(|opened| print_opened(&opened))
        }
        Command::Check { id } => check(&id).await,
        Command::Stop { id } => {
            admin::<TableStopped>(Method::DELETE, &format!("/admin/tables/{id}"), None)
                .await
                .map(|stopped| println!("Table {} stopped.", stopped.id))
        }
        Command::Lobby { port, max_tables } => cloud::lobby(port, max_tables).await,
        Command::Game { idle } => cloud::game(minutes(idle)).await,
        Command::Host {
            port,
            games,
            empty,
            idle,
        } => cloud::host(port, games, minutes(empty), idle).await,
        Command::Packs => cloud::packs(),
        Command::Accounts => cloud::accounts(),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("nat20: {why}");
            ExitCode::FAILURE
        }
    }
}

async fn serve(
    port: u16,
    local: bool,
    host: Option<String>,
    remote: bool,
    repo: Option<PathBuf>,
) -> Result<(), String> {
    if let Ok(Some(file)) = home::read()
        && answers(&file).await
    {
        return Err(format!(
            "a server already runs on port {} (process {}); `nat20 ls` lists its tables.",
            file.port, file.pid
        ));
    }
    let bind: IpAddr = if local {
        [127, 0, 0, 1].into()
    } else {
        [0, 0, 0, 0].into()
    };
    let link_host = host.unwrap_or_else(|| {
        if local {
            "127.0.0.1".to_owned()
        } else {
            link::lan_address().to_string()
        }
    });
    let repo = repo.unwrap_or_else(checkout);
    let art = ArtRoots::of_studio(&nat20_table::pack::studio());
    if !art.worlds.is_dir() {
        eprintln!(
            "nat20: no worlds/ at {}: tables will show no pictures; run `cargo run -p xtask -- studio`, or set $NAT20_STUDIO.",
            art.worlds.display()
        );
    }
    let stories = home::dir().ok().map(|dir| dir.join("stories"));
    let port = if port == 0 {
        port_again(bind, home::last_port(), stories.as_deref())
    } else {
        port
    };
    let from_anywhere = if local {
        None
    } else {
        anywhere(remote, RemoteConfig::of_this_machine())?
    };
    let admin_token = token::fresh();
    let (traces, tracing) = trace_keys(&process_env(), &repo);
    eprintln!("{tracing}");
    let config = server::ServerConfig {
        bind,
        port,
        link_host: link_host.clone(),
        admin_token: admin_token.clone(),
        art,
        runs: repo.join("runs"),
        repo,
        token_file: std::env::var_os("NAT20_CHATGPT_TOKEN_FILE").map(PathBuf::from),
        traces,
        remote: from_anywhere,
        stories,
        account: None,
        stall_rounds: None,
    };
    let (running, away) = start(config, remote).await?;
    let file = ServerFile {
        port: running.addr.port(),
        token: admin_token,
        pid: std::process::id(),
    };
    let path =
        home::write(&file).map_err(|error| format!("cannot write the server file: {error}"))?;
    if let Err(error) = home::keep_port(file.port) {
        eprintln!("nat20: the next server may take another port: {error}");
    }
    println!(
        "The table server listens on {}:{} (links name {link_host}); its admin token is in {}.",
        bind,
        file.port,
        path.display()
    );
    if !local {
        println!("Anyone on this network who has a table's link can sit at that table.");
    }
    if away {
        println!("A table's link works from any network while this Mac is awake.");
    }
    println!(
        "Open a table in another terminal: nat20 new the_silent_mill. Ctrl+C here stops the server."
    );
    let stop = running.stop.clone();
    tokio::select! {
        _ = tokio::signal::ctrl_c() => stop.cancel(),
        () = stop.cancelled() => {}
    }
    let _ = running.done.await;
    home::remove_own();
    println!("The table server stopped.");
    Ok(())
}

/// The nat20-table checkout this binary was built from.
fn minutes(minutes: f64) -> Duration {
    Duration::from_secs_f64(minutes.max(0.0) * 60.0)
}

fn checkout() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The port to listen on when none was asked for: the last server's, since the links of its stories
/// name it, or 0 for a free one. When it is taken, says which stories need their code scanned again.
fn port_again(bind: IpAddr, last: Option<u16>, stories: Option<&Path>) -> u16 {
    let Some(last) = last else { return 0 };
    let Err(why) = std::net::TcpListener::bind((bind, last)) else {
        return last;
    };
    eprintln!(
        "nat20: port {last}, the last server's, can't be used ({why}), so this one takes another."
    );
    let shelf = stories.map(|dir| Shelf::new(dir.to_owned()));
    for story in shelf.iter().flat_map(Shelf::stories) {
        let (id, title) = (story.table, story.title);
        eprintln!(
            "nat20: a phone that plays t{id}, {title}, on this network only scans its code again: nat20 qr t{id}"
        );
    }
    0
}

/// How this server is reached from other networks: `found`, or `None` with a line on stderr when it
/// can't be. Asked for by `--remote`, it is an error instead.
fn anywhere(
    asked: bool,
    found: Result<RemoteConfig, String>,
) -> Result<Option<RemoteConfig>, String> {
    match found {
        Ok(config) => Ok(Some(config)),
        Err(why) if asked => Err(why),
        Err(why) => {
            eprintln!("nat20: {HOME_ONLY}: {why}");
            Ok(None)
        }
    }
}

/// What a server says when a phone can reach it on the home network only.
const HOME_ONLY: &str = "the tables are open on this network only";

/// Starts the server, and says whether a phone on any network reaches it. One that can't open its
/// way there still serves the home network, unless `--remote` asked for more.
async fn start(
    mut config: server::ServerConfig,
    asked: bool,
) -> Result<(server::Running, bool), String> {
    let away = config.remote.is_some();
    let failed = match server::start(config.clone()).await {
        Ok(running) => return Ok((running, away)),
        Err(error) => format!("cannot listen: {error}"),
    };
    if !away || asked {
        return Err(failed);
    }
    config.remote = None;
    // A failure that has nothing to do with the other networks comes back the same.
    let running = server::start(config)
        .await
        .map_err(|error| format!("cannot listen: {error}"))?;
    eprintln!("nat20: {HOME_ONLY}: {failed}");
    Ok((running, false))
}

fn parse_seat(word: &str) -> Result<TableSeat, String> {
    match word {
        "phone" => Ok(TableSeat::Phone),
        "ai" => Ok(TableSeat::Ai),
        _ => Err("the seat is `phone` or `ai`".to_owned()),
    }
}

/// `--table bren,torva,kit,ilsa`: the human's seat first, then the AI seats in order.
fn parse_table(list: &str) -> Result<TableSeats, String> {
    let party: Vec<String> = list.split(',').map(|id| id.trim().to_owned()).collect();
    if party.iter().any(String::is_empty) {
        return Err("name the characters with commas between them, the human's seat first".into());
    }
    Ok(TableSeats {
        human: party.first().cloned(),
        party,
    })
}

fn parse_language(word: &str) -> Result<Language, String> {
    match word {
        "en" => Ok(Language::En),
        "ru" => Ok(Language::Ru),
        _ => Err("the language is `en` or `ru`".to_owned()),
    }
}

async fn new_replay(
    tape: PathBuf,
    pace_ms: Option<u64>,
    language: Option<Language>,
) -> Result<(), String> {
    // The server reads the tape where it runs: this machine, so its path is made whole here.
    let tape = std::fs::canonicalize(&tape)
        .map_err(|error| format!("cannot find {}: {error}", tape.display()))?;
    let opened = open(TableSource::Replay {
        tape: tape.to_string_lossy().into_owned(),
        pace_ms,
        language,
    })
    .await?;
    print_opened(&opened);
    Ok(())
}

async fn new_arrivals(language: Option<Language>) -> Result<(), String> {
    let opened = open(TableSource::Arrivals {
        language,
        clerk: None,
    })
    .await?;
    print_opened(&opened);
    Ok(())
}

/// How `--new-party` and `--replay-journey` start a saved party; `continue` when neither is given.
fn party_start(new_party: bool, replay_journey: bool) -> Option<PartyStart> {
    if new_party {
        Some(PartyStart::New)
    } else if replay_journey {
        Some(PartyStart::Again)
    } else {
        None
    }
}

async fn new_game(
    adventure: String,
    seat: Option<TableSeat>,
    party: Option<TableParty>,
    table: Option<TableSeats>,
    hero: Option<String>,
    language: Option<Language>,
) -> Result<(), String> {
    let opened = open(TableSource::Adventure {
        adventure,
        seat,
        party,
        table,
        hero,
        language,
    })
    .await?;
    if seat == Some(TableSeat::Ai) {
        println!(
            "Table {} ({}) plays with no phone; `nat20 ls` shows it, `nat20 stop {}` ends it.",
            opened.table.id, opened.table.title, opened.table.id
        );
    } else {
        print_opened(&opened);
    }
    Ok(())
}

/// Asks the server for a new table.
async fn open(source: TableSource) -> Result<TableOpened, String> {
    let body = serde_json::to_value(NewTable { source }).expect("requests serialize");
    admin(Method::POST, "/admin/tables", Some(body)).await
}

async fn check(id: &str) -> Result<(), String> {
    let opened: TableOpened = admin(Method::GET, &format!("/admin/tables/{id}"), None).await?;
    let reached = remote::reach(&opened.link)
        .await
        .map_err(|why| format!("a phone on another network can't sit at table {id}: {why}"))?;
    println!(
        "Table {id} answers through the relay: connected in {:.2} s, first answer in {:.2} s.",
        reached.connected.as_secs_f64(),
        reached.answered.as_secs_f64()
    );
    Ok(())
}

async fn ls() -> Result<(), String> {
    let list: TableList = admin(Method::GET, "/admin/tables", None).await?;
    if list.tables.is_empty() {
        println!("No tables. Open one with: nat20 new the_silent_mill");
    }
    for TableInfo {
        id,
        title,
        kind,
        state,
        seated,
        hero,
    } in list.tables
    {
        let seat = if seated { "phone seated" } else { "no phone" };
        let saved = hero.map(|h| format!("\tsaved {h}")).unwrap_or_default();
        println!(
            "{id}\t{}\t{}\t{seat}\t{title}{saved}",
            word(&kind),
            word(&state)
        );
    }
    Ok(())
}

/// An enum as the wire spells it: `replay`, `waiting`.
fn word<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn print_opened(opened: &TableOpened) {
    let table = &opened.table;
    println!("Table {} ({}): {}", table.id, table.title, opened.link);
    println!("Point the iPhone's camera at this code to sit at the table in Fine Print:");
    for line in qr::qr_lines(&link::code(&opened.link)) {
        println!("{line}");
    }
}

/// Whether a server answers at the file's port with its token.
async fn answers(file: &ServerFile) -> bool {
    request::<TableList>(file, Method::GET, "/admin/tables", None)
        .await
        .is_ok()
}

/// Asks the running server's `/admin`.
async fn admin<T: DeserializeOwned>(
    method: Method,
    path: &str,
    body: Option<serde_json::Value>,
) -> Result<T, String> {
    let file = home::read()
        .map_err(|error| format!("cannot read the server file: {error}"))?
        .ok_or("no server is running: start one with `nat20 serve`.")?;
    request(&file, method, path, body).await
}

async fn request<T: DeserializeOwned>(
    file: &ServerFile,
    method: Method,
    path: &str,
    body: Option<serde_json::Value>,
) -> Result<T, String> {
    let url = format!("http://127.0.0.1:{}{path}", file.port);
    let mut call = nat20_table::http::builder()
        // A stale server file may name a port something else holds; never wait on it forever.
        .timeout(Duration::from_secs(10))
        .no_proxy()
        .build()
        .map_err(|error| error.to_string())?
        .request(method, url)
        .bearer_auth(&file.token);
    if let Some(body) = body {
        call = call.json(&body);
    }
    let response = call
        .send()
        .await
        .map_err(|_| "the server does not answer: start one with `nat20 serve`.".to_owned())?;
    let status = response.status();
    let text = response.text().await.map_err(|error| error.to_string())?;
    if status.is_success() {
        serde_json::from_str(&text).map_err(|error| format!("the server's answer: {error}"))
    } else if let Ok(error) = serde_json::from_str::<AdminError>(&text) {
        Err(error.message)
    } else if status == StatusCode::UNAUTHORIZED {
        Err("the server refused the admin token.".into())
    } else {
        Err(format!("the server answered {status}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_way_from_other_networks_stops_only_a_server_asked_for_it() {
        let none = || Err("no relay token".to_owned());
        assert!(anywhere(false, none()).unwrap().is_none());
        assert_eq!(anywhere(true, none()).unwrap_err(), "no relay token");
    }
}
