//! What the pack that follows must read of this one (prologue party design H7 and §5, MAP-93).
//!
//! A deed an ending writes crosses to the next pack in the site's memory, and the Narrator
//! there is told of it; what he says of it is the next pack's text. A person of the world who
//! remembers such a deed, and whom the next pack's text names, is someone the party meets there:
//! each deed they remember of this pack has a line there that names it, or the deed comes back
//! as nothing. A person the next pack never names is somebody else's to read.

use std::collections::BTreeSet;
use std::path::Path;

use indexmap::IndexMap;
use serde_json::Value;

use super::super::campaign::world_dir;
use super::super::read::read_pack;
use super::super::read_json;
use super::super::text_scene::TextScene;

/// The deeds this pack's endings write.
pub(super) fn ending_deeds(text: &IndexMap<String, TextScene>) -> BTreeSet<String> {
    let endings = text.values().flat_map(|scene| &scene.header.endings);
    endings.filter_map(|e| e.remember.clone()).collect()
}

/// Whether the text names `id` the way a scene does: between backticks.
fn names(text: &str, id: &str) -> bool {
    text.contains(&format!("`{id}`"))
}

/// What is missing in `then`, the pack beside `dir` that follows it on `map`: for each person
/// of the world its text names, a line that names each of `deeds` the person remembers. Its text
/// is what its Narrator is given ([`read_pack`]), so a file the skeleton points to nowhere, a
/// draft or a scene taken out of play, answers for nothing.
pub(super) fn problems(dir: &Path, then: &str, map: &str, deeds: &BTreeSet<String>) -> Vec<String> {
    let next = dir.parent().unwrap_or(dir).join(then);
    let people = world_dir(dir, map).join("npcs.json");
    if deeds.is_empty() || !next.is_dir() || !people.exists() {
        return Vec::new();
    }
    let people: Value = match read_json(&people) {
        Ok(people) => people,
        Err(e) => return vec![e],
    };
    // A pack that does not read fails its own load, which says why.
    let Ok(next) = read_pack(&next) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for person in people["npcs"].as_array().into_iter().flatten() {
        let id = person["id"].as_str().unwrap_or_default();
        if !names(&next.text, id) {
            continue;
        }
        let lines = person["remembers"].as_array().into_iter().flatten();
        for deed in lines.filter_map(|line| line["deed"].as_str()) {
            if deeds.contains(deed) && !names(&next.text, deed) {
                out.push(format!(
                    "then: {then} names `{id}`, who remembers `{deed}` of this pack, and has no line that names `{deed}`: what the party did comes back as nothing"
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A studio of two packs on one world: the first's endings write `fed_the_dog` and
    /// `left_the_gate_open`, and the world's shepherd remembers both, its smith only the gate.
    fn studio(name: &str, next_prose: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("next-reads-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let world = root.join("scenarios/first/worlds/vale");
        std::fs::create_dir_all(&world).unwrap();
        std::fs::write(world.join("map.json"), "{}").unwrap();
        let people = serde_json::json!({"npcs": [
            {"id": "shepherd", "remembers": [{"deed": "fed_the_dog"}, {"deed": "left_the_gate_open"}, {"deed": "another_packs"}]},
            {"id": "smith", "remembers": [{"deed": "left_the_gate_open"}]},
        ]});
        std::fs::write(world.join("npcs.json"), people.to_string()).unwrap();
        let second = root.join("scenarios/second");
        std::fs::create_dir_all(second.join("prose")).unwrap();
        let skeleton = serde_json::json!({
            "format_version": 2, "id": "second", "title": "The second",
            "licence": "CC-BY-NC-4.0", "credit": "nat20-table contributors",
            "prose": [], "party": [{"handle": "bren", "seat": "human"}],
            "scenes": [{"id": "s1", "title": "S", "beat": "social", "prose": "prose/s1.md", "exits": []}],
        });
        assert!(read_pack(&second).is_err(), "no prose yet");
        std::fs::write(second.join("adventure.json"), skeleton.to_string()).unwrap();
        std::fs::write(second.join("prose/s1.md"), next_prose).unwrap();
        read_pack(&second).expect("the second pack reads");
        root
    }

    fn missing(root: &Path) -> Vec<String> {
        let deeds = ["fed_the_dog", "left_the_gate_open"].map(String::from);
        let first = root.join("scenarios/first");
        problems(&first, "second", "vale", &deeds.into_iter().collect())
    }

    #[test]
    fn a_person_the_next_pack_names_has_a_line_for_each_deed_they_remember() {
        let root = studio(
            "missing",
            "The shepherd (`shepherd`) is at the fold. On `fed_the_dog` she nods.\n",
        );
        let out = missing(&root);
        assert_eq!(out.len(), 1, "{out:?}");
        assert!(out[0].contains("`shepherd`") && out[0].contains("`left_the_gate_open`"));
        // The smith remembers the gate too, and this pack never names him: not its to read.
        assert!(!out[0].contains("smith"));
        // A file the skeleton points to nowhere is not the Narrator's text: a draft that names
        // the deed answers for nothing.
        std::fs::write(
            root.join("scenarios/second/prose/draft.md"),
            "On `left_the_gate_open` she counts her sheep.\n",
        )
        .unwrap();
        assert_eq!(missing(&root), out);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn every_line_written_is_no_problem_and_a_name_in_plain_words_is_no_naming() {
        let root = studio(
            "written",
            "The shepherd (`shepherd`): on `fed_the_dog` she nods, on `left_the_gate_open` she doesn't.\n",
        );
        assert_eq!(missing(&root), Vec::<String>::new());
        std::fs::write(
            root.join("scenarios/second/prose/s1.md"),
            "A shepherd is at the fold.\n",
        )
        .unwrap();
        assert_eq!(missing(&root), Vec::<String>::new());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
