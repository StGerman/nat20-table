//! `cargo run -p xtask -- studio [--check]` (CON-60; design
//! `docs/design/studio-content-root-design.md` §4): the writers' content checkout.
//!
//! `content.lock` at the repository root holds one line, the nat20-studio commit this table was
//! tested with. `studio` makes `studio/` (ignored by git) a checkout of that commit: it clones or
//! fetches only that commit, shallow, and checks it out detached. It refuses to touch a `studio/`
//! with uncommitted changes, so a writer's edits there are never lost. `--check` changes nothing and
//! says whether `studio/` sits on the lock's commit.

use std::path::Path;
use std::process::Command;

/// Where the writers' content lives.
pub const STUDIO_URL: &str = "https://github.com/StGerman/nat20-studio.git";

/// What the task printed and its exit code.
pub struct Outcome {
    pub lines: Vec<String>,
    pub code: u8,
}

fn fail(line: String) -> Outcome {
    Outcome {
        lines: vec![line],
        code: 1,
    }
}

/// The commit `content.lock` names: 40 lowercase hex digits on its first line.
pub fn read_lock(root: &Path) -> Result<String, String> {
    let file = root.join("content.lock");
    let text = std::fs::read_to_string(&file)
        .map_err(|e| format!("{} does not read: {e}", file.display()))?;
    let commit = text.lines().next().unwrap_or("").trim().to_string();
    if commit.len() == 40
        && commit
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    {
        Ok(commit)
    } else {
        Err(format!(
            "{} must hold one studio commit, 40 lowercase hex digits; it holds {commit:?}",
            file.display()
        ))
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| format!("git does not run: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(format!(
            "git {} failed in {}: {}",
            args.join(" "),
            dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Runs the task: `[]` checks out the lock's commit, `["--check"]` only compares.
pub fn run(root: &Path, args: &[&str]) -> Outcome {
    let commit = match read_lock(root) {
        Ok(commit) => commit,
        Err(e) => return fail(e),
    };
    let dir = root.join("studio");
    let head = || git(&dir, &["rev-parse", "HEAD"]).ok();
    match args {
        ["--check"] => match head() {
            Some(h) if h == commit => Outcome {
                lines: vec![format!("studio/ is on {commit}, as content.lock says")],
                code: 0,
            },
            Some(h) => fail(format!(
                "studio/ is on {h}, content.lock says {commit}: run `cargo run -p xtask -- studio`"
            )),
            None => fail(format!(
                "no studio checkout in {}: run `cargo run -p xtask -- studio`",
                dir.display()
            )),
        },
        [] => match checkout(&dir, &commit) {
            Ok(()) => Outcome {
                lines: vec![format!("studio/ is on {commit}")],
                code: 0,
            },
            Err(e) => fail(e),
        },
        _ => Outcome {
            lines: vec!["usage: cargo run -p xtask -- studio [--check]".to_string()],
            code: 2,
        },
    }
}

fn checkout(dir: &Path, commit: &str) -> Result<(), String> {
    if !dir.join(".git").exists() {
        if dir.exists() && std::fs::read_dir(dir).map_or(true, |mut d| d.next().is_some()) {
            return Err(format!(
                "{} exists and is not a git checkout: move it away, or point $NAT20_STUDIO at it",
                dir.display()
            ));
        }
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        git(dir, &["init", "-q"])?;
        git(dir, &["remote", "add", "origin", STUDIO_URL])?;
    } else {
        let changes = git(dir, &["status", "--porcelain"])?;
        if !changes.is_empty() {
            return Err(format!(
                "{} has uncommitted changes; commit or stash them first:\n{changes}",
                dir.display()
            ));
        }
    }
    if git(dir, &["rev-parse", "HEAD"]).ok().as_deref() == Some(commit) {
        return Ok(());
    }
    git(dir, &["fetch", "-q", "--depth", "1", "origin", commit])?;
    git(dir, &["checkout", "-q", "--detach", commit])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lock_holds_one_commit() {
        let dir = std::env::temp_dir().join(format!("xtask-lock-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sha = "0123456789abcdef0123456789abcdef01234567";
        std::fs::write(dir.join("content.lock"), format!("{sha}\n")).unwrap();
        assert_eq!(read_lock(&dir).unwrap(), sha);
        std::fs::write(dir.join("content.lock"), "main\n").unwrap();
        assert!(read_lock(&dir).unwrap_err().contains("40 lowercase hex"));
        std::fs::remove_file(dir.join("content.lock")).unwrap();
        assert!(read_lock(&dir).unwrap_err().contains("does not read"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
