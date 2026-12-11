//! `nat20-dev play <adventure>`: one live game on the Rust table, start to end, then what a run's
//! end did in `npm run play:full`: the roll audit and leak scan, Dina's digest and the upload.
//! It runs its own table server in this process, so it needs no `nat20 serve`, and leaves any
//! running one alone.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use nat20_seat_contract::{NewTable, TableOpened, TableSeat, TableSource, TableState};
use nat20_table::{art::ArtRoots, link, qr, server, token};
use reqwest::Method;
use serde::de::DeserializeOwned;

use crate::runs::{RUNS_REPO_ENV, Uploaded, default_clone, upload};
use crate::{audit, digest};

/// How a play goes.
#[derive(Debug, Clone)]
pub struct PlayOptions {
    /// The adventure, a folder of the checkout's `scenarios/`.
    pub adventure: String,
    /// Who sits at the human's seat.
    pub seat: TableSeat,
    /// Listen on this machine only.
    pub local: bool,
    /// The checkout: its adventures, prompts, art and `runs/`.
    pub repo: PathBuf,
    /// The runs repo to upload to; none skips the upload.
    pub upload: Option<String>,
}

/// What the play printed, and whether its checks passed.
pub struct Played {
    /// The run folder.
    pub run: PathBuf,
    /// Whether the audit and the digest passed.
    pub passed: bool,
}

/// The run folders under `runs`.
fn folders(runs: &Path) -> BTreeSet<PathBuf> {
    fs::read_dir(runs)
        .map(|dir| {
            dir.filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect()
        })
        .unwrap_or_default()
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
        return Err(format!("the table server answered {status}: {text}"));
    }
    serde_json::from_str(&text).map_err(|e| format!("the server's answer: {e}"))
}

/// Opens the table and waits for its game to end, or for Ctrl+C to stop it.
async fn drive(
    port: u16,
    token: &str,
    options: &PlayOptions,
    say: &mut impl FnMut(&str),
) -> Result<(), String> {
    let new = NewTable {
        source: TableSource::Adventure {
            adventure: options.adventure.clone(),
            seat: Some(options.seat),
        },
    };
    let opened: TableOpened = admin(port, token, Method::POST, "/admin/tables", Some(&new)).await?;
    let id = opened.table.id.clone();
    say(&format!("Table {id} ({}) is playing.", opened.table.title));
    if options.seat == TableSeat::Phone {
        say(&format!("Sit at it in Fine Print: {}", opened.link));
        for line in qr::qr_lines(&opened.link) {
            say(&line);
        }
    }
    let path = format!("/admin/tables/{id}");
    let ctrl_c = tokio::signal::ctrl_c();
    tokio::pin!(ctrl_c);
    loop {
        tokio::select! {
            _ = &mut ctrl_c => {
                say("Stopping the table: its run folder is written as it stops.");
                admin::<serde_json::Value>(port, token, Method::DELETE, &path, None).await?;
                break;
            }
            _ = tokio::time::sleep(Duration::from_secs(2)) => {
                // A look that fails is tried again on the next tick: stopping here would stop the game.
                let now = admin::<TableOpened>(port, token, Method::GET, &path, None).await;
                if now.is_ok_and(|now| now.table.state == TableState::Ended) {
                    break;
                }
            }
        }
    }
    Ok(())
}

/// Plays one game to its end (or Ctrl+C), then checks and uploads its run folder.
pub async fn play(options: PlayOptions, mut say: impl FnMut(&str)) -> Result<Played, String> {
    let runs = options.repo.join("runs");
    let before = folders(&runs);
    let admin_token = token::fresh();
    let bind = if options.local {
        [127, 0, 0, 1].into()
    } else {
        [0, 0, 0, 0].into()
    };
    let link_host = if options.local {
        "127.0.0.1".to_owned()
    } else {
        link::lan_address().to_string()
    };
    let running = server::start(server::ServerConfig {
        bind,
        port: 0,
        link_host,
        admin_token: admin_token.clone(),
        art: ArtRoots::of_repo(&options.repo),
        repo: options.repo.clone(),
        runs: runs.clone(),
        token_file: std::env::var_os("NAT20_CHATGPT_TOKEN_FILE").map(PathBuf::from),
    })
    .await
    .map_err(|e| format!("cannot listen: {e}"))?;
    let drove = drive(running.addr.port(), &admin_token, &options, &mut say).await;
    // The server waits for its games to write their run folders as it stops.
    running.stop.cancel();
    let _ = running.done.await;
    drove?;
    let new_runs: Vec<_> = folders(&runs).difference(&before).cloned().collect();
    let [run] = new_runs.as_slice() else {
        return Err(format!(
            "the game wrote {} run folders under {}, not one",
            new_runs.len(),
            runs.display()
        ));
    };
    say(&format!("Run folder: {}", run.display()));
    let pack = options.repo.join("scenarios").join(&options.adventure);
    let mut passed = true;
    for check in [audit, digest] {
        match check(&pack, run) {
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
    match options.upload {
        None => say(&format!(
            "The run was not uploaded: no runs repo is set (--upload StGerman/nat20-runs, or export {RUNS_REPO_ENV}=StGerman/nat20-runs)."
        )),
        Some(repo) => {
            // A failed upload never fails the run: `nat20-dev runs upload` sends it later.
            let line = match default_clone().and_then(|clone| upload(run, &repo, &clone)) {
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
    Ok(Played {
        run: run.clone(),
        passed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An all-AI game with no ChatGPT sign-in is refused before it starts: the play says why,
    /// writes no run folder, and its server stops.
    #[tokio::test]
    async fn an_all_ai_game_without_a_sign_in_is_refused() {
        // SAFETY: no other test in this crate reads this variable.
        unsafe { std::env::remove_var("NAT20_CHATGPT_TOKEN_FILE") };
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let runs = repo.join("runs");
        let before = folders(&runs);
        let options = PlayOptions {
            adventure: "the_silent_mill".into(),
            seat: TableSeat::Ai,
            local: true,
            repo,
            upload: None,
        };
        let refused = tokio::time::timeout(Duration::from_secs(30), play(options, |_| {}))
            .await
            .expect("the play ends")
            .err()
            .expect("refused");
        assert!(refused.contains("NAT20_CHATGPT_TOKEN_FILE"), "{refused}");
        assert_eq!(folders(&runs), before);
    }
}
