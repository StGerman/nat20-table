//! `nat20-dev`: the developer's commands over the Rust table's runs (CON-55).
//!
//! - `nat20-dev audit <run> [--pack <dir>]`: the roll audit and the leak scan.
//! - `nat20-dev digest <run> [--pack <dir>]`: Dina's digest, `narration-digest.jsonl`.
//! - `nat20-dev check <run> [--pack <dir>] [--batches]`: Dina's narration check. `--batches`
//!   writes her questions (`narration-batches.md`); without it her answers (`judge-answers.json`)
//!   are read back into `narration-check.jsonl`.
//!
//! The pack is the one the run's `run.json` names, unless `--pack` gives another; a path not on
//! this machine falls back to `scenarios/<name>` in `$NAT20_REPO` or the build's checkout. Exits 1 when a
//! check fails, 2 when it can't read its input.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use nat20_devkit::check::{read_answers, write_batches};
use nat20_devkit::{Outcome, audit, digest, pack_of};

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
}

fn main() -> ExitCode {
    // The checkout a run's pack is looked up in: `$NAT20_REPO`, else the build's, as the table does.
    let repo = std::env::var_os("NAT20_REPO")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let (run, pack, check): (PathBuf, Option<PathBuf>, fn(&Path, &Path) -> _) =
        match Cli::parse().command {
            Cmd::Audit { run, pack } => (run, pack, audit),
            Cmd::Digest { run, pack } => (run, pack, digest),
            Cmd::Check { run, pack, batches } => (
                run,
                pack,
                if batches { write_batches } else { read_answers },
            ),
        };
    let outcome: Result<Outcome, String> =
        pack_of(&run, pack.as_deref(), &repo).and_then(|pack| check(&pack, &run));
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
