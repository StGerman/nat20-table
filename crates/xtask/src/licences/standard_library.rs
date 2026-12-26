//! The standard library's own licences. It is linked in like any crate, yet it is no crate of
//! `Cargo.lock`: its notices come with the toolchain, in `share/doc/rust/`, for every platform Rust
//! runs on and for what only builds or tests it. This takes the ones for what is linked.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{Entries, add, mit, prefer_mit};

/// The library's crates from Rust's own tree, under the notices of its "In-tree files".
const IN_TREE: [&str; 15] = [
    "alloc",
    "compiler_builtins",
    "core",
    "panic_abort",
    "panic_unwind",
    "proc_macro",
    "profiler_builtins",
    "rustc_std_workspace_alloc",
    "rustc_std_workspace_core",
    "rustc_std_workspace_std",
    "std",
    "std_detect",
    "sysroot",
    "test",
    "unwind",
];

/// What the library links to print a backtrace and Rust's notices leave out. Each offers MIT.
const UNLISTED: [&str; 4] = ["addr2line", "adler2", "miniz_oxide", "object"];

/// Adds the library's entries, or says which of its crates has no licence we know of.
pub(super) fn add_to(entries: &mut Entries, root: &Path) -> Result<(), String> {
    let sysroot = sysroot(root)?;
    let docs = sysroot.join("share/doc/rust");
    let page = read(&docs.join("COPYRIGHT-library.html"))?;
    let (page, out_of_tree) = page
        .split_once("<h2 id=\"out-of-tree-dependencies\">")
        .ok_or("Rust's notices have a new form")?;
    let (_, in_tree) = page
        .split_once("<h2 id=\"in-tree-files\">")
        .ok_or("Rust's notices have a new form")?;
    let name = "The Rust standard library";
    let in_tree = plain(in_tree);
    let in_tree: Vec<&str> = in_tree
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    add(entries, "Apache-2.0 OR MIT", in_tree.join("\n"), name);
    add(entries, "MIT", mit("The Rust Project Developers"), name);
    for licence in ["Apache-2.0", "LLVM-exception", "Unicode-3.0"] {
        let text = read(&docs.join(format!("licenses/{licence}.txt")))?;
        add(entries, licence, text, name);
    }

    let mut left = linked(&sysroot)?;
    left.retain(|name| !IN_TREE.contains(&name.as_str()));
    let mut listed = BTreeSet::new();
    for block in out_of_tree.split("<h3>").skip(1) {
        let notice = Notice::of(block).ok_or("Rust's notices have a new form")?;
        let library = notice.name.replace('-', "_");
        if left.contains(&library) {
            for (licence, text) in notice.texts {
                let name = format!("{} {}", notice.name, notice.version);
                add(entries, &licence, text, &name);
            }
            listed.insert(library);
        }
    }
    for name in left.difference(&listed) {
        if !UNLISTED.contains(&name.as_str()) {
            return Err(format!("no licence for the standard library's {name}"));
        }
        let holder = format!("the contributors of {name}");
        add(entries, "MIT", mit(&holder), name);
    }
    Ok(())
}

/// One crate of the "Out-of-tree dependencies".
struct Notice {
    name: String,
    version: String,
    /// By licence, the texts we take.
    texts: Vec<(String, String)>,
}

impl Notice {
    /// Reads `📦 cfg-if-1.0.4</h3> … <b>License:</b> MIT OR Apache-2.0</p> …` and, for each file the
    /// crate ships, `<code>LICENSE-MIT</code></summary> <pre>…</pre>`.
    fn of(block: &str) -> Option<Self> {
        let title = between(block, " ", "</h3>")?;
        let dash = title
            .match_indices('-')
            .map(|(at, _)| at)
            .find(|at| title[at + 1..].starts_with(|c: char| c.is_ascii_digit()))?;
        let terms = plain(between(block, "<b>License:</b>", "</p>")?);
        let files = block.split("<code>").skip(1).filter_map(|file| {
            let (name, _) = file.split_once("</code>")?;
            Some((
                name.to_uppercase(),
                plain(between(file, "<pre>", "</pre>")?),
            ))
        });
        let (licence, files) = prefer_mit(&terms, files.collect());
        let texts = files.into_iter().map(|(_, text)| (licence.clone(), text));
        Some(Self {
            name: title[..dash].to_owned(),
            version: title[dash + 1..].to_owned(),
            texts: texts.collect(),
        })
    }
}

fn sysroot(root: &Path) -> Result<PathBuf, String> {
    let out = Command::new("rustc")
        .args(["--print", "sysroot"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("cannot run rustc: {e}"))?;
    Ok(PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()))
}

/// The library's crates as the toolchain ships them, `lib<name>-<hash>.rlib`, for every platform
/// installed.
fn linked(sysroot: &Path) -> Result<BTreeSet<String>, String> {
    let mut names = BTreeSet::new();
    for platform in files(&sysroot.join("lib/rustlib"))? {
        let Ok(libraries) = files(&platform.join("lib")) else {
            continue;
        };
        for library in libraries {
            let file = library.file_name().unwrap_or_default().to_string_lossy();
            if let Some(name) = file.strip_suffix(".rlib")
                && let Some((name, _)) = name.strip_prefix("lib").unwrap_or(name).rsplit_once('-')
            {
                names.insert(name.to_owned());
            }
        }
    }
    if names.is_empty() {
        return Err(format!("no standard library under {}", sysroot.display()));
    }
    Ok(names)
}

fn files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(entries.flatten().map(|entry| entry.path()).collect())
}

fn read(file: &Path) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(start)?;
    Some(rest.split_once(end)?.0)
}

/// The page's text with its tags gone and its escaped signs read back.
fn plain(html: &str) -> String {
    let mut text = String::new();
    for piece in html.split('<') {
        text.push_str(piece.split_once('>').map_or(piece, |(_, after)| after));
    }
    let signs = [("&#34;", "\""), ("&#39;", "'"), ("&#60;", "<")];
    for (escaped, sign) in signs.into_iter().chain([("&#62;", ">"), ("&#38;", "&")]) {
        text = text.replace(escaped, sign);
    }
    text.trim().to_owned()
}
