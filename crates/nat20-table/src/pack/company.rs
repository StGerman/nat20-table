//! A pack seated by role (CON-153; `docs/design/prologue-party-and-handoff-design.md` §3 and §5):
//! the company grows in front of the player, so a scene's header says who of it stands there
//! (`company`), one NPC is the companion who left (`role: left`), the skeleton names the pack that
//! follows (`then`), and a companion's card holds two notes for each route.
//!
//! A *route* is who left the company: Bren, Torva, Kit or Ilsa ([`made_hero::COMPANY`]). The hero
//! stands in that seat; the other three are the roles of [`PartyByRole`].
//!
//! This module reads those fields and holds what `pack load` checks of them with no model
//! ([`problems`]). A pack with none of the fields reads as it did.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use indexmap::IndexMap;
use nat20_api_contract::{CastSeat, Handle};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::adventure::Adventure;
use super::characters::read_character_in;
use super::read::{PackText, skeleton_file};
use super::read_json;
use super::text_scene::{TextScene, file_of};
use crate::made_hero::{self, PartyByRole};

/// Who of the company may stand in a scene beside the hero (rule S1): the roles of
/// [`PartyByRole`] but the one who left, whose seat is the hero's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// The one who stayed in Saltmouth to find a fourth hand.
    Saltmouth,
    /// The two who went ahead to the Halfway inn.
    Halfway,
}

impl Role {
    /// The word a header writes.
    pub fn word(self) -> &'static str {
        match self {
            Role::Saltmouth => "saltmouth",
            Role::Halfway => "halfway",
        }
    }
}

/// What an NPC is to the company (rule O1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NpcRole {
    /// The companion who left this autumn: the table gives the entry that character's name, look
    /// and pronoun, and refuses any fight that lists them (rule O3).
    Left,
}

/// Level 2's Experience Points (SRD 5.2.1, "Character Advancement"): what rule H5 holds the
/// pack's endings to, so that the hero comes to the pack that follows at level 2.
pub const LEVEL_TWO_XP: u32 = 300;

/// Whether the pack is seated by role (rule S1): one of its headers says who of the company
/// stands in its scene.
pub fn seated_by_role(text: &IndexMap<String, TextScene>) -> bool {
    text.values().any(|s| s.header.company.is_some())
}

/// The four routes, each with the trade whose level 1 template `pack load` stands as its hero:
/// the first trade of the companion who left.
pub fn routes() -> Vec<(&'static str, PartyByRole)> {
    made_hero::COMPANY
        .iter()
        .filter_map(|c| {
            let trade = c.trades.first()?;
            Some((*trade, made_hero::party_by_role(trade)?))
        })
        .collect()
}

/// Who stands in a scene whose header lists `company`, on `route`, in the order they join: the
/// hero in the seat of the one who left, the one who waited at Saltmouth, the two who went ahead.
pub fn standing(company: &[Role], route: &PartyByRole) -> Vec<&'static str> {
    let mut out = vec![route.left];
    if company.contains(&Role::Saltmouth) {
        out.push(route.saltmouth);
    }
    if company.contains(&Role::Halfway) {
        out.extend(route.halfway);
    }
    out
}

/// How the table seats a pack seated by role for one hero (rules S3 to S5): the route the hero's
/// trade gives, the hero's build, who of the company stands in each scene, and each companion's
/// build. The table, never the Narrator, makes every load's `party` and `join` from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seating {
    /// Who left, who waits at Saltmouth and who went ahead.
    pub route: PartyByRole,
    /// The hero's build, joined in the seat of the one who left.
    pub hero: String,
    /// Each scene's `company`, by scene id.
    pub scenes: IndexMap<String, Vec<Role>>,
    /// Each companion's build, by handle.
    pub builds: BTreeMap<&'static str, String>,
    /// The hero's trade: the route turns on it (rule S9).
    pub trade: String,
    /// The pack's person with `role: left`, by id (rules O1 and O3).
    pub owner: Option<String>,
}

impl Seating {
    /// The seating of the pack `adventure` with the text scenes `scenes` for a hero of `trade`
    /// built from `hero`, the companions' builds
    /// read in `characters`; none for a pack that is not seated by role.
    pub fn of(
        adventure: &Adventure,
        scenes: &IndexMap<String, TextScene>,
        trade: &str,
        hero: &str,
        characters: &Path,
    ) -> Result<Option<Self>, String> {
        if !seated_by_role(scenes) {
            return Ok(None);
        }
        let owner = adventure
            .npcs
            .iter()
            .find(|n| n.role == Some(NpcRole::Left));
        let route = made_hero::party_by_role(trade)
            .ok_or_else(|| format!("a {trade} has no seat in the company"))?;
        let mut builds = BTreeMap::new();
        for who in std::iter::once(route.saltmouth).chain(route.halfway) {
            builds.insert(who, companion_build(characters, who)?.0);
        }
        let scenes = scenes
            .iter()
            .map(|(id, s)| (id.clone(), s.header.company.clone().unwrap_or_default()))
            .collect();
        Ok(Some(Self {
            route,
            hero: hero.to_string(),
            scenes,
            builds,
            trade: trade.to_string(),
            owner: owner.map(|n| n.id.clone()),
        }))
    }

    /// The three companions, in the order they join.
    pub fn companions(&self) -> [&'static str; 3] {
        [
            self.route.saltmouth,
            self.route.halfway[0],
            self.route.halfway[1],
        ]
    }

    /// Who stands in `scene`, the hero first; the hero alone in a scene the pack does not list.
    pub fn standing(&self, scene: &str) -> Vec<&'static str> {
        let company = self.scenes.get(scene).map_or(&[][..], Vec::as_slice);
        standing(company, &self.route)
    }

    /// The first scene `who` stands in, in the pack's order.
    pub fn first_scene(&self, who: &str) -> Option<&str> {
        let found = self
            .scenes
            .keys()
            .find(|id| self.standing(id).contains(&who));
        found.map(String::as_str)
    }

    /// The Narrator's line of the route (rule S9): who left, who the hero is and of what trade,
    /// and who the headers' roles are. `called` gives a companion's name, `hero` the hero's.
    pub fn route_line(&self, hero: &str, called: impl Fn(&str) -> String) -> String {
        let [first, second] = self.route.halfway.map(&called);
        format!(
            "The company on this route, set by the table: {} is the one who left, and the hero {hero} is a {} in that seat. The headers' `{}` is {}; `{}` is {first} and {second}. Where a scene speaks of the one who left, of the missing trade or of the hero's own trade, it means these: never work the route out from the prose.",
            called(self.route.left),
            self.trade,
            Role::Saltmouth.word(),
            called(self.route.saltmouth),
            Role::Halfway.word(),
        )
    }

    /// [`Self::route_line`] for a hero called `hero`, each companion by the name on their card
    /// in `characters`, or by their handle where the card does not read.
    pub fn route_line_in(&self, hero: &str, characters: &Path) -> String {
        self.route_line(hero, |who| {
            let read = read_character_in(characters, who);
            read.map_or_else(|_| who.to_string(), |c| c.header.name)
        })
    }

    /// The `join` of a load of `scene` when `present` are in the engine already (rule S3).
    pub fn join(&self, scene: &str, present: &[String]) -> Vec<CastSeat> {
        self.standing(scene)
            .into_iter()
            .filter(|who| !present.iter().any(|p| p == who))
            .filter_map(|who| {
                let build = if who == self.route.left {
                    self.hero.clone()
                } else {
                    self.builds.get(who)?.clone()
                };
                Some(CastSeat {
                    handle: Handle(who.to_string()),
                    pregen: build,
                })
            })
            .collect()
    }
}

/// What the cast needs of a companion's build (rule S5): its id, and the class its AI player is
/// told, read from `characters/<id>/build.json` in `characters` and never from a scene file.
pub fn companion_build(characters: &Path, id: &str) -> Result<(String, String), String> {
    let file = characters.join(id).join("build.json");
    let build: Value = read_json(&file)?;
    let text = |key: &str| {
        build[key]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("characters/{id}/build.json has no {key}"))
    };
    let class = text("class")?;
    let class = class.rsplit('.').next().unwrap_or(&class).to_string();
    Ok((text("id")?, class))
}

/// The heading that opens a route's note on a companion's card (rule S7):
/// `## Route <who left>: until the green` or `## Route <who left>: after`. The note runs to the
/// card's next heading.
const ROUTE_HEADING: &str = "## Route ";
const UNTIL_THE_GREEN: &str = "until the green";
const AFTER: &str = "after";

/// A companion's two notes for one route (rule S7).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouteNotes {
    /// What the companion knows until Wendford green: who left, who the new hand is to them,
    /// and any paper they read aloud (rule S8).
    pub until_the_green: Option<String>,
    /// What stays true after it, at the Mill and at any table with a made hero.
    pub after: Option<String>,
}

/// A card's lines apart: the card a player is given at a table with no made hero, and each route
/// note under what follows `## Route ` in its heading.
fn card_parts(card: &str) -> (String, Vec<(String, String)>) {
    if !card.lines().any(|l| l.starts_with(ROUTE_HEADING)) {
        return (card.to_string(), Vec::new());
    }
    let mut kept: Vec<&str> = Vec::new();
    let mut notes: Vec<(String, Vec<&str>)> = Vec::new();
    let mut in_note = false;
    for line in card.lines() {
        if let Some(rest) = line.strip_prefix(ROUTE_HEADING) {
            notes.push((rest.trim().to_string(), Vec::new()));
            in_note = true;
            continue;
        }
        if line.starts_with("# ") || line.starts_with("## ") {
            in_note = false;
        }
        match notes.last_mut() {
            Some((_, body)) if in_note => body.push(line),
            _ => kept.push(line),
        }
    }
    let mut card = kept.join("\n").trim_end().to_string();
    card.push('\n');
    let notes = notes
        .into_iter()
        .map(|(heading, body)| (heading, body.join("\n").trim().to_string()))
        .collect();
    (card, notes)
}

/// The card without its route notes: what every player's prompt holds. A card that has none is
/// returned as it is.
pub fn without_route_notes(card: &str) -> String {
    card_parts(card).0
}

/// The heading a route's notes stand under in a player's prompt.
const ROUTE_IN_PROMPT: &str = "## The company now";

/// The card a player's prompt holds at a table with a made hero in `left`'s seat (rule S7): the
/// card, then this route's notes, both in the prologue (`prologue`) and only *after* anywhere
/// else. A card with no note for the route is the card alone.
pub fn card_on_route(card: &str, left: &str, prologue: bool) -> Result<String, String> {
    let notes = route_notes(card).map_err(|faults| faults.join("; "))?;
    let Some(notes) = notes.get(left) else {
        return Ok(without_route_notes(card));
    };
    let until = notes.until_the_green.as_deref().filter(|_| prologue);
    let told: Vec<&str> = until
        .into_iter()
        .chain(notes.after.as_deref())
        .filter(|note| !note.is_empty())
        .collect();
    let mut out = without_route_notes(card);
    if !told.is_empty() {
        out.push_str(&format!("\n{ROUTE_IN_PROMPT}\n\n{}\n", told.join("\n\n")));
    }
    Ok(out)
}

/// The card's route notes by who left, or what is wrong with their headings.
pub fn route_notes(card: &str) -> Result<IndexMap<String, RouteNotes>, Vec<String>> {
    let mut out: IndexMap<String, RouteNotes> = IndexMap::new();
    let mut faults = Vec::new();
    for (heading, body) in card_parts(card).1 {
        let part = heading
            .split_once(':')
            .map(|(who, part)| (who.trim(), part.trim()))
            .filter(|(who, part)| !who.is_empty() && [UNTIL_THE_GREEN, AFTER].contains(part));
        let Some((who, part)) = part else {
            faults.push(format!(
                "`{ROUTE_HEADING}{heading}`: a route's note is headed `{ROUTE_HEADING}<who left>: {UNTIL_THE_GREEN}` or `{ROUTE_HEADING}<who left>: {AFTER}`"
            ));
            continue;
        };
        let notes = out.entry(who.to_string()).or_default();
        let slot = if part == AFTER {
            &mut notes.after
        } else {
            &mut notes.until_the_green
        };
        if slot.is_some() {
            faults.push(format!("`{ROUTE_HEADING}{heading}` is there twice"));
        }
        *slot = Some(body);
    }
    if faults.is_empty() {
        Ok(out)
    } else {
        Err(faults)
    }
}

/// The documents a text sets off (rule S8): each run of `>` lines, as one line of single spaces.
pub fn set_off(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut open = false;
    for line in text.lines() {
        let Some(quoted) = line.trim_start().strip_prefix('>') else {
            open = false;
            continue;
        };
        if !open {
            out.push(String::new());
            open = true;
        }
        if let Some(block) = out.last_mut() {
            for word in quoted.split_whitespace() {
                if !block.is_empty() {
                    block.push(' ');
                }
                block.push_str(word);
            }
        }
    }
    out.retain(|block| !block.is_empty());
    out
}

/// What `pack load` checks of the fields above with no model (design §5), `characters` being
/// the folder of the companions' builds and cards. A pack with none of the fields has no
/// problem here.
pub fn problems(pack: &PackText, characters: &Path) -> Vec<String> {
    let (adventure, text) = (&pack.adventure, &pack.text_scenes);
    let campaign = skeleton_file(&pack.dir).ends_with("campaign.json");
    let mut out = closes_problems(text);
    out.extend(site_problem(adventure, text, campaign));
    out.extend(then_problems(&pack.dir, adventure, text));
    let seated = seated_by_role(text);
    out.extend(left_problems(adventure, characters, seated));
    if seated {
        if campaign {
            out.push(
                "a living-world pack can't be seated by role: start_campaign names its party"
                    .into(),
            );
        }
        out.extend(seating_problems(adventure, text));
        out.extend(handle_problems(&pack.dir, adventure));
        out.extend(build_problems(characters));
        out.extend(note_problems(characters, text));
    }
    out
}

/// Rules S1 and S2: every scene of a pack seated by role says who of the company stands in it,
/// and a role that stands in a scene stands in every later one, since the engine drops for good
/// a party creature a load leaves out.
fn seating_problems(adventure: &Adventure, text: &IndexMap<String, TextScene>) -> Vec<String> {
    let mut out = Vec::new();
    let mut stood: Vec<(Role, &str)> = Vec::new();
    for scene in &adventure.scenes {
        let Some(read) = text.get(&scene.id) else {
            out.push(format!(
                "scene {} is not a text scene, so no header says who of the company stands in it",
                scene.id
            ));
            continue;
        };
        let at = file_of(&scene.id);
        let Some(company) = &read.header.company else {
            out.push(format!(
                "{at} has no company, and the pack is seated by role: every header says who stands (an empty list for the hero alone)"
            ));
            continue;
        };
        for (role, since) in &stood {
            if !company.contains(role) {
                out.push(format!(
                    "{at} company leaves out {}, who stands since {since}: a role that stands in a scene stands in every later one",
                    role.word()
                ));
            }
        }
        for role in company {
            if !stood.iter().any(|(r, _)| r == role) {
                stood.push((*role, scene.id.as_str()));
            }
        }
    }
    out
}

/// Rule O1: a pack seated by role has the one who left as one entry with no name of its own, no
/// other pack has such an entry, and every companion the table may then play as a person has a
/// pronoun written.
fn left_problems(adventure: &Adventure, characters: &Path, seated: bool) -> Vec<String> {
    let left: Vec<&str> = adventure
        .npcs
        .iter()
        .filter(|n| n.role == Some(NpcRole::Left))
        .map(|n| n.id.as_str())
        .collect();
    let mut out = Vec::new();
    if !seated {
        out.extend(left.first().map(|id| {
            format!(
                "npc {id} has role left, and no header of the pack has company: only a pack seated by role knows who left"
            )
        }));
        return out;
    }
    if left.is_empty() {
        out.push(
            "no npc has role left, and the pack is seated by role: the one who left is one entry of npcs, for the table to name and to keep out of a fight"
                .into(),
        );
    }
    if left.len() > 1 {
        out.push(format!(
            "npcs {} all have role left: one entry is the one who left",
            left.join(", ")
        ));
    }
    for companion in &made_hero::COMPANY {
        let id = companion.handle;
        match read_character_in(characters, id) {
            Ok(c) if c.header.pronouns.is_none() => out.push(format!(
                "characters/{id}/character.md has no pronouns, and on the route where {id} left the table plays them as a person"
            )),
            Ok(_) => {}
            Err(e) => out.push(e),
        }
    }
    out
}

/// Rule O2: nothing in a pack seated by role has a companion's handle, which a party creature
/// takes when it joins: no NPC, no stat block entry, no creature a scene file places.
fn handle_problems(dir: &Path, adventure: &Adventure) -> Vec<String> {
    let companion = |id: &str| made_hero::COMPANY.iter().any(|c| c.handle == id);
    let mut out = Vec::new();
    for npc in adventure.npcs.iter().filter(|n| companion(&n.id)) {
        out.push(format!(
            "npc {} has a companion's handle: the one who left stands under an entry with role left and another id",
            npc.id
        ));
    }
    for block in adventure.stat_blocks.iter().filter(|b| companion(&b.id)) {
        out.push(format!("stat_blocks {} has a companion's handle", block.id));
    }
    for scene in &adventure.scenes {
        let file = dir.join("scenes").join(format!("{}.json", scene.id));
        let Ok(placed) = read_json::<Value>(&file) else {
            continue;
        };
        let spawned = placed["spawns"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|s| s["creatures"].as_array().into_iter().flatten());
        let handles: BTreeSet<&str> = placed["creatures"]
            .as_array()
            .into_iter()
            .flatten()
            .chain(spawned)
            .filter_map(|c| c["handle"].as_str())
            .filter(|h| companion(h))
            .collect();
        for handle in handles {
            out.push(format!(
                "scenes/{}.json places {handle}: in a pack seated by role a scene file places no party, the table joins it (run nat20-dev pack places)",
                scene.id
            ));
        }
    }
    out
}

/// Rule S5: the cast finds every companion's build and class in `characters/`.
fn build_problems(characters: &Path) -> Vec<String> {
    made_hero::COMPANY
        .iter()
        .filter_map(|c| companion_build(characters, c.handle).err())
        .collect()
}

/// Rule H3's `closes`: each names an ending of its own scene, once.
fn closes_problems(text: &IndexMap<String, TextScene>) -> Vec<String> {
    let mut out = Vec::new();
    for scene in text.values() {
        let header = &scene.header;
        let mut seen = BTreeSet::new();
        for ending in &header.closes {
            if !header.endings.iter().any(|e| e.id == *ending) {
                out.push(format!(
                    "{} closes: {ending} is no ending of this scene",
                    file_of(&scene.id)
                ));
            } else if !seen.insert(ending) {
                out.push(format!(
                    "{} closes: {ending} is listed twice",
                    file_of(&scene.id)
                ));
            }
        }
    }
    out
}

/// Rule H2: a pack whose endings write deeds plays in a world, since with none a deed writes
/// nothing.
fn site_problem(
    adventure: &Adventure,
    text: &IndexMap<String, TextScene>,
    campaign: bool,
) -> Option<String> {
    if campaign || adventure.site.is_some() {
        return None;
    }
    let scene = text
        .values()
        .find(|s| s.header.endings.iter().any(|e| e.remember.is_some()))?;
    Some(format!(
        "{} has an ending that remembers a deed, and the pack has no site: with no world a deed writes nothing",
        file_of(&scene.id)
    ))
}

/// Rules H3, H5 and H7 for a pack that names the one after it: `then` is a pack on this pack's
/// map whose first scene stands the four seats, the hero comes to it with level 2's XP on both
/// ways it starts, and it has a line for each deed of this pack that a person it names
/// remembers ([`reads`]).
fn then_problems(
    dir: &Path,
    adventure: &Adventure,
    text: &IndexMap<String, TextScene>,
) -> Vec<String> {
    let Some(then) = &adventure.then else {
        return Vec::new();
    };
    let mut out = Vec::new();
    match &adventure.site {
        None => out.push(format!(
            "then: {then} follows only a pack with a site: the party and its deeds cross on one map"
        )),
        Some(site) => {
            out.extend(next_pack_problem(dir, then, &site.map));
            let deeds = reads::ending_deeds(text);
            out.extend(reads::problems(dir, then, &site.map, &deeds));
        }
    }
    out.extend(xp_problems(adventure, text, then));
    out
}

/// What is wrong with the pack `then` names, read from the folder beside this pack's.
fn next_pack_problem(dir: &Path, then: &str, map: &str) -> Option<String> {
    let next = dir.parent().unwrap_or(dir).join(then);
    let adventure = match super::read::read_skeleton(&next) {
        Ok(adventure) => adventure,
        Err(e) => return Some(format!("then: pack {then} does not read: {e}")),
    };
    match super::deeds::pack_map(&next) {
        Ok(Some(its)) if its == map => {}
        Ok(its) => {
            return Some(format!(
                "then: pack {then} plays on {}, and this pack's site is on {map}: a world on another map starts fresh",
                its.as_deref().unwrap_or("no map")
            ));
        }
        Err(e) => return Some(format!("then: pack {then}: {e}")),
    }
    let first = adventure.scenes.first()?;
    let file = next.join("scenes").join(format!("{}.json", first.id));
    let scene: Value = read_json(&file).unwrap_or_default();
    let placed = |handle: &str| {
        scene["creatures"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|c| c["handle"] == handle && c["side"] == "party")
    };
    let missing: Vec<&str> = made_hero::COMPANY
        .iter()
        .map(|c| c.handle)
        .filter(|h| !placed(h))
        .collect();
    (!missing.is_empty()).then(|| {
        format!(
            "then: the first scene of {then} ({}) stands no {}: the party comes to it as the company's four seats",
            first.id,
            missing.join(", ")
        )
    })
}

/// Rule H5's two sums: each scene's lowest ending, and each `closes` ending on top of the scenes
/// before it, give level 2's XP.
fn xp_problems(
    adventure: &Adventure,
    text: &IndexMap<String, TextScene>,
    then: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut before: u32 = 0;
    for scene in &adventure.scenes {
        let Some(header) = text.get(&scene.id).map(|s| &s.header) else {
            continue;
        };
        for ending in header
            .endings
            .iter()
            .filter(|e| header.closes.contains(&e.id))
        {
            let sum = before + ending.xp;
            if sum < LEVEL_TWO_XP {
                out.push(format!(
                    "{} closes with {} at {sum} XP ({before} from the scenes before it and its own {}), and the hero comes to {then} at level 2, at {LEVEL_TWO_XP} XP",
                    file_of(&scene.id),
                    ending.id,
                    ending.xp
                ));
            }
        }
        before += header.endings.iter().map(|e| e.xp).min().unwrap_or(0);
    }
    if before < LEVEL_TWO_XP {
        out.push(format!(
            "then: the scenes' lowest endings give {before} XP, and the hero comes to {then} at level 2, at {LEVEL_TWO_XP} XP"
        ));
    }
    out
}

/// Rules S7 and S8: every companion's card has both notes for each route but its own, and a
/// paper an *until the green* note sets off is, word for word, a paper one of the scenes sets
/// off.
fn note_problems(characters: &Path, text: &IndexMap<String, TextScene>) -> Vec<String> {
    let papers: BTreeSet<String> = text.values().flat_map(|s| set_off(&s.prose)).collect();
    let mut out = Vec::new();
    for companion in &made_hero::COMPANY {
        let id = companion.handle;
        let at = format!("characters/{id}/character.md");
        let Ok(character) = read_character_in(characters, id) else {
            // `left_problems` or `build_problems` names a folder that does not read.
            continue;
        };
        let notes = match route_notes(&character.card) {
            Ok(notes) => notes,
            Err(faults) => {
                out.extend(faults.into_iter().map(|f| format!("{at}: {f}")));
                continue;
            }
        };
        for who in notes.keys() {
            if who == id {
                out.push(format!(
                    "{at} has a note for the route where {id} left, and on it nobody plays this card"
                ));
            } else if !made_hero::COMPANY.iter().any(|c| c.handle == who) {
                out.push(format!(
                    "{at} has a note for the route {who}, who is no companion"
                ));
            }
        }
        for other in made_hero::COMPANY.iter().filter(|c| c.handle != id) {
            let route = notes.get(other.handle).cloned().unwrap_or_default();
            let parts = [
                (UNTIL_THE_GREEN, &route.until_the_green),
                (AFTER, &route.after),
            ];
            for (part, note) in parts {
                if note.as_deref().is_none_or(str::is_empty) {
                    out.push(format!(
                        "{at} has no `{ROUTE_HEADING}{}: {part}` note",
                        other.handle
                    ));
                }
            }
            for paper in set_off(route.until_the_green.as_deref().unwrap_or_default()) {
                if !papers.contains(&paper) {
                    out.push(format!(
                        "{at}, `{ROUTE_HEADING}{}: {UNTIL_THE_GREEN}`: the paper it sets off is in no scene of this pack word for word: {paper:?}",
                        other.handle
                    ));
                }
            }
        }
    }
    out
}

/// [`problems`] of the pack in `dir`, read as the load reads it.
#[cfg(test)]
pub(crate) fn problems_of(dir: &Path, characters: &Path) -> Vec<String> {
    let pack = super::read::read_pack(dir).expect("the pack reads");
    problems(&pack, characters)
}

mod reads;

#[cfg(test)]
pub(crate) mod tests;
