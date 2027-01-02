//! Scripted stand-ins for the agents and the human (TS `table/scripted.ts` and the fixture DMs of
//! `game/test/scripts.ts`; M6 spec §8: CI never calls a model). They play through the same bound
//! tools as the model agents, from a fixed policy, so the loop is tested with a seeded engine.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};

use nat20_api_contract::Handle;
use nat20_seat_contract::{Choice, ChoiceAct, HumanPrompt, PlayerIntent, SeatCommand, TableEvent};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::agents::{BoxFuture, DmAgent, PlayerAgent, PlayerWake, Seat, WakeError, WakeResult};
use crate::briefing::{BriefingLine, render};
use crate::hold_lines::RESIST;
use crate::tools::{DmTools, EndReason, PlayerTools};
use crate::transcript::DmWake;
use crate::view::reacting_to;

/// The pregens' spells that heal the creature they target.
const HEALING_SPELLS: [&str; 2] = ["healing_word", "cure_wounds"];

/// The pregens' spells that harm the creature they target.
const HARMFUL_SPELLS: [&str; 6] = [
    "acid_splash",
    "fire_bolt",
    "guiding_bolt",
    "ice_knife",
    "ray_of_frost",
    "sacred_flame",
];

/// A scripted player's fight (TS `CombatPolicy`), by name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CombatPolicy {
    /// TS `attackNearest`.
    #[default]
    AttackNearest,
    /// TS `rescueThenAttack`.
    RescueThenAttack,
}

/// What a scripted player does (TS `ScriptedPlayerPolicy`), by name; unset parts take the
/// defaults.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ScriptedPlayerPolicy {
    /// Its fight.
    #[serde(default)]
    pub combat: CombatPolicy,
    /// A line it says between turns in a fight (TS `bark`: `say` it and return nothing). Without
    /// one it is never woken to react (AGT-34).
    #[serde(default)]
    pub bark: Option<String>,
    /// Its answer to a hand wake (`SPEAK`, `BOTH`, `ACT: <intent>`, `PASS`). Default: `BOTH`
    /// with a `declare`, `PASS` without.
    #[serde(default)]
    pub hand: Option<String>,
    /// What it does with the floor (TS `declare`): says `say`, if any, and sets out to do `act`.
    #[serde(default)]
    pub declare: Option<Declare>,
    /// On a road card it votes for the own move when one is among the choices, else the first
    /// choice (TS `votesOwnMove`, AGT-123). Default: the first choice.
    #[serde(default)]
    pub votes_own_move: bool,
}

/// A scripted player's turn with the floor.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Declare {
    /// What it says first.
    #[serde(default)]
    pub say: Option<String>,
    /// What it sets out to do; none passes.
    #[serde(default)]
    pub act: Option<String>,
}

/// The default fight (TS `attackNearest`): the first option that harms a hostile creature already
/// in reach; with none in reach, walk up to the nearest hostile it can see (dashing and walking on
/// if it is still out of reach) and look again; then end the turn.
pub async fn attack_nearest(tools: &PlayerTools) -> Result<(), WakeError> {
    let mut pick = nearest_attack(tools).await?;
    if pick.is_none() {
        let look = tools.look().await?;
        let mut hostile: Vec<&Value> = others(look.data.as_ref())
            .iter()
            .filter(|c| c["side"] == "hostile" && c["health"] != "down")
            .collect();
        hostile.sort_by(|a, b| {
            let (a, b) = (number(&a["distance_ft"]), number(&b["distance_ft"]));
            a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
        });
        if let Some(handle) = hostile.first().map(|c| c["handle"].clone()) {
            let to = json!({"kind": "creature", "handle": handle});
            // A walk that runs out of movement still goes part of the way: Dash and walk on if no
            // attack is in reach yet.
            let walked = tools.move_to(&to).await?.ok;
            pick = if walked {
                nearest_attack(tools).await?
            } else {
                None
            };
            if pick.is_none()
                && tools
                    .submit_decision(&json!({"option_id": "dash"}))
                    .await?
                    .ok
            {
                tools.move_to(&to).await?;
                pick = nearest_attack(tools).await?;
            }
        }
    }
    if let Some(pick) = pick {
        tools.submit_decision(&pick).await?;
    }
    tools.end_turn().await?;
    Ok(())
}

/// A fight that looks after the party first (TS `rescueThenAttack`, AGT-39): a party member who is
/// down gets a healing spell, else a Potion of Healing, from whoever can reach them; then the turn
/// goes on as [`attack_nearest`]. The engine decides whether it takes (Rule 4).
pub async fn rescue_then_attack(tools: &PlayerTools) -> Result<(), WakeError> {
    let look = tools.look().await?;
    let down: Vec<&Value> = others(look.data.as_ref())
        .iter()
        .filter(|c| c["side"] == "party" && c["health"] == "down")
        .map(|c| &c["handle"])
        .collect();
    if !down.is_empty() {
        let listed = tools.legal_actions(None).await?;
        let options = if listed.ok {
            options_of(listed.data.as_ref())
        } else {
            Vec::new()
        };
        let spell = |o: &Value| {
            o["spell"]["id"]
                .as_str()
                .is_some_and(|id| HEALING_SPELLS.contains(&id))
        };
        let potion = |o: &Value| {
            o["option_id"]
                .as_str()
                .is_some_and(|id| id.starts_with("use/potion_of_healing"))
        };
        let mut heals = options
            .iter()
            .filter(|o| spell(o))
            .chain(options.iter().filter(|o| potion(o)));
        let pick = heals.find_map(|o| {
            targets(o)
                .find(|t| down.contains(&&t["handle"]) && t["in_range"] == true)
                .map(|t| json!({"option_id": o["option_id"], "targets": [t["handle"]]}))
        });
        if let Some(pick) = pick {
            tools.submit_decision(&pick).await?;
        }
    }
    attack_nearest(tools).await
}

/// The other creatures a player's `look` lists; none in any other view.
fn others(look: Option<&Value>) -> &[Value] {
    look.filter(|s| s["view"] == "player")
        .and_then(|s| s["others"].as_array())
        .map_or(&[], Vec::as_slice)
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn options_of(data: Option<&Value>) -> Vec<Value> {
    data.and_then(|d| d["options"].as_array())
        .cloned()
        .unwrap_or_default()
}

fn targets(option: &Value) -> impl Iterator<Item = &Value> {
    option["targets"].as_array().into_iter().flatten()
}

async fn nearest_attack(tools: &PlayerTools) -> Result<Option<Value>, WakeError> {
    let listed = tools.legal_actions(None).await?;
    if !listed.ok {
        return Ok(None);
    }
    Ok(choose(&options_of(listed.data.as_ref())))
}

/// Whether an option damages the one creature it targets: an attack, or a damaging spell.
fn damages(option: &Value) -> bool {
    let variants = option["variants"].as_array().map_or(0, Vec::len);
    if option["targeting"] != "single" || variants > 0 {
        return false;
    }
    if !option["spell"].is_null() {
        return option["spell"]["id"]
            .as_str()
            .is_some_and(|id| HARMFUL_SPELLS.contains(&id));
    }
    let id = option["option_id"].as_str().unwrap_or("");
    !id.starts_with("help/") && !id.starts_with("use/")
}

/// The first harmful option with a hostile target in reach.
fn choose(options: &[Value]) -> Option<Value> {
    options.iter().filter(|o| damages(o)).find_map(|option| {
        targets(option)
            .find(|t| t["side"] == "hostile" && t["in_range"] == true)
            .map(|t| json!({"option_id": option["option_id"], "targets": [t["handle"]]}))
    })
}

/// The default reaction: take the first one offered, unless it answers another party member.
async fn react_unless_ally(me: &Handle, briefing: &str, tools: &PlayerTools) -> WakeResult {
    if let Some(about) = reacting_to(briefing).filter(|about| about != me) {
        let look = tools.look().await?;
        let ally = others(look.data.as_ref())
            .iter()
            .any(|c| c["handle"] == about.0.as_str() && c["side"] == "party");
        if ally {
            tools.react(None).await?;
            return Ok(None);
        }
    }
    tools.react(Some(0)).await?;
    Ok(None)
}

/// A scripted AI player (TS `ScriptedPlayer`).
pub struct ScriptedPlayer {
    handle: Handle,
    policy: ScriptedPlayerPolicy,
    /// Every wake it was woken with, and its briefing.
    pub briefings: Mutex<Vec<(PlayerWake, String)>>,
    /// The summaries each new scene's session started from.
    pub scenes: Mutex<Vec<String>>,
}

impl ScriptedPlayer {
    /// A player for `handle` with `policy`.
    pub fn new(handle: &str, policy: ScriptedPlayerPolicy) -> Self {
        ScriptedPlayer {
            handle: Handle(handle.into()),
            policy,
            briefings: Mutex::new(Vec::new()),
            scenes: Mutex::new(Vec::new()),
        }
    }

    async fn play(&self, wake: PlayerWake, briefing: &str, tools: &PlayerTools) -> WakeResult {
        match wake {
            PlayerWake::CombatTurn => {
                match self.policy.combat {
                    CombatPolicy::AttackNearest => attack_nearest(tools).await?,
                    CombatPolicy::RescueThenAttack => rescue_then_attack(tools).await?,
                }
                Ok(None)
            }
            PlayerWake::Reaction => react_unless_ally(&self.handle, briefing, tools).await,
            PlayerWake::Hand => Ok(Some(self.policy.hand.clone().unwrap_or_else(|| {
                if self.policy.declare.is_some() {
                    "BOTH"
                } else {
                    "PASS"
                }
                .into()
            }))),
            PlayerWake::Declare => {
                let Some(declare) = &self.policy.declare else {
                    return Ok(None);
                };
                if let Some(say) = &declare.say {
                    tools.say(say, None).await?;
                }
                Ok(declare.act.clone())
            }
            PlayerWake::Bark => {
                if let Some(line) = &self.policy.bark {
                    tools.say(line, None).await?;
                }
                Ok(None)
            }
            PlayerWake::Granted => Ok(None),
            PlayerWake::Summary => Ok(Some(format!("{} remembers the scene.", self.handle.0))),
            PlayerWake::Road => {
                // Does what the briefing proposes.
                let at = ["camp", "inn"]
                    .into_iter()
                    .find(|at| briefing.contains(&format!("rest_night with where {at}")));
                match at {
                    Some(at) => tools.rest_night(&json!(at)).await?,
                    None => tools.travel(&json!("normal"), None).await?,
                };
                Ok(None)
            }
            PlayerWake::Card => {
                // The first choice the briefing lists, or the own move when it votes for one.
                let listed = briefing.lines().find_map(|l| l.strip_prefix("Choices: "));
                let ids = listed.map(card_ids).unwrap_or_default();
                let choice = if self.policy.votes_own_move {
                    ids.iter()
                        .find(|id| *id == crate::choices::OWN_MOVE)
                        .or(ids.first())
                        .cloned()
                } else {
                    // TS reads only an id that starts the list.
                    let rest = listed.unwrap_or("");
                    ids.into_iter()
                        .next()
                        .filter(|id| rest.starts_with(&format!("{id}:")))
                };
                if let Some(choice) = choice {
                    tools.choose_card(&choice).await?;
                }
                Ok(None)
            }
        }
    }
}

impl PlayerAgent for ScriptedPlayer {
    fn handle(&self) -> &Handle {
        &self.handle
    }

    fn reacts(&self) -> bool {
        self.policy.bark.is_some()
    }

    fn wake<'a>(
        &'a self,
        wake: PlayerWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<PlayerTools>,
    ) -> BoxFuture<'a, WakeResult> {
        let briefing = render(briefing);
        self.briefings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((wake, briefing.clone()));
        Box::pin(async move { self.play(wake, &briefing, tools).await })
    }

    fn new_scene<'a>(&'a self, summary: &'a str) -> BoxFuture<'a, ()> {
        self.scenes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(summary.into());
        Box::pin(async {})
    }
}

/// The DM's own view of the state, from `get_state`.
async fn dm_state(tools: &DmTools) -> Result<Option<Value>, WakeError> {
    let outcome = tools.get_state().await?;
    Ok(outcome
        .data
        .map(|d| d["state"].clone())
        .filter(|s| s["view"] == "dm"))
}

/// The DM's view, or the error a scripted DM throws on any other (TS `dmState` in `scripts.ts`).
async fn dm_view(tools: &DmTools) -> Result<Value, WakeError> {
    dm_state(tools)
        .await?
        .ok_or_else(|| WakeError::Failed("the DM got a player view".into()))
}

/// Offers the human the surrender the engine shows available (TS `offerAnySurrender`), of the
/// creatures it names, when `may` allows every one of them by name; with no human at the table,
/// accepts it itself (AGT-40).
pub async fn offer_any_surrender(
    tools: &DmTools,
    may: impl Fn(&str) -> bool,
) -> Result<(), WakeError> {
    let Some(state) = dm_state(tools).await? else {
        return Ok(());
    };
    let surrendering: Vec<String> = state["encounters"]
        .as_array()
        .and_then(|all| {
            all.iter()
                .find(|e| e["running"] == true && e["surrender_available"] == true)
        })
        .and_then(|e| e["surrendering"].as_array())
        .map(|h| {
            h.iter()
                .filter_map(|h| h.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let named = |h: &str| {
        state["creatures"]
            .as_array()
            .and_then(|all| all.iter().find(|c| c["handle"] == h))
            .and_then(|c| c["name"].as_str())
            .unwrap_or(h)
            .to_string()
    };
    if surrendering.is_empty() || !surrendering.iter().all(|h| may(&named(h))) {
        return Ok(());
    }
    if tools.human().is_some() {
        tools.offer_surrender(&surrendering).await?;
    } else {
        tools.end_combat("surrender").await?;
    }
    Ok(())
}

/// The Milestone 5 yard fight's DM on its own (TS `yardDm`): it opens the scene, starts the fight,
/// narrates every part with one plain line, and ends the adventure when the fight ends.
pub struct YardDm {
    /// The fight it starts.
    pub encounter: String,
}

impl DmAgent for YardDm {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        _: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            match wake {
                DmWake::SceneOpen => {
                    tools
                        .narrate("Goblins and wolves wait in the mill yard.", None)
                        .await?;
                    tools.start_combat(&self.encounter).await?;
                }
                DmWake::Narrate => {
                    offer_any_surrender(tools, |_| true).await?;
                    tools
                        .narrate("Steel and teeth flash in the yard.", None)
                        .await?;
                }
                DmWake::CombatOver => {
                    tools
                        .end_adventure("The yard falls quiet.", EndReason::Finished)
                        .await?;
                }
                _ => {}
            }
            Ok(None)
        })
    }
}

/// The level-up table test's DM (TS `level-up-table.test.ts`): it opens the scene with a fight
/// whose bosses flee at once, so the party earns their XP, and `leaves_open` starts a level-up
/// and leaves it open, as a failed wake would.
pub struct RoutDm {
    /// The table, to send the open level-up on.
    pub game: std::sync::Arc<crate::state::GameState>,
    /// The fight.
    pub encounter: String,
    /// The AI player whose level-up is left open.
    pub leaves_open: Option<String>,
}

impl DmAgent for RoutDm {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        _: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            if wake == DmWake::SceneOpen {
                tools.start_combat(&self.encounter).await?;
                tools.end_combat("fled").await?;
                if let Some(h) = &self.leaves_open {
                    let command = json!({"cmd": "level_up", "actor": h});
                    crate::tools::send(&self.game, h, command, |_| "open".into(), None, None)
                        .await?;
                }
            }
            Ok(None)
        })
    }
}

// DEPRECATED(AGT-164): drop with `card_ids` and `ROAD_SUGGESTION`: scripted own-move words and
// suggested cards; own move on a card goes (Stas's card 2026-12-11 15:14Z; decision 0124), and the
// card format with it (F11).
/// The road DM that also answers a player's words on a card (TS `benchDm`, AGT-123): a question
/// (words that end in `?`) is only answered; any other words become an own move, Persuasion at
/// `dc`, the card's first choice on a success and its second on a failure, or no failure at all
/// with `falls` (decision 0079: the move then falls on a failed roll). The engine rolls it.
pub struct CardWordsDm {
    /// The own move's DC.
    pub dc: i64,
    /// The own move has no failure.
    pub falls: bool,
}

impl DmAgent for CardWordsDm {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        if wake != DmWake::CardWords {
            return RoadDm.wake(wake, briefing, tools);
        }
        Box::pin(async move {
            static QUESTION: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
                regex::Regex::new(r#"(?m)says or does: ".*\?"$"#).expect("question")
            });
            let briefing = render(briefing);
            let question = QUESTION.is_match(&briefing);
            let listed = briefing
                .lines()
                .find_map(|l| l.strip_prefix("Its choices: "))
                .unwrap_or("");
            let ids = card_ids(listed);
            // While an own move waits for the table's word, the loop asks for an answer only.
            if question || ids.len() < 2 || briefing.contains("These words make no move") {
                tools
                    .own_move_or_answer("The road gives its answer.", None)
                    .await?;
                return Ok(None);
            }
            let spec = crate::tools::OwnMoveSpec {
                ability: json!("charisma"),
                skill: json!("persuasion"),
                dc: json!(self.dc),
                success: ids[0].clone(),
                failure: (!self.falls).then(|| ids[1].clone()),
            };
            tools
                .own_move_or_answer("The road hears the plan.", Some(spec))
                .await?;
            tools.remember("The road heard a plan.");
            Ok(None)
        })
    }
}

/// The road DM that proposes the road (AGT-80): at each table turn it proposes the next of
/// `steps`, round and round, then narrates as the road DM does; whoever drives takes it or not.
pub struct ProposingDm {
    /// The steps, in turn.
    pub steps: Vec<crate::state::RoadStep>,
    /// Table turns so far.
    pub turns: std::sync::atomic::AtomicUsize,
}

impl DmAgent for ProposingDm {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            if wake == DmWake::TableTurn && !self.steps.is_empty() {
                let turn = self
                    .turns
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                tools
                    .propose_road(self.steps[turn % self.steps.len()])
                    .await?;
            }
            RoadDm.wake(wake, briefing, tools).await
        })
    }
}

/// The card choice ids a briefing's choices line lists (`id: text | id: text`).
fn card_ids(listed: &str) -> Vec<String> {
    static ID: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"(?:^|\| )([a-z0-9_]+): ").expect("id"));
    ID.captures_iter(listed).map(|c| c[1].to_string()).collect()
}

/// A DM that does nothing at any wake (TS `new ScriptedDm({})`).
pub struct SilentDm;

impl DmAgent for SilentDm {
    fn wake<'a>(
        &'a self,
        _: DmWake,
        _: &'a [BriefingLine],
        _: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async { Ok(None) })
    }
}

/// A DM for a campaign without a model (TS `roadDm`, AGT-80): the journey loads the scenes and
/// the players move the caravan, so it narrates every wake with one plain line and starts
/// nothing; it picks the first card rolled and suggests one fixed card.
pub struct RoadDm;

/// The road DM's one fixed suggestion (AGT-91), in TS `JSON.stringify`'s key order.
const ROAD_SUGGESTION: &str = r#"{"cards":[{"id":"scripted_suggestion","zone":"road","when":"road","target":"blades","text":"A scripted card the DM suggests.","choices":[{"id":"one","text":"Take it."},{"id":"two","text":"Leave it."}]}],"why":["a scripted run suggests one fixed card"]}"#;

impl DmAgent for RoadDm {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            let line = match wake {
                DmWake::SceneOpen => "The caravan comes to a new place.",
                DmWake::TableTurn => "The road waits for the party's next move.",
                DmWake::Narrate => "The moment passes as the engine says.",
                DmWake::CombatOver => "The fight is over.",
                DmWake::Road => "The caravan moves on along the road.",
                DmWake::Card => "A road card meets the caravan.",
                DmWake::Suggest => return Ok(Some(ROAD_SUGGESTION.into())),
                DmWake::Summary => return Ok(Some("The caravan went on along the road.".into())),
                DmWake::Pick => {
                    // The first card rolled, as the briefing lists them (AGT-88).
                    let first = render(briefing).lines().find_map(|l| {
                        let rest = l.strip_prefix("Offered card 1: ")?;
                        let id: String = rest
                            .chars()
                            .take_while(|c| {
                                c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_'
                            })
                            .collect();
                        (!id.is_empty() && rest[id.len()..].starts_with(' ')).then_some(id)
                    });
                    if let Some(first) = first {
                        tools.pick_card(&first, "The first card rolled.").await?;
                    }
                    // The pick wake opens the card it picked (AGT-100).
                    tools
                        .narrate("A road card meets the caravan.", None)
                        .await?;
                    return Ok(None);
                }
                _ => return Ok(None),
            };
            offer_any_surrender(tools, |_| true).await?;
            tools.narrate(line, None).await?;
            Ok(None)
        })
    }
}

/// A DM that walks the party through `order` (TS `walkOnDm`): it opens each scene with one plain
/// line and starts the scene's fight from `fights`, if any; out of a fight its table turn takes
/// `party` on to the next scene, and after the last one it ends the adventure; it narrates every
/// part of a fight with one plain line, offers any surrender the engine shows, and ends the
/// adventure when a fight ends.
pub struct WalkOnDm {
    /// The scenes, in order.
    pub order: Vec<String>,
    /// The fight to start when a scene opens, by scene id.
    pub fights: HashMap<String, String>,
    /// The party it carries on.
    pub party: Vec<String>,
    scene: Mutex<String>,
}

impl WalkOnDm {
    /// A DM for `order`, with `fights` and `party`.
    pub fn new(order: Vec<String>, fights: HashMap<String, String>, party: Vec<String>) -> Self {
        Self {
            order,
            fights,
            party,
            scene: Mutex::new(String::new()),
        }
    }

    fn scene(&self) -> String {
        self.scene
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl DmAgent for WalkOnDm {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        _: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            match wake {
                DmWake::SceneOpen => {
                    let scene = dm_state(tools)
                        .await?
                        .and_then(|s| s["scene_id"].as_str().map(str::to_string))
                        .unwrap_or_default();
                    *self.scene.lock().unwrap_or_else(PoisonError::into_inner) = scene.clone();
                    let fight = self.fights.get(&scene);
                    let line = if fight.is_some() {
                        "Foes wait ahead."
                    } else {
                        "A new place opens before you."
                    };
                    tools.narrate(line, None).await?;
                    if let Some(fight) = fight {
                        tools.start_combat(fight).await?;
                    }
                }
                DmWake::TableTurn => {
                    let scene = self.scene();
                    // TS `order[order.indexOf(scene) + 1]`: a scene not in the order walks to the first.
                    let at = self.order.iter().position(|s| *s == scene);
                    let next = self.order.get(at.map_or(0, |i| i + 1));
                    match next {
                        None => {
                            tools
                                .end_adventure("The road ends here.", EndReason::Finished)
                                .await?;
                        }
                        Some(next) => {
                            tools.narrate("You move on.", None).await?;
                            tools.load_scene(next, Some(&self.party)).await?;
                        }
                    }
                }
                DmWake::Narrate => {
                    offer_any_surrender(tools, |_| true).await?;
                    tools.narrate("Steel and teeth flash.", None).await?;
                }
                DmWake::CombatOver => {
                    tools
                        .end_adventure("The fight is done.", EndReason::Finished)
                        .await?;
                }
                _ => {}
            }
            Ok(None)
        })
    }
}

/// One scene of an adventure as [`ChainDm`] plays it, from the scenario pack (TS `ChainScene`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainScene {
    /// The scene's id.
    pub id: String,
    /// The fight to start when the scene opens, if any.
    pub fight: Option<String>,
    /// The scene's checks, asked in order when the scene opens.
    pub checks: Vec<String>,
    /// Whether its exit carries the creatures that surrendered along with the party.
    pub captives: bool,
    /// Whether the party takes a short rest when it opens.
    pub rest: bool,
    /// Whether its checks question a prisoner: it comes after an exit that carries captives.
    pub interrogation: bool,
}

/// The pack's scenes as [`ChainDm`] plays them (TS `chainScenes`): each scene's first fight; an
/// exploration scene's every check and any other scene's first one; captives where the exit says
/// so; a rest in a scene with no fight right after a fight; an interrogation after captives.
pub fn chain_scenes(scenes: &[crate::pack::adventure::Scene]) -> Vec<ChainScene> {
    use crate::pack::adventure::{Beat, Carry};
    let carries = |s: &crate::pack::adventure::Scene| {
        s.exits.iter().any(|e| e.carry == Carry::PartyAndCaptives)
    };
    scenes
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let take = if s.beat == Beat::Exploration {
                s.checks.len()
            } else {
                1
            };
            let before = i.checked_sub(1).map(|j| &scenes[j]);
            ChainScene {
                id: s.id.clone(),
                fight: s.encounters.first().map(|e| e.encounter.clone()),
                checks: s
                    .checks
                    .iter()
                    .take(take)
                    .map(|c| c.check.clone())
                    .collect(),
                captives: carries(s),
                rest: before.is_some_and(|b| b.beat == Beat::Fight) && s.encounters.is_empty(),
                interrogation: before.is_some_and(carries),
            }
        })
        .collect()
}

/// Who can be questioned as a prisoner (TS `SPEAKS`): the pack has no creature types on the wire,
/// and the Silent Mill's only foes that speak are its goblins.
fn speaks(name: &str) -> bool {
    name.to_lowercase().contains("goblin")
}

/// A DM for the whole adventure without a model (TS `chainDm`, M7 spec §4.6, AGT-39): it opens
/// each scene with one plain line, short-rests the party where the scene says so, asks the
/// scene's checks of `checker` (or the first party member still up; an interrogation only of a
/// prisoner who can talk), and starts its fight; it narrates every part of a fight with one plain
/// line and offers any surrender of a foe that speaks; out of a fight its table turn takes the
/// party, and any captive the exit carries, on to the next scene, and after the last scene it
/// ends the adventure, as it does when a fight leaves nobody in the party standing.
pub struct ChainDm {
    scenes: Vec<ChainScene>,
    party: Vec<String>,
    checker: String,
    at: Mutex<Option<usize>>,
}

impl ChainDm {
    /// A DM for `scenes`, carrying `party`, asking checks of `checker`.
    pub fn new(scenes: Vec<ChainScene>, party: Vec<String>, checker: &str) -> Self {
        Self {
            scenes,
            party,
            checker: checker.into(),
            at: Mutex::new(None),
        }
    }

    fn at(&self) -> Option<usize> {
        *self.at.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn scene_open(&self, tools: &DmTools) -> Result<(), WakeError> {
        let state = dm_state(tools).await?;
        let at = state.as_ref().and_then(|s| {
            self.scenes
                .iter()
                .position(|c| s["scene_id"] == c.id.as_str())
        });
        *self.at.lock().unwrap_or_else(PoisonError::into_inner) = at;
        let scene = at.map(|i| &self.scenes[i]);
        let line = if scene.is_some_and(|s| s.fight.is_some()) {
            "Foes wait ahead."
        } else {
            "A new place opens before you."
        };
        tools.narrate(line, None).await?;
        let (Some(scene), Some(state)) = (scene, state) else {
            return Ok(());
        };
        let creatures = state["creatures"].as_array().map_or(&[][..], Vec::as_slice);
        // Only a creature with Hit Points left may rest or make a check (SRD 5.2.1, Short Rest).
        let up: Vec<String> = self
            .party
            .iter()
            .filter(|h| {
                creatures
                    .iter()
                    .any(|c| c["handle"] == h.as_str() && c["hp"].as_f64().unwrap_or(0.0) > 0.0)
            })
            .cloned()
            .collect();
        if scene.rest && !up.is_empty() {
            let hurt: Vec<Value> = creatures
                .iter()
                .filter(|c| {
                    up.iter().any(|h| c["handle"] == h.as_str())
                        && c["hp"].as_f64().unwrap_or(0.0) < c["hp_max"].as_f64().unwrap_or(0.0)
                })
                .map(|c| json!({"handle": c["handle"], "count": 1}))
                .collect();
            tools.short_rest(&up, Some(&Value::Array(hurt))).await?;
        }
        // A prisoner's questioning needs a prisoner who can talk.
        let prisoner = creatures.iter().any(|c| {
            c["side"] == "neutral"
                && c["life_state"] == "conscious"
                && speaks(c["name"].as_str().unwrap_or(""))
        });
        let asked = if up.contains(&self.checker) {
            Some(self.checker.clone())
        } else {
            up.first().cloned()
        };
        if let Some(asked) = asked
            && (!scene.interrogation || prisoner)
        {
            for check in &scene.checks {
                tools
                    .request_check(
                        &asked,
                        &json!({"kind": "scenario", "check_id": check}),
                        None,
                    )
                    .await?;
            }
        }
        if let Some(fight) = &scene.fight {
            tools.start_combat(fight).await?;
        }
        Ok(())
    }

    async fn table_turn(&self, tools: &DmTools) -> Result<(), WakeError> {
        // TS `scenes[at + 1]` with `at` -1 when the scene is not in the chain: the first scene.
        let at = self.at();
        let next = self.scenes.get(at.map_or(0, |i| i + 1));
        let Some(next) = next else {
            tools
                .end_adventure("The road ends here.", EndReason::Finished)
                .await?;
            return Ok(());
        };
        let state = dm_state(tools).await?;
        let captives: Vec<String> = if at.is_some_and(|i| self.scenes[i].captives) {
            state
                .as_ref()
                .and_then(|s| s["creatures"].as_array())
                .into_iter()
                .flatten()
                .filter(|c| {
                    c["side"] == "neutral"
                        && c["life_state"] == "conscious"
                        && !self.party.iter().any(|h| c["handle"] == h.as_str())
                })
                .filter_map(|c| c["handle"].as_str().map(str::to_string))
                .collect()
        } else {
            Vec::new()
        };
        tools.narrate("You move on.", None).await?;
        let carried: Vec<String> = self.party.iter().cloned().chain(captives).collect();
        tools.load_scene(&next.id, Some(&carried)).await?;
        Ok(())
    }

    async fn combat_over(&self, tools: &DmTools) -> Result<(), WakeError> {
        let state = dm_state(tools).await?;
        // A party with nobody standing goes no further.
        if let Some(state) = state {
            let standing = state["creatures"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|c| {
                    self.party.iter().any(|h| c["handle"] == h.as_str())
                        && c["life_state"] == "conscious"
                });
            if !standing {
                tools
                    .end_adventure("The party falls.", EndReason::Finished)
                    .await?;
                return Ok(());
            }
        }
        tools.narrate("The fight is over.", None).await?;
        Ok(())
    }
}

impl DmAgent for ChainDm {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        _: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            match wake {
                DmWake::SceneOpen => self.scene_open(tools).await?,
                DmWake::TableTurn => self.table_turn(tools).await?,
                DmWake::Narrate => {
                    // Only a foe that speaks begs for mercy; a wolf fights on.
                    offer_any_surrender(tools, speaks).await?;
                    tools.narrate("Steel and teeth flash.", None).await?;
                }
                DmWake::CombatOver => self.combat_over(tools).await?,
                _ => {}
            }
            Ok(None)
        })
    }
}

/// One step of the trail's plan.
enum TrailStep {
    Walk(&'static str),
    Check(&'static str),
    Fight(&'static str),
    Ask(&'static str),
    Rest,
}

/// Where the trail DM stands.
#[derive(Default)]
struct Trail {
    scene: String,
    step: usize,
    reserve: bool,
}

/// The Milestone 3 trail as a DM would run it (TS `trailDm` in `game/test/scripts.ts`): each human
/// action moves the scene one step on; the yard fight ends in a surrender the human accepts, the
/// prisoners are carried into the storeroom, and the cellar fight brings in the reserve in round 2
/// and ends by the scenario in round 4.
#[derive(Default)]
pub struct TrailDm {
    at: Mutex<Trail>,
}

impl TrailDm {
    fn plan(scene: &str) -> Option<(Vec<TrailStep>, Option<&'static str>)> {
        use TrailStep::*;
        Some(match scene {
            "m3_s1_green" => (
                vec![Walk("reeve_porch"), Check("reeve_insight")],
                Some("m3_s2_road"),
            ),
            "m3_s2_road" => (
                vec![
                    Walk("snare_bend"),
                    Check("find_tracks"),
                    Walk("mill_gate"),
                    Check("spot_lookouts"),
                ],
                Some("m3_s3_yard"),
            ),
            "m3_s3_yard" => (vec![Fight("yard_fight")], None),
            "m3_s4_prisoner" => (
                vec![
                    Ask("The goblin shakes. What do you ask it?"),
                    Check("interrogate"),
                    Rest,
                ],
                Some("m3_s5_cellar"),
            ),
            "m3_s5_cellar" => (vec![Fight("cellar_fight")], None),
            _ => return None,
        })
    }

    fn at<R>(&self, f: impl FnOnce(&mut Trail) -> R) -> R {
        f(&mut self.at.lock().unwrap_or_else(PoisonError::into_inner))
    }

    async fn table_turn(&self, tools: &DmTools) -> Result<(), WakeError> {
        let scene = self.at(|t| t.scene.clone());
        let Some((steps, next)) = Self::plan(&scene) else {
            return Ok(());
        };
        let step = self.at(|t| {
            t.step += 1;
            t.step - 1
        });
        let bren = "bren";
        match steps.get(step) {
            Some(step) => {
                match step {
                    TrailStep::Walk(anchor) => {
                        tools
                            .move_to(bren, &json!({"kind": "anchor", "anchor": anchor}))
                            .await?
                    }
                    TrailStep::Check(id) => {
                        tools
                            .request_check(bren, &json!({"kind": "scenario", "check_id": id}), None)
                            .await?
                    }
                    TrailStep::Fight(id) => tools.start_combat(id).await?,
                    TrailStep::Ask(question) => tools.ask_human(question).await?,
                    TrailStep::Rest => {
                        let spend = json!([{"handle": bren, "count": 1}]);
                        tools.short_rest(&[bren.into()], Some(&spend)).await?
                    }
                };
                tools.narrate("The world answers.", None).await?;
            }
            None => {
                if let Some(next) = next {
                    tools.narrate("You move on.", None).await?;
                    tools.load_scene(next, Some(&[bren.into()])).await?;
                }
            }
        }
        Ok(())
    }

    async fn narrate(&self, tools: &DmTools) -> Result<(), WakeError> {
        let state = dm_view(tools).await?;
        let scene = self.at(|t| t.scene.clone());
        let round = state["round"].as_u64().unwrap_or(0);
        let surrender = state["encounters"].as_array().is_some_and(|all| {
            all.iter()
                .any(|e| e["running"] == true && e["surrender_available"] == true)
        });
        if scene == "m3_s3_yard" && surrender {
            offer_any_surrender(tools, |_| true).await?;
        } else if scene == "m3_s5_cellar" && round >= 4 {
            tools.end_combat("scenario").await?;
        } else if scene == "m3_s5_cellar" && round >= 2 && !self.at(|t| t.reserve) {
            self.at(|t| t.reserve = true);
            tools.spawn("reserve").await?;
        }
        tools.narrate("Blades flash.", None).await?;
        Ok(())
    }

    async fn combat_over(&self, tools: &DmTools) -> Result<(), WakeError> {
        let state = dm_view(tools).await?;
        let creatures = state["creatures"].as_array().map_or(&[][..], Vec::as_slice);
        let bren_up = creatures
            .iter()
            .any(|c| c["handle"] == "bren" && c["life_state"] == "conscious");
        if !bren_up {
            tools
                .end_adventure("Bren falls, and the trail ends here.", EndReason::Finished)
                .await?;
            return Ok(());
        }
        if self.at(|t| t.scene == "m3_s3_yard") {
            let mut party = vec!["bren".to_string()];
            party.extend(
                creatures
                    .iter()
                    .filter(|c| c["side"] == "neutral" && c["life_state"] == "conscious")
                    .filter_map(|c| c["handle"].as_str().map(String::from)),
            );
            tools.narrate("The yard is yours.", None).await?;
            tools.load_scene("m3_s4_prisoner", Some(&party)).await?;
        } else {
            tools
                .end_adventure(
                    "The cellar falls silent. The mill is quiet again.",
                    EndReason::Finished,
                )
                .await?;
        }
        Ok(())
    }
}

impl DmAgent for TrailDm {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        _: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            match wake {
                DmWake::SceneOpen => {
                    let scene = dm_view(tools).await?["scene_id"]
                        .as_str()
                        .unwrap_or("")
                        .to_string();
                    self.at(|t| {
                        t.scene = scene;
                        t.step = 0;
                    });
                    tools.narrate("A new place opens before you.", None).await?;
                }
                DmWake::TableTurn => self.table_turn(tools).await?,
                DmWake::Narrate => self.narrate(tools).await?,
                DmWake::CombatOver => self.combat_over(tools).await?,
                _ => {}
            }
            Ok(None)
        })
    }
}

/// What a scripted seat answers once its listed answers run out (TS `ScriptedSeat.pass`,
/// `ScriptedSeat.fight`), by name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeatPolicy {
    /// Ends every combat turn, waits out of combat, takes every reaction but one on an ally.
    #[default]
    Pass,
    /// Fights by rule, as the Milestone 3 trail driver does.
    Fight,
    /// A Hired Blade who moves the caravan (TS `caravanSeat`, AGT-80): out of a fight it lists
    /// the options, then moves the caravan on along the merchant's route whenever it may, and
    /// makes camp once a move was refused or none is offered. It fights by rule and passes every
    /// other prompt.
    Caravan,
    /// A human who lists the options once, levels up when offered, asks for `/options` at the
    /// first level-up choice, takes each recommended pick with Enter, then quits (TS `leveller`
    /// in `level-up-table.test.ts`).
    Leveller,
}

/// The fight policy's place in its turn plan.
#[derive(Default)]
struct Plan {
    step: u8,
    attacks: u8,
}

#[derive(Default)]
struct SeatBook {
    shown: Vec<TableEvent>,
    prompts: Vec<HumanPrompt>,
    choices: Vec<Choice>,
    plan: Plan,
    answers: VecDeque<PlayerIntent>,
    /// The caravan policy listed the options at its last explore prompt.
    listed: bool,
    /// What the caravan policy had been shown at its last pick.
    seen: usize,
    /// The leveller asked for `/options` at a level-up choice.
    relisted: bool,
    /// The leveller took a level-up pick.
    leveled: bool,
    /// Lines typed at road cards before the policy answers them.
    card_lines: VecDeque<String>,
    /// Lines typed at the road question before the policy answers it.
    road_lines: VecDeque<String>,
}

/// A human seat that answers from a list of intents in order, then by its policy (TS
/// `ScriptedSeat`). It keeps what the loop showed it, so a policy can pick by rule.
pub struct ScriptedSeat {
    /// The human's character.
    pub handle: Handle,
    allies: HashSet<Handle>,
    policy: SeatPolicy,
    book: Mutex<SeatBook>,
}

impl ScriptedSeat {
    /// A seat for `handle` that answers `answers` first, then by `policy`.
    pub fn new(
        handle: &str,
        answers: Vec<PlayerIntent>,
        policy: SeatPolicy,
        allies: &[Handle],
    ) -> Self {
        ScriptedSeat {
            handle: Handle(handle.into()),
            allies: allies.iter().cloned().collect(),
            policy,
            book: Mutex::new(SeatBook {
                answers: answers.into(),
                ..SeatBook::default()
            }),
        }
    }

    // DEPRECATED(AGT-164): replace: scripted words at a drawn scene's decision, where the vote
    // stays (0062); the card format goes (F11; decision 0124).
    /// Types `lines` at road card prompts, one a prompt, before its policy answers them; a line
    /// that is a bare number is that choice's number.
    #[must_use]
    pub fn with_card_lines(self, lines: Vec<String>) -> Self {
        self.book().card_lines = lines.into();
        self
    }

    /// Types `lines` at the road question (`HumanPrompt::Road`), one a prompt, before its policy
    /// answers it: a bare number is that line's number, `/options` the command.
    #[must_use]
    pub fn with_road_lines(self, lines: Vec<String>) -> Self {
        self.book().road_lines = lines.into();
        self
    }

    /// Everything it was shown, in order.
    pub fn shown(&self) -> Vec<TableEvent> {
        self.book().shown.clone()
    }

    /// Every prompt it was asked, in order.
    pub fn prompts(&self) -> Vec<HumanPrompt> {
        self.book().prompts.clone()
    }

    fn book(&self) -> std::sync::MutexGuard<'_, SeatBook> {
        self.book.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn option(number: u32) -> PlayerIntent {
        PlayerIntent::Option { number }
    }

    fn command(name: SeatCommand) -> PlayerIntent {
        PlayerIntent::Command { name }
    }

    fn text(text: impl Into<String>) -> PlayerIntent {
        PlayerIntent::Text {
            text: text.into(),
            suggestion: None,
        }
    }

    /// TS `ScriptedSeat.pass`.
    fn pass(&self, prompt: &HumanPrompt, book: &SeatBook) -> PlayerIntent {
        let last_preset = || {
            book.shown.iter().rev().find_map(|e| match e {
                TableEvent::Options { preset, .. } => Some(preset.unwrap_or(1)),
                _ => None,
            })
        };
        match prompt {
            HumanPrompt::CombatTurn {} | HumanPrompt::Pick {} => book
                .choices
                .iter()
                .find(|c| match &c.act {
                    Some(ChoiceAct::EndTurn {}) => true,
                    // A held character has nothing else to press.
                    Some(ChoiceAct::Submit { decision }) => decision.option_id == RESIST,
                    _ => false,
                })
                .map(|c| Self::option(c.number))
                .unwrap_or(Self::command(SeatCommand::Options)),
            HumanPrompt::Reaction {} => {
                let about = book.shown.iter().rev().find_map(|e| match e {
                    TableEvent::Reaction { summary, .. } => Some(reacting_to(summary)),
                    _ => None,
                });
                let ally = about.flatten().is_some_and(|a| self.allies.contains(&a));
                PlayerIntent::Reaction { take: !ally }
            }
            HumanPrompt::Surrender {} | HumanPrompt::LevelUp {} => Self::option(1),
            HumanPrompt::Road {} | HumanPrompt::Card { .. } => {
                Self::option(last_preset().unwrap_or(1))
            }
            _ => Self::text("I wait."),
        }
    }

    /// TS `ScriptedSeat.fight`.
    fn fight(&self, prompt: &HumanPrompt, book: &mut SeatBook) -> PlayerIntent {
        if matches!(prompt, HumanPrompt::Pick {}) {
            let foe = book.choices.iter().find(|c| hostile(c) || walks_to_foe(c));
            let number = foe.or(book.choices.first()).map_or(1, |c| c.number);
            return Self::option(number);
        }
        if !matches!(prompt, HumanPrompt::CombatTurn {}) {
            return self.pass(prompt, book);
        }
        let attack = book
            .choices
            .iter()
            .find(|c| harms(c) && hostile(c) && c.target.as_ref().is_some_and(|t| t.in_range))
            .map(|c| c.number);
        if let Some(attack) = attack.filter(|_| book.plan.attacks < 3) {
            book.plan.attacks += 1;
            return Self::option(attack);
        }
        let walk = book
            .choices
            .iter()
            .find(|c| walks_to_foe(c))
            .map(|c| c.number);
        let dash = book
            .choices
            .iter()
            .find(|c| {
                matches!(&c.act, Some(ChoiceAct::Submit { decision }) if decision.option_id == "dash")
            })
            .map(|c| c.number);
        match (book.plan.step, walk, dash) {
            (0, Some(walk), _) => {
                book.plan.step = 1;
                Self::option(walk)
            }
            (1, Some(_), Some(dash)) => {
                book.plan.step = 2;
                Self::option(dash)
            }
            (2, Some(walk), _) => {
                book.plan.step = 3;
                Self::option(walk)
            }
            _ => self.pass(prompt, book),
        }
    }
}

impl ScriptedSeat {
    /// TS `leveller`.
    fn leveller(&self, prompt: &HumanPrompt, book: &mut SeatBook) -> PlayerIntent {
        if matches!(prompt, HumanPrompt::LevelUp {}) {
            if !book.relisted {
                book.relisted = true;
                return Self::command(SeatCommand::Options);
            }
            book.leveled = true;
            return Self::option(1);
        }
        if !matches!(prompt, HumanPrompt::Explore {}) {
            return self.pass(prompt, book);
        }
        if book.leveled {
            return Self::command(SeatCommand::Quit);
        }
        if !book.listed {
            book.listed = true;
            return Self::command(SeatCommand::Options);
        }
        book.listed = false;
        match book
            .choices
            .iter()
            .find(|c| matches!(c.act, Some(ChoiceAct::LevelUp {})))
        {
            Some(up) => Self::option(up.number),
            None => Self::text("I wait."),
        }
    }

    /// TS `caravanSeat`. It picks a line by what the line does, so it plays in either language.
    fn caravan(&self, prompt: &HumanPrompt, book: &mut SeatBook) -> PlayerIntent {
        if !matches!(prompt, HumanPrompt::Explore {}) {
            return self.fight(prompt, book);
        }
        if !book.listed {
            book.listed = true;
            return Self::command(SeatCommand::Options);
        }
        book.listed = false;
        // A refused move since the last pick: the day's travel is spent, so the night comes.
        let refused_titles = [
            crate::words::Seat(nat20_seat_contract::Language::En).not_accepted(),
            crate::words::Seat(nat20_seat_contract::Language::Ru).not_accepted(),
        ];
        let refused = book.shown[book.seen.min(book.shown.len())..].iter().any(
            |e| matches!(e, TableEvent::Info { title, .. } if refused_titles.contains(&title.as_str())),
        );
        book.seen = book.shown.len();
        let move_on = if refused {
            None
        } else {
            book.choices.iter().find(|c| {
                matches!(&c.act, Some(ChoiceAct::Travel { pace, to: None })
                    if *pace == nat20_api_contract::Pace::Normal)
            })
        };
        let choice = move_on.or_else(|| {
            book.choices.iter().find(|c| {
                matches!(
                    &c.act,
                    Some(ChoiceAct::RestNight {
                        at: nat20_api_contract::Lodging::Camp
                    })
                )
            })
        });
        match choice {
            Some(c) => Self::option(c.number),
            None => Self::text("I keep watch."),
        }
    }
}

/// A line that walks to a foe, or opens a pick with one that does.
fn walks_to_foe(choice: &Choice) -> bool {
    let walks = matches!(
        choice.act,
        Some(ChoiceAct::Move { .. } | ChoiceAct::DashMove { .. })
    );
    (walks && hostile(choice)) || choice.next.iter().flatten().any(walks_to_foe)
}

/// A line whose target is hostile.
fn hostile(choice: &Choice) -> bool {
    choice
        .target
        .as_ref()
        .is_some_and(|t| t.side == nat20_api_contract::Side::Hostile)
}

/// A line that harms its target: not Help, not a potion.
fn harms(choice: &Choice) -> bool {
    matches!(&choice.act, Some(ChoiceAct::Submit { decision })
        if !decision.option_id.starts_with("help/") && !decision.option_id.starts_with("use/"))
}

impl Seat for ScriptedSeat {
    fn show(&self, event: TableEvent) -> BoxFuture<'_, ()> {
        let mut book = self.book();
        match &event {
            TableEvent::Options { choices, .. } => book.choices = choices.clone(),
            TableEvent::Status { text } if text.starts_with("Your turn") => {
                book.plan = Plan::default();
            }
            _ => {}
        }
        book.shown.push(event);
        Box::pin(async {})
    }

    fn ask(&self, prompt: HumanPrompt) -> BoxFuture<'_, PlayerIntent> {
        let mut book = self.book();
        book.prompts.push(prompt.clone());
        let typed = |book: &mut SeatBook| {
            let line = match prompt {
                HumanPrompt::Card { .. } => book.card_lines.pop_front()?,
                HumanPrompt::Road {} => book.road_lines.pop_front()?,
                _ => return None,
            };
            Some(match line.parse::<u32>() {
                Ok(number) if line.bytes().all(|b| b.is_ascii_digit()) => Self::option(number),
                _ if line == "/options" => Self::command(SeatCommand::Options),
                _ => Self::text(line),
            })
        };
        let answer = match book.answers.pop_front().or_else(|| typed(&mut book)) {
            Some(answer) => answer,
            None => match self.policy {
                SeatPolicy::Pass => self.pass(&prompt, &book),
                SeatPolicy::Fight => self.fight(&prompt, &mut book),
                SeatPolicy::Caravan => self.caravan(&prompt, &mut book),
                SeatPolicy::Leveller => self.leveller(&prompt, &mut book),
            },
        };
        Box::pin(async move { answer })
    }
}
