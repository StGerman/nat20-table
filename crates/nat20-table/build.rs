//! Records the commit the table was built from, whether its Rust code had changes, and the studio
//! commit its `content.lock` names (CON-60), so a run names the build that played it and not
//! whatever the checkout holds when it starts.

use std::{env, path::Path, process::Command};

fn main() {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(&root)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    // Built again when the commit moves (HEAD, its branch, packed refs), the index changes, or
    // any of the workspace's crates does.
    let mut watched = vec!["HEAD".to_string(), "index".into(), "packed-refs".into()];
    watched.extend(git(&["symbolic-ref", "-q", "HEAD"]));
    for name in watched {
        if let Some(path) = git(&["rev-parse", "--git-path", &name]) {
            println!("cargo:rerun-if-changed={}", root.join(path).display());
        }
    }
    println!("cargo:rerun-if-changed={}", root.join("crates").display());
    println!(
        "cargo:rerun-if-changed={}",
        root.join("Cargo.lock").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        root.join("content.lock").display()
    );
    let commit = git(&["rev-parse", "HEAD"]).unwrap_or_else(|| "unknown".into());
    let dirty = git(&[
        "status",
        "--porcelain",
        "--untracked-files=no",
        "--",
        "crates",
        "Cargo.toml",
        "Cargo.lock",
    ])
    .is_none_or(|status| !status.is_empty());
    // As the app counts its own builds.
    let number = git(&["rev-list", "--count", "HEAD"]).unwrap_or_else(|| "0".into());
    println!("cargo:rustc-env=NAT20_TABLE_BUILD_COMMIT={commit}");
    println!("cargo:rustc-env=NAT20_TABLE_BUILD_NUMBER={number}");
    println!("cargo:rustc-env=NAT20_TABLE_BUILD_DIRTY={dirty}");
    let lock = std::fs::read_to_string(root.join("content.lock"))
        .map(|t| t.lines().next().unwrap_or("").trim().to_string())
        .unwrap_or_default();
    println!("cargo:rustc-env=NAT20_TABLE_STUDIO_LOCK={lock}");
}
