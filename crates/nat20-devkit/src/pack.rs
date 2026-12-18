//! `nat20-dev pack places [pack ...]` writes each scene file's anchors from its place.
//!
//! `nat20-dev pack check [--json] [pack ...]` checks each pack with the engine in this process;
//! `--json` prints the reports as JSON. Both take every pack in `scenarios/` when none is named.

// DEPRECATED(CON-60): `pack check` goes (F21, Stas 2026-12-11) once CON-60's design says whether
// nat20-studio's CI keeps it (decision 0127); `pack places` stays.

use std::path::{Path, PathBuf};

use nat20_table::pack::{check, places, read};

/// Every pack in the repository: each folder of `scenarios/`, by name.
fn repo_packs(root: &Path) -> Vec<PathBuf> {
    let mut packs: Vec<PathBuf> =
        std::fs::read_dir(nat20_table::pack::studio_of(root).join("scenarios"))
            .map(|dir| {
                dir.filter_map(|entry| entry.ok().map(|e| e.path()))
                    .filter(|p| p.is_dir())
                    .collect()
            })
            .unwrap_or_default();
    packs.sort();
    packs
}

/// Writes each scene file's anchors from its place, and each text scene's whole file: nothing for
/// a pack in no world.
fn write_places(pack: &Path, root: &Path) -> Result<(), String> {
    let adventure = read::read_skeleton(pack)?;
    let Some(world) = read::pack_world(pack, &adventure) else {
        return Ok(());
    };
    let text = read::read_text_scenes(pack)?;
    let scenes = places::scene_places(&adventure, &text);
    for file in places::write_pack_places(pack, &world, &scenes)? {
        let shown = file.strip_prefix(root).unwrap_or(&file);
        println!("wrote {}", shown.display());
    }
    Ok(())
}

/// A path's parts with `.` and `..` worked out on its text.
fn parts(p: &Path) -> Vec<std::path::Component<'_>> {
    use std::path::Component;
    let mut out: Vec<Component> = Vec::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// `to` relative to `from`, both worked out on their text, as Node's
/// `path.relative(cwd, path.resolve(pack))` does; `.` for the same folder.
fn relative(from: &Path, to: &Path) -> String {
    let (from, to) = (parts(from), parts(to));
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut out = PathBuf::new();
    for _ in common..from.len() {
        out.push("..");
    }
    for c in &to[common..] {
        out.push(c);
    }
    match out.display().to_string() {
        s if s.is_empty() => ".".into(),
        s => s,
    }
}

/// Prints each report, as the TS `pack:check` did; true when any pack has a problem. Warnings
/// never fail the check (MAP-11: fights are a recommendation).
fn print_reports(reports: &[check::PackReport]) -> bool {
    let cwd = std::env::current_dir().unwrap_or_default();
    let mut failed = false;
    for report in reports {
        let name = relative(&cwd, &std::path::absolute(&report.pack).unwrap_or_default());
        let warnings: Vec<String> = report
            .warnings
            .iter()
            .map(|w| format!("  - warning: {w}"))
            .collect();
        if report.problems.is_empty() {
            let more = if warnings.is_empty() {
                String::new()
            } else {
                format!("; {} warning(s)", warnings.len())
            };
            println!(
                "{name}: ok, {}, {} scenes load in order{more}",
                report.title.as_deref().unwrap_or_default(),
                report.loaded.len()
            );
        } else {
            failed = true;
            println!("{name}: {} problem(s)", report.problems.len());
            for problem in &report.problems {
                println!("  - {problem}");
            }
        }
        for w in &warnings {
            println!("{w}");
        }
    }
    failed
}

/// Runs `pack <command> [pack ...]`.
pub fn run(root: &Path, args: &[&str]) {
    match args {
        ["places", packs @ ..] => {
            let packs: Vec<PathBuf> = if packs.is_empty() {
                repo_packs(root)
            } else {
                packs.iter().map(PathBuf::from).collect()
            };
            for pack in packs {
                if let Err(error) = write_places(&pack, root) {
                    eprintln!("{}: {error}", pack.display());
                    std::process::exit(1);
                }
            }
        }
        ["deeds"] => {
            // Every world's deed index (`worlds/<world>/deeds.md`): who writes each deed, who reads it.
            let worlds = nat20_table::pack::studio_of(root).join("worlds");
            let mut dirs: Vec<PathBuf> = std::fs::read_dir(&worlds)
                .map(|d| {
                    d.filter_map(|e| e.ok().map(|e| e.path()))
                        .filter(|p| p.join("map.json").exists())
                        .collect()
                })
                .unwrap_or_default();
            dirs.sort();
            for world in dirs {
                let id = world
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let written = nat20_table::pack::deed_index::packs_on_world(
                    &nat20_table::pack::studio_of(root).join("scenarios"),
                    &id,
                )
                .and_then(|packs| nat20_table::pack::deed_index::deed_index(&world, &packs))
                .and_then(|ix| {
                    let unwritten = ix.unwritten().len();
                    std::fs::write(world.join("deeds.md"), ix.markdown())
                        .map_err(|e| e.to_string())?;
                    println!(
                        "{}: {} deeds, {} owed a reader, {} read and never written",
                        world.display(),
                        ix.writers
                            .keys()
                            .chain(ix.readers.keys())
                            .collect::<std::collections::BTreeSet<_>>()
                            .len(),
                        ix.unread().len(),
                        unwritten
                    );
                    Ok(())
                });
                if let Err(error) = written {
                    eprintln!("{}: {error}", world.display());
                    std::process::exit(1);
                }
            }
        }
        ["check", rest @ ..] => {
            let json = rest.first() == Some(&"--json");
            let rest = if json { &rest[1..] } else { rest };
            let packs: Vec<PathBuf> = if rest.is_empty() {
                repo_packs(root)
            } else {
                rest.iter().map(PathBuf::from).collect()
            };
            let reports: Vec<check::PackReport> =
                packs.iter().map(|p| check::check_pack(p)).collect();
            let failed = if json {
                println!(
                    "{}",
                    serde_json::to_string(&reports).expect("reports serialize")
                );
                reports.iter().any(|r| !r.problems.is_empty())
            } else {
                print_reports(&reports)
            };
            if failed {
                std::process::exit(1);
            }
        }
        _ => {
            eprintln!("usage: nat20-dev pack places|check [--json] [pack ...] | pack deeds");
            std::process::exit(2);
        }
    }
}
