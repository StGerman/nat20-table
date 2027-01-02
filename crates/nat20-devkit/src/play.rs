//! `nat20-dev play <adventure>`: one live game on the Rust table, start to end, then what a run's
//! end did in the TS table's `game/src/play/full.ts`: the roll audit and leak scan, Dina's digest and the upload.
//! It runs its own table server in this process, so it needs no `nat20 serve`, and leaves any
//! running one alone: the game writes into a folder of its own under `runs/`, moved into `runs/`
//! once the server stops, so another table writing there is never taken for this one. A made
//! hero's game may go on to the adventure that follows at the same table (CON-155): that is a
//! second run folder, followed, checked and moved as the first.

use std::fs;
use std::io::{BufRead, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use nat20_seat_contract::{
    AdminError, Language, NewTable, TableOpened, TableParty, TableSeat, TableSeats, TableSource,
    TableState,
};
use nat20_table::{art::ArtRoots, langfuse::LangfuseKeys, link, qr, server, token};
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::sync::Notify;

use crate::runs::{RUNS_REPO_ENV, Uploaded, default_clone, upload};
use crate::{audit, digest};

/// How long a phone's table stays open after its game ends, so pages first opened then (the map,
/// People) still draw their pictures, as the TS driver kept it (`STAY_OPEN_MS`).
pub const STAY_OPEN: Duration = Duration::from_secs(30 * 60);
/// How long a stopped game may take to write its run folder before the play says it is short.
const WRITTEN_GRACE: Duration = Duration::from_secs(90);
/// How long the time in a run folder's name is: `2026-12-30T17-42-40-273Z`.
const RUN_TIME_LEN: usize = 24;
/// Status looks that fail in a row before the play says so.
const LOOKS_BEFORE_A_WORD: u32 = 5;

/// Where the run goes once it is checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadTo {
    /// To this runs repo.
    Repo(String),
    /// Nowhere: `--no-upload`.
    Declined,
    /// Nowhere: no `--upload` and no `$NAT20_RUNS_REPO`.
    NotSet,
}

/// How a play goes.
#[derive(Debug, Clone)]
pub struct PlayOptions {
    /// The adventure, a folder of the checkout's `scenarios/`.
    pub adventure: String,
    /// Who sits at the human's seat.
    pub seat: TableSeat,
    /// The saved party the game plays and saves (API-45), in the checkout's `rosters/`.
    pub party: Option<TableParty>,
    /// Who sits (MAP-47); the adventure's world's table when absent.
    pub table: Option<TableSeats>,
    /// A made hero the arrivals book saved (CON-92), by id: the human's at a phone's seat, an
    /// AI player's at an all-AI table.
    pub hero: Option<String>,
    /// The run's language (CON-82); English when absent.
    pub language: Option<Language>,
    /// Listen on this machine only (an all-AI table always does: nobody needs to reach it).
    pub local: bool,
    /// The checkout: its adventures, prompts and art.
    pub repo: PathBuf,
    /// Where run folders go: the checkout's `runs/`.
    pub runs: PathBuf,
    /// The ChatGPT sign-in an all-AI table calls the model with (`NAT20_CHATGPT_TOKEN_FILE`).
    pub token_file: Option<PathBuf>,
    /// The Langfuse project the game's agent turns are traced to, if any.
    pub traces: Option<LangfuseKeys>,
    /// Where the run goes once it is checked.
    pub upload: UploadTo,
    /// How long a phone's table stays open after its game ends.
    pub stay_open: Duration,
    /// Quiet rounds before an all-AI table stops as stalled; the table's own limit when absent.
    pub stall_rounds: Option<u32>,
}

/// What the play printed, and whether its checks passed.
pub struct Played {
    /// The run folder; the last one, when the game went on to the adventure that follows.
    pub run: PathBuf,
    /// Whether the run ended without a crash and the audit and the digest passed.
    pub passed: bool,
}

async fn admin<T: DeserializeOwned>(
    port: u16,
    token: &str,
    method: Method,
    path: &str,
    body: Option<&NewTable>,
) -> Result<T, String> {
    let mut call = nat20_table::http::builder()
        .timeout(Duration::from_secs(30))
        .no_proxy()
        .build()
        .map_err(|e| e.to_string())?
        .request(method, format!("http://127.0.0.1:{port}{path}"))
        .bearer_auth(token);
    if let Some(body) = body {
        call = call.json(body);
    }
    let reply = call.send().await.map_err(|e| e.to_string())?;
    let status = reply.status();
    let text = reply.text().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(serde_json::from_str::<AdminError>(&text).map_or_else(
            |_| format!("the table server answered {status}: {text}"),
            |e| e.message,
        ));
    }
    serde_json::from_str(&text).map_err(|e| format!("the server's answer: {e}"))
}

/// The scenes a live run has opened so far, read from its transcript as it grows; the newest
/// run's, once the game has gone on to the adventure that follows.
struct Progress {
    started: Instant,
    run: Option<PathBuf>,
    read: u64,
}

impl Progress {
    /// Says each scene the run opened since the last look, with the minutes since the play began.
    fn follow(&mut self, run_dir: &Path, say: &mut impl FnMut(&str)) {
        let Some(run) = run_folders(run_dir).pop() else {
            return;
        };
        if self.run.as_ref() != Some(&run) {
            (self.run, self.read) = (Some(run.clone()), 0);
        }
        let Ok(mut file) = fs::File::open(run.join("transcript.jsonl")) else {
            return;
        };
        if file.seek(SeekFrom::Start(self.read)).is_err() {
            return;
        }
        let mut reader = std::io::BufReader::new(file);
        let mut line = String::new();
        // Only whole lines: a line still being written is read on the next look.
        while reader.read_line(&mut line).is_ok_and(|n| n > 0) && line.ends_with('\n') {
            self.read += line.len() as u64;
            let record: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
            if record["kind"] == "system"
                && let Some(scene) = record["text"]
                    .as_str()
                    .and_then(|t| t.strip_prefix("scene "))
            {
                let minutes = self.started.elapsed().as_secs_f64() / 60.0;
                say(&format!("[{minutes:5.1} min] {scene}"));
            }
            line.clear();
        }
    }
}

/// Opens the table and waits for its game to end, or for a stop (Ctrl+C) to end it. `Ok(true)`
/// when the game ended on its own.
async fn drive(
    port: u16,
    token: &str,
    options: &PlayOptions,
    run_dir: &Path,
    stop: &Notify,
    alive: impl Fn() -> bool,
    say: &mut impl FnMut(&str),
) -> Result<bool, String> {
    let new = NewTable {
        source: TableSource::Adventure {
            adventure: options.adventure.clone(),
            seat: Some(options.seat),
            party: options.party.clone(),
            table: options.table.clone(),
            hero: options.hero.clone(),
            language: options.language,
        },
    };
    let opened: TableOpened = admin(port, token, Method::POST, "/admin/tables", Some(&new)).await?;
    let id = opened.table.id.clone();
    say(&format!("Table {id} ({}) is playing.", opened.table.title));
    if options.seat == TableSeat::Phone {
        say(&format!("Sit at it in Fine Print: {}", opened.link));
        for line in qr::qr_lines(&link::code(&opened.link)) {
            say(&line);
        }
    }
    let path = format!("/admin/tables/{id}");
    let mut progress = Progress {
        started: Instant::now(),
        run: None,
        read: 0,
    };
    let mut failed = 0;
    loop {
        tokio::select! {
            () = stop.notified() => {
                say("Stopping the table: its run folder is written as it stops. Ctrl+C again leaves at once.");
                // The server's stop ends the table too: a refused delete is said, not fatal.
                if let Err(why) = admin::<Value>(port, token, Method::DELETE, &path, None).await {
                    say(&format!("The table did not answer the stop ({why}); the server stops it."));
                }
                return Ok(false);
            }
            () = tokio::time::sleep(Duration::from_secs(2)) => {
                progress.follow(run_dir, say);
                if !alive() {
                    return Err("the table server stopped listening".into());
                }
                // A look that fails is tried again on the next tick: stopping here would stop the game.
                match admin::<TableOpened>(port, token, Method::GET, &path, None).await {
                    Ok(now) if now.table.state == TableState::Ended => {
                        progress.follow(run_dir, say);
                        return Ok(true);
                    }
                    Ok(_) => failed = 0,
                    Err(why) => {
                        failed += 1;
                        if failed == LOOKS_BEFORE_A_WORD {
                            say(&format!("The table server doesn't answer ({why}); still trying."));
                        }
                    }
                }
            }
        }
    }
}

/// The run folders under `dir`, oldest first: one for a game, and one more for each adventure
/// the game went on to at the same table (CON-155).
fn run_folders(dir: &Path) -> Vec<PathBuf> {
    let Ok(read) = fs::read_dir(dir) else {
        return Vec::new();
    };
    // A run folder is `<adventure>-<time>`, the time as long in every name: by that time.
    let time = |p: &PathBuf| {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        let from = name.len().saturating_sub(RUN_TIME_LEN);
        name.get(from..).unwrap_or_default().to_owned()
    };
    let mut found: Vec<PathBuf> = read
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    found.sort_by_cached_key(|p| (time(p), p.clone()));
    found
}

/// The run's record once it says the run ended, waiting up to `grace` for it.
async fn ended_record(run: &Path, grace: Duration) -> Option<Value> {
    let deadline = Instant::now() + grace;
    loop {
        let record: Option<Value> = fs::read_to_string(run.join("run.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok());
        if record.as_ref().is_some_and(|r| r["ended_at"].is_string()) || Instant::now() > deadline {
            return record;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// Keeps a Mac awake for as long as this process runs, as the TS driver's `keepAwake` did: an
/// unattended run lasts up to two hours, and a phone that sleeps finds the table where it was.
fn keep_awake() {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("caffeinate")
            .args(["-i", "-w", &std::process::id().to_string()])
            .spawn();
    }
}

/// How soon after the first Ctrl+C another one counts as the same key press, passed on twice.
const ECHO: Duration = Duration::from_secs(1);

/// Plays one game to its end (or Ctrl+C), then checks and uploads its run folder. A second Ctrl+C,
/// a second or more after the first, leaves at once (exit 130).
pub async fn play(options: PlayOptions, mut say: impl FnMut(&str)) -> Result<Played, String> {
    if options.seat == TableSeat::Ai && options.token_file.is_none() {
        return Err(
            "an all-AI game calls the model with your ChatGPT sign-in: export NAT20_CHATGPT_TOKEN_FILE=<its token file>, or play with --seat phone".into(),
        );
    }
    keep_awake();
    let stop = Arc::new(Notify::new());
    let interrupts = tokio::spawn({
        let stop = stop.clone();
        async move {
            if tokio::signal::ctrl_c().await.is_ok() {
                let first = Instant::now();
                stop.notify_one();
                while tokio::signal::ctrl_c().await.is_ok() {
                    // One key press can arrive twice when a launcher that stays alive (a shell
                    // script, a process manager) passes its process group's signal on to us;
                    // `cargo run` execs and sends none. So a second press within a second counts
                    // as that echo, and a real one that fast needs one more press.
                    if first.elapsed() >= ECHO {
                        std::process::exit(130);
                    }
                }
            }
        }
    });
    let played = play_on(&options, &stop, &mut say).await;
    interrupts.abort();
    played
}

async fn play_on(
    options: &PlayOptions,
    stop: &Notify,
    say: &mut impl FnMut(&str),
) -> Result<Played, String> {
    // The game's own folder: whatever else writes under runs/ meanwhile is never this run.
    let run_dir = options
        .runs
        .join(format!(".nat20-dev-play-{}", std::process::id()));
    fs::create_dir_all(&run_dir).map_err(|e| format!("cannot make {}: {e}", run_dir.display()))?;
    let admin_token = token::fresh();
    // Nobody needs to reach an all-AI table.
    let local = options.local || options.seat == TableSeat::Ai;
    let running = server::start(server::ServerConfig {
        bind: if local {
            [127, 0, 0, 1].into()
        } else {
            [0, 0, 0, 0].into()
        },
        port: 0,
        link_host: if local {
            "127.0.0.1".to_owned()
        } else {
            link::lan_address().to_string()
        },
        admin_token: admin_token.clone(),
        art: ArtRoots::of_studio(&nat20_table::pack::studio()),
        repo: options.repo.clone(),
        runs: run_dir.clone(),
        token_file: options.token_file.clone(),
        traces: options.traces.clone(),
        remote: None,
        stories: None,
        account: None,
        stall_rounds: options.stall_rounds,
    })
    .await
    .map_err(|e| format!("cannot listen: {e}"))?;
    let done = running.done;
    let port = running.addr.port();
    let drove = drive(
        port,
        &admin_token,
        options,
        &run_dir,
        stop,
        || !done.is_finished(),
        say,
    )
    .await;
    let mut checked = None;
    if drove.is_ok() {
        for run in run_folders(&run_dir) {
            let passed = check(options, &run, say).await;
            // Every run is checked, and the first failure is the play's.
            checked = match (checked, passed) {
                (None, passed) => Some(passed),
                (Some(Ok(before)), Ok(passed)) => Some(Ok(before && passed)),
                (Some(Ok(_)), Err(why)) => Some(Err(why)),
                (failed, _) => failed,
            };
        }
    }
    // A phone's table stays open a while after its game ends, so its pages still draw.
    if options.seat == TableSeat::Phone && matches!(drove, Ok(true)) && !options.stay_open.is_zero()
    {
        say(&format!(
            "The table stays open {} minutes for the phone's pages; Ctrl+C closes it now.",
            options.stay_open.as_secs() / 60
        ));
        tokio::select! {
            () = tokio::time::sleep(options.stay_open) => {}
            () = stop.notified() => {}
        }
    }
    running.stop.cancel();
    let _ = done.await;
    // Into runs/ beside the others, each under its own name.
    let mut moved = Vec::new();
    for run in run_folders(&run_dir) {
        let to = options
            .runs
            .join(run.file_name().ok_or("a run folder has a name")?);
        fs::rename(&run, &to).map_err(|e| format!("cannot move the run into runs/: {e}"))?;
        moved.push(to);
    }
    let _ = fs::remove_dir(&run_dir);
    drove?;
    for run in &moved {
        say(&format!("Run folder: {}", run.display()));
    }
    let run = moved.pop().ok_or("the game wrote no run folder")?;
    let passed = checked.ok_or("the run was not checked")??;
    Ok(Played { run, passed })
}

/// Whether the run saved its party, as TS's run end said it; none for a run with no roster.
fn party_line(record: &Value) -> Option<String> {
    let roster = record.get("roster").filter(|r| r.is_object())?;
    let name = roster["name"].as_str().unwrap_or("?");
    Some(
        match (
            roster["saved_sha256"].as_str(),
            roster["not_saved"].as_str(),
        ) {
            (_, Some(why)) if roster["night_sha256"].is_string() => format!(
                "The party was not saved as {name} at the end ({why}); the last night's save stands: --roster {name} plays on from it."
            ),
            (_, Some(why)) => format!("The party was not saved as {name}: {why}"),
            (Some(_), None) => {
                format!("Your party is saved as {name}: --roster {name} plays it again.")
            }
            (None, None) => format!("The party was not saved as {name}: the run wrote no save."),
        },
    )
}

/// Waits for the run's record to say it ended, then audits, digests and uploads it: whether it
/// ended without a crash and its checks passed.
async fn check(
    options: &PlayOptions,
    run: &Path,
    say: &mut impl FnMut(&str),
) -> Result<bool, String> {
    let Some(record) = ended_record(run, WRITTEN_GRACE).await else {
        return Err(format!(
            "the game wrote no run.json in {}: it never started (the server's lines above say why)",
            run.display()
        ));
    };
    let mut passed = true;
    if !record["ended_at"].is_string() {
        say(
            "The run's record says it has not ended: the game is still writing; the run is not uploaded.",
        );
        return Ok(false);
    }
    if record["stop"] == "crash" {
        say(&format!(
            "The run crashed: {}",
            record["ended"].as_str().unwrap_or("no reason written")
        ));
        passed = false;
    }
    if let Some(line) = party_line(&record) {
        say(&line);
    }
    // The pack this run played: the adventure's, or the one that follows it.
    let pack = crate::pack_of(run, None).unwrap_or_else(|_| {
        let scenarios = nat20_table::pack::studio().join("scenarios");
        scenarios.join(&options.adventure)
    });
    for outcome in [audit(Ok(&pack), run), digest(&pack, run)] {
        match outcome {
            Ok(outcome) => {
                outcome.lines.iter().for_each(|l| say(l));
                passed &= outcome.passed;
            }
            Err(why) => {
                say(&format!("The check failed: {why}"));
                passed = false;
            }
        }
    }
    match &options.upload {
        UploadTo::Declined => say("The run stays on this machine (--no-upload)."),
        UploadTo::NotSet => say(&format!(
            "The run was not uploaded: no runs repo is set (--upload StGerman/nat20-runs, or export {RUNS_REPO_ENV}=StGerman/nat20-runs)."
        )),
        UploadTo::Repo(repo) => {
            // A failed upload never fails the run: `cargo run --release --locked -p nat20-devkit --
            // runs upload` sends it later.
            let line = match default_clone().and_then(|clone| upload(run, repo, &clone)) {
                Ok(Uploaded::Done {
                    changed,
                    pushed,
                    commit,
                    at,
                }) => format!(
                    "Uploaded: {}{}. {at}",
                    if changed {
                        format!("commit {commit}")
                    } else {
                        "already up to date".into()
                    },
                    if pushed { ", pushed" } else { "" }
                ),
                Ok(Uploaded::Skipped(why)) => format!("Not uploaded: {why}"),
                Err(why) => format!("The upload failed, and the run is kept in its folder: {why}"),
            };
            say(&line);
        }
    }
    Ok(passed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(runs: &Path, seat: TableSeat) -> PlayOptions {
        PlayOptions {
            adventure: "the_silent_mill".into(),
            seat,
            party: None,
            table: None,
            hero: None,
            language: None,
            local: true,
            repo: Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
            runs: runs.to_path_buf(),
            token_file: None,
            traces: None,
            upload: UploadTo::Declined,
            stay_open: Duration::ZERO,
            stall_rounds: None,
        }
    }

    /// An all-AI game with no ChatGPT sign-in is refused before anything starts, and writes no
    /// run folder.
    #[tokio::test]
    async fn an_all_ai_game_without_a_sign_in_is_refused() {
        let runs = std::env::temp_dir().join(format!("nat20-devkit-play-{}", std::process::id()));
        let refused = play(options(&runs, TableSeat::Ai), |_| {})
            .await
            .err()
            .expect("refused");
        assert!(refused.contains("NAT20_CHATGPT_TOKEN_FILE"), "{refused}");
        assert!(!runs.exists());
    }

    /// The play's run folders are every folder under its own, the oldest first: a game that
    /// went on to the adventure that follows has two.
    #[test]
    fn the_runs_are_the_folders_of_the_play_oldest_first() {
        let dir = std::env::temp_dir().join(format!("nat20-devkit-runs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(run_folders(&dir), Vec::<PathBuf>::new());
        fs::create_dir_all(&dir).expect("dir");
        assert_eq!(run_folders(&dir), Vec::<PathBuf>::new());
        let hour = dir.join("the_lodgers_birthday-2027-01-01T20-00-00-000Z");
        fs::create_dir_all(&hour).expect("run");
        fs::write(dir.join("stray.txt"), "").expect("file");
        assert_eq!(run_folders(&dir), vec![hour.clone()]);
        // The adventure that follows may sort before it by name: the time decides.
        let next = dir.join("a_later_adventure-2027-01-01T21-10-00-000Z");
        fs::create_dir_all(&next).expect("run");
        assert_eq!(run_folders(&dir), vec![hour, next]);
        let _ = fs::remove_dir_all(&dir);
    }

    /// The play says whether a roster run saved its party, and says nothing without a roster.
    #[test]
    fn the_play_says_whether_the_party_was_saved() {
        let record = |roster: Value| serde_json::json!({ "roster": roster });
        assert_eq!(party_line(&serde_json::json!({})), None);
        assert_eq!(
            party_line(&record(
                serde_json::json!({"name": "crew", "saved_sha256": "ab", "not_saved": null})
            ))
            .as_deref(),
            Some("Your party is saved as crew: --roster crew plays it again.")
        );
        assert_eq!(
            party_line(&record(serde_json::json!({"name": "crew", "saved_sha256": null, "not_saved": "the party never reached a scene"}))).as_deref(),
            Some("The party was not saved as crew: the party never reached a scene")
        );
        assert_eq!(
            party_line(&record(serde_json::json!({"name": "crew", "saved_sha256": null, "not_saved": "the engine is gone", "night_sha256": "cd"}))).as_deref(),
            Some("The party was not saved as crew at the end (the engine is gone); the last night's save stands: --roster crew plays on from it.")
        );
    }

    /// The play follows the transcript as it grows: each scene once, only whole lines.
    #[test]
    fn the_play_says_each_scene_once() {
        let dir =
            std::env::temp_dir().join(format!("nat20-devkit-progress-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let run = dir.join("the_silent_mill-1");
        fs::create_dir_all(&run).expect("run");
        let line = |text: &str| format!("{{\"kind\":\"system\",\"text\":\"{text}\"}}\n");
        fs::write(
            run.join("transcript.jsonl"),
            line("scene s1_village_green") + "{\"kind\":\"sys",
        )
        .expect("t");
        let mut progress = Progress {
            started: Instant::now(),
            run: None,
            read: 0,
        };
        let mut said = Vec::new();
        progress.follow(&dir, &mut |l: &str| said.push(l.to_owned()));
        progress.follow(&dir, &mut |l: &str| said.push(l.to_owned()));
        assert_eq!(said.len(), 1);
        assert!(said[0].ends_with("s1_village_green"), "{}", said[0]);
        let mut text = fs::read_to_string(run.join("transcript.jsonl")).expect("t");
        text.truncate(text.rfind('{').expect("the half line"));
        text += &line("scene s2_mill_road");
        fs::write(run.join("transcript.jsonl"), text).expect("t");
        progress.follow(&dir, &mut |l: &str| said.push(l.to_owned()));
        assert_eq!(said.len(), 2);
        assert!(said[1].ends_with("s2_mill_road"));
        // The game went on to the adventure that follows: its run is read from its first line.
        let next = dir.join("the_silent_mill-2");
        fs::create_dir_all(&next).expect("the next run");
        fs::write(
            next.join("transcript.jsonl"),
            line("scene s1_village_green"),
        )
        .expect("t");
        progress.follow(&dir, &mut |l: &str| said.push(l.to_owned()));
        progress.follow(&dir, &mut |l: &str| said.push(l.to_owned()));
        assert_eq!(said.len(), 3);
        assert!(said[2].ends_with("s1_village_green"), "{}", said[2]);
        let _ = fs::remove_dir_all(&dir);
    }
}
