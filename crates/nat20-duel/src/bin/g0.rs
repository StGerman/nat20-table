//! `nat20-g0`: the first cut of the Godmother's gate G0 (ENG-67). Plays the stand-in for fight 2
//! under the oak with a scripted party, seed after seed, and prints the table as Markdown.
//!
//! Usage: nat20-g0 [--seeds N] [--from SEED]
//!
//! The fights are played by child processes of this binary (`--row I`, a few dozen seeds each,
//! one JSON line a fight), as many at a time as the machine has cores: an engine is one thread's
//! (core's dice are per thread), and a process that has played some hundreds of fights holds
//! gigabytes it does not give back.

use std::collections::BTreeMap;
use std::process::Command;
use std::sync::Mutex;

use nat20_duel::g0::{self, FightResult};

/// Seeds one child process plays.
const SEEDS_PER_CHILD: u32 = 40;

fn main() {
    let mut seeds = 200;
    let mut from = 1;
    let mut row = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or_else(|| panic!("{arg} takes a number"))
        };
        match arg.as_str() {
            "--seeds" => seeds = value(),
            "--from" => from = value(),
            "--row" => row = Some(value() as usize),
            other => panic!("unknown argument {other}"),
        }
    }
    if let Some(row) = row {
        let setup = g0::setups()[row];
        for seed in from..from + seeds {
            let fight = g0::run_fight(setup, seed);
            println!(
                "{}",
                serde_json::to_string(&fight).expect("a fight serializes")
            );
        }
        return;
    }

    let mut jobs = Vec::new();
    for row in g0::played() {
        let mut first = from;
        while first < from + seeds {
            let count = SEEDS_PER_CHILD.min(from + seeds - first);
            jobs.push((row, first, count));
            first += count;
        }
    }
    let total = jobs.len();
    let jobs = Mutex::new(jobs);
    let fights: Mutex<BTreeMap<usize, Vec<FightResult>>> = Mutex::new(BTreeMap::new());
    let exe = std::env::current_exe().expect("this binary's path");
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let Some((row, first, count)) = jobs.lock().expect("the job list").pop() else {
                        return;
                    };
                    let output = Command::new(&exe)
                        .args(["--row", &row.to_string()])
                        .args(["--from", &first.to_string()])
                        .args(["--seeds", &count.to_string()])
                        .output()
                        .expect("a child process plays its seeds");
                    assert!(
                        output.status.success(),
                        "row {row} from seed {first} failed"
                    );
                    let played: Vec<FightResult> = String::from_utf8_lossy(&output.stdout)
                        .lines()
                        .map(|line| serde_json::from_str(line).expect("a fight's JSON line"))
                        .collect();
                    assert_eq!(played.len(), count as usize, "row {row} from seed {first}");
                    fights
                        .lock()
                        .expect("the fights")
                        .entry(row)
                        .or_default()
                        .extend(played);
                    let left = jobs.lock().expect("the job list").len();
                    eprintln!("nat20-g0: {} of {total} batches left", left);
                }
            });
        }
    });
    let mut fights = fights.into_inner().expect("the fights");
    for played in fights.values_mut() {
        played.sort_by_key(|f| f.seed);
    }
    print!(
        "{}",
        g0::table(from, seeds, |row| fights
            .get(&row)
            .cloned()
            .unwrap_or_default())
    );
}
