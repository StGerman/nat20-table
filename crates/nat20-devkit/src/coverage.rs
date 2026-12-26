//! `nat20-dev coverage [--exit]`: which tier 1 entries a party can meet in the world (DAT-14,
//! `docs/design/tier-one-in-the-world-design.md` §4.1, §4.2, rules K1 to K3).
//!
//! Three lists meet here:
//! - the tier list, `crates/nat20-devkit/data/tier-one.csv` (`kind,id,name,needs_caster,waits_on`):
//!   every tier 1 monster, spell and magic item of SRD 5.2.1. `id` is core's registry id. An entry
//!   that is many registry items ("Weapon +1", a file a weapon) lists them all, with a space
//!   between: it is registered when each one is, and placed when any one is. `waits_on` is the
//!   task that will place the entry, or empty;
//! - the hold list, `docs/scope/tier-one-hold-list.csv` (`kind,id,name,reason,word`): the entries
//!   Stas keeps out of the world. An entry core does not have yet waits as well as being held;
//! - what the writers' content places ([`placed`]).
//!
//! The rules ([`problems`]): K1, an entry that waits on nothing is registered, and placed or held.
//! K2, a held entry and a waiting one are not placed. K3, with `--exit` (the v1.0 gate) nothing
//! waits.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use nat20_api_server::adapter::{Registered, registered};
use nat20_table::pack::{read, text_scene};
use serde_json::Value;

use crate::Outcome;

/// The tier list, from the checkout's root.
pub const TIER_LIST: &str = "crates/nat20-devkit/data/tier-one.csv";
/// The hold list, from the checkout's root.
pub const HOLD_LIST: &str = "docs/scope/tier-one-hold-list.csv";

/// What an entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A stat block.
    Monster,
    /// A spell.
    Spell,
    /// A magic item.
    Item,
}

impl Kind {
    /// Every kind, in the lists' order.
    pub const ALL: [Kind; 3] = [Kind::Monster, Kind::Spell, Kind::Item];

    /// The word the lists and the registry ids use.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Monster => "monster",
            Kind::Spell => "spell",
            Kind::Item => "item",
        }
    }

    fn read(word: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.word() == word)
    }

    /// The registry id of `id` as the writers' content writes it: `wolf` is
    /// `nat20_core::monster.wolf`, a namespaced id is itself.
    fn registry_id(self, id: &str) -> String {
        if id.contains("::") {
            id.to_string()
        } else {
            format!("nat20_core::{}.{id}", self.word())
        }
    }
}

/// One entry of the tier list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// What it is.
    pub kind: Kind,
    /// Its registry ids, one or more.
    pub ids: Vec<String>,
    /// Its name in the SRD.
    pub name: String,
    /// A spell that shapes a scene: a class list is not enough, someone in the world casts it.
    pub needs_caster: bool,
    /// The task that will place it, or empty.
    pub waits_on: String,
}

/// One entry of the hold list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// What it is.
    pub kind: Kind,
    /// Its registry ids, as the tier list has them.
    pub ids: Vec<String>,
    /// Its name in the SRD.
    pub name: String,
}

/// The registry ids of each kind.
pub type Ids = BTreeMap<Kind, BTreeSet<String>>;

/// What core has registered, as the check reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Registry {
    /// The registered ids.
    pub ids: Ids,
    /// Each asked class's spell list.
    pub class_spells: BTreeMap<String, BTreeSet<String>>,
    /// The spells each asked stat block casts (MON-27).
    pub block_spells: BTreeMap<String, BTreeSet<String>>,
}

/// What the writers' content puts in front of a party.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Placed {
    /// The stat blocks, the items, and the spells the characters at the table pick. A spell a
    /// person casts is on their stat block ([`Registry::block_spells`]).
    pub ids: Ids,
    /// The classes the arrivals book offers, by registry id.
    pub classes: BTreeSet<String>,
}

impl Placed {
    fn add(&mut self, kind: Kind, id: &str) {
        let id = kind.registry_id(id);
        self.ids.entry(kind).or_default().insert(id);
    }

    /// Adds a creature: its stat block and the items it carries, from any record that has them.
    fn creature(&mut self, record: &Value) {
        if let Some(monster) = record["monster"].as_str() {
            self.add(Kind::Monster, monster);
        }
        for carried in list(&record["carries"]["items"]) {
            if let Some(item) = carried["item"].as_str() {
                self.add(Kind::Item, item);
            }
        }
    }

    /// Whether the world has `entry` (design §4.2): one of its ids is enough.
    fn has(&self, entry: &Entry, registry: &Registry) -> bool {
        let here = |id: &String| self.ids.get(&entry.kind).is_some_and(|s| s.contains(id));
        let offered = |id: &String| {
            self.classes
                .iter()
                .filter_map(|class| registry.class_spells.get(class))
                .any(|spells| spells.contains(id))
        };
        let blocks = self.ids.get(&Kind::Monster);
        let cast = |id: &String| {
            blocks
                .into_iter()
                .flatten()
                .filter_map(|block| registry.block_spells.get(block))
                .any(|spells| spells.contains(id))
        };
        entry.ids.iter().any(|id| match entry.kind {
            Kind::Monster | Kind::Item => here(id),
            Kind::Spell => offered(id) && (!entry.needs_caster || here(id) || cast(id)),
        })
    }
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// One line's fields: a comma ends a field, unless the field is in double quotes (`""` is a quote).
fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        let field = out.last_mut().expect("one field at least");
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(String::new()),
            c => field.push(c),
        }
    }
    out
}

/// The rows below `header`, each with as many fields as it.
fn rows(text: &str, header: &str) -> Result<Vec<(usize, Vec<String>)>, String> {
    let mut lines = text.lines().enumerate();
    if lines.next().map(|(_, l)| l) != Some(header) {
        return Err(format!("its first line is not {header}"));
    }
    let columns = fields(header).len();
    lines
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(i, line)| match fields(line) {
            row if row.len() == columns => Ok((i + 1, row)),
            row => Err(format!(
                "line {} has {} fields, not {columns}",
                i + 1,
                row.len()
            )),
        })
        .collect()
}

/// A row's kind and ids; each id is of that kind.
fn kind_and_ids(line: usize, kind: &str, ids: &str) -> Result<(Kind, Vec<String>), String> {
    let kind = Kind::read(kind).ok_or_else(|| format!("line {line}: no kind {kind}"))?;
    let ids: Vec<String> = ids.split_whitespace().map(String::from).collect();
    let of_kind = format!("::{}.", kind.word());
    match ids.iter().find(|id| !id.contains(&of_kind)) {
        Some(id) => Err(format!(
            "line {line}: {id} is no {} registry id",
            kind.word()
        )),
        None if ids.is_empty() => Err(format!("line {line}: no id")),
        None => Ok((kind, ids)),
    }
}

/// Reads the tier list; an id in two entries is refused.
pub fn read_tier_list(text: &str) -> Result<Vec<Entry>, String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (line, row) in rows(text, "kind,id,name,needs_caster,waits_on")? {
        let (kind, ids) = kind_and_ids(line, &row[0], &row[1])?;
        if let Some(id) = ids.iter().find(|id| !seen.insert((*id).clone())) {
            return Err(format!("line {line}: {id} is listed twice"));
        }
        let needs_caster = match row[3].as_str() {
            "yes" if kind == Kind::Spell => true,
            "" => false,
            _ => {
                return Err(format!(
                    "line {line}: needs_caster is yes on a spell, or empty"
                ));
            }
        };
        out.push(Entry {
            kind,
            ids,
            name: row[2].clone(),
            needs_caster,
            waits_on: row[4].clone(),
        });
    }
    Ok(out)
}

/// Reads the hold list; every row says why, and in whose word.
pub fn read_hold_list(text: &str) -> Result<Vec<Held>, String> {
    rows(text, "kind,id,name,reason,word")?
        .into_iter()
        .map(|(line, row)| {
            let (kind, ids) = kind_and_ids(line, &row[0], &row[1])?;
            if row[3].is_empty() || row[4].is_empty() {
                return Err(format!(
                    "line {line}: a held entry needs a reason and a word"
                ));
            }
            Ok(Held {
                kind,
                ids,
                name: row[2].clone(),
            })
        })
        .collect()
}

fn json(file: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))
}

/// `file` when it is there, else nothing in it.
fn json_if_there(file: &Path) -> Result<Value, String> {
    if file.exists() {
        json(file)
    } else {
        Ok(Value::Null)
    }
}

/// What `dir` holds, by name; empty when there is no such folder.
fn entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    if !dir.exists() {
        return Ok(vec![]);
    }
    let mut out = std::fs::read_dir(dir)
        .and_then(|found| {
            found
                .map(|e| e.map(|e| e.path()))
                .collect::<Result<Vec<_>, _>>()
        })
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    out.sort();
    Ok(out)
}

/// The stat blocks a card's effects bring to a fight (`wolf`, or `{"stat": "bandit", ...}`),
/// through its checks.
fn fights(effects: &Value, out: &mut Placed) {
    for effect in list(effects) {
        for foe in list(&effect["monsters"]) {
            if let Some(monster) = foe.as_str().or(foe["stat"].as_str()) {
                out.add(Kind::Monster, monster);
            }
        }
        fights(&effect["success"], out);
        fights(&effect["failure"], out);
    }
}

/// Reads the deck in `dir`: the fights of its cards; returns the persons the cards cast.
fn deck(dir: &Path, out: &mut Placed) -> Result<BTreeSet<String>, String> {
    let mut cast = BTreeSet::new();
    for file in entries(&dir.join("deck"))? {
        if file.extension().is_none_or(|x| x != "json") {
            continue;
        }
        for card in list(&json(&file)?["cards"]) {
            cast.extend(names(&card["cast"]));
            for choice in list(&card["choices"]) {
                fights(&choice["effects"], out);
            }
        }
    }
    Ok(cast)
}

fn names(value: &Value) -> impl Iterator<Item = String> + '_ {
    list(value)
        .iter()
        .filter_map(Value::as_str)
        .map(String::from)
}

/// The people file's records, by id.
fn people(world: &Path) -> Result<BTreeMap<String, Value>, String> {
    Ok(list(&json_if_there(&world.join("npcs.json"))?["npcs"])
        .iter()
        .filter_map(|p| Some((p["id"].as_str()?.to_string(), p.clone())))
        .collect())
}

/// The spells a character's build picks, whatever prompt asked for them.
fn build_spells(value: &Value, out: &mut Placed) {
    match value {
        Value::String(id) if id.contains("::spell.") => out.add(Kind::Spell, id),
        Value::Array(items) => items.iter().for_each(|v| build_spells(v, out)),
        Value::Object(map) => map.values().for_each(|v| build_spells(v, out)),
        _ => {}
    }
}

/// Reads a world: who rides with the wagon, its deck, the persons who live at a place or whom a
/// card or the company brings, and the spells of the characters at its table.
fn read_world(root: &Path, world: &Path, out: &mut Placed) -> Result<(), String> {
    let mut met = deck(world, out)?;
    for rider in list(&json_if_there(&world.join("company.json"))?["company"]) {
        out.creature(rider);
        met.extend(rider["npc"].as_str().map(String::from));
    }
    for (id, person) in people(world)? {
        if person["place"].is_string() || met.contains(&id) {
            out.creature(&person);
        }
    }
    let table = json_if_there(&world.join("world.json"))?;
    for character in names(&table["table"]["party"]) {
        let build = root.join("characters").join(character).join("build.json");
        build_spells(&json(&build)?["choices"], out);
    }
    Ok(())
}

/// Reads one scene the skeleton lists: a text scene's finds, `here`, `later` and every variant in
/// its `stands`, or the creatures and spawns of a scene file written by hand. Returns the names a
/// text scene stands. The skeleton says which it is, as it does for the game: a text scene's
/// entry is its id alone, and a text beside a longer entry is not played.
fn read_scene(pack: &Path, entry: &Value, out: &mut Placed) -> Result<Vec<String>, String> {
    let id = entry["id"].as_str().unwrap_or_default();
    let fields = entry.as_object().into_iter().flat_map(|e| e.keys());
    if fields.filter(|k| *k != "_comment").count() == 1 {
        let text = pack.join(text_scene::file_of(id));
        let text =
            std::fs::read_to_string(&text).map_err(|e| format!("{}: {e}", text.display()))?;
        let header = text_scene::parse(id, &text)
            .map_err(|faults| format!("{}: {}", pack.display(), faults.join("; ")))?
            .header;
        for find in &header.finds {
            out.add(Kind::Item, &find.item);
        }
        let variants = header.stands.into_values().flatten();
        return Ok(header
            .here
            .into_iter()
            .chain(header.later)
            .chain(variants)
            .collect());
    }
    let scene = json(&pack.join(format!("scenes/{id}.json")))?;
    list(&scene["creatures"])
        .iter()
        .for_each(|c| out.creature(c));
    for spawn in list(&scene["spawns"]) {
        list(&spawn["creatures"])
            .iter()
            .for_each(|c| out.creature(c));
    }
    Ok(vec![])
}

/// Reads a pack: its deck, its caravan's owner and teams, and who stands in the scenes it lists. An entry of
/// `stat_blocks` counts only when a scene names it.
fn read_pack(root: &Path, pack: &Path, out: &mut Placed) -> Result<(), String> {
    let skeleton = json(&read::skeleton_file(pack))?;
    let mut met = deck(pack, out)?;
    for scene in list(&skeleton["scenes"]) {
        met.extend(read_scene(pack, scene, out)?);
    }
    // The caravan's owner rides with the party the whole way (ENG-48).
    let caravan = &skeleton["world"]["caravan"];
    let owner = caravan["owner"].as_str();
    met.extend(owner.and_then(|o| o.strip_prefix("npc:")).map(String::from));
    for wagon in list(&caravan["wagons"]) {
        for animal in list(&wagon["team"]) {
            if let Some(animal) = animal["animal"].as_str() {
                out.add(Kind::Monster, animal);
            }
        }
    }
    let world = skeleton["world"]["map"]
        .as_str()
        .or(skeleton["site"]["map"].as_str());
    let people = match world {
        Some(map) => people(&root.join("worlds").join(map))?,
        None => BTreeMap::new(),
    };
    let stat_block = |id: &str| {
        list(&skeleton["stat_blocks"])
            .iter()
            .find(|b| b["id"] == id)
    };
    for id in met {
        let npc = list(&skeleton["npcs"]).iter().find(|n| n["id"] == *id);
        let fights_as = npc.and_then(|n| n["stat_block"].as_str()).unwrap_or(&id);
        let person = npc.and_then(|n| n["person"].as_str()).unwrap_or(&id);
        for record in [stat_block(fights_as), people.get(person)]
            .into_iter()
            .flatten()
        {
            out.creature(record);
        }
    }
    Ok(())
}

/// Everything the writers' content under `root` places (design §4.2): its worlds, its packs and
/// the classes of the arrivals book's templates. What a rumour, a note, lore or prose names is
/// not placed, and is not read.
pub fn placed(root: &Path) -> Result<Placed, String> {
    let mut out = Placed::default();
    for world in entries(&root.join("worlds"))? {
        if world.is_dir() {
            read_world(root, &world, &mut out)?;
        }
    }
    for pack in entries(&root.join("scenarios"))? {
        if pack.is_dir() {
            read_pack(root, &pack, &mut out)?;
        }
    }
    for template in entries(&root.join("characters/templates"))? {
        if let Some(class) = json(&template)?["hero"]["class"].as_str() {
            out.classes.insert(class.to_string());
        }
    }
    Ok(out)
}

/// What core has registered, with the spell lists of the classes and the stat blocks `placed`
/// holds.
pub fn registry(placed: &Placed) -> Registry {
    let ids = |what| registered(what).into_iter().collect::<BTreeSet<String>>();
    Registry {
        ids: BTreeMap::from([
            (Kind::Monster, ids(Registered::Monsters)),
            (Kind::Spell, ids(Registered::Spells)),
            (Kind::Item, ids(Registered::Items)),
        ]),
        class_spells: placed
            .classes
            .iter()
            .map(|class| (class.clone(), ids(Registered::ClassSpells(class))))
            .collect(),
        block_spells: placed
            .ids
            .get(&Kind::Monster)
            .into_iter()
            .flatten()
            .map(|block| (block.clone(), ids(Registered::BlockSpells(block))))
            .collect(),
    }
}

/// What breaks rules K1 to K3, a line each; K3 is asked only at the `exit`.
pub fn problems(
    tier: &[Entry],
    held: &[Held],
    registry: &Registry,
    placed: &Placed,
    exit: bool,
) -> Vec<String> {
    let mut out: Vec<String> = held
        .iter()
        .filter(|h| !tier.iter().any(|e| e.kind == h.kind && e.ids == h.ids))
        .map(|h| format!("held: {} {} is not on the tier list", h.kind.word(), h.name))
        .collect();
    for entry in tier {
        let what = format!("{} {}", entry.kind.word(), entry.name);
        let known = registry.ids.get(&entry.kind);
        let missing: Vec<&str> = entry
            .ids
            .iter()
            .filter(|id| !known.is_some_and(|ids| ids.contains(*id)))
            .map(String::as_str)
            .collect();
        let is_held = held
            .iter()
            .any(|h| h.kind == entry.kind && h.ids == entry.ids);
        let is_placed = placed.has(entry, registry);
        let waits = !entry.waits_on.is_empty();
        if !waits && !missing.is_empty() {
            out.push(format!(
                "K1: {what} waits on nothing and core has no {}",
                missing.join(", ")
            ));
        }
        if !waits && !is_placed && !is_held {
            out.push(format!(
                "K1: {what} waits on nothing and is neither placed nor held"
            ));
        }
        if is_held && is_placed {
            out.push(format!("K2: {what} is held and placed"));
        }
        if waits && is_placed {
            out.push(format!(
                "K2: {what} is placed: clear its waits_on ({})",
                entry.waits_on
            ));
        }
        if exit && waits {
            out.push(format!("K3: {what} still waits on {}", entry.waits_on));
        }
    }
    out
}

/// The check over the lists of the checkout `repo` and the writers' content `root`: a line a
/// kind, what the waiting entries wait on, and each problem.
pub fn run(repo: &Path, root: &Path, exit: bool) -> Result<Outcome, String> {
    let text = |name: &str| {
        std::fs::read_to_string(repo.join(name)).map_err(|e| format!("cannot read {name}: {e}"))
    };
    if !root.join("scenarios").is_dir() {
        return Err(format!(
            "no scenarios/ under {}{}",
            root.display(),
            nat20_api_server::paths::studio_missing_hint()
        ));
    }
    let tier = read_tier_list(&text(TIER_LIST)?).map_err(|e| format!("{TIER_LIST}: {e}"))?;
    let held = read_hold_list(&text(HOLD_LIST)?).map_err(|e| format!("{HOLD_LIST}: {e}"))?;
    let placed = placed(root)?;
    let registry = registry(&placed);
    let mut lines: Vec<String> = Kind::ALL
        .into_iter()
        .map(|kind| {
            let of_kind = || tier.iter().filter(move |e| e.kind == kind);
            format!(
                "Tier 1 {}s: {} of {} placed, {} waiting, {} held.",
                kind.word(),
                of_kind().filter(|e| placed.has(e, &registry)).count(),
                of_kind().count(),
                of_kind().filter(|e| !e.waits_on.is_empty()).count(),
                held.iter().filter(|h| h.kind == kind).count()
            )
        })
        .collect();
    let mut waiting: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in tier.iter().filter(|e| !e.waits_on.is_empty()) {
        *waiting.entry(&entry.waits_on).or_default() += 1;
    }
    if !waiting.is_empty() {
        let tasks: Vec<String> = waiting.iter().map(|(t, n)| format!("{t} {n}")).collect();
        lines.push(format!("Waiting on: {}.", tasks.join(", ")));
    }
    let problems = problems(&tier, &held, &registry, &placed, exit);
    lines.push(format!("Coverage: {} problems.", problems.len()));
    let passed = problems.is_empty();
    lines.extend(problems.iter().map(|p| format!("  {p}")));
    Ok(Outcome { lines, passed })
}
