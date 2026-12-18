//! Every pack in `scenarios/` passes the pack check with no warning and loads its scenes (was the TS table's
//! `game/test/pack-check.test.ts`, gone with CON-56): a stale scene file, an unknown stat block or
//! a card missing a section fails here instead of at a live run's start.
// DEPRECATED(CON-60): goes with the pack check, when CON-60's design says (decision 0127).

use std::path::Path;

use nat20_table::pack::check::check_pack;

#[test]
fn every_pack_in_the_repository_passes_the_pack_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // The pack check finds worlds and people through `$NAT20_REPO`: this checkout's, as its packs.
    // SAFETY: this file's only test, set before anything reads the environment.
    unsafe { std::env::set_var("NAT20_REPO", &root) };
    let scenarios = nat20_table::pack::studio_of(&root).join("scenarios");
    let mut packs: Vec<_> = std::fs::read_dir(&scenarios)
        .expect("scenarios/")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    packs.sort();
    assert!(packs.len() >= 3, "the Mill, Fair in Wend and The Way Back");
    for pack in packs {
        let report = check_pack(&pack);
        assert!(
            report.problems.is_empty(),
            "{}: {:#?}",
            pack.display(),
            report.problems
        );
        assert!(
            report.warnings.is_empty(),
            "{}: {:#?}",
            pack.display(),
            report.warnings
        );
        assert!(
            !report.loaded.is_empty(),
            "{}: no scene loaded",
            pack.display()
        );
    }
}
