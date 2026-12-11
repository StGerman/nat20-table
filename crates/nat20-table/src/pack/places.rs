//! The world's place records against a pack (TS `game/src/pack/place-records.ts`, MAP-39): each
//! record read and checked, each scene's engine anchors made from its place, and the scene files
//! written from them (`pack places`), so the engine's scene format does not change and the pack
//! check fails on a stale file.

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use indexmap::IndexMap;

use super::{
    from_json,
    json::Json,
    place::{AnchorKind, AnchorUsed, Feet, PlaceAnchor, PlaceRecord, Spot},
    read_json,
};

/// The world's place records by id, in file-name order, and each file's problems; none for a
/// world with no `places/`.
pub fn read_place_records(world: &Path) -> (IndexMap<String, PlaceRecord>, Vec<String>) {
    let dir = world.join("places");
    let mut places = IndexMap::new();
    let mut problems = Vec::new();
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return (places, problems);
    };
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .filter(|n| n.ends_with(".json"))
        .collect();
    names.sort();
    for name in names {
        let raw: Json = match read_json(&dir.join(&name)) {
            Ok(raw) => raw,
            Err(error) => {
                problems.push(format!("places/{name} is not JSON: {error}"));
                continue;
            }
        };
        let record: PlaceRecord = match from_json(&raw, "(root)") {
            Ok(record) => record,
            Err(fault) => {
                problems.push(format!("places/{name} {fault}"));
                continue;
            }
        };
        let faults = record.problems();
        if !faults.is_empty() {
            problems.extend(faults.into_iter().map(|f| format!("places/{name} {f}")));
            continue;
        }
        if format!("{}.json", record.id) != name {
            problems.push(format!("places/{name}: its id is {}", record.id));
        }
        places.insert(record.id.clone(), record);
    }
    (places, problems)
}

/// An anchor as the engine's scene file holds it.
fn engine_anchor(id: &str, name: &str, at: Feet) -> Json {
    let number = |v: f64| serde_json::Number::from_f64(v).map_or(Json::Null, Json::Number);
    let position: IndexMap<String, Json> = [
        ("x_ft".to_string(), number(at.x_ft)),
        ("y_ft".to_string(), number(at.y_ft)),
        ("z_ft".to_string(), number(at.z_ft)),
    ]
    .into();
    Json::Object(
        [
            ("id".to_string(), Json::String(id.into())),
            ("name".to_string(), Json::String(name.into())),
            ("position_ft".to_string(), Json::Object(position)),
        ]
        .into(),
    )
}

/// The scene's engine anchors: the place anchors it shows, in its order, then its own spots.
fn scene_anchors(
    place: &PlaceRecord,
    used: &[AnchorUsed],
    spots: &[Spot],
) -> Result<Vec<Json>, String> {
    let mut anchors = Vec::new();
    for u in used {
        let Some(a) = place.anchors.iter().find(|a| a.id == u.anchor) else {
            return Err(format!("place {} has no anchor {}", place.id, u.anchor));
        };
        let id = u.id.as_deref().unwrap_or(&a.id);
        let name = u.name.as_deref().unwrap_or(&a.name);
        anchors.push(engine_anchor(id, name, a.position_ft));
    }
    anchors.extend(
        spots
            .iter()
            .map(|s| engine_anchor(&s.id, &s.name, s.position_ft)),
    );
    Ok(anchors)
}

/// The ids in `ids` listed more than once, each once, in first-seen order.
fn twice(ids: &[&str]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out: Vec<String> = Vec::new();
    for id in ids {
        if !seen.insert(*id) && !out.iter().any(|o| o == id) {
            out.push((*id).into());
        }
    }
    out
}

/// What is wrong with one place record against the world: its map place, its files, its doors.
fn place_problems(
    place: &PlaceRecord,
    world: &Path,
    map_places: &BTreeSet<String>,
    place_ids: &BTreeSet<String>,
    people: &BTreeSet<String>,
) -> Vec<String> {
    let mut out = Vec::new();
    let at = format!("place {}", place.id);
    if let Some(inside) = place.inside.as_ref().filter(|i| !map_places.contains(*i)) {
        out.push(format!(
            "{at} lies in {inside}, which the map does not have"
        ));
    }
    let ids: Vec<&str> = place.anchors.iter().map(|a| a.id.as_str()).collect();
    for id in twice(&ids) {
        out.push(format!("{at} names anchor {id} twice"));
    }
    for a in &place.anchors {
        if let Some(to) = a.leads_to.as_ref().filter(|t| !place_ids.contains(*t)) {
            out.push(format!("{at}: {} leads to {to}, which is no place", a.id));
        }
    }
    for p in &place.pictures {
        if !world.join("places/pictures").join(&p.file).exists() {
            out.push(format!("{at}: picture pictures/{} is missing", p.file));
        }
        for who in p.people.iter().filter(|w| !people.contains(*w)) {
            out.push(format!(
                "{at}: picture {} draws {who}, whom the people file doesn't record",
                p.file
            ));
        }
    }
    for p in &place.plans {
        if !world.join("places/plans").join(&p.file).exists() {
            out.push(format!("{at}: plan plans/{} is missing", p.file));
        }
    }
    out
}

// DEPRECATED(CON-56): replace with serde_json's writer down to `js_float`: JSON.stringify's output
// was kept only for byte-equal files (N02, N01 dropped by Stas, 2026-12-11).
/// A JSON value as `JSON.stringify` writes it, compact or indented by `indent` spaces: numbers in
/// JavaScript's form (a whole number has no `.0`), keys in their order.
pub fn js_json(value: &Json, indent: Option<usize>) -> String {
    let mut out = String::new();
    write_js(value, indent, 0, &mut out);
    out
}

fn write_js(value: &Json, indent: Option<usize>, depth: usize, out: &mut String) {
    let (newline, pad, inner, colon) = match indent {
        Some(n) => (
            "\n",
            " ".repeat(n * depth),
            " ".repeat(n * (depth + 1)),
            ": ",
        ),
        None => ("", String::new(), String::new(), ":"),
    };
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Number(n) => out.push_str(&js_number(n)),
        Json::String(s) => out.push_str(&serde_json::to_string(s).unwrap_or_default()),
        Json::Array(items) if items.is_empty() => out.push_str("[]"),
        Json::Object(map) if map.is_empty() => out.push_str("{}"),
        Json::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                out.push_str(if i > 0 { "," } else { "" });
                out.push_str(newline);
                out.push_str(&inner);
                write_js(item, indent, depth + 1, out);
            }
            out.push_str(newline);
            out.push_str(&pad);
            out.push(']');
        }
        Json::Object(map) => {
            out.push('{');
            for (i, (key, item)) in map.iter().enumerate() {
                out.push_str(if i > 0 { "," } else { "" });
                out.push_str(newline);
                out.push_str(&inner);
                out.push_str(&serde_json::to_string(key).unwrap_or_default());
                out.push_str(colon);
                write_js(item, indent, depth + 1, out);
            }
            out.push_str(newline);
            out.push_str(&pad);
            out.push('}');
        }
    }
}

/// A number as `JSON.stringify` writes it: an integer as it is, a float by [`js_float`].
fn js_number(n: &serde_json::Number) -> String {
    match n.as_f64() {
        Some(f) if n.is_f64() => js_float(f),
        _ => n.to_string(),
    }
}

/// A float as JavaScript's `Number.prototype.toString` writes it: the shortest digits that read
/// back (Rust's `{:e}` gives the same digits), in plain notation for exponents -7 to 20 and
/// `1.5e-7`, `1e+21` beyond them; `-0` is `0`. The value is the one `serde_json` read, which
/// for the plain decimals of scene and place files is the one `JSON.parse` reads.
pub(crate) fn js_float(f: f64) -> String {
    if f == 0.0 {
        return "0".into();
    }
    let sign = if f < 0.0 { "-" } else { "" };
    let sci = format!("{:e}", f.abs());
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let k = digits.len() as i32;
    // The decimal point stands after `n` digits.
    let n = exp.parse::<i32>().unwrap_or(0) + 1;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let rest = if k > 1 {
            format!(".{}", &digits[1..])
        } else {
            String::new()
        };
        let e = n - 1;
        format!("{}{rest}e{}{e}", &digits[..1], if e < 0 { "" } else { "+" })
    };
    format!("{sign}{body}")
}

/// A scene file as the repository's files are written (Python's `json.dumps(indent=4)`, their
/// first writer): 4 spaces, and every whole number of feet with `.0`.
pub fn scene_json(scene: &Json) -> String {
    let text = js_json(scene, Some(4));
    let mut out: String = text
        .lines()
        .map(|line| feet_with_point(line).unwrap_or_else(|| line.to_string()))
        .collect::<Vec<_>>()
        .join("\n");
    out.push('\n');
    out
}

/// A line `"<name>_ft": <whole number>` (and a comma), with `.0` added after the number; none
/// when the line is not one, as the TS regex `("[a-z_]*_ft": )(-?\d+)(?=,?\n)` reads it.
fn feet_with_point(line: &str) -> Option<String> {
    let body = line.trim_start();
    let rest = body.strip_prefix('"')?;
    let (key, rest) = rest.split_once('"')?;
    let number = rest.strip_prefix(": ")?;
    let (number, comma) = number.strip_suffix(',').map_or((number, ""), |n| (n, ","));
    let digits = number.strip_prefix('-').unwrap_or(number);
    let feet = key.ends_with("_ft") && key.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
    if !feet || digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let lead = &line[..line.len() - body.len()];
    Some(format!("{lead}\"{key}\": {number}.0{comma}"))
}

/// What a text scene's header gives its engine file (MAP-45): the way in and its typed checks.
#[derive(Debug, Clone, PartialEq)]
pub struct BareScene {
    /// The place anchor the party comes in by.
    pub enter: Option<String>,
    /// The header's checks, as written.
    pub checks: Vec<IndexMap<String, Json>>,
}

/// A skeleton scene's place links.
#[derive(Debug, Clone, PartialEq)]
pub struct ScenePlace {
    /// The scene id.
    pub id: String,
    /// Its place.
    pub place: Option<String>,
    /// The place anchors it shows.
    pub anchors_used: Vec<AnchorUsed>,
    /// Its own spots.
    pub spots: Vec<Spot>,
    /// A text scene: its whole engine file is generated from the place and the header.
    pub bare: Option<BareScene>,
}

/// A pack's scenes with their place links, text scenes with what their headers give.
pub fn scene_places(
    adventure: &super::adventure::Adventure,
    text: &IndexMap<String, super::text_scene::TextScene>,
) -> Vec<ScenePlace> {
    adventure
        .scenes
        .iter()
        .map(|s| ScenePlace {
            id: s.id.clone(),
            place: s.place.clone(),
            anchors_used: s.anchors_used.clone(),
            spots: s.spots.clone(),
            bare: text.get(&s.id).map(|t| BareScene {
                enter: t.header.enter.clone(),
                checks: t.header.checks.clone(),
            }),
        })
        .collect()
}

/// A text scene's engine file (MAP-45, design §3.3 step 1): every anchor of its place, the way in
/// as the one `party_start`, and the header's typed checks.
fn bare_scene(scene: &str, place: &PlaceRecord, bare: &BareScene) -> Result<Json, String> {
    let door = place
        .anchors
        .iter()
        .find(|a| matches!(a.kind, AnchorKind::Door | AnchorKind::Edge))
        .map(|a| a.id.clone());
    let Some(enter) = bare.enter.clone().or(door) else {
        return Err(format!(
            "scene {scene}: place {} has no door or edge to come in by; name one with enter",
            place.id
        ));
    };
    if !place.anchors.iter().any(|a| a.id == enter) {
        return Err(format!(
            "scene {scene} enters by {enter}, which place {} doesn't have",
            place.id
        ));
    }
    let mut file: IndexMap<String, Json> = IndexMap::new();
    file.insert("id".into(), Json::String(scene.into()));
    file.insert(
        "description".into(),
        Json::String(format!(
            "Generated by npm run pack:places from place {} and the header of scenes/{scene}.md. Do not edit by hand.",
            place.id
        )),
    );
    file.insert(
        "anchors".into(),
        Json::Array(
            place
                .anchors
                .iter()
                .map(|a: &PlaceAnchor| engine_anchor(&a.id, &a.name, a.position_ft))
                .collect(),
        ),
    );
    file.insert("party_start".into(), Json::Array(vec![Json::String(enter)]));
    if !bare.checks.is_empty() {
        file.insert(
            "checks".into(),
            Json::Array(bare.checks.iter().cloned().map(Json::Object).collect()),
        );
    }
    Ok(Json::Object(file))
}

// DEPRECATED(CON-56): drop down to `pack_place_problems`: a pack check (F21 dropped by Stas,
// 2026-12-11).
/// The map's place ids; none when the world has no readable map.
fn map_place_ids(world: &Path) -> BTreeSet<String> {
    read_json::<serde_json::Value>(&world.join("map.json"))
        .ok()
        .and_then(|map| map.get("places").and_then(|p| p.as_array()).cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|p| p.get("id").and_then(|i| i.as_str()).map(String::from))
        .collect()
}

/// How far a point stands from a prop, in feet: 0 inside its footprint, else to its nearest edge.
fn clearance(at: Feet, prop: &PlaceAnchor) -> f64 {
    let poly: Vec<(f64, f64)> = prop
        .footprint_ft
        .clone()
        .unwrap_or_else(|| vec![(prop.position_ft.x_ft, prop.position_ft.y_ft)]);
    let (x, y) = (at.x_ft, at.y_ft);
    let mut inside = false;
    let mut best = f64::INFINITY;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        let (dx, dy) = (xj - xi, yj - yi);
        let t = if dx == 0.0 && dy == 0.0 {
            0.0
        } else {
            (((x - xi) * dx + (y - yi) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0)
        };
        best = best.min((x - (xi + t * dx)).hypot(y - (yi + t * dy)));
        j = i;
    }
    if inside && poly.len() >= 3 { 0.0 } else { best }
}

/// The place rules of one pack (MAP-39, design §8.2): every scene of a pack that plays in a world
/// names a place; each place record is valid against the map, the people and its files; a scene
/// uses only its place's anchors and spots of its own, never within 5 ft of a prop; and each
/// scene file's `anchors` are the ones its place gives.
pub fn pack_place_problems(
    dir: &Path,
    world: Option<&Path>,
    scenes: &[ScenePlace],
    people: &BTreeSet<String>,
) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(world) = world else {
        for s in scenes {
            if let Some(place) = &s.place {
                problems.push(format!(
                    "scene {} names place {place}, and the pack plays in no world",
                    s.id
                ));
            }
        }
        return problems;
    };
    let (places, read) = read_place_records(world);
    problems.extend(read);
    let map_places = map_place_ids(world);
    let place_ids: BTreeSet<String> = places.keys().cloned().collect();
    for place in places.values() {
        problems.extend(place_problems(
            place,
            world,
            &map_places,
            &place_ids,
            people,
        ));
    }
    let world_name = world
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    for s in scenes {
        let Some(name) = &s.place else {
            problems.push(format!(
                "scene {} names no place, and the pack plays in a world",
                s.id
            ));
            continue;
        };
        let Some(place) = places.get(name) else {
            problems.push(format!(
                "scene {} names place {name}, which worlds/{world_name}/places/ doesn't hold",
                s.id
            ));
            continue;
        };
        let file = dir.join("scenes").join(format!("{}.json", s.id));
        if let Some(bare) = &s.bare {
            match bare_scene(&s.id, place, bare) {
                Err(problem) => problems.push(problem),
                Ok(made) => {
                    if std::fs::read_to_string(&file).ok() != Some(scene_json(&made)) {
                        problems.push(format!(
                            "scenes/{id}.json is not the scene place {} and the header of scenes/{id}.md give: run npm run pack:places",
                            place.id,
                            id = s.id
                        ));
                    }
                }
            }
            continue;
        }
        let missing: Vec<&AnchorUsed> = s
            .anchors_used
            .iter()
            .filter(|u| !place.anchors.iter().any(|a| a.id == u.anchor))
            .collect();
        for u in &missing {
            problems.push(format!(
                "scene {} uses anchor {}, which place {} doesn't have",
                s.id, u.anchor, place.id
            ));
        }
        if !missing.is_empty() {
            continue;
        }
        let props: Vec<&PlaceAnchor> = place
            .anchors
            .iter()
            .filter(|a| a.kind == AnchorKind::Prop)
            .collect();
        for spot in &s.spots {
            if let Some(near) = props.iter().find(|p| clearance(spot.position_ft, p) < 5.0) {
                problems.push(format!(
                    "scene {}: spot {} starts within 5 ft of {}",
                    s.id, spot.id, near.id
                ));
            }
        }
        let Ok(anchors) = scene_anchors(place, &s.anchors_used, &s.spots) else {
            continue;
        };
        let ids: Vec<&str> = anchors
            .iter()
            .filter_map(|a| a.get("id").and_then(Json::as_str))
            .collect();
        for id in twice(&ids) {
            problems.push(format!("scene {} shows anchor {id} twice", s.id));
        }
        if !file.exists() {
            continue;
        }
        let have = read_json::<Json>(&file)
            .ok()
            .and_then(|scene| scene.get("anchors").cloned())
            .unwrap_or(Json::Array(vec![]));
        if js_json(&have, None) != js_json(&Json::Array(anchors), None) {
            problems.push(format!(
                "scenes/{}.json: its anchors are not the ones place {} gives: run npm run pack:places",
                s.id, place.id
            ));
        }
    }
    problems
}

/// Writes every scene file's anchors from its place, and each text scene's whole file; the files
/// changed. A bad record, an unknown place or a scene file that can't be built writes nothing:
/// every file is built before the first is written.
pub fn write_pack_places(
    dir: &Path,
    world: &Path,
    scenes: &[ScenePlace],
) -> Result<Vec<PathBuf>, String> {
    let (places, mut problems) = read_place_records(world);
    for s in scenes {
        if let Some(name) = s.place.as_ref().filter(|p| !places.contains_key(*p)) {
            problems.push(format!(
                "scene {} names place {name}, which no valid record holds",
                s.id
            ));
        }
    }
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }
    let mut writes = Vec::new();
    for s in scenes {
        let Some(place) = s.place.as_ref().and_then(|p| places.get(p)) else {
            continue;
        };
        let file = dir.join("scenes").join(format!("{}.json", s.id));
        let after = if let Some(bare) = &s.bare {
            scene_json(&bare_scene(&s.id, place, bare)?)
        } else {
            let mut scene: Json = read_json(&file)?;
            let anchors = scene_anchors(place, &s.anchors_used, &s.spots)?;
            // TS sets `anchors` on what it read and fails on a root that is not an object.
            let Json::Object(map) = &mut scene else {
                return Err(format!(
                    "{}: the scene file is not a JSON object",
                    file.display()
                ));
            };
            map.insert("anchors".into(), Json::Array(anchors));
            scene_json(&scene)
        };
        if std::fs::read_to_string(&file).ok().as_deref() != Some(after.as_str()) {
            writes.push((file, after));
        }
    }
    let mut changed = Vec::new();
    for (file, after) in writes {
        std::fs::write(&file, after).map_err(|e| format!("{}: {e}", file.display()))?;
        changed.push(file);
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_null_where_a_key_may_be_left_out_is_refused() {
        let world = std::env::temp_dir().join(format!("nat20-places-null-{}", std::process::id()));
        std::fs::create_dir_all(world.join("places")).unwrap();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../worlds/wend/places");
        let text = std::fs::read_to_string(repo.join("mill_cellar.json")).unwrap();
        let mut record: serde_json::Value = serde_json::from_str(&text).unwrap();
        record["pictures"][0]["when"] = serde_json::Value::Null;
        let file = world.join("places/mill_cellar.json");
        std::fs::write(&file, record.to_string()).unwrap();
        let (places, problems) = read_place_records(&world);
        assert!(places.is_empty());
        assert!(
            problems[0].starts_with("places/mill_cellar.json pictures[0].when: invalid type: null"),
            "{problems:?}"
        );
        std::fs::write(&file, &text).unwrap();
        assert!(
            read_place_records(&world).1.is_empty(),
            "the record as written reads"
        );
        std::fs::remove_dir_all(&world).unwrap();
    }

    #[test]
    fn a_float_is_written_as_javascript_writes_it() {
        for (f, js) in [
            (0.0, "0"),
            (-0.0, "0"),
            (5.0, "5"),
            (-12.5, "-12.5"),
            (0.1, "0.1"),
            (0.000001, "0.000001"),
            (1.5e-7, "1.5e-7"),
            (1e-7, "1e-7"),
            (123456789012345680000.0, "123456789012345680000"),
            (1e21, "1e+21"),
            (1.25e22, "1.25e+22"),
            (0.30000000000000004, "0.30000000000000004"),
        ] {
            assert_eq!(js_float(f), js, "{f}");
        }
    }

    #[test]
    fn a_scene_file_is_written_as_json_stringify_and_the_python_feet_write_it() {
        let scene: Json = serde_json::from_str(
            r#"{"id":"s","n":1.0,"anchors":[{"id":"a","position_ft":{"x_ft":5.0,"y_ft":-2.5,"z_ft":0}}],"empty":[],"none":{}}"#,
        )
        .unwrap();
        assert_eq!(
            scene_json(&scene),
            "{\n    \"id\": \"s\",\n    \"n\": 1,\n    \"anchors\": [\n        {\n            \"id\": \"a\",\n            \"position_ft\": {\n                \"x_ft\": 5.0,\n                \"y_ft\": -2.5,\n                \"z_ft\": 0.0\n            }\n        }\n    ],\n    \"empty\": [],\n    \"none\": {}\n}\n"
        );
        assert_eq!(
            js_json(&scene, None),
            r#"{"id":"s","n":1,"anchors":[{"id":"a","position_ft":{"x_ft":5,"y_ft":-2.5,"z_ft":0}}],"empty":[],"none":{}}"#
        );
    }

    #[test]
    fn clearance_is_zero_inside_a_footprint_and_the_edge_distance_outside() {
        let prop: PlaceAnchor = serde_json::from_str(
            r#"{"id":"well","name":"w","name_ru":"к","kind":"prop","position_ft":{"x_ft":0,"y_ft":0,"z_ft":0},
                "footprint_ft":[[-2.5,-2.5],[2.5,-2.5],[2.5,2.5],[-2.5,2.5]],"solid":true,"height_ft":3}"#,
        )
        .unwrap();
        let at = |x, y| Feet {
            x_ft: x,
            y_ft: y,
            z_ft: 0.0,
        };
        assert_eq!(clearance(at(0.0, 0.0), &prop), 0.0);
        assert_eq!(clearance(at(6.5, 0.0), &prop), 4.0);
    }
}
