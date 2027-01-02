//! `nat20-dev`: the developer's commands over the Rust table's runs (CON-55).
//!
//! - `nat20-dev audit <run> [--pack <dir>]`: the roll audit and the leak scan.
//! - `nat20-dev digest <run> [--pack <dir>]`: Dina's digest, `narration-digest.jsonl`.
//! - `nat20-dev check <run> [--pack <dir>] [--batches]`: Dina's narration check. `--batches`
//!   writes her questions (`narration-batches.md`); without it her answers (`judge-answers.json`)
//!   are read back into `narration-check.jsonl`.
//! - `nat20-dev play [<adventure>] [--seat ai|phone] [--hero <id> | --roster <name> [--new-party |
//!   --replay-journey]] [--local] [--upload <repo> | --no-upload]`: one
//!   live game on the Rust table (The Silent Mill unless another is named), then the audit, the
//!   digest and the upload of its run folder.
//! - `nat20-dev clerk [--language en|ru] [--answers <file>] [--effort <effort>] [--save]`: one
//!   visit to the arrivals book with the model's clerk and a fixed set of answers (CON-90 exit
//!   row 7); `--save` keeps the hero it made for `play --hero` (CON-92).
//! - `nat20-dev suggestions <run>… [--replay [--prompt <file>]]`: the moves suggested to the human
//!   beside what they sent; `--replay` asks the saved questions again with the old prompt and the
//!   new (AGT-181).
//! - `nat20-dev seat <id> [--from <seq>]`: a seat in the terminal at a running table.
//! - `nat20-dev runs upload [<run>…] [--repo <owner/repo>]`: run folders to the runs repo.
//! - `nat20-dev pack places|load [--json] [<pack>…]`: scene anchors from their places, and every
//!   pack loaded as the table loads it (CON-60).
//! - `nat20-dev pack deeds`: each world's deed index, `worlds/<world>/deeds.md` (who writes each deed,
//!   who reads it, what is owed a reader).
//! - `nat20-dev coverage [--exit]`: which tier 1 entries of the SRD a party can meet in the world,
//!   and which wait on a task or are held (DAT-14); `--exit` fails while anything waits.
//! - `nat20-dev prompts pull|push [--label <labels>]`: `prompts/` and their Langfuse prompts.
//!
//! The pack is the one the run's `run.json` names, unless `--pack` gives another; a path not on
//! this machine falls back to `scenarios/<name>` under the content root of `$NAT20_REPO` or the
//! build's checkout (`$NAT20_STUDIO`, else the checkout's `studio/` once it has a `content.lock`,
//! else the checkout; CON-60). The engine reads pregens and worlds from the build's content root
//! and maps from the build's checkout.
//! The roll audit needs no pack. Exits 1 when a check fails, 2 when it can't read its input.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use nat20_devkit::check::{read_answers, write_batches};
use nat20_devkit::play::{PlayOptions, STAY_OPEN, UploadTo};
use nat20_devkit::runs::{RUNS_REPO_ENV, Uploaded, default_clone};
use nat20_devkit::{Outcome, audit, digest, moves_check, pack_of};
use nat20_seat_contract::{Language, PartyStart, TableParty, TableSeat, TableSeats};

#[derive(Parser)]
#[command(name = "nat20-dev", about = "Checks over the Rust table's runs.")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// The roll audit and the leak scan over a run folder.
    Audit {
        /// The run folder.
        run: PathBuf,
        /// The scenario pack it played; by default the one its run.json names.
        #[arg(long)]
        pack: Option<PathBuf>,
    },
    /// Dina's digest: the engine's state at each Narrator line, written into the run folder.
    Digest {
        /// The run folder.
        run: PathBuf,
        /// The scenario pack it played; by default the one its run.json names.
        #[arg(long)]
        pack: Option<PathBuf>,
    },
    /// Dina's narration check: her questions with --batches, else her answers read back.
    Check {
        /// The run folder.
        run: PathBuf,
        /// The scenario pack it played; by default the one its run.json names.
        #[arg(long)]
        pack: Option<PathBuf>,
        /// Write narration-batches.md, the questions Dina answers, and stop.
        #[arg(long)]
        batches: bool,
    },
    /// Play one live game on the Rust table, then audit, digest and upload its run folder.
    Play {
        /// The adventure, a folder of the checkout's `scenarios/`.
        #[arg(default_value = "the_silent_mill")]
        adventure: String,
        /// Who sits at the human's seat: `ai` (every character an AI player, the calls made with
        /// `NAT20_CHATGPT_TOKEN_FILE`) or `phone` (Fine Print; the link and QR code are printed).
        #[arg(long, value_parser = parse_seat, default_value = "ai")]
        seat: TableSeat,
        /// Play the party saved as `rosters/<NAME>.json` of the checkout, and save it there on
        /// every exit.
        #[arg(long, value_name = "NAME")]
        roster: Option<String>,
        /// Who sits, by character (`characters/<id>/`): the human's seat first, then the AI
        /// seats in order (`bren,torva,kit,ilsa`); the adventure's world's table when absent.
        #[arg(long, value_name = "HUMAN,AI…", value_parser = parse_table)]
        table: Option<TableSeats>,
        /// A made hero the arrivals book saved (`nat20-dev clerk --save` prints the id), in the
        /// seat of the companion who shares the hero's trade: the human's with `--seat phone`,
        /// an AI player's otherwise. The hero plays their own saved party.
        #[arg(long, value_name = "ID", conflicts_with_all = ["roster", "table"])]
        hero: Option<String>,
        /// Start the saved party over with the adventure's own characters.
        #[arg(long, requires = "roster", conflicts_with = "replay_journey")]
        new_party: bool,
        /// Play the saved party's last journey again from where it began.
        #[arg(long, requires = "roster")]
        replay_journey: bool,
        /// The run's language, `en` or `ru`: the Narrator and the AI players write in it and the
        /// seat's words follow it (CON-82).
        #[arg(long, value_parser = parse_language)]
        lang: Option<Language>,
        /// Listen on this machine only: no phone can reach it.
        #[arg(long)]
        local: bool,
        /// The runs repo to upload to; by default $NAT20_RUNS_REPO.
        #[arg(long, conflicts_with = "no_upload")]
        upload: Option<String>,
        /// Keep the run on this machine only.
        #[arg(long)]
        no_upload: bool,
        /// How many rounds in a row of talk that changes nothing in the engine stop an all-AI
        /// game as stalled (12 when absent; 0 never stops it). A scene of talk needs more.
        #[arg(long, value_name = "ROUNDS")]
        stall_rounds: Option<u32>,
    },
    /// One visit to the arrivals book with the model's clerk and fixed answers, printed to read
    /// (the calls made with `NAT20_CHATGPT_TOKEN_FILE`).
    Clerk {
        /// The run's language: `en` or `ru`.
        #[arg(long, default_value = "en")]
        language: String,
        /// The answers, one per line as `<moment>: <answer>` (`origin: I was a ferryman's
        /// daughter.`, `that_you: 2`, `trade: =cleric`): a number picks that offer, `=<id>` the
        /// written answer of that id wherever it stands, anything else is own words; the fixed
        /// set for the language when absent.
        #[arg(long)]
        answers: Option<PathBuf>,
        /// His effort.
        #[arg(long, default_value = "medium")]
        effort: String,
        /// Save the hero the book made in the characters folder (`NAT20_CHARACTERS_DIR`), as a
        /// table's own book does, and print the id `play --hero` takes.
        #[arg(long)]
        save: bool,
    },
    /// The moves suggested to the human beside what they sent: the counts, then every question.
    Suggestions {
        /// The run folders.
        #[arg(required = true)]
        runs: Vec<PathBuf>,
        /// Ask every saved question again, with the prompt its run had and with the new one: two
        /// model calls a question, made with `NAT20_CHATGPT_TOKEN_FILE`.
        #[arg(long)]
        replay: bool,
        /// The new prompt; the checkout's `prompts/suggest.md` when absent.
        #[arg(long, requires = "replay")]
        prompt: Option<PathBuf>,
        /// Lay each run's finished scenes that Dina has not read yet out for her
        /// (`suggestion-scenes.md`). The run may still be playing.
        #[arg(long, conflicts_with_all = ["replay", "answers"])]
        scenes: bool,
        /// Read her answers (`suggestion-answers.json`) and write what she found, a line a scene
        /// (`suggestion-check.jsonl`).
        #[arg(long, conflicts_with = "replay")]
        answers: bool,
    },
    /// Sit at a table of the running `nat20 serve` in this terminal: its messages printed raw,
    /// moves typed (a number, `#2` for a suggestion's row, words, /back, /take, /pass, /sheet and the
    /// other seat commands, /quit).
    Seat {
        /// The table's id, as `nat20 ls` shows it.
        id: String,
        /// Resume after this event; 0 replays the whole run.
        #[arg(long, default_value_t = 0)]
        from: u64,
        /// Sit even where a window sits: it is closed for good and stops asking for the seat.
        #[arg(long)]
        take: bool,
    },
    /// The runs repo.
    Runs {
        #[command(subcommand)]
        command: RunsCmd,
    },
    /// Which tier 1 entries of the SRD a party can meet in the world: the tier list against
    /// core's registries, the writers' content and Stas's hold list (DAT-14).
    Coverage {
        /// The v1.0 gate: an entry that still waits on a task fails too.
        #[arg(long)]
        exit: bool,
    },
    /// The packs: `places [<pack>…]` writes each scene file's anchors from its place, `check
    /// [--json] [<pack>…]` checks each pack; every pack in `scenarios/` when none is named.
    Pack {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, required = true)]
        args: Vec<String>,
    },
    /// The prompts: `pull [--label production]` writes `prompts/` from Langfuse, `push [--label
    /// staging]` saves each changed file there as a new version (needs the `LANGFUSE_*` keys).
    Prompts {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, required = true)]
        args: Vec<String>,
    },
}

#[derive(Subcommand)]
enum RunsCmd {
    /// Upload the Rust table's run folders to the runs repo: the ones named, else those in runs/.
    Upload {
        /// The run folders; none uploads every one in the checkout's runs/.
        runs: Vec<PathBuf>,
        /// The runs repo: owner/repo, a git URL or a path; by default $NAT20_RUNS_REPO.
        #[arg(long)]
        repo: Option<String>,
    },
}

fn main() -> ExitCode {
    let repo = checkout();
    let outcome: Result<Outcome, String> = match Cli::parse().command {
        Cmd::Runs {
            command: RunsCmd::Upload { runs, repo: to },
        } => return upload(runs, to, &repo),
        Cmd::Seat { id, from, take } => return seat(&id, from, take),
        Cmd::Clerk {
            language,
            answers,
            effort,
            save,
        } => return clerk(&repo, &language, answers.as_deref(), (&effort, save)),
        Cmd::Suggestions {
            runs, scenes: true, ..
        } => each_run(&runs, moves_check::write_scenes),
        Cmd::Suggestions {
            runs,
            answers: true,
            ..
        } => each_run(&runs, moves_check::read_answers),
        Cmd::Suggestions {
            runs,
            replay,
            prompt,
            ..
        } => suggestions(&repo, &runs, replay, prompt.as_deref()),
        Cmd::Pack { args } => {
            nat20_devkit::pack::run(&args.iter().map(String::as_str).collect::<Vec<_>>());
            return ExitCode::SUCCESS;
        }
        Cmd::Prompts { args } => {
            nat20_devkit::prompts::run(&args.iter().map(String::as_str).collect::<Vec<_>>());
            return ExitCode::SUCCESS;
        }
        Cmd::Play {
            adventure,
            seat,
            roster,
            table,
            hero,
            new_party,
            replay_journey,
            lang,
            local,
            upload,
            no_upload,
            stall_rounds,
        } => {
            let upload = upload_to(upload, no_upload);
            return play(PlayOptions {
                adventure,
                seat,
                party: roster.map(|roster| TableParty {
                    roster,
                    start: party_start(new_party, replay_journey),
                }),
                table,
                hero,
                language: lang,
                local,
                runs: repo.join("runs"),
                repo: repo.clone(),
                token_file: std::env::var_os("NAT20_CHATGPT_TOKEN_FILE")
                    .filter(|f| !f.is_empty())
                    .map(PathBuf::from),
                traces: traces(&repo),
                upload,
                stay_open: STAY_OPEN,
                stall_rounds,
            });
        }
        Cmd::Audit { run, pack } => {
            let pack = pack_of(&run, pack.as_deref());
            audit(pack.as_deref().map_err(Clone::clone), &run)
        }
        Cmd::Coverage { exit } => {
            nat20_devkit::coverage::run(&repo, &nat20_table::pack::studio(), exit)
        }
        Cmd::Digest { run, pack } => {
            pack_of(&run, pack.as_deref()).and_then(|pack| digest(&pack, &run))
        }
        // The pack only builds a missing digest: reading answers back needs none.
        Cmd::Check { run, pack, batches } => {
            let pack = pack_of(&run, pack.as_deref());
            let pack = pack.as_deref().map_err(Clone::clone);
            if batches {
                write_batches(pack, &run)
            } else {
                read_answers(pack, &run)
            }
        }
    };
    report(outcome)
}

/// The Langfuse keys a game of the checkout `repo` is traced with, having said whether it is.
fn traces(repo: &Path) -> Option<nat20_table::langfuse::LangfuseKeys> {
    use nat20_table::langfuse::{process_env, trace_keys};
    let (keys, line) = trace_keys(&process_env(), repo);
    eprintln!("{line}");
    keys
}

/// The checkout a run's pack is looked up in: `$NAT20_REPO`, else the build's, as the table does.
fn checkout() -> PathBuf {
    let repo = std::env::var("NAT20_REPO")
        .ok()
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    std::fs::canonicalize(&repo).unwrap_or(repo)
}

/// Where `play` sends its run folder: `--no-upload`, then `--upload`, then `$NAT20_RUNS_REPO`.
fn upload_to(upload: Option<String>, no_upload: bool) -> UploadTo {
    if no_upload {
        return UploadTo::Declined;
    }
    upload
        .or_else(|| std::env::var(RUNS_REPO_ENV).ok().filter(|r| !r.is_empty()))
        .map_or(UploadTo::NotSet, UploadTo::Repo)
}

fn party_start(new_party: bool, replay_journey: bool) -> Option<PartyStart> {
    if new_party {
        Some(PartyStart::New)
    } else if replay_journey {
        Some(PartyStart::Again)
    } else {
        None
    }
}

/// Prints a check's outcome: exit 0 when it passed, 1 when it failed, 2 when it could not run.
fn report(outcome: Result<Outcome, String>) -> ExitCode {
    match outcome {
        Ok(outcome) => {
            for line in &outcome.lines {
                println!("{line}");
            }
            if outcome.passed {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(e) => {
            eprintln!("nat20-dev: {e}");
            ExitCode::from(2)
        }
    }
}

/// `nat20-dev runs upload`: every run named, else every folder in `runs/`; a folder that can't go
/// up fails the command (exit 1). One with no `run.json`, or the TS table's (`runs.ts upload` sends
/// it), is skipped, which fails the command only when it was named.
fn upload(runs: Vec<PathBuf>, to: Option<String>, repo: &Path) -> ExitCode {
    let Some(to) = to.or_else(|| std::env::var(RUNS_REPO_ENV).ok().filter(|r| !r.is_empty()))
    else {
        eprintln!(
            "nat20-dev: no runs repo is set: pass --repo StGerman/nat20-runs or export {RUNS_REPO_ENV}=StGerman/nat20-runs"
        );
        return ExitCode::from(2);
    };
    let clone = match default_clone() {
        Ok(clone) => clone,
        Err(e) => {
            eprintln!("nat20-dev: {e}");
            return ExitCode::from(2);
        }
    };
    let named = !runs.is_empty();
    let runs = if runs.is_empty() {
        let folder = repo.join("runs");
        let mut all: Vec<_> = match std::fs::read_dir(&folder) {
            Ok(dir) => dir
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect(),
            Err(e) => {
                eprintln!("nat20-dev: cannot read {}: {e}", folder.display());
                return ExitCode::from(2);
            }
        };
        if all.is_empty() {
            println!("No run folders in {}.", folder.display());
        }
        all.sort();
        all
    } else {
        runs
    };
    let mut failed = 0;
    for run in &runs {
        let name = run.file_name().map_or(run.display().to_string(), |n| {
            n.to_string_lossy().into_owned()
        });
        match nat20_devkit::runs::upload(run, &to, &clone) {
            Ok(Uploaded::Done {
                changed,
                pushed,
                commit,
                at,
            }) => {
                let what = if changed {
                    format!("commit {commit}")
                } else {
                    "up to date".to_owned()
                };
                let pushed = if pushed { ", pushed" } else { "" };
                println!("{name}: {what}{pushed}. {at}");
            }
            Ok(Uploaded::Skipped(why)) => {
                println!("{name}: skipped: {why}");
                failed += usize::from(named);
            }
            Err(why) => {
                failed += 1;
                println!("{name}: {why}");
            }
        }
    }
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// `nat20-dev clerk`: plays the visit and prints it, then the entry, his build (exit row 11) and
/// how many of his turns fell back to the book. Exits 1 when any did, 2 when it can't start.
fn clerk(
    repo: &Path,
    language: &str,
    answers: Option<&Path>,
    (effort, save): (&str, bool),
) -> ExitCode {
    use nat20_devkit::clerk::{ANSWERS_EN, ANSWERS_RU, parse_answers, visit};
    use nat20_table::arrivals::Lang;
    let fail = |why: String| {
        eprintln!("nat20-dev: {why}");
        ExitCode::from(2)
    };
    let lang = match language {
        "en" => Lang::En,
        "ru" => Lang::Ru,
        other => return fail(format!("--language {other}: expected en or ru")),
    };
    let text = match answers {
        Some(file) => match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) => return fail(format!("{}: {e}", file.display())),
        },
        None => match lang {
            Lang::En => ANSWERS_EN.to_string(),
            Lang::Ru => ANSWERS_RU.to_string(),
        },
    };
    let Some(token_file) = std::env::var_os("NAT20_CHATGPT_TOKEN_FILE").filter(|f| !f.is_empty())
    else {
        return fail("the clerk calls the model with your ChatGPT sign-in: export NAT20_CHATGPT_TOKEN_FILE=<its token file>".into());
    };
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(e) => return fail(e.to_string()),
    };
    let played = runtime.block_on(visit(
        repo,
        lang,
        &match parse_answers(&text) {
            Ok(answers) => answers,
            Err(why) => return fail(why),
        },
        Path::new(&token_file),
        effort,
    ));
    match played {
        Ok((lines, made, fitted, fell_back)) => {
            for line in &lines {
                println!("{line}");
            }
            println!("\n--- the entry ---\n{}", made.entry);
            println!("\n--- his build ---");
            for line in nat20_devkit::clerk::sheet_lines(&made, &fitted) {
                println!("{line}");
            }
            println!("\n--- his turns that fell back to the book: {fell_back} ---");
            if save {
                match nat20_table::made_hero::save_made(&made) {
                    Ok(saved) => println!(
                        "\n{} is saved as {} ({}). Play them: nat20-dev play <adventure> --hero {}",
                        made.name,
                        saved.id,
                        saved.dir.display(),
                        saved.id
                    ),
                    Err(why) => {
                        return fail(format!("the hero {} was not saved: {why}", made.name));
                    }
                }
            }
            if fell_back == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(why) => fail(why),
    }
}

/// Dina's half of `nat20-dev suggestions`, one run after another.
fn each_run(
    runs: &[PathBuf],
    dina: impl Fn(&Path) -> Result<Outcome, String>,
) -> Result<Outcome, String> {
    let mut lines = Vec::new();
    for run in runs {
        lines.extend(dina(run)?.lines);
    }
    Ok(Outcome {
        lines,
        passed: true,
    })
}

/// `nat20-dev suggestions`: the runs' records, and with `replay` both prompts' answers.
fn suggestions(
    repo: &Path,
    runs: &[PathBuf],
    replay: bool,
    prompt: Option<&Path>,
) -> Result<Outcome, String> {
    use nat20_devkit::suggestions::{Replay, read_checked, report};
    let runs = runs
        .iter()
        .map(|run| read_checked(run))
        .collect::<Result<Vec<_>, _>>()?;
    let replay = if replay {
        let prompt = prompt.map_or_else(|| repo.join("prompts/suggest.md"), Path::to_path_buf);
        let token_file = std::env::var_os("NAT20_CHATGPT_TOKEN_FILE").filter(|f| !f.is_empty());
        let token_file = token_file.ok_or("--replay calls the model with your ChatGPT sign-in: export NAT20_CHATGPT_TOKEN_FILE=<its token file>")?;
        Some(Replay::new(&prompt, Path::new(&token_file))?)
    } else {
        None
    };
    let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    Ok(runtime.block_on(report(&runs, replay.as_ref())))
}

/// `nat20-dev seat`: sits at the table until it closes the seat or the input ends (Ctrl+D).
fn seat(id: &str, from: u64, take: bool) -> ExitCode {
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("nat20-dev: {e}");
            return ExitCode::from(2);
        }
    };
    let sat = runtime.block_on(async {
        let url = nat20_devkit::seat::seat_url(id, take).await?;
        let input = tokio::io::BufReader::new(tokio::io::stdin());
        nat20_devkit::seat::sit(&url, from, input, |line| {
            // A closed pipe (`| head`) ends the seat, not with a panic.
            if writeln!(std::io::stdout().lock(), "{line}").is_err() {
                std::process::exit(0);
            }
        })
        .await
    });
    // The read of stdin waits on a thread nothing can cancel: don't wait for it.
    runtime.shutdown_background();
    match sat {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("nat20-dev: {e}");
            ExitCode::from(2)
        }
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

fn parse_language(language: &str) -> Result<Language, String> {
    serde_json::from_value(language.into())
        .map_err(|_| format!("`{language}`: the language is `en` or `ru`"))
}

fn parse_seat(seat: &str) -> Result<TableSeat, String> {
    serde_json::from_value(seat.into())
        .map_err(|_| format!("`{seat}`: the seat is `ai` or `phone`"))
}

/// `nat20-dev play`: exits 1 when the audit or the digest failed, 2 when the game couldn't run.
fn play(options: PlayOptions) -> ExitCode {
    let played = tokio::runtime::Runtime::new()
        .map_err(|e| e.to_string())
        .and_then(|runtime| {
            runtime.block_on(nat20_devkit::play::play(options, |l| println!("{l}")))
        });
    match played {
        Ok(played) if played.passed => ExitCode::SUCCESS,
        Ok(_) => ExitCode::from(1),
        Err(e) => {
            eprintln!("nat20-dev: {e}");
            ExitCode::from(2)
        }
    }
}
