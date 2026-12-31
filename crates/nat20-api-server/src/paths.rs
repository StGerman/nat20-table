//! Where the engine reads its content at run time (TASKS.md API-18, contract/protocol.md §2.1).
//!
//! Each directory comes from an environment variable when it is set and not empty, so the binary
//! runs outside the checkout it was built in: the game spawns it with a scenario pack as its data
//! directory. Unset, each falls back to its place in the build checkout, as before.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

/// The data directory: `scenes/<scene_id>.json` is read from it. A scenario pack is one.
pub const DATA_DIR_VAR: &str = "NAT20_DATA_DIR";
/// The directory of the shipped characters, `<character>/build.json` (protocol §2.2; MAP-47).
/// Its name is from when they were flat pregen files.
pub const PREGENS_DIR_VAR: &str = "NAT20_PREGENS_DIR";
/// The directory of terrain meshes, `<map>.obj`.
pub const MAPS_DIR_VAR: &str = "NAT20_MAPS_DIR";
/// The directory of shared worlds, `<id>/map.json` and `<id>/goods.json` (API-41).
pub const WORLDS_DIR_VAR: &str = "NAT20_WORLDS_DIR";
/// The writers' content root (CON-60): scenario packs, worlds, characters, portraits.
pub const STUDIO_VAR: &str = "NAT20_STUDIO";
/// The file at a checkout's root that names the nat20-studio commit it was tested with (CON-60).
pub const CONTENT_LOCK: &str = "content.lock";

/// The writers' content root of this build's checkout: see [`studio_root_of`].
pub fn studio_root() -> PathBuf {
    studio_root_of(&checkout())
}

/// The writers' content root of the checkout `base` (CON-60; design
/// `docs/design/studio-content-root-design.md` §1): `$NAT20_STUDIO` when it is set and not empty;
/// else `base/studio/`, the nat20-studio checkout, once `base` names a studio commit in
/// `content.lock`; else `base` itself, while the content still lives in this repository.
/// `scenarios/`, `worlds/`, `characters/` and `portraits/` are read under it.
pub fn studio_root_of(base: &Path) -> PathBuf {
    let in_checkout = if base.join(CONTENT_LOCK).is_file() {
        base.join("studio")
    } else {
        base.to_path_buf()
    };
    resolve(std::env::var_os(STUDIO_VAR), in_checkout)
}

/// Nothing when the writers' content root ([`studio_root`]) is there; else a sentence naming the
/// command that makes it, for a read error to end with (CON-60 design §1: a missing root is a load
/// error that says how to make it, never an empty game).
pub fn studio_missing_hint() -> String {
    let root = studio_root();
    if root.is_dir() {
        String::new()
    } else {
        format!(
            " (no writers' content at {}: run `cargo run -p xtask -- studio`, or set ${STUDIO_VAR})",
            root.display()
        )
    }
}

/// The data directory: `$NAT20_DATA_DIR`, else this crate's `data/`.
pub fn data_dir() -> PathBuf {
    resolve(
        std::env::var_os(DATA_DIR_VAR),
        checkout().join("crates/nat20-api-server/data"),
    )
}

/// The shipped characters' directory: `$NAT20_PREGENS_DIR`, else `characters/` under the
/// content root ([`studio_root`]). Each character is a folder with its build, `<character>/build.json`.
pub fn pregens_dir() -> PathBuf {
    resolve(
        std::env::var_os(PREGENS_DIR_VAR),
        studio_root().join("characters"),
    )
}

/// Every build in the shipped characters' directory and the made heroes' one ([`characters_dir`],
/// CON-92), as (the build's `id`, its file): `<folder>/<character>/build.json`, read for its `id` alone. A folder with no
/// build (`characters/templates/`) is skipped; a file that does not read is listed under its
/// folder's name, so [`find_build`] reports it rather than skipping it.
pub fn builds() -> Vec<(String, PathBuf)> {
    let mut roots = vec![pregens_dir(), characters_dir()];
    roots.extend(more_builds().iter().cloned());
    builds_in(&roots)
}

/// Folders of builds this process reads beside those two ([`also_builds_in`]).
static MORE_BUILDS: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

fn more_builds() -> std::sync::MutexGuard<'static, Vec<PathBuf>> {
    MORE_BUILDS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Has [`builds`] read `dir` too, laid out as the made heroes' folder is, until the guard is
/// dropped. `pack load` stands its trial heroes in such a folder, so that a check never writes
/// into the player's own (CON-153). Their ids are the caller's to keep apart from every other.
pub fn also_builds_in(dir: PathBuf) -> MoreBuilds {
    more_builds().push(dir.clone());
    MoreBuilds(dir)
}

/// A folder [`builds`] reads until this is dropped ([`also_builds_in`]).
#[derive(Debug)]
pub struct MoreBuilds(PathBuf);

impl Drop for MoreBuilds {
    fn drop(&mut self) {
        let mut all = more_builds();
        if let Some(at) = all.iter().position(|d| *d == self.0) {
            all.remove(at);
        }
    }
}

fn builds_in(roots: &[PathBuf]) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    for root in roots {
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        let mut files: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path().join("build.json")))
            .filter(|f| f.is_file())
            .collect();
        files.sort();
        for file in files {
            let id = std::fs::read_to_string(&file)
                .ok()
                .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
                .and_then(|v| v["id"].as_str().map(str::to_owned))
                .unwrap_or_else(|| {
                    let folder = file.parent().and_then(|p| p.file_name());
                    folder.map_or_else(String::new, |f| f.to_string_lossy().into_owned())
                });
            out.push((id, file));
        }
    }
    out
}

/// The build file whose `id` is `id`, among [`builds`]; refused when none has it or two do.
pub fn find_build(id: &str) -> Result<PathBuf, String> {
    find_in(builds(), id)
}

fn find_in(all: Vec<(String, PathBuf)>, id: &str) -> Result<PathBuf, String> {
    let mut found = all.iter().filter(|(b, _)| b == id).map(|(_, f)| f);
    match (found.next(), found.next()) {
        (Some(file), None) => Ok(file.clone()),
        (Some(a), Some(b)) => Err(format!(
            "Two builds have the id {id}: {} and {}.",
            a.display(),
            b.display()
        )),
        _ => {
            let mut ids: Vec<&str> = all.iter().map(|(b, _)| b.as_str()).collect();
            ids.sort_unstable();
            ids.dedup();
            Err(format!(
                "There is no pregen {id}; known pregens: {}.",
                ids.join(", ")
            ))
        }
    }
}

/// The terrain directory: `$NAT20_MAPS_DIR`, else `maps/` at the repository root.
pub fn maps_dir() -> PathBuf {
    resolve(std::env::var_os(MAPS_DIR_VAR), checkout().join("maps"))
}

/// The shared worlds directory: `$NAT20_WORLDS_DIR`, else `worlds/` under the content root
/// ([`studio_root`]). A scenario pack's own `worlds/<id>/` comes first.
pub fn worlds_dir() -> PathBuf {
    resolve(
        std::env::var_os(WORLDS_DIR_VAR),
        studio_root().join("worlds"),
    )
}

/// The directory of made heroes, `<id>/build.json` (CON-92, decision 0116's layout):
/// `$NAT20_CHARACTERS_DIR`, else `characters/` in `$NAT20_HOME`, else `~/.nat20/characters`.
/// A hero a player made lives with the player, not in the repository.
pub const CHARACTERS_DIR_VAR: &str = "NAT20_CHARACTERS_DIR";

/// See [`CHARACTERS_DIR_VAR`].
pub fn characters_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os(CHARACTERS_DIR_VAR).filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    if let Some(home) = std::env::var_os("NAT20_HOME").filter(|d| !d.is_empty()) {
        return PathBuf::from(home).join("characters");
    }
    std::env::home_dir()
        .map(|home| home.join(".nat20/characters"))
        .unwrap_or_else(|| PathBuf::from(".nat20/characters"))
}

/// Our registry overlay, `content/registries/` at the repository root: content in our own
/// namespace `nat20_demo::` that core loads beside its own (the goblin species, CHR-17). Core's
/// `NAT20_REGISTRY_OVERLAYS` may name more folders.
pub fn registry_overlay_dir() -> PathBuf {
    checkout().join("content/registries")
}

/// The repository root this binary was built in.
fn checkout() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn resolve(value: Option<OsString>, fallback: PathBuf) -> PathBuf {
    match value {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => fallback,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_set_variable_wins_and_an_empty_one_falls_back() {
        let fallback = PathBuf::from("/checkout/maps");
        assert_eq!(
            resolve(Some("/pack".into()), fallback.clone()),
            PathBuf::from("/pack")
        );
        assert_eq!(resolve(Some("".into()), fallback.clone()), fallback);
        assert_eq!(resolve(None, fallback.clone()), fallback);
    }

    #[test]
    fn the_fallbacks_are_the_checkout_directories() {
        assert!(
            checkout()
                .join("crates/nat20-api-server/data/scenes")
                .is_dir()
        );
        assert!(studio_root().join("characters").is_dir());
        assert!(checkout().join("maps").is_dir());
    }

    /// The content root is the checkout itself until a `content.lock` names a studio commit, then
    /// the checkout's `studio/`.
    #[test]
    fn the_studio_root_follows_the_lock() {
        let base = std::env::temp_dir().join(format!("nat20-studio-root-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        if std::env::var_os(STUDIO_VAR).is_none_or(|v| v.is_empty()) {
            assert_eq!(studio_root_of(&base), base);
            std::fs::write(base.join(CONTENT_LOCK), "0".repeat(40)).unwrap();
            assert_eq!(studio_root_of(&base), base.join("studio"));
        }
        std::fs::remove_dir_all(&base).unwrap();
    }

    /// A build is found by its `id`, not its folder; a folder with no build is skipped; two
    /// builds with one id are refused, naming both.
    #[test]
    fn a_build_is_found_by_its_id_and_two_with_one_id_are_refused() {
        let root = std::env::temp_dir().join(format!("nat20-builds-{}", std::process::id()));
        let put = |folder: &str, id: &str| {
            let dir = root.join(folder);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("build.json"), format!(r#"{{"id": "{id}"}}"#)).unwrap();
        };
        put("bren", "fighter_l2");
        std::fs::create_dir_all(root.join("templates")).unwrap();
        let all = builds_in(std::slice::from_ref(&root));
        assert_eq!(all.len(), 1);
        assert_eq!(
            find_in(all.clone(), "fighter_l2").unwrap(),
            root.join("bren/build.json")
        );
        let none = find_in(all, "bren").unwrap_err();
        assert!(none.contains("known pregens: fighter_l2"), "{none}");
        put("bren_again", "fighter_l2");
        let two = find_in(builds_in(std::slice::from_ref(&root)), "fighter_l2").unwrap_err();
        assert!(
            two.starts_with("Two builds have the id fighter_l2"),
            "{two}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
