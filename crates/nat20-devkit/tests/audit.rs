//! `nat20-dev audit` on a recorded game (`crates/nat20-duel/tests/fixtures/m5_yard`): a clean run
//! passes, and a planted leak fails it with exit code 1.

use std::{fs, path::PathBuf, process::Command};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The engine's test scenes: the pack the game fixtures play.
fn pack() -> PathBuf {
    repo().join("crates/nat20-api-server/data")
}

fn read(name: &str, file: &str) -> String {
    let path = repo().join(format!("crates/nat20-duel/tests/fixtures/{name}.{file}"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn the_cli_passes_a_clean_run_and_fails_a_planted_leak() {
    let run = std::env::temp_dir().join(format!("nat20-dev-audit-{}", std::process::id()));
    fs::create_dir_all(&run).unwrap();
    for file in ["transcript.jsonl", "session-log.jsonl", "inputs.jsonl"] {
        fs::write(run.join(file), read("m5_yard", file)).unwrap();
    }
    let audit = || {
        Command::new(env!("CARGO_BIN_EXE_nat20-dev"))
            .arg("audit")
            .arg(&run)
            .arg("--pack")
            .arg(pack())
            .output()
            .unwrap()
    };
    let clean = audit();
    let stdout = String::from_utf8_lossy(&clean.stdout).to_string();
    assert!(clean.status.success(), "{stdout}");
    assert!(
        stdout.contains("0 problems") && stdout.contains("0 leaks"),
        "{stdout}"
    );

    let planted = r#"{"seat":"maren","text":"What happened:\nThe DM starts yard_fight."}"#;
    fs::write(
        run.join("inputs.jsonl"),
        read("m5_yard", "inputs.jsonl") + planted + "\n",
    )
    .unwrap();
    let leaky = audit();
    let stdout = String::from_utf8_lossy(&leaky.stdout).to_string();
    assert_eq!(leaky.status.code(), Some(1), "{stdout}");
    assert!(
        stdout.contains("leak: inputs line") && stdout.contains("yard_fight"),
        "{stdout}"
    );
    fs::remove_dir_all(&run).unwrap();
}
