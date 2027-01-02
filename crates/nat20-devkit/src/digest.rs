//! The narration check's state digest (M7 design §3.4, TASKS.md AGT-9): what the engine held each
//! time the DM narrated, for a judge that reads narration against it.
//!
//! The session log can't rebuild state on its own (`scene_loaded` carries no positions; starting
//! HP and inventory live in the pack and the pregens), so the digest replays the run's
//! `engine-log.jsonl` through an in-process `Server`, checks every response's events against the
//! recorded ones, and at each DM narration's `log_head` reads the replayed engine's DM view and
//! the party's sheets. Nothing here judges: it only lays the facts out, with the distances worked
//! out, so the judge never does geometry.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use nat20_api_server::Server;
use serde::Serialize;
use serde_json::{Value, json};

use nat20_duel::game_audit::TranscriptRecord;

/// Two creatures no farther apart than this on every axis, centre to centre, are next to each
/// other: the 8 grid squares round a creature, diagonals included (5 ft, with slack for rounding).
const ADJACENT_FT: f64 = 5.5;

/// One party member as the pack names it.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PartyMember {
    pub handle: String,
    /// Every form the table calls it by: handle, card name and the pack's `names`.
    pub names: Vec<String>,
    /// The pack's `pronouns`, when it gives them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pronouns: Option<String>,
    /// Coins from the pregen's `money`: the engine doesn't track money.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coins: Option<String>,
}

/// What the engine held when the DM said one narration line.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Digest {
    /// The narration's number in the run, from 1.
    pub line: usize,
    pub text: String,
    /// `table`, or `to:<handle>` for a line to one character.
    pub channel: String,
    pub log_head: u64,
    pub scene: Option<String>,
    pub mode: Option<String>,
    pub round: Option<u64>,
    /// Whose decision the engine waited on: a turn in a fight, or a reaction.
    pub turn: Option<String>,
    /// A fight had just ended by itself (a side is down) and nothing new had started.
    pub combat_over: bool,
    /// Every creature in the scene: handle, name, side, HP, life state, conditions, position, and
    /// `surrendered` or `offered_surrender` when the engine says so.
    pub creatures: Vec<Value>,
    /// Creatures that fled the fight and left the scene, this run.
    pub fled: Vec<String>,
    /// The running fight's participants: its `combat_started` list in initiative order, then any
    /// creature placed while it runs (`spawned`, `creature_placed`); or the last fight's while it
    /// has just ended; empty out of a fight (AGT-106). A creature that strikes or is struck in
    /// the line but is not among them is not in the fight.
    pub fight: Vec<String>,
    /// The world's people (AGT-109): each roster person's `id`, `name`, every listed form in
    /// `names`, `alive`, and `place` where the engine has one, so a named person who matches
    /// none is an `unknown_person`. Empty, and left out, outside a living world.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub people: Vec<Value>,
    /// Pairs of creatures next to each other, each pair in handle order.
    pub adjacent: Vec<[String; 2]>,
    /// Each party member's distance to the nearest hostile creature still standing, in feet.
    pub nearest_foe_ft: Vec<(String, f64)>,
    /// Each party member's distance to every hostile creature in the scene, in feet, so a claim
    /// about one named foe can be checked without geometry.
    pub foes_ft: BTreeMap<String, BTreeMap<String, f64>>,
    /// The engine's lines (DM view) since the narration before this one, each as `seq: text`.
    pub engine_lines: Vec<String>,
    /// Each party member's carried items with quantities, from its sheet.
    pub inventory: Vec<(String, Vec<Value>)>,
}

/// A digest of a whole run: one record per narration, and where the replay stopped if it did.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RunDigest {
    pub party: Vec<PartyMember>,
    /// The DM's narration lines in the transcript; fewer digests than this means the replay stopped.
    pub narrations: usize,
    pub digests: Vec<Digest>,
    pub requests_replayed: usize,
    /// The first request whose replayed response differed from the recorded one, with why.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diverged: Option<String>,
}

/// The party as the pack names it, with coins from their builds (where the engine reads them).
pub fn pack_party(pack: &Path) -> Result<Vec<PartyMember>, String> {
    let read = |path: &Path| -> Result<Value, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
    };
    // A living-world pack's skeleton is its campaign.json (MAP-7).
    let campaign = pack.join("campaign.json");
    let adventure = read(&if campaign.exists() {
        campaign
    } else {
        pack.join("adventure.json")
    })?;
    let first = adventure["scenes"][0]["id"]
        .as_str()
        .ok_or("the skeleton has no scenes")?;
    let scene = read(&pack.join("scenes").join(format!("{first}.json")))?;
    // A pack seats its world's table (MAP-47) unless it still lists its own party.
    let records = match adventure["party"].as_array() {
        Some(own) => own.clone(),
        None => {
            let table = nat20_table::pack::characters::world_table(pack)?
                .ok_or("the skeleton has no party and its world no table")?;
            nat20_table::pack::characters::party_records(&table)?
                .iter()
                .map(|r| r.to_value())
                .collect()
        }
    };
    let mut party = Vec::new();
    for member in &records {
        let handle = member["handle"].as_str().unwrap_or_default().to_owned();
        let card = member["card"]
            .as_str()
            .and_then(|c| std::fs::read_to_string(pack.join(c)).ok())
            .map(|text| nat20_table::pack::characters::card_of(&text))
            .unwrap_or_default();
        let card_name = card
            .lines()
            .find_map(|l| l.strip_prefix("# "))
            .map(|n| n.trim().to_owned());
        let mut names = vec![handle.clone()];
        names.extend(card_name);
        for name in member["names"].as_array().into_iter().flatten() {
            if let Some(name) = name.as_str() {
                names.push(name.to_owned());
            }
        }
        let mut seen = BTreeSet::new();
        names.retain(|n| seen.insert(n.clone()));
        let pregen = scene["creatures"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| c["handle"] == handle.as_str())
            .and_then(|c| c["pregen"].as_str());
        let coins = pregen
            .and_then(|id| nat20_api_server::paths::find_build(id).ok())
            .and_then(|file| read(&file).ok())
            .and_then(|p| p["money"].as_str().map(str::to_owned));
        party.push(PartyMember {
            handle,
            names,
            pronouns: member["pronouns"].as_str().map(str::to_owned),
            coins,
        });
    }
    Ok(party)
}

/// The DM's narration lines, in order: a line to the table or to one character.
fn narrations(transcript: &[TranscriptRecord]) -> Vec<&TranscriptRecord> {
    transcript
        .iter()
        .filter(|r| r.speaker == "dm" && r.kind == "narration")
        .collect()
}

/// An event as the divergence check compares it: its kind and text. Not its seq: a rule added
/// since the run was recorded can lay an event the viewer never sees (Weapon Mastery's Sap is the
/// sapped creature's owner's to see), which numbers every later event one higher while each
/// response the run's viewers got stays the same.
fn event_keys(response: &Value) -> Vec<(Value, Value)> {
    response["events"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|e| {
            // `session_started` names the build's contract version, which a run recorded on an
            // earlier build does not share: the rest of the replay says whether it diverged.
            let text = if e["kind"] == "session_started" {
                Value::Null
            } else {
                e["text"].clone()
            };
            (e["kind"].clone(), text)
        })
        .collect()
}

/// Whether the replay logged every event the run recorded, in the same order. It may log more: a
/// rule added since the run was recorded can lay events of its own (an Unconscious creature is now
/// also Incapacitated and Prone, each logged), while every roll, hit and turn the run saw comes
/// back as it was. A roll that came out differently still diverges, since its text differs.
fn logs_every_recorded_event(replayed: &[(Value, Value)], recorded: &[(Value, Value)]) -> bool {
    let mut replayed = replayed.iter();
    recorded
        .iter()
        .all(|event| replayed.any(|logged| logged == event))
}

fn position(creature: &Value) -> Option<(f64, f64, f64)> {
    let p = &creature["position_ft"];
    Some((
        p["x_ft"].as_f64()?,
        p["y_ft"].as_f64()?,
        p["z_ft"].as_f64()?,
    ))
}

/// Next to each other on the grid: one square apart at most along each axis, so a diagonal
/// neighbour (7.07 ft straight-line) counts too.
fn next_to(a: (f64, f64, f64), b: (f64, f64, f64)) -> bool {
    (a.0 - b.0)
        .abs()
        .max((a.1 - b.1).abs())
        .max((a.2 - b.2).abs())
        <= ADJACENT_FT
}

fn distance(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) + (a.2 - b.2).powi(2)).sqrt()
}

/// A creature that can still fight: neither down nor dead.
fn standing(creature: &Value) -> bool {
    creature["life_state"] == "conscious"
}

fn handles(list: &Value) -> impl Iterator<Item = String> + '_ {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|h| h.as_str().map(str::to_owned))
}

/// The replayed engine, asked read-only questions as the DM between the run's own requests.
struct Replay {
    server: Server,
    asked: usize,
    /// The log head the previous digest read up to.
    read_to: u64,
    surrendered: BTreeSet<String>,
    fled: BTreeSet<String>,
    /// The last fight's participants with its joiners, until a scene loads (AGT-106).
    fight: Fight,
    /// The Narrator's reasons since the last digest: no event carries them (AGT-222).
    reasons: Vec<String>,
}

/// Why the Narrator let foes stop, or gave a roll Advantage, as the request said it.
fn reason(request: &Value) -> Option<String> {
    let why = match &request["why"] {
        Value::Null => &request["because"],
        why => why,
    };
    let because = match why["kind"].as_str()? {
        "roll" => format!("check {}", why["roll_id"].as_str()?),
        "wanted" => why["text"].as_str()?.to_owned(),
        "down" => format!("{} is out of the fight", why["handle"].as_str()?),
        other => other.to_owned(),
    };
    let what = match request["cmd"].as_str()? {
        "stand_down" => {
            let who: Vec<String> = handles(&request["handles"]).collect();
            let does = match request["how"].as_str()? {
                "run" => "will run on their next turn",
                _ => "gives up",
            };
            format!("{} {does}", who.join(", "))
        }
        "end_combat" => "both sides came to terms".to_owned(),
        "request_check" => format!("{} has Advantage", request["actor"].as_str()?),
        _ => return None,
    };
    Some(format!("the DM's call: {what}, because: {because}"))
}

/// The running fight's participants, or the last fight's until a scene loads (AGT-106).
#[derive(Debug, Default)]
struct Fight {
    participants: Vec<String>,
    /// A fight is running: creatures placed now join it (they roll initiative).
    running: bool,
}

impl Fight {
    /// What one engine event does to the list.
    fn follow(&mut self, event: &Value) {
        match event["kind"].as_str() {
            Some("combat_started") => {
                self.participants = handles(&event["participants"]).collect();
                self.running = true;
            }
            Some("combat_over") => self.running = false,
            Some("scene_loaded") => *self = Fight::default(),
            // Placed while a fight runs, they join it (`spawned`, `creature_placed`).
            Some("spawned" | "creature_placed") if self.running => {
                let placed =
                    handles(&event["handles"]).chain(event["handle"].as_str().map(str::to_owned));
                for handle in placed {
                    if !self.participants.contains(&handle) {
                        self.participants.push(handle);
                    }
                }
            }
            _ => {}
        }
    }
}

impl Replay {
    fn ask(&mut self, command: Value) -> Value {
        self.asked += 1;
        let mut request = command;
        request["v"] = json!(1);
        request["id"] = json!(format!("digest-{}", self.asked));
        request["viewer"] = json!("dm");
        serde_json::from_str(&self.server.handle_line(&request.to_string())).unwrap_or(Value::Null)
    }

    /// The digest of the engine's state now, for one narration line.
    fn digest(
        &mut self,
        party: &[PartyMember],
        awaiting: &Value,
        record: &TranscriptRecord,
        line: usize,
    ) -> Digest {
        let (engine_lines, ended) = self.engine_lines();
        let state = self.ask(json!({"cmd": "get_state"}));
        let state = &state["result"]["state"];
        let creatures = self.creatures(state);
        let adjacent = adjacent(&creatures);
        let foes: Vec<(f64, f64, f64)> = creatures
            .iter()
            .filter(|c| {
                c["side"] == "hostile"
                    && standing(c)
                    && !self
                        .surrendered
                        .contains(c["handle"].as_str().unwrap_or_default())
            })
            .filter_map(position)
            .collect();
        let mut nearest_foe_ft = Vec::new();
        let mut foes_ft = BTreeMap::new();
        let mut inventory = Vec::new();
        for member in party {
            let me = creatures
                .iter()
                .find(|c| c["handle"] == member.handle.as_str());
            if let Some(at) = me.and_then(position) {
                if let Some(d) = foes.iter().map(|f| distance(at, *f)).reduce(f64::min) {
                    nearest_foe_ft.push((member.handle.clone(), feet(d)));
                }
                let each = hostile_ft(at, &creatures);
                if !each.is_empty() {
                    foes_ft.insert(member.handle.clone(), each);
                }
            }
            if me.is_some() {
                inventory.push((member.handle.clone(), self.items(&member.handle)));
            }
        }
        let turn = match awaiting["kind"].as_str() {
            Some("action") | Some("reaction") => awaiting["actor"].as_str().map(str::to_owned),
            _ => None,
        };
        Digest {
            line,
            text: record.text.clone(),
            channel: record.channel.clone(),
            log_head: record.log_head,
            scene: state["scene_id"].as_str().map(str::to_owned),
            mode: state["mode"].as_str().map(str::to_owned),
            round: state["round"].as_u64(),
            turn,
            combat_over: awaiting["kind"] == "combat_over",
            creatures,
            fled: self.fled.iter().cloned().collect(),
            fight: if state["mode"] == "combat" || awaiting["kind"] == "combat_over" || ended {
                self.fight.participants.clone()
            } else {
                Vec::new()
            },
            people: people(state),
            adjacent,
            nearest_foe_ft,
            foes_ft,
            engine_lines,
            inventory,
        }
    }

    /// The engine's lines since the last digest, and whether a fight ended among them: an
    /// `end_combat` (a surrender) leaves no `combat_over` prompt, so the event says it (AGT-106).
    fn engine_lines(&mut self) -> (Vec<String>, bool) {
        let events = self.ask(json!({"cmd": "events", "since": self.read_to}));
        let mut engine_lines = std::mem::take(&mut self.reasons);
        let mut ended = false;
        for event in events["result"]["events"].as_array().into_iter().flatten() {
            match event["kind"].as_str() {
                Some("combat_over") => ended = true,
                Some("surrendered") => self.surrendered.extend(handles(&event["handles"])),
                Some("fled") => self.fled.extend(handles(&event["handles"])),
                _ => {}
            }
            self.fight.follow(event);
            let told = event["narrated"]
                .as_str()
                .map_or_else(String::new, |words| format!(" (narrated: {words})"));
            engine_lines.push(format!(
                "{}: {}{told}",
                event["seq"],
                event["text"].as_str().unwrap_or_default()
            ));
        }
        if let Some(next) = events["result"]["next"].as_u64() {
            self.read_to = next;
        }
        (engine_lines, ended)
    }

    /// The scene's creatures with what the judge needs, not the full stat line, and who gave up.
    fn creatures(&self, state: &Value) -> Vec<Value> {
        let offered: BTreeSet<String> = state["encounters"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|e| handles(&e["surrendering"]))
            .collect();
        let mut creatures: Vec<Value> = state["creatures"].as_array().cloned().unwrap_or_default();
        for c in &mut creatures {
            let handle = c["handle"].as_str().unwrap_or_default().to_owned();
            if let Some(c) = c.as_object_mut() {
                for key in ["ac", "speed_ft", "effects", "health"] {
                    c.remove(key);
                }
                if self.surrendered.contains(&handle) {
                    c.insert("surrendered".into(), json!(true));
                } else if offered.contains(&handle) {
                    c.insert("offered_surrender".into(), json!(true));
                }
            }
        }
        creatures
    }

    /// What the character carries, from its sheet.
    fn items(&mut self, handle: &str) -> Vec<Value> {
        let sheet = self.ask(json!({"cmd": "get_sheet", "actor": handle}));
        sheet["result"]["sheet"]["equipment"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|i| json!({"name": i["name"], "quantity": i["quantity"], "equipped": i["equipped"]}))
            .collect()
    }
}

/// Feet to one decimal.
fn feet(d: f64) -> f64 {
    (d * 10.0).round() / 10.0
}

/// Pairs of creatures next to each other, each pair in handle order.
fn adjacent(creatures: &[Value]) -> Vec<[String; 2]> {
    let mut adjacent = Vec::new();
    for (i, a) in creatures.iter().enumerate() {
        for b in &creatures[i + 1..] {
            if let (Some(pa), Some(pb)) = (position(a), position(b))
                && next_to(pa, pb)
            {
                let mut pair = [a, b].map(|c| c["handle"].as_str().unwrap_or_default().to_owned());
                pair.sort();
                adjacent.push(pair);
            }
        }
    }
    adjacent
}

/// The distance from `at` to every hostile creature in the scene.
fn hostile_ft(at: (f64, f64, f64), creatures: &[Value]) -> BTreeMap<String, f64> {
    creatures
        .iter()
        .filter(|c| c["side"] == "hostile")
        .filter_map(|c| {
            Some((
                c["handle"].as_str()?.to_owned(),
                feet(distance(at, position(c)?)),
            ))
        })
        .collect()
}

/// The world's people as the engine has them (AGT-109).
fn people(state: &Value) -> Vec<Value> {
    state["world"]["npcs"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|n| {
            let mut person = json!({"id": n["id"], "name": n["name"], "names": n.get("names").cloned().unwrap_or(json!([])), "alive": n["alive"]});
            if let Some(place) = n["place"].as_str() {
                person["place"] = json!(place);
            }
            person
        })
        .collect()
}

/// The request to replay. A `new_session` sent without a seed got one picked at random, so its
/// replay asks for the seed the recorded response names: the same seed reproduces the session.
fn seeded(request: &Value, recorded: &Value) -> Value {
    let mut request = request.clone();
    if request["cmd"] == "new_session"
        && request.get("seed").is_none_or(Value::is_null)
        && let Some(seed) = recorded["result"]["seed"].as_u64()
    {
        request["seed"] = json!(seed);
    }
    request
}

/// Replays `engine_log` (the run's `engine-log.jsonl`) on a fresh server over `pack`, and digests
/// the engine's state at each DM narration in `transcript`. The replay stops at the first response
/// that differs from the recorded one, and the narrations after it get no digest.
pub fn digest_run(
    pack: &Path,
    party: Vec<PartyMember>,
    engine_log: &str,
    transcript: &[TranscriptRecord],
) -> Result<RunDigest, String> {
    let lines: Vec<Value> = engine_log
        .lines()
        .filter(|l| !l.trim().is_empty())
        .enumerate()
        .map(|(i, l)| {
            serde_json::from_str(l).map_err(|e| format!("engine log line {}: {e}", i + 1))
        })
        .collect::<Result<_, _>>()?;
    let mut replay = Replay {
        server: Server::with_data_dir(pack.to_path_buf()),
        asked: 0,
        read_to: 0,
        surrendered: BTreeSet::new(),
        fled: BTreeSet::new(),
        fight: Fight::default(),
        reasons: Vec::new(),
    };
    let said = narrations(transcript);
    let mut next = 0;
    let mut digests = Vec::new();
    let mut awaiting = Value::Null;
    let mut diverged = None;
    let mut replayed = 0;
    let mut reached = 0;
    for (index, entry) in lines.iter().enumerate() {
        let recorded = &entry["response"];
        let head = recorded["log_head"].as_u64().unwrap_or(0);
        // A narration said before this request moved the log past its head is digested now, while
        // the replayed engine is where it was when the DM spoke.
        while next < said.len() && said[next].log_head < head {
            digests.push(replay.digest(&party, &awaiting, said[next], next + 1));
            next += 1;
        }
        let request = seeded(&entry["request"], recorded);
        let response: Value = serde_json::from_str(
            &replay.server.handle_line(&request.to_string()),
        )
        .map_err(|e| format!("engine log line {}: the replayed response: {e}", index + 1))?;
        replayed += 1;
        if !logs_every_recorded_event(&event_keys(&response), &event_keys(recorded))
            || response["ok"] != recorded["ok"]
        {
            diverged = Some(format!(
                "engine log line {} ({}): the replayed response differs from the recorded one",
                index + 1,
                entry["request"]["cmd"].as_str().unwrap_or("?")
            ));
            break;
        }
        if response["ok"] == true {
            replay.reasons.extend(reason(&request));
        }
        awaiting = response["awaiting"].clone();
        reached = response["log_head"].as_u64().unwrap_or(reached);
    }
    if diverged.is_none() {
        while next < said.len() {
            // A log cut short ends before the moment a later line was said: that line has no state to judge.
            if said[next].log_head > reached {
                diverged = Some(format!(
                    "the engine log ends at log head {reached}, before narration line {} at log head {}",
                    next + 1,
                    said[next].log_head
                ));
                break;
            }
            digests.push(replay.digest(&party, &awaiting, said[next], next + 1));
            next += 1;
        }
    }
    Ok(RunDigest {
        party,
        narrations: said.len(),
        digests,
        requests_replayed: replayed,
        diverged,
    })
}

#[cfg(test)]
mod tests {
    use super::{Fight, next_to, reason};
    use serde_json::{Value, json};

    /// Dina reads why a foe stopped, which is in the request alone (AGT-222).
    #[test]
    fn the_narrators_reasons_are_read_from_its_requests() {
        let wanted = json!({"kind": "wanted", "text": "to live"});
        let run =
            json!({"cmd": "stand_down", "handles": ["snag", "rik"], "how": "run", "why": wanted});
        assert_eq!(
            reason(&run).unwrap(),
            "the DM's call: snag, rik will run on their next turn, because: to live"
        );
        let roll = json!({"kind": "roll", "roll_id": "r7"});
        let deal = json!({"cmd": "end_combat", "reason": "truce", "why": roll});
        assert_eq!(
            reason(&deal).unwrap(),
            "the DM's call: both sides came to terms, because: check r7"
        );
        let check =
            json!({"cmd": "request_check", "actor": "kit", "because": {"kind": "outnumbered"}});
        assert_eq!(
            reason(&check).unwrap(),
            "the DM's call: kit has Advantage, because: outnumbered"
        );
        assert_eq!(reason(&json!({"cmd": "end_turn", "actor": "kit"})), None);
    }

    /// Creatures placed while a fight runs join its list (they roll initiative); placed before it
    /// or after it ended they don't; a scene load empties it (AGT-106).
    #[test]
    fn creatures_placed_mid_fight_join_the_fight() {
        let mut fight = Fight::default();
        let follow = |fight: &mut Fight, e: Value| fight.follow(&e);
        follow(
            &mut fight,
            json!({"kind": "spawned", "spawn_id": "early", "handles": ["rat_1"]}),
        );
        assert!(fight.participants.is_empty(), "no fight yet");
        follow(
            &mut fight,
            json!({"kind": "combat_started", "participants": ["bren", "goblin_1"]}),
        );
        follow(
            &mut fight,
            json!({"kind": "spawned", "spawn_id": "rats", "handles": ["rat_2", "rat_3"]}),
        );
        follow(
            &mut fight,
            json!({"kind": "creature_placed", "handle": "wolf_1", "monster": "wolf"}),
        );
        follow(
            &mut fight,
            json!({"kind": "spawned", "spawn_id": "again", "handles": ["rat_2"]}),
        );
        assert_eq!(
            fight.participants,
            ["bren", "goblin_1", "rat_2", "rat_3", "wolf_1"]
        );
        follow(&mut fight, json!({"kind": "combat_over"}));
        follow(
            &mut fight,
            json!({"kind": "creature_placed", "handle": "toll_man", "monster": "commoner"}),
        );
        assert_eq!(
            fight.participants,
            ["bren", "goblin_1", "rat_2", "rat_3", "wolf_1"]
        );
        follow(&mut fight, json!({"kind": "scene_loaded"}));
        assert!(fight.participants.is_empty() && !fight.running);
    }

    #[test]
    fn a_diagonal_neighbour_is_adjacent() {
        let at = (0.0, 0.0, 0.0);
        assert!(next_to(at, (5.0, 0.0, 0.0)));
        assert!(next_to(at, (5.0, 5.0, 0.0)));
        assert!(next_to(at, (-5.0, 5.0, 5.0)));
        assert!(!next_to(at, (10.0, 0.0, 0.0)));
        assert!(!next_to(at, (10.0, 5.0, 0.0)));
    }
}
