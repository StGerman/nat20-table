//! Scenario packs (TS `game/src/pack/`, CON-52): the skeleton and its text scenes, the people and
//! places of the pack's world, and the whole pack as the Narrator's prompt carries it.
//!
//! - [`adventure`]: the skeleton's types and the rules its schema adds.
//! - [`text_scene`]: a scene that is a text file with a YAML header (MAP-45).
//! - [`place`]: what a skeleton scene says of its place, and a world's place records (MAP-39).
//! - [`model`]: a place as a model, what stands there and what it wears (CON-159).
//! - [`places`]: the place records checked against a pack, and the scene files written from them.
//! - [`pick`]: which picture and plan of a scene's place the window shows (AGT-159, CON-30).
//! - [`chapter`]: the drawing a new place opens its chapter page with (MAP-52).
//! - [`campaign`]: a living-world pack's campaign and its world's names (M9, MAP-19, MAP-24).
//! - [`characters`]: `characters/<id>/` and the world's default table (MAP-47).
//! - [`read`]: the pack read whole.
//! - [`deed_index`]: every deed of a world, who writes it and who reads it.
//! - [`load`]: a pack loaded as the table loads it, with an engine in process (CON-60).
//! - [`json`]: a JSON value that keeps its key order, for the parts copied as written.

pub mod adventure;
pub mod campaign;
pub mod chapter;
pub mod characters;
pub mod company;
pub mod deed_index;
pub mod deeds;
pub mod json;
pub mod load;
pub mod model;
pub mod pick;
pub mod place;
pub mod places;
pub mod read;
pub mod text_scene;

use std::path::{Path, PathBuf};

/// The table's checkout (prompts, `arrivals/`, maps): `$NAT20_REPO` when it is set, so a binary
/// built elsewhere finds them, else the checkout this crate was built in. It reaches nothing of
/// the writers' content: packs and worlds are read under [`studio`], which `$NAT20_STUDIO` moves
/// (CON-60 design §1).
pub fn repo() -> PathBuf {
    std::env::var_os("NAT20_REPO")
        .filter(|dir| !dir.is_empty())
        .map_or_else(
            || Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
            PathBuf::from,
        )
}

/// The writers' content root: scenario packs, shared worlds, characters and portraits live under
/// it (CON-60). `$NAT20_STUDIO` when set, else the `studio/` checkout of the build's own checkout
/// (`cargo run -p xtask -- studio`); `$NAT20_REPO` never moves it. See
/// [`nat20_api_server::paths::studio_root`].
pub fn studio() -> PathBuf {
    nat20_api_server::paths::studio_root()
}

/// The writers' content root of the checkout `repo`, for a test that builds its own checkout.
pub fn studio_of(repo: &Path) -> PathBuf {
    nat20_api_server::paths::studio_root_of(repo)
}

/// A JSON file, read as `T`; its path and the reason when it can't be.
pub(crate) fn read_json<T: serde::de::DeserializeOwned>(file: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))
}

/// A field that may be left out but holds a value when it is there: `null` is refused, as zod's
/// `.optional()` refuses it (a key left out is `None` through `#[serde(default)]`). An empty YAML
/// value reads as `null`, so it is refused too.
pub(crate) fn present<'de, D, T>(reader: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    T::deserialize(reader).map(Some)
}

/// Reads `T` from a value whose key order counts, keeping that order, as `path: message` on a
/// fault: `(root)` for the value itself, else the dotted path (`npcs.0.name`).
pub(crate) fn from_json<T: serde::de::DeserializeOwned>(
    json: &json::Json,
    root: &str,
) -> Result<T, String> {
    let text = serde_json::to_string(json).map_err(|e| format!("{root}: {e}"))?;
    let mut reader = serde_json::Deserializer::from_str(&text);
    serde_path_to_error::deserialize(&mut reader).map_err(|error| {
        let at = error.path().to_string();
        format!("{}: {}", if at == "." { root } else { &at }, error.inner())
    })
}
