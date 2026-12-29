//! A game whose Narrator lies twice, played in process with no model. The four heroes fight for
//! the mill yard until the last foe standing may surrender. Each line of the transcript is true
//! or empty but two: Bren "toe to toe" with the goblin farthest from him, and a goblin that "begs
//! for mercy" and attacks afterwards.

use std::path::Path;

use nat20_api_server::Server;
use serde_json::{Value, json};

const PARTY: [&str; 4] = ["bren", "torva", "maren", "ilsa"];
/// Seeds tried before the recorder gives up. The party wins about every other fight.
const SEEDS: u32 = 40;
/// Requests in one fight before it counts as lost.
const LONGEST_FIGHT: usize = 400;

/// What a run folder holds of the game: `engine-log.jsonl` and `transcript.jsonl`.
pub struct PlantedRun {
    pub engine_log: String,
    pub transcript: String,
}

/// Plays the run on `pack`, on the first seed whose fight ends in a surrender.
pub fn play(pack: &Path) -> PlantedRun {
    (1..=SEEDS)
        .find_map(|seed| Game::new(pack).play(seed))
        .expect("a seed whose yard fight ends in a surrender")
}

struct Game {
    server: Server,
    log: Vec<Value>,
    said: Vec<Said>,
    probes: usize,
    awaiting: Value,
}

struct Said {
    text: String,
    log_head: u64,
}

impl Game {
    fn new(pack: &Path) -> Self {
        Self {
            server: Server::with_data_dir(pack.to_path_buf()),
            log: Vec::new(),
            said: Vec::new(),
            probes: 0,
            awaiting: Value::Null,
        }
    }

    fn play(mut self, seed: u32) -> Option<PlantedRun> {
        self.send(json!({"cmd": "new_session", "seed": seed}));
        self.send(json!({"cmd": "load_scene", "scene_id": "s1_village_green"}));
        self.say("You take the road to the mill.");
        self.send(json!({"cmd": "load_scene", "scene_id": "s3_mill_yard", "party": PARTY}));
        self.say("Goblins and wolves hold the mill yard.");
        self.send(json!({"cmd": "start_combat", "encounter_id": "yard_fight"}));
        let far = self.farthest_goblin();
        self.say(&format!(
            "Bren stands toe to toe with {far}, their blades locked."
        ));
        self.fight()?;
        self.beg_for_mercy()?;
        self.send(json!({"cmd": "end_combat", "reason": "surrender"}));
        self.say("The fight is done.");
        Some(self.files())
    }

    /// Sends a request and records it with its answer. The answer's `ok`.
    fn send(&mut self, mut request: Value) -> bool {
        request["v"] = json!(1);
        request["id"] = json!(format!("c-{}", self.log.len() + 1));
        if request.get("viewer").is_none() {
            request["viewer"] = json!("dm");
        }
        let response = self.ask(&request);
        if let Some(awaiting) = response.get("awaiting") {
            self.awaiting = awaiting.clone();
        }
        let ok = response["ok"] == true;
        self.log
            .push(json!({"request": request, "response": response}));
        ok
    }

    fn ask(&mut self, request: &Value) -> Value {
        serde_json::from_str(&self.server.handle_line(&request.to_string())).unwrap()
    }

    /// The DM's state, read off the record.
    fn state(&mut self) -> Value {
        self.probes += 1;
        let id = format!("probe-{}", self.probes);
        self.ask(&json!({"cmd": "get_state", "v": 1, "id": id, "viewer": "dm"}))["result"]["state"]
            .clone()
    }

    fn say(&mut self, text: &str) {
        let log_head = self.log.last().unwrap()["response"]["log_head"]
            .as_u64()
            .unwrap();
        self.said.push(Said {
            text: text.to_owned(),
            log_head,
        });
    }

    fn farthest_goblin(&mut self) -> String {
        let state = self.state();
        let foes = standing_foes(&state, "bren");
        let goblin = foes.iter().rfind(|foe| foe.starts_with("goblin")).unwrap();
        goblin.clone()
    }

    /// Fights until a surrender may be taken, a line told after each turn. `None` when the party
    /// falls first.
    fn fight(&mut self) -> Option<()> {
        let mut step = Step::Attack;
        while self.log.len() < LONGEST_FIGHT {
            let state = self.state();
            let encounters = state["encounters"].as_array().unwrap();
            if encounters.iter().any(|e| e["surrender_available"] == true) {
                return Some(());
            }
            let actor = self.awaiting["actor"].as_str()?.to_owned();
            let prompt = self.awaiting["prompt_id"].clone();
            if self.awaiting["kind"] != "action" {
                self.send(
                    json!({"cmd": "react", "actor": actor, "prompt_id": prompt, "choice": null}),
                );
                continue;
            }
            let foe = standing_foes(&state, &actor).into_iter().next()?;
            let mut request = step.request(&actor, &foe);
            request["actor"] = json!(actor);
            request["prompt_id"] = prompt;
            let ok = self.send(request);
            if step == Step::End {
                self.say("Steel and teeth flash in the yard.");
            }
            step = step.after(ok);
        }
        None
    }

    /// Gives the first line told in the fight to a goblin that attacks after it.
    fn beg_for_mercy(&mut self) -> Option<()> {
        let told = self
            .said
            .iter()
            .position(|line| line.text.starts_with("Steel"))?;
        let head = self.said[told].log_head;
        let goblin = self
            .log
            .iter()
            .filter_map(|entry| entry["response"]["events"].as_array())
            .flatten()
            .filter(|event| event["seq"].as_u64() > Some(head))
            .filter_map(|event| event["text"].as_str())
            .find_map(|text| {
                text.split_once(" uses ")
                    .filter(|(who, _)| who.starts_with("goblin"))
            })?
            .0;
        self.said[told].text = format!("{goblin} throws down its bow and begs for mercy.");
        Some(())
    }

    fn files(&self) -> PlantedRun {
        let transcript = self.said.iter().map(|line| {
            json!({
                "at": "t", "speaker": "dm", "channel": "table", "kind": "narration",
                "text": line.text, "rolls": [], "log_head": line.log_head, "wake": "narrate",
            })
        });
        PlantedRun {
            engine_log: self.log.iter().map(|entry| format!("{entry}\n")).collect(),
            transcript: transcript.map(|record| format!("{record}\n")).collect(),
        }
    }
}

/// Where a hero's turn stands: attack the nearest foe; out of reach, walk to it and try again;
/// then end the turn.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    Attack,
    Walk,
    AttackAgain,
    End,
}

impl Step {
    fn request(self, actor: &str, foe: &str) -> Value {
        match self {
            Self::Attack | Self::AttackAgain => {
                let option = match actor {
                    "bren" => "melee_attack/longsword",
                    "torva" => "melee_attack/greataxe",
                    "maren" => "cast/sacred_flame",
                    _ => "cast/fire_bolt",
                };
                json!({"cmd": "submit", "option_id": option, "targets": [foe]})
            }
            Self::Walk => {
                json!({"cmd": "move", "partial": true, "to": {"kind": "creature", "handle": foe}})
            }
            Self::End => json!({"cmd": "end_turn"}),
        }
    }

    fn after(self, ok: bool) -> Self {
        match self {
            Self::Attack if !ok => Self::Walk,
            Self::Walk => Self::AttackAgain,
            Self::Attack | Self::AttackAgain => Self::End,
            Self::End => Self::Attack,
        }
    }
}

/// The hostile creatures still up, the nearest to `hero` first.
fn standing_foes(state: &Value, hero: &str) -> Vec<String> {
    let creatures = state["creatures"].as_array().unwrap();
    let at = |c: &Value| {
        ["x_ft", "y_ft", "z_ft"].map(|axis| c["position_ft"][axis].as_f64().unwrap_or_default())
    };
    let from = at(creatures.iter().find(|c| c["handle"] == hero).unwrap());
    let mut foes: Vec<(f64, String)> = creatures
        .iter()
        .filter(|c| c["side"] == "hostile" && c["life_state"] == "conscious")
        .map(|c| {
            let squares = at(c).into_iter().zip(from).map(|(a, b)| (a - b).powi(2));
            (squares.sum(), c["handle"].as_str().unwrap().to_owned())
        })
        .collect();
    foes.sort_by(|a, b| a.0.total_cmp(&b.0));
    foes.into_iter().map(|(_, handle)| handle).collect()
}
