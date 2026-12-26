//! `cargo run -p xtask -- licences <file>` (CON-102): the licences the Fine Print app shows for its
//! Rust half, each crate linked into `nat20-phone` with the text the crate itself ships. Which
//! licences may be there at all is `cargo deny`'s to say (`deny.toml`); this writes them down.
//!
//! An entry is the licence's name, its crates one to a line, and the text; a line of 80 `=` stands
//! between two. nat20-app reads that form.

mod standard_library;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use serde_json::Value;

/// What the library is built for (`tools/phone-lib/build.sh`).
const TARGETS: [&str; 3] = [
    "aarch64-apple-ios",
    "aarch64-apple-ios-sim",
    "aarch64-apple-darwin",
];

/// A licence's name and text, and the crates under it.
type Entries = BTreeMap<(String, String), BTreeSet<String>>;

/// Writes the licences to `out`.
pub fn run(root: &Path, out: &str) -> Result<(), String> {
    let linked = linked(root)?;
    let mut args = vec!["metadata", "--format-version", "1"];
    args.extend(
        TARGETS
            .iter()
            .flat_map(|target| ["--filter-platform", target]),
    );
    let metadata = cargo(root, &args)?;
    let metadata: Value = serde_json::from_str(&metadata).map_err(|e| e.to_string())?;
    let packages = metadata["packages"].as_array().ok_or("no packages")?;
    let mut entries = Entries::new();
    standard_library::add_to(&mut entries, root)?;
    let others = packages.iter().filter(|p| !p["source"].is_null());
    for package in others {
        let name = format!("{} {}", word(package, "name"), word(package, "version"));
        if linked.contains(&name) {
            for (licence, text) in texts(package).map_err(|e| format!("{name}: {e}"))? {
                add(&mut entries, &licence, text, &name);
            }
        }
    }
    std::fs::write(out, written(&entries)).map_err(|e| format!("cannot write {out}: {e}"))
}

/// Every crate whose code is in the library, as `name version`: not what only builds it.
fn linked(root: &Path) -> Result<BTreeSet<String>, String> {
    let mut args = vec!["tree", "-p", "nat20-phone", "--prefix", "none"];
    args.extend(["--edges", "normal,no-proc-macro", "--format", "{p}"]);
    args.extend(TARGETS.iter().flat_map(|target| ["--target", target]));
    let tree = cargo(root, &args)?;
    let crates = tree.lines().filter_map(|line| {
        let mut words = line.split(' ');
        let name = words.next()?;
        Some(format!("{name} {}", words.next()?.strip_prefix('v')?))
    });
    Ok(crates.collect())
}

fn cargo(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("cargo")
        .args(args)
        .arg("--locked")
        .current_dir(root)
        .output()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    String::from_utf8(out.stdout).map_err(|e| e.to_string())
}

/// A crate's licences by name and text.
fn texts(package: &Value) -> Result<Vec<(String, String)>, String> {
    let terms = word(package, "license");
    let dir = Path::new(word(package, "manifest_path"))
        .parent()
        .ok_or("no folder")?;
    let mut files = Vec::new();
    for file in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let file = file.map_err(|e| e.to_string())?;
        let name = file.file_name().to_string_lossy().to_uppercase();
        let is_licence = ["LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE"]
            .iter()
            .any(|start| name.starts_with(start));
        if is_licence && file.path().is_file() {
            let text = std::fs::read_to_string(file.path()).map_err(|e| e.to_string())?;
            files.push((name, text.replace("\r\n", "\n")));
        }
    }
    files.sort();
    let (licence, files) = prefer_mit(terms, files);
    // Some crates name their licence and ship no text of it.
    if files.is_empty() && licence == "MIT" {
        return Ok(vec![(licence, mit(&holder(package)))]);
    }
    if files.is_empty() {
        return Err(format!("ships no text of its licence, {terms}"));
    }
    let texts = files.into_iter().map(|(_, text)| (licence.clone(), text));
    Ok(texts.collect())
}

/// Where a crate offers MIT among others, MIT is the one we take: its name, and of the crate's files
/// (by upper-case name) the one that holds it.
fn prefer_mit(terms: &str, mut files: Vec<(String, String)>) -> (String, Vec<(String, String)>) {
    if terms.contains("AND") || !terms.split([' ', '/']).any(|term| term == "MIT") {
        return (terms.to_owned(), files);
    }
    if files.iter().any(|(name, _)| name.contains("MIT")) {
        files.retain(|(name, _)| name.contains("MIT"));
    }
    ("MIT".to_owned(), files)
}

/// Who holds the rights to a crate that ships no licence text: its authors, else its contributors.
fn holder(package: &Value) -> String {
    let authors = package["authors"].as_array().into_iter().flatten();
    let authors: Vec<&str> = authors.filter_map(Value::as_str).collect();
    if authors.is_empty() {
        format!("the contributors of {}", word(package, "name"))
    } else {
        authors.join(", ")
    }
}

fn word<'a>(package: &'a Value, field: &str) -> &'a str {
    package[field].as_str().unwrap_or_default()
}

fn add(entries: &mut Entries, licence: &str, text: String, name: &str) {
    let key = (licence.to_owned(), text.trim().to_owned());
    entries.entry(key).or_default().insert(name.to_owned());
}

fn written(entries: &Entries) -> String {
    let line = format!("\n{}\n\n", "=".repeat(80));
    let entries = entries.iter().map(|((licence, text), crates)| {
        let crates: String = crates.iter().map(|name| format!("- {name}\n")).collect();
        format!("{licence}\n\n{crates}\n{text}\n")
    });
    entries.collect::<Vec<_>>().join(&line)
}

fn mit(holder: &str) -> String {
    format!("Copyright (c) {holder}\n\n{MIT}")
}

const MIT: &str = "\
Permission is hereby granted, free of charge, to any person obtaining a copy of this software and \
associated documentation files (the \"Software\"), to deal in the Software without restriction, \
including without limitation the rights to use, copy, modify, merge, publish, distribute, \
sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is \
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or \
substantial portions of the Software.

THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT \
NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND \
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, \
DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT \
OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.";

#[cfg(test)]
mod tests {
    use super::*;

    /// CDLA-Permissive-2.0 is allowed on condition that the app carries its text (CON-101).
    #[test]
    fn every_linked_crate_has_its_text() {
        let root = crate::root();
        let out = std::env::temp_dir().join(format!("licences-{}.txt", std::process::id()));
        run(&root, out.to_str().unwrap()).unwrap();
        let file = std::fs::read_to_string(&out).unwrap();
        std::fs::remove_file(&out).unwrap();
        for name in linked(&root).unwrap() {
            assert!(
                name.starts_with("nat20-") || file.contains(&format!("- {name}\n")),
                "{name}"
            );
        }
        // The standard library's own, which are no crates of Cargo.lock.
        for notice in [
            "2014 Alex Crichton",
            "Unicode, Inc",
            "- gimli ",
            "- addr2line\n",
        ] {
            assert!(file.contains(notice), "{notice}");
        }
        assert!(
            !file.contains("- clap "),
            "what only builds Rust is not in the library"
        );

        let line = format!("\n{}\n", "=".repeat(80));
        let mut entries = file.split(&line);
        let roots = entries.find(|entry| entry.contains("- webpki-roots "));
        let roots = roots.expect("the root certificates");
        assert!(roots.trim().starts_with("CDLA-Permissive-2.0\n"));
        assert!(roots.contains("Community Data License Agreement"));
    }
}
