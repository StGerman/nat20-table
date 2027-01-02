//! The DM agent on the table's Responses loop (TS `agents/dm.ts`; M6 spec §3.2, §3.3, §3.6, §3.7).
//! It runs the table through the DM's tools: it narrates, maps the players' words to engine calls,
//! picks checks from the pack or the SRD ladder, moves the story along the skeleton's exits, and
//! remembers what it established in fiction. The engine decides every outcome (Rule 4). One session
//! per scene: the next one starts from the scene's state, its memory and its summaries, with the
//! same system prompt, so the prompt stays cached.

use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use nat20_api_contract::BestiaryEntry;
use nat20_seat_contract::{Language, NarratorVoice, PackAgent};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

use super::dm_prompt::dm_prompt;
use super::player::{
    SESSIONS_A_WAKE, close_session, decision, engine_failed, given, handle_prop, lock, refused,
    reply, run_tool, story_so_far, str_arg, strings, this_scene, wake_error,
};
use super::prompt::{PromptPiece, pack_tools};
use super::schema::{
    Prop, Shape, ToolDef, array, boolean, int, nonnegative_int, number, object, one_of,
    positive_int, string, tool,
};
use super::{BoxFuture, DmAgent, WakeError, WakeResult, dm_wake_kind, dm_wake_name};
use crate::agent_wire::{AgentSession, AgentWire, WakeRules};
use crate::briefing::{BriefingLine, data};
use crate::pack::adventure::GOODS_SINCE;
use crate::pack::read::PackText;
use crate::prompts::{PromptName, Prompts};
use crate::responses::{
    FunctionTool, ToolResult, ToolSet, ToolsFuture, TurnError, Written, so_far,
};
use crate::state::{RoadStep, ToolOutcome};
use crate::tools::{
    Bringing, DmTools, DriveStep, EndReason, FightTerms, OwnMoveSpec, SurrenderTerms, why_of,
};
use crate::transcript::DmWake;

/// A DM turn that runs longer falls back to the engine lines alone (spec §6).
pub const DM_TURN_TIMEOUT_MS: u64 = 12_000;
/// Opening a scene. A text scene's people are placed before it is told, so its opening takes two
/// model calls at the least, and one refused call more ran past 30 s in both scenes of the first
/// live run of The Yellow Flag (MAP-71): the scene then opened a wake late.
pub const DM_SCENE_OPEN_TIMEOUT_MS: u64 = 60_000;
/// The DM's wakes that may run longer: resolving the table's turn, the scene's
/// summary, suggesting cards, picking a road card, and playing a body that is not its owner's.
pub const DM_LONG_WAKE_TIMEOUT_MS: u64 = 30_000;
const DM_LONG_WAKES: [&str; 5] = ["table_turn", "summary", "suggest", "pick", "drive"];
/// A player's words on a card (AGT-99): a refused own move and its retry rewrite the narration.
const DM_CARD_WORDS_TIMEOUT_MS: u64 = 30_000;

/// The tool that tells the story, whose words the table shows while they are written.
const NARRATE: &str = "narrate";

/// What a `drive` call that leaves nothing to decide settles as: any other one goes on.
const DROVE: &str = "drove";

/// What a narration to the table settles as in a wake that may go on after one, unless it said
/// `more` is coming.
const TOLD: &str = "told";

/// The calls that end the Responses loop with no further one (AGT-149, AGT-137, AGT-213). One that
/// is not in [`DM_SETTLE_ON`] lets the rest of its response run first.
pub const DM_STOP_ON: [(&str, &str); 12] = [
    ("drive", DROVE),
    ("narrate", "narrate"),
    ("combat_over", "narrate"),
    ("road", "narrate"),
    ("pick", "narrate"),
    ("card", "narrate"),
    ("card_words", "own_move_or_answer"),
    ("table_turn", TOLD),
    ("table_turn", "ask_human"),
    ("table_turn", "load_scene"),
    ("table_turn", "end_adventure"),
    ("scene_open", TOLD),
];

/// The wakes a successful `narrate` ends for the loop (M10 S2, decision 0053).
pub const DM_SETTLE_ON: [(&str, &str); 9] = [
    ("drive", DROVE),
    ("narrate", "narrate"),
    ("combat_over", "narrate"),
    ("road", "narrate"),
    ("pick", "narrate"),
    ("card", "narrate"),
    ("card_words", "own_move_or_answer"),
    ("table_turn", TOLD),
    ("scene_open", TOLD),
];

/// What a successful call counts as in `wake`: its own name, or [`TOLD`] for the narration that
/// ends a wake where others may go on.
fn counts_as<'a>(wake: DmWake, name: &'a str, args: &Value) -> &'a str {
    let goes_on = matches!(wake, DmWake::TableTurn | DmWake::SceneOpen);
    let last = text(args, "audience") == "table" && args["more"] != true;
    if name == NARRATE && goes_on && last {
        TOLD
    } else {
        name
    }
}

/// Each skill's own ability (SRD 5.2.1, Skills), so the DM names only the skill.
const SKILL_ABILITY: [(&str, &str); 18] = [
    ("acrobatics", "dexterity"),
    ("animal_handling", "wisdom"),
    ("arcana", "intelligence"),
    ("athletics", "strength"),
    ("deception", "charisma"),
    ("history", "intelligence"),
    ("insight", "wisdom"),
    ("intimidation", "charisma"),
    ("investigation", "intelligence"),
    ("medicine", "wisdom"),
    ("nature", "intelligence"),
    ("perception", "wisdom"),
    ("performance", "charisma"),
    ("persuasion", "charisma"),
    ("religion", "intelligence"),
    ("sleight_of_hand", "dexterity"),
    ("stealth", "dexterity"),
    ("survival", "wisdom"),
];

fn skills() -> Vec<&'static str> {
    SKILL_ABILITY.iter().map(|(s, _)| *s).collect()
}

fn ability_of(skill: &str) -> &'static str {
    SKILL_ABILITY
        .iter()
        .find(|(s, _)| *s == skill)
        .map_or("", |(_, a)| a)
}

/// The SRD DC ladder (SRD 5.2.1, Difficulty Class).
const LADDER: [i64; 6] = [5, 10, 15, 20, 25, 30];

pub(super) fn ladder() -> String {
    LADDER.map(|n| n.to_string()).join(", ")
}

/// A voice's name as the craft's headings spell it.
pub fn voice_name(voice: NarratorVoice) -> &'static str {
    match voice {
        NarratorVoice::Plain => "Plain",
        NarratorVoice::Fireside => "Fireside",
        NarratorVoice::Appetite => "Appetite",
        NarratorVoice::Defence => "Defence",
        NarratorVoice::Dare => "Dare",
    }
}

/// The voice's own section of the craft's `voice` part (`## Appetite, the voice of the body` to the
/// next heading); empty when the part has none.
fn voice_section(craft: &str, voice: NarratorVoice) -> String {
    let heading = format!("## {}, ", voice_name(voice));
    let Some(start) = craft.find(&heading) else {
        return String::new();
    };
    let rest = &craft[start..];
    let end = rest[heading.len()..]
        .find("\n## ")
        .map_or(rest.len(), |i| i + heading.len());
    rest[..end].trim().to_string()
}

/// What the DM is told when the player's chosen voice is not the one its session last heard of. It
/// rides on a wake and not in the system prompt, so a change in mid-game keeps the session and its
/// cache, and the prompt is one for the whole run. It carries the voice's whole section of the
/// craft: a name alone was not enough to change the telling (Stas's Appetite run of 2026-12-17
/// read as Plain).
fn voice_line(voice: NarratorVoice, section: String) -> BriefingLine {
    match voice {
        NarratorVoice::Plain => BriefingLine::VoicePlain { section },
        _ => BriefingLine::VoiceChosen {
            name: voice_name(voice).into(),
            section,
        },
    }
}

/// Whether any of the pack's scenes lists its written endings (API-79): a text scene in its
/// header, any other in its file (MAP-94).
pub(super) fn has_endings(pack: &PackText) -> bool {
    let written = |s: &crate::pack::text_scene::TextScene| !s.header.endings.is_empty();
    pack.file_endings || pack.text_scenes.values().any(written)
}

fn coins() -> Prop {
    let count = || nonnegative_int().optional();
    object(vec![
        ("cp", count()),
        ("sp", count()),
        ("ep", count()),
        ("gp", count()),
        ("pp", count()),
    ])
    .describe("Coins by kind: cp, sp, ep, gp, pp.")
}

/// A fight's terms as the DM reads them from a text scene (MAP-45, design §3.4).
fn fight_terms() -> Vec<(&'static str, Prop)> {
    vec![
        (
            "surprised",
            one_of(&["party", "foes"]).optional().describe("The side caught unready: it rolls Initiative with Disadvantage. Only when a check the engine rolled says so (a flag in get_state, a successful check), never on your own judgement."),
        ),
        (
            "surrender",
            object(vec![
                ("creatures", array(string()).describe("The handles of those who may give up, each one in the fight.")),
                ("standing_at_most", positive_int().optional().describe("They give up once at most this many of them still stand.")),
                ("hp_fraction_at_most", number().optional().describe("They give up once their Hit Points together are at most this share, above 0 and below 1.")),
                ("leader_down", string().optional().describe("They give up once this one of them, by handle, is down.")),
            ])
            .optional()
            .describe("Who may give up and when, as the scene's text says. Without it nobody surrenders in this fight."),
        ),
        (
            "flee",
            boolean().optional().describe("Whether the foes may run, as the scene's text says. Never in a scene whose header has on_end."),
        ),
    ]
}

/// What the DM's tool list depends on.
struct ToolsFor<'a> {
    human: Option<&'a str>,
    text_scenes: bool,
    endings: bool,
    goods: bool,
    living_world: bool,
    /// Whether the pack is seated by role: its Narrator introduces each joiner (rule S6 of
    /// `docs/design/prologue-party-and-handoff-design.md`).
    company: bool,
}

/// The DM's tools of spec §3.2 (TS `defineTools`), in TS's order, with the ones this table has no
/// use for left out.
fn defs(f: &ToolsFor<'_>) -> Vec<ToolDef> {
    let human = f.human.unwrap_or("undefined");
    let mut list = scene_tools(f.human, human);
    list.extend(creature_tools(f.text_scenes));
    if f.endings {
        list.push(end_scene_tool());
    }
    list.extend(road_card_tools());
    list.extend(goods_tools());
    list.extend(body_tools());
    if f.goods {
        list.push(steal_tool());
    }
    list.extend(party_tools(f.human));
    list.extend(own_turn_tools(human));
    list.push(drive_tool());
    list.extend(telling_tools(human));
    // With no human at the table, nothing is the human's to take, ask or answer (M7 spec §4.2).
    let human_only = [
        "offer_surrender",
        "legal_actions",
        "submit",
        "spare",
        "end_turn",
        "ask_human",
        "companion_leaves",
        "companion_returns",
    ];
    // On the road the journey loads the scenes and the contract or the days end the run (AGT-80).
    let scenes_only: &[&str] = if f.living_world {
        &[
            "load_scene",
            "carry_scene",
            "end_adventure",
            "companion_leaves",
            "companion_returns",
        ]
    } else {
        &[
            "propose_road",
            "pass_time",
            "pick_card",
            "own_move_or_answer",
        ]
    };
    // A pack seated by role has its joiners introduced at every table, an all-AI one too.
    let introduces = |name: &str| f.company && name == "companion_returns";
    list.retain(|t| {
        (f.human.is_some() || !human_only.contains(&t.name) || introduces(t.name))
            && !scenes_only.contains(&t.name)
    });
    list
}

/// The scene and its encounters.
fn scene_tools(seated: Option<&str>, human: &str) -> Vec<ToolDef> {
    vec![
        tool(
            "get_state",
            "Everything in the scene now, as only you see it: creatures with Hit Points, AC, state and position, places, checks, encounters, spawns, flags.",
            Shape::empty(),
        ),
        tool(
            "get_sheet",
            "A creature's character sheet or stat block. A thing's `called` is its name at the player's table and `line` what the player reads under it: name it so, and keep to what the line says.",
            Shape::new(vec![("actor", handle_prop())]),
        ),
        tool(
            "load_scene",
            "Load the scene the party goes to, any of the skeleton's, and carry the party into it with whoever comes along. One they have been in stands as they left it.",
            Shape::new(vec![
                ("scene_id", string()),
                (
                    "party",
                    array(handle_prop()).describe(
                        "Who goes along: the party, and whoever goes with them (a captive, somebody they freed).",
                    ),
                ),
                (
                    "released",
                    array(handle_prop()).optional().describe(
                        "Captives the party lets go: they leave. Any other captive stays behind, tied or not.",
                    ),
                ),
            ]),
        ),
        tool(
            "carry_scene",
            "The party passed a scene by, and what matters in it can come to them where they are: play it here, in this scene. Its checks and its endings work here from then on, its people and things come as you bring them, and it counts as played. Once for a scene, and never one the party has been in.",
            Shape::new(vec![("scene_id", string().describe("The scene passed by."))]),
        ),
        tool(
            "start_combat",
            "Start one of the scene's encounters. The engine rolls Initiative and plays the monsters.",
            Shape::new(vec![("encounter_id", string())]),
        ),
        tool(
            "end_combat",
            match seated {
                Some(h) => format!("End the running fight for everybody: fled, scenario, or truce. A truce with the reason (roll_id or wanted) is a deal both sides struck and may come at any time: the table asks {h} about one they didn't ask for. Without a reason it takes get_state showing one available. Surrender only after {h} accepted your offer in words, or when {h} is down."),
                None => "End the running fight for everybody: fled, scenario, truce, or surrender while get_state shows one available. A truce with the reason (roll_id or wanted) is a deal both sides struck and may come at any time; without one it takes get_state showing it available.".into(),
            },
            Shape::new(
                std::iter::once(("reason", one_of(&["surrender", "fled", "scenario", "truce"])))
                    .chain(why_props(seated))
                    .collect(),
            ),
        ),
        tool(
            "stand_down",
            "Some foes stop while the rest fight on. yield: they give up now and are captives. run: each makes off on its next turn, takes the blows it gives an opening for, and is gone if it gets clear. Say why, one way: roll_id or wanted.",
            Shape::new(
                [
                    ("handles", array(handle_prop()).describe("The foes who stop, on their feet in this fight.")),
                    ("how", one_of(&["yield", "run"])),
                ]
                .into_iter()
                .chain(why_props(seated))
                .collect(),
            ),
        ),
        tool(
            "offer_surrender",
            format!("Offer {human} the surrender of the creatures get_state lists as surrendering, only while the engine shows one available. The table asks the human at once; nothing happens before the answer."),
            Shape::new(vec![(
                "handles",
                array(handle_prop()).describe("The creatures that give up, as you narrated them."),
            )]),
        ),
        tool(
            "spawn",
            "Bring in one of the scene's spawns.",
            Shape::new(vec![("spawn_id", string())]),
        ),
    ]
}

/// Why foes stop fighting and, with a human at the table, whether they asked for it.
fn why_props(seated: Option<&str>) -> Vec<(&'static str, Prop)> {
    let mut props = vec![
        ("roll_id", string().optional().describe("Why: the id of the check that moved them, such as r12.")),
        ("wanted", string().optional().describe("Why, when they were willing without a roll: what they wanted and what they got, in a few words. Nobody at the table hears it.")),
    ];
    props.extend(seated.map(|human| {
        let asked = format!("true when {human} asked for exactly this, or the offer was theirs. Otherwise the table asks them, except about foes that run.");
        ("asked", boolean().optional().describe(&asked))
    }));
    props
}

/// Creatures and fights the scene doesn't hold, for an adventure that lists creatures for them.
fn creature_tools(text_scenes: bool) -> Vec<ToolDef> {
    let person = if text_scenes {
        "The person this creature is, by id: one of the scene's `here`, one of `later` when they come in as themselves, somebody of another scene whom the story brings here, or somebody you made up before. A person stands under their own id: it is the creature's handle from then on, whatever handle you give."
    } else {
        "The person this creature is, by id: one of the adventure's people whom the story brings here, or somebody you made up before. A person stands under their own id: it is the creature's handle from then on, whatever handle you give."
    };
    let new_person = || {
        array(string()).optional().describe("Only for somebody you make up now: every form of their name as you will write it, each with a capital letter, the one the table calls them by first (Jory Pell, Jory; in Russian every case: Марта, Марты, Марте, Марту, Мартой). They are a person of the story from then on: their wounds and their death stay, and the player's page of people has them once you say the name.")
    };
    let place = vec![
        ("entry", string().describe("An entry of the adventure's own list, or a creature of the bestiary by its id.")),
        ("handle", string().describe("A new handle: the kind and a number, in letters, digits and _, such as bandit_1.")),
        ("place", string().optional().describe("A place in the scene (anchor id).")),
        ("beside", handle_prop().optional().describe("A creature to stand beside.")),
        ("name", string().optional().describe("What the table calls it, in the language you narrate in (such as «Пиклер»); without it, the entry's name. With new_person: who they are in a word or two («возница»), for the player's page of people.")),
        ("side", one_of(&["hostile", "neutral"]).optional().describe("For a creature of the bestiary: hostile unless you say neutral; a person is neutral unless you say hostile. The adventure's own entries have theirs.")),
        ("person", string().optional().describe(person)),
        ("new_person", new_person()),
    ];
    let mut fight = vec![(
        "participants",
        array(handle_prop()).describe("Every creature in the fight."),
    )];
    if text_scenes {
        fight.extend(fight_terms());
    }
    let becomes = if text_scenes {
        "A creature here turns out to be a person. With person, one of the people a text scene's header lists under `later` (the goblin that yields is Snitt from then on); somebody of `later` who walks in as themselves is placed with place_creature's person instead. With new_person, somebody you make up (the guard tells his name). Say it once; the table calls the creature by that name from then on."
    } else {
        "A creature here turns out to be somebody. With person, one of the adventure's own people the scene's text keeps among its creatures (the goblin that gives up is Snitt); with new_person, somebody you make up (the guard tells his name). Say it once; the table calls the creature by that name from then on."
    };
    vec![
        tool(
            "place_creature",
            "Bring in a creature or a person the scene doesn't hold, when the story needs one (a wolf drawn by blood, a carter on the road). Give the entry, a new handle such as bandit_1, and a place or a creature to stand beside. In a fight it joins with its own initiative. The engine refuses a creature of the bestiary this party couldn't face and says what still fits.",
            Shape::new(place),
        ),
        tool(
            "start_fight",
            format!(
                "Start a fight the scene's encounters don't hold, among creatures present: someone of the party and someone against them, every one standing. A neutral creature you name turns hostile and stays so: the fight is the attack on it, or its attack on the party. The engine rolls Initiative and plays the monsters. {} ends when one side is down, or sooner by your stand_down and end_combat.",
                if text_scenes {
                    "Without terms it"
                } else {
                    "It"
                }
            ),
            Shape::new(fight),
        ),
        tool(
            "becomes",
            becomes,
            Shape::new(vec![
                ("handle", handle_prop().describe("The creature.")),
                (
                    "person",
                    string().optional().describe(if text_scenes {
                        "The person's id, from the header's `later`."
                    } else {
                        "The person's id, as the scene's text gives it."
                    }),
                ),
                ("new_person", new_person()),
            ]),
        ),
    ]
}

/// The road's cards, and time passing.
fn road_card_tools() -> Vec<ToolDef> {
    let ladder = ladder();
    let skills = skills();
    vec![
        tool(
            "pick_card",
            "A draw offered two or three road cards: put one on the table, by its id, with one line of why. The others stay in the deck for later. The table hears only the card you pick.",
            Shape::new(vec![
                ("card", string().describe("The offered card's id.")),
                ("reason", string().describe("One line: why this card now.")),
            ]),
        ),
        tool(
            "own_move_or_answer",
            "Answer a player's own words on the road card waiting (\"A player's words on the road card\"). With move, their words become an own move on the card: the check they call for (a skill and a DC from the ladder), the card's choice a success brings and, only when another choice plainly is what a failure brings, that choice; with no failure, a failed roll runs no choice and the card is decided on a written choice, by the words left or by the seats asked again. The seats then vote on it as on any choice. Without move, only your narration answers them, and the card waits. Narration answers the words, the attempt only, never how it turns out.",
            Shape::new(vec![
                ("narration", string().describe("One to three sentences: what the people in the scene say or do at the words.")),
                (
                    "move",
                    object(vec![
                        ("skill", one_of(&skills)),
                        ("dc", int().describe(&format!("From the ladder: {ladder}."))),
                        ("success", string().describe("The card's choice id a success brings.")),
                        ("failure", string().nullish().describe("The card's choice id a failure brings, only when one plainly is: never one that breaks a custom or is a deliberate act the words did not ask for. Leave it out when none fits.")),
                    ])
                    .optional(),
                ),
            ]),
        ),
        tool(
            "pass_time",
            "Out of combat, let time pass where the party is (a meal, a long talk, a search, a wait): short_while is half an hour, hour an hour, watch until the next part of the day begins. Never past midnight: the night is the players' call.",
            Shape::new(vec![("span", one_of(&["short_while", "hour", "watch"]).describe("How long."))]),
        ),
    ]
}

/// What the characters carry, wear and lay down.
fn goods_tools() -> Vec<ToolDef> {
    vec![
        tool(
            "give",
            "Out of combat, one character hands another within 5 feet some coin or one item they carry (worn or wielded gear stays). Give coins or an item.",
            Shape::new(vec![
                ("actor", handle_prop().describe("Who gives.")),
                ("to", handle_prop().describe("Who receives.")),
                ("coins", coins().optional()),
                ("item", string().optional().describe("An item id as on the sheet, such as potion_of_healing.")),
            ]),
        ),
        tool(
            "drop",
            "A creature puts down one item it carries or a weapon it wields, and it lies on the ground at its feet: a goblin that yields throws down its blade. Worn armor and shields don't drop. Takes no action, in a fight or out of one. The human's character drops something only when their player says so. The item then lies under a handle the state's ground_items shows, for anyone to pick up.",
            Shape::new(vec![
                ("actor", handle_prop().describe("Who drops it.")),
                ("item", string().describe("An item id as on the sheet, such as scimitar.")),
            ]),
        ),
        tool(
            "equip",
            "A character puts on a thing they carry, or takes it in hand: a found cloak, sword or shield. The engine picks the slot and puts what was there in the pack. In a fight only on that character's own turn: a weapon or a small worn thing takes the turn's one free object interaction, a shield takes the whole action (tell the player so before you call it), and armor can't be changed. When the free interaction is gone (they picked the sword up this turn), one weapon can still be drawn as part of an attack; drawn before the attack, it leaves them only that attack for their action, so call it when they mean to strike. The human's character changes gear only when their player says so.",
            Shape::new(vec![
                ("actor", handle_prop().describe("Who puts it on or takes it in hand.")),
                ("item", string().describe("An item id as on the sheet, such as shield. It must be in their pack: pick it up or have it given first.")),
            ]),
        ),
        tool(
            "unequip",
            "A character takes off a thing they wear or stows a weapon or shield they hold, and it goes into their pack; then they can also give it away. In a fight it costs what equip costs. The human's character changes gear only when their player says so.",
            Shape::new(vec![
                ("actor", handle_prop().describe("Who takes it off or stows it.")),
                ("item", string().describe("An item id as on the sheet, such as shield.")),
            ]),
        ),
        tool(
            "attune",
            "A character means to make a magic thing their own: on the sheet it says \"needs attunement\", and its magic doesn't work for them yet. Call it out of a fight once they say so; it happens at the end of their next Short Rest, one thing per rest, three things at most, so they need a short_rest after it. With end, they let a thing go at that rest instead and keep it in the pack. At the table say that the thing will serve them or stops serving them, never the word attunement. The human's character does this only when their player says so.",
            Shape::new(vec![
                ("actor", handle_prop().describe("Whose thing it is.")),
                ("item", string().describe("An item id as on the sheet, such as cloak_of_protection. They must carry or wear it.")),
                ("end", boolean().optional().describe("true to let the thing go instead.")),
            ]),
        ),
        tool(
            "place_item",
            "Lay an item at one of the scene's anchors when it lies there (a rope coiled on a post), so the characters can pick it up. What the scene's text puts there comes first, and what its header lists under `finds` lies there for certain: lay each of those the moment somebody opens, lifts or uncovers what holds it, and never sooner, because everybody sees a thing once it is laid. The rest is advice, not a limit: a plain thing that belongs in the place may lie there too, and a magic one of your own only seldom, when the story has earned it.",
            Shape::new(vec![
                ("item", string().describe("An item id, such as rope.")),
                ("handle", string().describe("A new plain name for it in this scene, such as rope.")),
                ("at", string().describe("The anchor's id.")),
            ]),
        ),
        tool(
            "lay_mark",
            "Put a told illusion (Minor Illusion, Silent Image) where it is heard or seen, right after it is cast and before you tell it: the table's map shows it there, and creatures can go to it. It stays until its spell ends or is cast again. In the story and in its name it is what it pretends to be, whoever cast it.",
            Shape::new(vec![
                ("by", handle_prop().describe("Whose spell it is.")),
                ("spell", string().optional().describe("The spell's name as the reminder has it, only when they hold up two that need a place.")),
                ("mark", string().describe("A new plain name for it in this scene, such as hare_squeal.")),
                ("name", string().describe("What is heard or seen there, in the table's language, such as \"a hare's squeal\": a few words everyone reads on the map, never that it is an illusion.")),
                ("kind", one_of(&["sound", "image"])),
                ("near", string().describe("Where: an anchor's id or a creature's handle.")),
                ("toward", string().optional().describe("With ft: another anchor or creature, when it lies some feet from near toward it.")),
                ("ft", positive_int().optional().describe("How many feet from near toward it.")),
            ]),
        ),
        tool(
            "notice_mark",
            "Out of combat: say who notices a mark now, the whole list each time, so leave out whoever lost interest or saw through it. The map turns each of them to it. It rolls nothing: whether a trick fools somebody who could doubt it is a check first. Whoever goes to look is in go too, and is there when it answers: no move for them.",
            Shape::new(vec![
                ("mark", string().describe("The mark's name.")),
                ("noticed", array(handle_prop())),
                ("go", array(handle_prop()).optional().describe("Who of them goes to it now.")),
            ]),
        ),
        tool(
            "pick_up",
            "Out of combat, a character walks up to an item lying on the ground and picks it up, by its handle in the state's ground_items. It goes into their pack. The human's character picks something up only when their player says so.",
            Shape::new(vec![
                ("actor", handle_prop().describe("Who picks it up.")),
                ("item", string().describe("The item's handle on the ground, such as scimitar_1.")),
            ]),
        ),
    ]
}

/// Taking what somebody else has while they have it.
fn steal_tool() -> ToolDef {
    tool(
        "steal",
        "Out of combat, a character tries to take coin or an item from a creature within 5 feet unseen. The engine rolls Sleight of Hand against the target's passive Perception. A theft that goes unseen is told to the thief alone.",
        Shape::new(vec![
            ("actor", handle_prop().describe("The thief.")),
            ("target", handle_prop().describe("Who is robbed.")),
            ("coins", coins().optional()),
            (
                "item",
                string().optional().describe("An item id as on the sheet."),
            ),
        ]),
    )
}

/// What the party does with the fallen and with a captive.
fn body_tools() -> Vec<ToolDef> {
    vec![
        tool(
            "search",
            "Out of combat, a character searches the fallen, the knocked out or the surrendered: all of them in one call when they search everyone. They walk up by themselves, so no move for it. The engine names to the whole table every coin and thing in each pack, and moves nothing. What it doesn't name isn't there.",
            Shape::new(vec![
                ("actor", handle_prop().describe("Who searches.")),
                (
                    "from",
                    array(handle_prop()).describe("Whom they search, each of them."),
                ),
            ]),
        ),
        tool(
            "loot",
            "Out of combat, a character takes from a fallen, knocked out or surrendered creature, walking up to it: the coins or the one item you name, or everything in its pack when you name neither.",
            Shape::new(vec![
                ("actor", handle_prop().describe("Who takes.")),
                ("from", handle_prop().describe("Whom they take it from.")),
                ("coins", coins().optional()),
                (
                    "item",
                    string()
                        .optional()
                        .describe("An item id, as search named it."),
                ),
            ]),
        ),
        tool(
            "break_free",
            "Out of combat, a captive who is tied up gets loose. They try it themselves, when the story gives them a moment for it: the engine rolls and everyone sees how it went. Or somebody who is not one of the characters cuts or unties the knot: no roll. Everyone stays tied until this or a character's own untie option.",
            Shape::new(vec![
                ("actor", handle_prop().describe("The captive.")),
                (
                    "how",
                    one_of(&["slip", "burst", "untied"]).describe(
                        "slip out of it by nimbleness, burst it by strength, or untied by someone else.",
                    ),
                ),
                (
                    "by",
                    handle_prop()
                        .optional()
                        .describe("With untied: who does it, not one of the characters."),
                ),
            ]),
        ),
    ]
}

/// What the party does outside its own turns: checks, help, a rest, a walk.
fn party_tools(seated: Option<&str>) -> Vec<ToolDef> {
    let ladder = ladder();
    let skills = skills();
    vec![
        tool(
            "request_check",
            "Ask a character for an ability check: one of the scene's checks by its id, a skill with a DC from the ladder, or words meant to move one creature (influence), whose DC the engine sets. The engine rolls and decides. In a fight it is the actor's action, on their own turn.",
            Shape::new(vec![
                ("actor", handle_prop().describe("The character who tries.")),
                ("check_id", string().optional().describe("A scene check's id.")),
                ("skill", one_of(&skills).optional()),
                ("dc", int().optional().describe(&format!("For a ladder check: {ladder}."))),
                ("influence", handle_prop().optional().describe("For words meant to move a creature, a foe in a fight too: whom they are to move. Give the skill (deception, intimidation, persuasion, performance or animal_handling) and no dc.")),
                ("much_to_lose", boolean().optional().describe("With influence: true when giving in would cost that creature much, as it would a leader.")),
                ("because_roll", string().optional().describe("Advantage for a reason: the id of a check that succeeded in this scene and helps this one, such as r12 for the lie they believed. Each serves once.")),
                ("because_down", handle_prop().optional().describe("Advantage for a reason, with influence: one of that creature's own side who is down, tied or has given up.")),
                ("because_outnumbered", boolean().optional().describe("Advantage for a reason, with influence: true when the party on its feet is at least twice that creature's side.")),
                ("tool", string().optional().describe("The item id of the tool they use, as on the sheet, such as thieves_tools for a lock; they must carry it. The engine adds what their training with it gives. Leave it out for a check with bare hands, and for a saving throw.")),
            ]),
        ),
        tool(
            "help",
            "One character helps another: with a check (ally and skill), or by stabilizing a creature at 0 Hit Points (stabilize).",
            Shape::new(vec![
                ("actor", handle_prop().describe("The helper.")),
                ("ally", handle_prop().optional()),
                ("skill", one_of(&skills).optional()),
                ("stabilize", handle_prop().optional()),
            ]),
        ),
        tool(
            "short_rest",
            match seated {
                Some(h) => format!("A Short Rest for these characters; each may spend Hit Point Dice. It takes an hour and moves the clock itself: no pass_time for it. Never ask about the dice: if {h} is hurt, ask in the story whether they take a breather and bind their wounds; on a yes, spend the dice each hurt character needs, no more than they have."),
                None => "A Short Rest for these characters; each may spend Hit Point Dice. It takes an hour and moves the clock itself: no pass_time for it. Spend the dice each hurt character needs, no more than they have.".into(),
            },
            Shape::new(vec![
                ("participants", array(handle_prop())),
                (
                    "hit_dice",
                    array(object(vec![("handle", handle_prop()), ("count", positive_int())])).optional(),
                ),
            ]),
        ),
        tool(
            "move",
            match seated {
                Some(h) => format!("Out of combat: move any creature to a place (anchor id), next to a creature or to a mark (what a told illusion put somewhere); when several go, one move each, all in one response. In a fight: only {h}, on {h}'s turn, as far as {h}'s movement goes; the answer says if they stopped short."),
                None => "Out of combat: move any creature to a place (anchor id), next to a creature or to a mark (what a told illusion put somewhere); when several go, one move each, all in one response. In a fight the characters move themselves.".into(),
            },
            Shape::new(vec![
                ("actor", handle_prop()),
                ("place", string().optional()),
                ("creature", handle_prop().optional()),
                ("mark", string().optional()),
            ]),
        ),
    ]
}

/// The DM's way to close a scene on one of its written endings (API-79, MAP-71).
fn end_scene_tool() -> ToolDef {
    tool(
        "end_scene",
        "Out of combat: the party settled this scene in one of the ways out its text lists. The engine writes what the world remembers and gives the story's experience, once. The scene stays loaded: narrate its close, then load the next one.",
        Shape::new(vec![(
            "ending",
            string().describe("The id of the ending that happened, from the scene's text."),
        )]),
    )
}

/// The human's own options, the road under the party and an AI player's turn to act.
fn own_turn_tools(human: &str) -> Vec<ToolDef> {
    vec![
        tool(
            "legal_actions",
            format!("{human}'s options now: any time out of combat, on {human}'s turn in a fight."),
            Shape::empty(),
        ),
        tool(
            "submit",
            format!(
                "Take one of {human}'s options for the human, from what they said. Targets by handle; a variant when the option lists them; an aim for an area or an option that goes to a free space (aim_place \"away\" when it lists away)."
            ),
            Shape::new(vec![
                ("option_id", string()),
                ("targets", array(handle_prop()).optional()),
                ("variant", string().optional()),
                ("aim_creature", handle_prop().optional()),
                ("aim_place", string().optional()),
                ("spare", boolean().optional().describe("true when their words mean to leave the target of this attack alive, as spare keeps it.")),
            ]),
        ),
        tool(
            "spare",
            format!("{human}'s player said they mean to leave a foe alive (\"I stop her\", \"I don't want to kill him\", \"take him alive\"), with a strike or before it. The table keeps it until the fight is over: a melee blow of {human}'s that would kill knocks the foe out instead. Call it with alive false when they change their mind. Only from their words, never your idea."),
            Shape::new(vec![
                ("foe", handle_prop()),
                ("alive", boolean().optional().describe("false when they no longer mean to spare it.")),
            ]),
        ),
        tool(
            "end_turn",
            format!("End {human}'s turn in a fight."),
            Shape::empty(),
        ),
        tool(
            "propose_road",
            "Out of combat on the road: the party said in the story that they move on (\"let's go\", \"we take the road\") or settle down for the night (make camp, go to sleep, take rooms). The table asks whoever drives the caravan at once, with the matching lines and Enter on the first; you never move the caravan or end the day yourself.",
            Shape::new(vec![(
                "step",
                one_of(&["move_on", "camp", "inn"])
                    .describe("move_on: the caravan leaves; camp or inn: the day ends there."),
            )]),
        ),
        tool(
            "grant_action",
            "Out of combat: let an AI player take one of its own options now, such as a spell or a potion it declared.",
            Shape::new(vec![("actor", handle_prop())]),
        ),
    ]
}

/// The Narrator's hand on a body that is not its owner's (AGT-199, decision 0157).
fn drive_tool() -> ToolDef {
    tool(
        "drive",
        "Only when you are woken because a turn is not its character's own: the next thing the body does. Give one option from the list, or a walk, and end_turn when nothing more follows; end_turn alone leaves the body standing.",
        Shape::new(vec![
            ("option_id", string().optional()),
            ("targets", array(handle_prop()).optional()),
            ("variant", string().optional()),
            ("aim_creature", handle_prop().optional()),
            ("aim_place", string().optional()),
            ("walk_to_creature", handle_prop().optional()),
            ("walk_to_place", string().optional()),
            (
                "let_go",
                one_of(&["completed", "released"])
                    .optional()
                    .describe("The hold is over for good. completed: the body has done what it was told; released: whoever held it left it."),
            ),
            ("end_turn", boolean().optional()),
        ]),
    )
}

/// What the table hears, and what the DM keeps.
fn telling_tools(human: &str) -> Vec<ToolDef> {
    vec![
        tool(
            "narrate",
            "Say this to the table, or to one character only. Give `audience` first: \"table\" for everyone, or one character's handle. Fiction only: the guard refuses a number for Hit Points, Armor Class, a DC or a bonus, and ids.",
            // The body's keys go out sorted (N08) and a model writes its arguments in the schema's
            // order: a line can be read while it is written only when its audience sorts first.
            Shape::new(vec![
                ("audience", string().describe("\"table\" for everyone, or one character's handle for that character only.")),
                ("text", string()),
                ("to_remember", string().optional().describe("A fact this narration establishes in fiction, kept for the rest of the adventure, as remember keeps it. Leave it out when there is none.")),
                ("more", boolean().optional().describe("true only when another call of yours must still follow this narration: the next scene's load, a fight's start, a question. Leave it out otherwise: a narration to the table without it can end your wake.")),
            ]),
        ),
        tool(
            "ask_human",
            format!("Ask the human playing {human} a question; their next words answer it."),
            Shape::new(vec![("question", string())]),
        ),
        tool(
            "remember",
            "Keep a fact you established in fiction for the rest of the adventure. Fiction only: no Hit Points, Armor Class or DCs. With a narration, give the fact in narrate's to_remember instead: a call of its own makes the table wait. Without one, call it before the answer that ends your wake: after that call you are not asked again. When you answer a player's words with own_move_or_answer, never keep how the attempt turned out: the roll and the card record that.",
            Shape::new(vec![("fact", string())]),
        ),
        tool(
            "end_adventure",
            "The closing narration, then the run ends for good. finished: after the last scene, when the whole party is down, or in an earlier scene once the human has nothing left they want here, which the table has you ask them first. turned_down: the human turned the adventure down and told you they leave it there.",
            Shape::new(vec![
                ("text", string()),
                ("reason", one_of(&["finished", "turned_down"])),
            ]),
        ),
        tool(
            "companion_leaves",
            "Out of combat: an AI player said its character goes its own way, without the human's character. Move it to the way out first. The table keeps where it went, and its player hears nothing and does nothing until companion_returns. Only by that player's own word, never your idea.",
            Shape::new(vec![
                ("actor", handle_prop()),
                ("place", string().describe("Where it goes, in the story's words.")),
                ("doing", string().describe("What it means to do there, as its player said.")),
            ]),
        ),
        tool(
            "companion_returns",
            "A character that went its own way is with the company again, or one the table brought into the scene and nobody has met yet is introduced. Call it before you narrate the meeting. A scene that loads or a fight it stands in brings it in by itself.",
            Shape::new(vec![("actor", handle_prop())]),
        ),
    ]
}

/// The goods a give or steal names: coins or one item, never both (TS `goods`).
fn goods(args: &Value) -> Option<Value> {
    let coins = args.get("coins").filter(|c| c.is_object());
    let item = given(args, "item");
    if coins.is_some() == item.is_some() {
        return None;
    }
    if let Some(item) = item {
        return Some(json!({"kind": "item", "item": item}));
    }
    let c = coins?;
    let mut out = Map::new();
    for kind in ["cp", "sp", "ep", "gp", "pp"] {
        if let Some(n) = c.get(kind).filter(|n| n.as_f64().is_some_and(|f| f != 0.0)) {
            out.insert(kind.into(), n.clone());
        }
    }
    Some(json!({"kind": "coins", "coins": out}))
}

/// What a tool of the DM answers.
type Outcome = Result<ToolOutcome, String>;

/// A text argument, empty when it was left out.
fn text<'a>(a: &'a Value, key: &str) -> &'a str {
    str_arg(a, key).unwrap_or("")
}

/// Brings in a creature, or somebody made up.
async fn place_creature(t: &DmTools, a: &Value) -> Outcome {
    let (place, beside) = (given(a, "place"), given(a, "beside"));
    if place.is_some() == beside.is_some() {
        return Ok(refused("give either a place or a creature to stand beside"));
    }
    t.place_creature(Bringing {
        entry: text(a, "entry"),
        handle: text(a, "handle"),
        place,
        near: if place.is_some() { None } else { beside },
        name: given(a, "name"),
        person: given(a, "person"),
        new_person: &strings(&a["new_person"]),
        side: given(a, "side"),
    })
    .await
}

/// A creature here comes to be one of the story's people, or somebody made up.
async fn becomes(t: &DmTools, a: &Value) -> Outcome {
    let new = strings(&a["new_person"]);
    match (given(a, "person"), new.is_empty()) {
        (Some(person), true) => t.becomes(text(a, "handle"), person).await,
        (None, false) => t.is_somebody(text(a, "handle"), &new).await,
        _ => Ok(refused("give either person or new_person")),
    }
}

/// Starts a fight the scene's encounters don't hold.
async fn start_fight(t: &DmTools, a: &Value) -> Outcome {
    let surrender = a
        .get("surrender")
        .filter(|v| v.is_object())
        .map(|v| SurrenderTerms {
            creatures: strings(&v["creatures"]),
            standing_at_most: v.get("standing_at_most").cloned(),
            hp_fraction_at_most: v.get("hp_fraction_at_most").and_then(Value::as_f64),
            leader_down: str_arg(v, "leader_down").map(str::to_string),
        });
    let terms = FightTerms {
        surprised: given(a, "surprised").map(str::to_string),
        surrender,
        flee: a["flee"].as_bool() == Some(true),
    };
    t.start_fight(&strings(&a["participants"]), &terms).await
}

/// Answers a player's own words on the road card, with a move on it or without.
async fn own_move_or_answer(t: &DmTools, a: &Value) -> Outcome {
    let mv = a.get("move").filter(|v| v.is_object());
    let answer_only = t.card_words().and_then(|w| w.answer_only).is_some();
    if let Some(mv) = mv
        && !answer_only
        && !mv["dc"].as_i64().is_some_and(|dc| LADDER.contains(&dc))
    {
        return Ok(refused(&format!("a DC from the ladder: {}", ladder())));
    }
    let spec = mv.map(|mv| OwnMoveSpec {
        ability: json!(ability_of(str_arg(mv, "skill").unwrap_or(""))),
        skill: mv["skill"].clone(),
        dc: mv["dc"].clone(),
        success: str_arg(mv, "success").unwrap_or("").into(),
        failure: str_arg(mv, "failure").map(str::to_string),
    });
    t.own_move_or_answer(text(a, "narration"), spec).await
}

/// A gift or a theft: `name` says which.
async fn hand_over(t: &DmTools, name: &str, a: &Value) -> Outcome {
    let Some(what) = goods(a) else {
        return Ok(refused("give either coins or an item"));
    };
    if name == "give" {
        t.give(text(a, "actor"), text(a, "to"), &what).await
    } else {
        t.steal(text(a, "actor"), text(a, "target"), &what).await
    }
}

/// Takes from a body what is named, or everything when nothing is.
async fn take_from(t: &DmTools, a: &Value) -> Outcome {
    let named = a.get("coins").is_some_and(Value::is_object) || given(a, "item").is_some();
    let what = goods(a);
    if named && what.is_none() {
        return Ok(refused(
            "give either coins or an item, or neither to take it all",
        ));
    }
    t.loot(text(a, "actor"), text(a, "from"), what.as_ref())
        .await
}

async fn request_check(t: &DmTools, a: &Value) -> Outcome {
    match asked_check(a) {
        Ok((check, because)) => {
            t.request_check(text(a, "actor"), &check, because.as_ref())
                .await
        }
        Err(why) => Ok(refused(why)),
    }
}

/// The check `a` asks for, a scene's by its id, a skill with a DC from the ladder, or words to
/// move a creature, and the one reason it gives for Advantage.
fn asked_check(a: &Value) -> Result<(Value, Option<Value>), &'static str> {
    let tool = given(a, "tool");
    let (skill, dc) = (given(a, "skill"), a.get("dc").filter(|dc| !dc.is_null()));
    let check = match (given(a, "check_id"), given(a, "influence"), skill, dc) {
        (Some(id), None, _, _) => json!({"kind": "scenario", "check_id": id, "tool": tool}),
        (None, Some(_), _, Some(_)) => {
            return Err("with influence the engine sets the dc: leave dc out");
        }
        (None, Some(target), Some(skill), None) => {
            let much = a["much_to_lose"] == true;
            json!({"kind": "influence", "target": target, "skill": skill, "much_to_lose": much})
        }
        (None, None, Some(skill), Some(dc)) => {
            json!({"kind": "ladder", "ability": ability_of(skill), "skill": skill, "dc": dc, "tool": tool})
        }
        _ => return Err("give a check_id, or a skill and a dc, or influence and a skill"),
    };
    let mut reasons = [
        given(a, "because_roll").map(|id| json!({"kind": "roll", "roll_id": id})),
        given(a, "because_down").map(|who| json!({"kind": "down", "handle": who})),
        (a["because_outnumbered"] == true).then(|| json!({"kind": "outnumbered"})),
    ]
    .into_iter()
    .flatten();
    let because = reasons.next();
    if reasons.next().is_some() {
        return Err("one reason for Advantage is enough: give one because");
    }
    Ok((check, because))
}

/// Ends the fight, or strikes the deal that ends it: a truce that says why.
async fn end_combat(t: &DmTools, a: &Value) -> Outcome {
    let (reason, why) = (text(a, "reason"), (given(a, "roll_id"), given(a, "wanted")));
    if reason != "truce" || why == (None, None) {
        return t.end_combat(reason).await;
    }
    match why_of(why.0, why.1) {
        Ok(why) => t.come_to_terms(why, a["asked"] == true).await,
        Err(wrong) => Ok(ToolOutcome::refused(true, wrong)),
    }
}

/// Foes give up or run while the rest fight on.
async fn stand_down(t: &DmTools, a: &Value) -> Outcome {
    match why_of(given(a, "roll_id"), given(a, "wanted")) {
        Ok(why) => {
            let runs = text(a, "how") == "run";
            t.stand_down(&strings(&a["handles"]), runs, why, a["asked"] == true)
                .await
        }
        Err(wrong) => Ok(ToolOutcome::refused(true, wrong)),
    }
}

/// Help with a check, or for a creature at 0 Hit Points.
async fn help(t: &DmTools, a: &Value) -> Outcome {
    if let Some(target) = given(a, "stabilize") {
        t.help(
            text(a, "actor"),
            &json!({"kind": "stabilize", "target": target}),
        )
        .await
    } else if let (Some(ally), Some(skill)) = (given(a, "ally"), given(a, "skill")) {
        t.help(
            text(a, "actor"),
            &json!({"kind": "assist_check", "ally": ally, "skill": skill}),
        )
        .await
    } else {
        Ok(refused("give an ally and a skill, or stabilize"))
    }
}

/// A Short Rest with the Hit Point Dice each spends.
async fn short_rest(t: &DmTools, a: &Value) -> Outcome {
    let dice = a.get("hit_dice").map(|d| {
        Value::Array(
            d.as_array()
                .into_iter()
                .flatten()
                .map(|h| json!({"handle": h["handle"], "count": h["count"]}))
                .collect(),
        )
    });
    t.short_rest(&strings(&a["participants"]), dice.as_ref())
        .await
}

/// A step of the body the wake plays: an option, a walk to a creature or a place, or its release.
fn drive_step(a: &Value) -> DriveStep {
    let walk = match (given(a, "walk_to_creature"), given(a, "walk_to_place")) {
        (Some(creature), _) => Some(json!({"kind": "creature", "handle": creature})),
        (None, Some(place)) => Some(json!({"kind": "anchor", "anchor": place})),
        (None, None) => None,
    };
    DriveStep {
        decision: given(a, "option_id").map(|_| decision(a)),
        walk,
        let_go: given(a, "let_go").map(String::from),
        end_turn: a["end_turn"] == true,
    }
}

/// Moves a creature to a place, next to another or to a mark.
async fn move_to(t: &DmTools, a: &Value) -> Outcome {
    let to = match (given(a, "place"), given(a, "creature"), given(a, "mark")) {
        (Some(place), None, None) => json!({"kind": "anchor", "anchor": place}),
        (None, Some(creature), None) => json!({"kind": "creature", "handle": creature}),
        (None, None, Some(mark)) => json!({"kind": "mark", "mark": mark}),
        _ => return Ok(refused("give one of a place, a creature or a mark")),
    };
    t.move_to(text(a, "actor"), &to).await
}

/// Asks whoever drives the caravan about the step the party named.
async fn propose_road(t: &DmTools, a: &Value) -> Outcome {
    let step = match text(a, "step") {
        "camp" => RoadStep::Camp,
        "inn" => RoadStep::Inn,
        _ => RoadStep::MoveOn,
    };
    t.propose_road(step).await
}

/// What the DM's seat keeps from wake to wake.
struct DmSeat {
    defs: Vec<ToolDef>,
    session: Mutex<Option<Arc<AgentSession>>>,
    described: Mutex<HashSet<String>>,
    /// What it established in fiction (spec §3.6), in order.
    memory: Mutex<Vec<String>>,
}

/// One wake's calls: they act through that wake's tools, whenever they come.
struct DmCalls {
    seat: Arc<DmSeat>,
    tools: Arc<DmTools>,
    wake: DmWake,
    /// The wake's settling call was made: after it only `remember` still acts.
    over: AtomicBool,
    /// The engine's failure a tool met: the wake fails with it.
    engine: Mutex<Option<String>>,
}

impl DmCalls {
    /// Keeps a fact in the adventure's memory and this scene's.
    fn remember(&self, fact: &str) -> ToolOutcome {
        let outcome = self.tools.remember(fact);
        if outcome.ok {
            lock(&self.seat.memory).push(fact.into());
        }
        outcome
    }

    async fn bound(&self, name: &str, args: Value) -> ToolResult {
        if name == "remember" {
            let outcome = self.remember(str_arg(&args, "fact").unwrap_or(""));
            return reply(&outcome.text, !outcome.ok);
        }
        if self.over.load(Ordering::SeqCst) {
            return reply("not now: that wake is over", true);
        }
        let done = if name == "drive" {
            let drove = self.tools.drive(&drive_step(&args)).await;
            drove.map(|(outcome, over)| (outcome, if over { DROVE } else { name }))
        } else {
            let outcome = self.seat.call(&self.tools, name, &args).await;
            outcome.map(|outcome| (outcome, counts_as(self.wake, name, &args)))
        };
        match done {
            Ok((outcome, counts_as)) => {
                let fact = str_arg(&args, "to_remember").map(str::trim).unwrap_or("");
                let mut said = outcome.text.clone();
                if name == NARRATE && outcome.ok && !fact.is_empty() {
                    said = format!("{said}; {}", self.remember(fact).text);
                }
                // Whom the Narrator made up outlives this scene's session (rule B4).
                if let Some(somebody) = self.tools.just_made_up() {
                    self.remember(&somebody);
                }
                let settling = (dm_wake_name(self.wake), counts_as);
                let settles = outcome.ok && DM_SETTLE_ON.contains(&settling);
                self.over.fetch_or(settles, Ordering::SeqCst);
                ToolResult {
                    settles_as: settles.then(|| counts_as.to_string()),
                    ..reply(&said, !outcome.ok)
                }
            }
            Err(e) => engine_failed(&self.engine, name, e),
        }
    }
}

impl DmSeat {
    fn tools(&self) -> Vec<FunctionTool> {
        self.defs.iter().map(ToolDef::function_tool).collect()
    }

    /// Runs one tool: the scene, its fights, the road and what the table hears here, the rest in
    /// `call_party`.
    async fn call(&self, t: &DmTools, name: &str, a: &Value) -> Outcome {
        let str_of = |key: &str| text(a, key);
        match name {
            "get_state" => t.get_state().await,
            "get_sheet" => t.get_sheet(str_of("actor")).await,
            "load_scene" => {
                let (party, released) = (strings(&a["party"]), strings(&a["released"]));
                t.leave_for(str_of("scene_id"), Some(&party), &released)
                    .await
            }
            "carry_scene" => t.carry_scene(str_of("scene_id")).await,
            "end_scene" => t.end_scene(str_of("ending")).await,
            "start_combat" => t.start_combat(str_of("encounter_id")).await,
            "end_combat" => end_combat(t, a).await,
            "stand_down" => stand_down(t, a).await,
            "offer_surrender" => t.offer_surrender(&strings(&a["handles"])).await,
            "spawn" => t.spawn(str_of("spawn_id")).await,
            "place_creature" => place_creature(t, a).await,
            "start_fight" => start_fight(t, a).await,
            "becomes" => becomes(t, a).await,
            "pick_card" => t.pick_card(str_of("card"), str_of("reason")).await,
            "own_move_or_answer" => own_move_or_answer(t, a).await,
            "pass_time" => t.pass_time(&a["span"]).await,
            "narrate" => {
                let to = str_of("audience");
                t.narrate(str_of("text"), (to != "table").then_some(to))
                    .await
            }
            "ask_human" => t.ask_human(str_of("question")).await,
            "end_adventure" => {
                let reason = match str_of("reason") {
                    "turned_down" => EndReason::TurnedDown,
                    _ => EndReason::Finished,
                };
                t.end_adventure(str_of("text"), reason).await
            }
            "companion_leaves" => {
                Ok(t.companion_leaves(str_of("actor"), str_of("place"), str_of("doing")))
            }
            "companion_returns" => Ok(t.companion_returns(str_of("actor"))),
            _ => self.call_party(t, name, a).await,
        }
    }

    /// The tools that act for a character: their goods, checks, rests, walks and options.
    async fn call_party(&self, t: &DmTools, name: &str, a: &Value) -> Outcome {
        let str_of = |key: &str| text(a, key);
        match name {
            "give" | "steal" => hand_over(t, name, a).await,
            "search" => t.search(str_of("actor"), &strings(&a["from"])).await,
            "loot" => take_from(t, a).await,
            "break_free" => {
                let by = a["by"].as_str().filter(|by| !by.is_empty());
                t.break_free(str_of("actor"), str_of("how"), by).await
            }
            "spare" => t.spare(str_of("foe"), a["alive"] != false).await,
            "drop" => t.drop_item(str_of("actor"), str_of("item")).await,
            "equip" => t.equip(str_of("actor"), str_of("item")).await,
            "unequip" => t.unequip(str_of("actor"), str_of("item")).await,
            "attune" => {
                t.attune(str_of("actor"), str_of("item"), a["end"] == true)
                    .await
            }
            "place_item" => {
                t.place_item(str_of("item"), str_of("handle"), str_of("at"))
                    .await
            }
            "lay_mark" => t.lay_mark(a).await,
            "notice_mark" => {
                let (noticed, go) = (strings(&a["noticed"]), strings(&a["go"]));
                t.heed_mark(str_of("mark"), &noticed, &go).await
            }
            "pick_up" => t.pick_up(str_of("actor"), str_of("item")).await,
            "request_check" => request_check(t, a).await,
            "help" => help(t, a).await,
            "short_rest" => short_rest(t, a).await,
            "move" => move_to(t, a).await,
            "legal_actions" => t.legal_actions(Some(&self.described)).await,
            "submit" => t.submit(&decision(a)).await,
            "end_turn" => t.end_turn().await,
            "propose_road" => propose_road(t, a).await,
            "grant_action" => t.grant_action(str_of("actor")).await,
            other => Ok(refused(&format!("No tool named {other}."))),
        }
    }
}

impl ToolSet for DmCalls {
    fn tools(&self) -> Vec<FunctionTool> {
        self.seat.tools()
    }

    fn run<'a>(&'a self, name: &'a str, args: Value) -> ToolsFuture<'a> {
        Box::pin(run_tool(&self.seat.defs, name, args, |parsed| {
            self.bound(name, parsed)
        }))
    }

    /// The table reads a narration while it is written (CON-125): one to everyone, that no call of
    /// the same reply comes before but `remember`. Any other may still change what is true.
    fn writing<'a>(&'a self, call: Written<'a>, turn: &'a CancellationToken) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let first = call.after.iter().all(|name| name == "remember");
            if call.name != NARRATE || !first || self.over.load(Ordering::SeqCst) {
                return;
            }
            let Some(args) = so_far(call.args) else {
                return;
            };
            if text(&args, "audience") == "table" {
                // An engine that is gone is the finished call's to report.
                let _ = self.tools.writes(text(&args, "text"), turn).await;
            }
        })
    }
}

/// A model DM's config (TS `ModelDmConfig`).
#[derive(Clone)]
pub struct ModelDmConfig {
    /// The human's character; none for a table with no human (AGT-40).
    pub human: Option<String>,
    /// The AI players' characters.
    pub players: Vec<String>,
    /// A made hero an AI player plays, as (name, seat handle): the one the adventure's "the
    /// human" means at a table with no human (CON-92). None at any other table.
    pub hero: Option<(String, String)>,
    /// The model.
    pub model: String,
    /// The table's effort name.
    pub effort: String,
    /// The narration voice the player chose (AGT-184): the first wake waits until the window has
    /// said it. With no window, the Narrator stays Plain.
    pub voice: Option<watch::Receiver<Option<NarratorVoice>>>,
    /// Cancelled once the human's seat will ask nothing more (it quit, or the table stopped
    /// asking): the wait for a voice ends on it, with no model turn opened.
    pub seat_ended: Option<tokio_util::sync::CancellationToken>,
    /// Every wake's limit: default [`DM_TURN_TIMEOUT_MS`], and the long one for the long wakes.
    pub turn_timeout_ms: Option<u64>,
    /// Where its sessions are opened; with none, a wake is a bug.
    pub wire: Option<AgentWire>,
    /// Whether the pack runs the living world (M9, AGT-80).
    pub living_world: bool,
    /// The engine's own creatures, which it may bring in (AGT-223).
    pub bestiary: Vec<BestiaryEntry>,
    /// The run's language, which the prompt names (CON-82).
    pub language: Language,
}

impl ModelDmConfig {
    /// A config with TS's defaults: Plain, no limits set, no session, not the living world.
    pub fn new(human: Option<&str>, players: &[String], model: &str, effort: &str) -> Self {
        ModelDmConfig {
            human: human.map(str::to_string),
            players: players.to_vec(),
            hero: None,
            model: model.into(),
            effort: effort.into(),
            voice: None,
            seat_ended: None,
            turn_timeout_ms: None,
            wire: None,
            living_world: false,
            bestiary: Vec::new(),
            language: Language::En,
        }
    }
}

/// The DM on a model (TS `ModelDm`).
pub struct ModelDm {
    prompt: Vec<PromptPiece>,
    /// The prompt as its runtime writes it.
    system_prompt: String,
    config: ModelDmConfig,
    seat: Arc<DmSeat>,
    /// What it wrote at the end of each scene (AGT-6).
    summaries: Mutex<Vec<String>>,
    /// The voice its open session was last told; a new session starts Plain.
    told_voice: Mutex<NarratorVoice>,
    /// A wake that carried a voice change failed: the session may or may not hold that line, so
    /// the next wake says the current choice again, whatever it is.
    voice_unsure: Mutex<bool>,
    /// The craft's `voice` part, whose sections a chosen voice is told with.
    voice_craft: String,
}

impl ModelDm {
    /// The DM of `pack`, its prompt read from `prompts`.
    pub fn new(config: ModelDmConfig, pack: &PackText, prompts: &Prompts) -> Result<Self, String> {
        let human = config.human.as_deref();
        let prompt = dm_prompt(prompts, pack, &config)?;
        let system_prompt = prompts.write(&prompt)?;
        let defs = defs(&ToolsFor {
            human,
            text_scenes: !pack.text_scenes.is_empty(),
            endings: has_endings(pack),
            goods: pack.adventure.format_version >= GOODS_SINCE,
            living_world: config.living_world,
            company: crate::pack::company::seated_by_role(&pack.text_scenes),
        });
        Ok(ModelDm {
            prompt,
            system_prompt,
            seat: Arc::new(DmSeat {
                defs,
                session: Mutex::new(None),
                described: Mutex::new(HashSet::new()),
                memory: Mutex::new(Vec::new()),
            }),
            config,
            summaries: Mutex::new(Vec::new()),
            told_voice: Mutex::new(NarratorVoice::Plain),
            voice_unsure: Mutex::new(false),
            // A DM prompt with no `# voice` part still plays Plain: the part is read only to
            // tell a chosen voice (an older Langfuse label has `# craft` and `# model` alone).
            voice_craft: prompts
                .part(PromptName::Dm, "voice", &[])
                .unwrap_or_default(),
        })
    }

    /// Its system prompt.
    pub fn system_prompt(&self) -> &str {
        &self.system_prompt
    }

    /// Its tools as the request lists them.
    pub fn function_tools(&self) -> Vec<FunctionTool> {
        self.seat.tools()
    }

    /// What it established in fiction, in order.
    pub fn memory(&self) -> Vec<String> {
        lock(&self.seat.memory).clone()
    }

    /// What the prompt pack says of it: all its runtime needs to think as the Narrator.
    pub fn pack_agent(&self) -> PackAgent {
        let mut ends_on = BTreeMap::<String, Vec<String>>::new();
        for (wake, tool) in DM_STOP_ON {
            ends_on.entry(wake.into()).or_default().push(tool.into());
        }
        PackAgent {
            agent: "dm".into(),
            role: "dm".into(),
            model: self.config.model.clone(),
            effort: self.config.effort.clone(),
            prompt: self.prompt.clone(),
            tools: pack_tools(self.seat.tools(), &[NARRATE]),
            ends_on,
        }
    }

    /// What its wakes are held to.
    fn rules(&self) -> WakeRules {
        let own = self.config.turn_timeout_ms;
        let long = DM_LONG_WAKES
            .iter()
            .map(|w| (w.to_string(), DM_LONG_WAKE_TIMEOUT_MS))
            .chain([
                ("scene_open".to_string(), DM_SCENE_OPEN_TIMEOUT_MS),
                ("card_words".to_string(), DM_CARD_WORDS_TIMEOUT_MS),
            ])
            .filter(|_| own.is_none());
        WakeRules {
            tools: self.seat.defs.iter().map(|t| t.name.to_string()).collect(),
            limit_ms: Some(own.unwrap_or(DM_TURN_TIMEOUT_MS)),
            limits_ms: long.collect(),
        }
    }

    /// A new session's first lines: the scene as it stands, who its variant stands here (`who`),
    /// the story so far, its memory, and what was `said` in this scene.
    pub fn seed(
        &self,
        state: &ToolOutcome,
        who: Option<&str>,
        said: Vec<String>,
    ) -> Vec<BriefingLine> {
        let mut lines = vec![if state.ok {
            BriefingLine::SceneNow {
                state: state.text.clone(),
            }
        } else {
            BriefingLine::SceneUnread
        }];
        if let Some(who) = who {
            lines.extend([data(""), BriefingLine::StandHere { who: who.into() }]);
        }
        lines.extend(story_so_far(&lock(&self.summaries)));
        let memory = lock(&self.seat.memory).clone();
        if !memory.is_empty() {
            lines.extend([data(""), BriefingLine::Established]);
            lines.extend(memory.iter().map(|m| data(format!("- {m}"))));
        }
        lines.extend(this_scene(BriefingLine::TableSaid, said));
        lines
    }

    /// One wake, given to a new session when the device that held this one's is gone.
    async fn run_wake(
        &self,
        wake: DmWake,
        briefing: &[BriefingLine],
        tools: &Arc<DmTools>,
    ) -> WakeResult {
        let chosen = self.chosen_voice().await?;
        let mut lost = WakeError::Lost("dm: its session is gone".into());
        let mut own_model = false;
        for _ in 0..SESSIONS_A_WAKE {
            let (session, seed) = self.session(briefing, tools, own_model).await?;
            let mut context: Vec<BriefingLine> = Vec::new();
            // Marked as told only once the turn that carries it has ended well: a wake that timed
            // out behind another may never have delivered it.
            let changed = self.new_voice(chosen);
            if let Some(voice) = changed {
                let line = voice_line(voice, voice_section(&self.voice_craft, voice));
                context.extend([line, data("")]);
            }
            if let Some(seed) = seed {
                context.extend(seed);
                context.push(data(""));
            }
            context.extend_from_slice(briefing);
            let calls = Arc::new(DmCalls {
                seat: self.seat.clone(),
                tools: tools.clone(),
                wake,
                over: AtomicBool::new(false),
                engine: Mutex::new(None),
            });
            let said = session
                .wake(dm_wake_kind(wake), context, calls.clone())
                .await;
            if changed.is_some() {
                *lock(&self.voice_unsure) = said.is_err();
            }
            if let Some(e) = lock(&calls.engine).take() {
                return Err(WakeError::Engine(e));
            }
            match said {
                Ok(text) => {
                    if let Some(voice) = changed {
                        *lock(&self.told_voice) = voice;
                    }
                    return Ok(matches!(wake, DmWake::Summary | DmWake::Suggest).then_some(text));
                }
                Err(e @ TurnError::ConnectionLost(_)) if session.lost() => {
                    self.close_session().await;
                    lost = wake_error(e);
                }
                // The model the player chose may be one their sign-in no longer has: the scene is
                // told on the table's own. One that has answered is there, and what its calls did
                // stands: the briefing is not told twice.
                Err(TurnError::Failed(why)) if let Some(model) = session.unproven_model() => {
                    tools.log(&format!("The Narrator goes on without {model}: {why}"));
                    self.close_session().await;
                    own_model = true;
                    lost = WakeError::Failed(why);
                }
                Err(e) => return Err(wake_error(e)),
            }
        }
        Err(lost)
    }

    /// The open session, or a new one with the first lines it is to hear, on the table's own model
    /// when `own_model`.
    async fn session(
        &self,
        briefing: &[BriefingLine],
        tools: &DmTools,
        own_model: bool,
    ) -> Result<(Arc<AgentSession>, Option<Vec<BriefingLine>>), WakeError> {
        let open = lock(&self.seat.session).clone().filter(|s| !s.lost());
        if let Some(session) = open {
            return Ok((session, None));
        }
        let Some(wire) = &self.config.wire else {
            return Err(WakeError::Failed(
                "dm: no session was opened for this agent (the run passes a wire)".into(),
            ));
        };
        self.close_session().await;
        // A briefing that says who is here needs no second telling.
        let told = |who: &String| {
            let line = BriefingLine::WhoIsHere { who: who.clone() };
            briefing.contains(&line)
        };
        let who = tools.who_here().filter(|who| !told(who));
        let (state, said) = (tools.get_state().await?, tools.said_before(briefing));
        let seed = self.seed(&state, who.as_deref(), said);
        let session = Arc::new(if own_model {
            wire.open_own("dm", self.rules())
        } else {
            wire.open("dm", self.rules())
        });
        *lock(&self.seat.session) = Some(session.clone());
        Ok((session, Some(seed)))
    }

    /// The voice the window chose; the first call waits until it has said one. None with no window.
    async fn chosen_voice(&self) -> Result<Option<NarratorVoice>, WakeError> {
        let Some(mut voice) = self.config.voice.clone() else {
            return Ok(None);
        };
        let ended = self.config.seat_ended.clone().unwrap_or_default();
        tokio::select! {
            said = voice.wait_for(Option::is_some) => match said {
                Ok(said) => Ok(*said),
                // The seat is gone and took the choice with it: the table is stopping, so no
                // model turn opens, whichever of the two signals came first.
                Err(_) => Err(WakeError::Timeout(
                    "the seat ended before a voice was chosen".into(),
                )),
            },
            // The seat quit or the table stopped asking before any window said a voice: nothing
            // is told, and no model turn opens.
            () = ended.cancelled() => Err(WakeError::Timeout(
                "the seat ended before a voice was chosen".into(),
            )),
        }
    }

    /// The chosen voice, when the open session was not told it yet: a new session begins in Plain
    /// (AGT-184), and the player may choose another in mid-scene.
    fn new_voice(&self, chosen: Option<NarratorVoice>) -> Option<NarratorVoice> {
        let chosen = chosen?;
        (*lock(&self.voice_unsure) || *lock(&self.told_voice) != chosen).then_some(chosen)
    }

    async fn close_session(&self) {
        *lock(&self.told_voice) = NarratorVoice::Plain;
        *lock(&self.voice_unsure) = false;
        close_session(&self.seat.session, &self.seat.described).await;
    }
}

impl DmAgent for ModelDm {
    fn wake<'a>(
        &'a self,
        wake: DmWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            let result = self.run_wake(wake, briefing, tools).await;
            if let Err(e) = &result
                && !matches!(e, WakeError::Timeout(_) | WakeError::UsageLimit(_))
            {
                self.close_session().await;
            }
            result
        })
    }

    fn kept(&self) -> Value {
        let (memory, summaries) = (lock(&self.seat.memory), lock(&self.summaries));
        json!({"memory": *memory, "summaries": *summaries})
    }

    fn take_back(&self, kept: Value) -> Result<(), String> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Carried {
            memory: Vec<String>,
            summaries: Vec<String>,
        }
        let carried: Carried = serde_json::from_value(kept).map_err(|e| format!("dm: {e}"))?;
        *lock(&self.seat.memory) = carried.memory;
        *lock(&self.summaries) = carried.summaries;
        Ok(())
    }

    fn new_scene<'a>(&'a self, summary: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let summary = str::trim(summary);
            if !summary.is_empty() {
                lock(&self.summaries).push(summary.into());
            }
            self.close_session().await;
        })
    }

    fn close(&self) -> BoxFuture<'_, ()> {
        Box::pin(self.close_session())
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::agents::player::{Human, ModelPlayer, ModelPlayerConfig, player_prompt};
    use crate::engine::GameEngine;
    use crate::pack::read::read_pack;
    use crate::responses::{FakeTransport, ScriptedAnswer};
    use crate::state::{Emit, GameState, TableOptions};
    use nat20_runtime::CallItem;
    use nat20_runtime::template::prompt_parts;

    fn repo() -> &'static Path {
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
    }

    fn prompts() -> Prompts {
        Prompts::from_files(&repo().join("prompts")).expect("the prompt files")
    }

    /// Rule S6: the Narrator of a pack seated by role introduces its joiners at every table, an
    /// all-AI one too, where nobody goes their own way.
    /// The three ways to ask for a check, and the one reason for Advantage (AGT-221).
    #[test]
    fn a_check_is_asked_one_way_with_one_reason() {
        let ask = |a: Value| asked_check(&a);
        let urged = json!({"actor": "kit", "influence": "gritch", "skill": "intimidation", "much_to_lose": true, "because_roll": "r12"});
        let (check, because) = ask(urged).expect("asked");
        assert_eq!(
            check,
            json!({"kind": "influence", "target": "gritch", "skill": "intimidation", "much_to_lose": true})
        );
        assert_eq!(because, Some(json!({"kind": "roll", "roll_id": "r12"})));
        let (check, because) = ask(json!({"check_id": "door"})).expect("asked");
        assert_eq!(check["check_id"], "door");
        assert_eq!(because, None);
        for wrong in [
            json!({"influence": "gritch", "skill": "persuasion", "dc": 15}),
            json!({"influence": "gritch"}),
            json!({"check_id": "door", "influence": "gritch", "skill": "persuasion"}),
            json!({"skill": "stealth"}),
            json!({"influence": "gritch", "skill": "persuasion", "because_down": "snag", "because_outnumbered": true}),
        ] {
            assert!(ask(wrong.clone()).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_pack_seated_by_role_has_its_joiners_introduced_at_every_table() {
        for (human, company) in [(None, false), (None, true), (Some("bren"), false)] {
            let defs = defs(&ToolsFor {
                human,
                text_scenes: true,
                endings: true,
                goods: true,
                living_world: false,
                company,
            });
            let has = |name: &str| defs.iter().any(|d| d.name == name);
            assert_eq!(has("companion_returns"), company || human.is_some());
            assert_eq!(has("companion_leaves"), human.is_some());
        }
    }

    /// E6: every pack's Narrator searches and takes from the fallen; `steal` comes with goods.
    #[test]
    fn a_format_one_pack_searches_and_loots_and_never_steals() {
        for goods in [false, true] {
            let defs = defs(&ToolsFor {
                human: Some("bren"),
                text_scenes: false,
                endings: false,
                goods,
                living_world: false,
                company: false,
            });
            let has = |name: &str| defs.iter().any(|d| d.name == name);
            assert!(has("search") && has("loot") && has("break_free"));
            assert_eq!(has("steal"), goods);
        }
    }

    /// The craft every DM reads holds the rules of decision 0144 and the review of table #823.
    #[test]
    fn the_craft_lets_the_world_choose_its_attention() {
        let social = prompts()
            .part(PromptName::Dm, "social-scenes", &[])
            .expect("the social-scenes part");
        for rule in [
            "choose what deserves their attention",
            "Never roll for a player's\nconsent",
            "claims to be what they are not",
            "what it\nwould give and what it cannot afford to lose",
        ] {
            assert!(social.contains(rule), "{rule}");
        }
        let pacing = prompts()
            .part(PromptName::Dm, "pacing", &[])
            .expect("the pacing part");
        for rule in [
            "never take a player for their character",
            "When the human says the party goes, it goes",
            "take it the first time",
            "ask them once",
        ] {
            assert!(pacing.contains(rule), "{rule}");
        }
    }

    /// A table of a pack: with a human or without, in one of the run's languages.
    struct TableCase {
        id: &'static str,
        dir: PathBuf,
        pack: PackText,
        living: bool,
        human: Option<String>,
        language: Language,
    }

    /// Every pack, with and without a human, in both languages.
    fn every_table() -> Vec<TableCase> {
        let mut out = Vec::new();
        for id in ["the_silent_mill", "fair_in_wend", "the_way_back"] {
            let dir = crate::pack::studio().join("scenarios").join(id);
            for seated in [true, false] {
                for language in [Language::En, Language::Ru] {
                    let pack = read_pack(&dir).expect("the pack");
                    out.push(TableCase {
                        id,
                        living: dir.join("campaign.json").exists(),
                        human: seated.then(|| pack.adventure.party[0].handle.clone()),
                        dir: dir.clone(),
                        pack,
                        language,
                    });
                }
            }
        }
        out
    }

    /// Every part of the table's own files is in some agent's prompt, so none is dead text.
    #[test]
    fn every_part_of_the_tables_files_is_read() {
        let mut read: HashSet<(String, String)> = HashSet::new();
        let mut keep = |pieces: Vec<PromptPiece>| {
            read.extend(pieces.into_iter().map(|p| (p.file, p.part)));
        };
        for mut table in every_table() {
            let mut config = ModelDmConfig::new(table.human.as_deref(), &[], "m", "medium");
            config.living_world = table.living;
            config.language = table.language;
            config.bestiary = vec![BestiaryEntry {
                monster: "rat".into(),
                name: "Rat".into(),
                challenge_rating: "0".into(),
                xp: 10,
            }];
            let party = &mut table.pack.adventure.party;
            (party[0].oath, party[0].oath_ru) = (Some("I will.".into()), None);
            keep(dm_prompt(&prompts(), &table.pack, &config).expect("the prompt"));
            if table.human.is_none() {
                config.hero = Some(("Wren".into(), "bren".into()));
                keep(dm_prompt(&prompts(), &table.pack, &config).expect("the prompt"));
            }
            table.pack.text_scenes.insert("quay".into(), quay());
            keep(dm_prompt(&prompts(), &table.pack, &config).expect("the prompt"));
            table.pack.adventure.stat_blocks.clear();
            table.pack.adventure.format_version = 1;
            keep(dm_prompt(&prompts(), &table.pack, &config).expect("the prompt"));
            let card = "# Torva\n\n## Voice in Russian\nТихо.";
            let mut config = ModelPlayerConfig::new("torva", card, "barbarian", "m", "low");
            config.living_world = table.living;
            config.speech.language = table.language;
            keep(player_prompt(&config).expect("the prompt"));
        }
        for file in ["dm-rules", "player-rules", "language"] {
            let parts = prompt_parts(&prompts().files()[file]).expect("the parts");
            for part in parts.into_keys() {
                assert!(
                    read.contains(&(file.to_string(), part.clone())),
                    "{file}: # {part}"
                );
            }
        }
    }

    /// A table of the pack `id`.
    fn table_of(id: &str) -> TableCase {
        let mut tables = every_table().into_iter();
        tables.find(|t| t.id == id).expect("a table of the pack")
    }

    /// A text scene with a written ending.
    fn quay() -> crate::pack::text_scene::TextScene {
        let text = "---\nplace: quay\ntitle: The quay\nendings:\n  - {id: signed, xp: 50, remember: signed_off}\n---\n\nThe quay.\n";
        crate::pack::text_scene::parse("quay", text).expect("the quay reads")
    }

    /// The prompt's sentence that names the run's language.
    fn played_in(language: Language) -> &'static str {
        match language {
            Language::En => "The game is played in English",
            Language::Ru => "The game is played in Russian",
        }
    }

    fn dm_at(table: &TableCase, prompts: &Prompts) -> ModelDm {
        let human = table.human.as_deref();
        let players: Vec<String> = table
            .pack
            .adventure
            .party
            .iter()
            .map(|p| p.handle.clone())
            .filter(|h| Some(h.as_str()) != human)
            .collect();
        let mut config = ModelDmConfig::new(human, &players, "m", "medium");
        config.living_world = table.living;
        config.language = table.language;
        ModelDm::new(config, &table.pack, prompts).expect("the DM")
    }

    /// At every table the DM's prompt fills every variable, names no missing human and speaks the
    /// run's language.
    #[test]
    fn the_dms_prompt_fits_every_table() {
        let prompts = prompts();
        for table in every_table() {
            let (id, living, language) = (table.id, table.living, table.language);
            let seated = table.human.is_some();
            let dm = dm_at(&table, &prompts);
            let prompt = dm.system_prompt();
            assert!(
                !prompt.contains("{{"),
                "{id}: a variable left in the DM's prompt"
            );
            assert!(
                prompt.ends_with(table.pack.text.as_str()) || living,
                "{id}: the pack closes the prompt"
            );
            assert_eq!(prompt.contains("## The road"), living, "{id}");
            assert_eq!(
                prompt.contains("can intervene, ask_human"),
                seated,
                "{id}: only a human table can pause for intervention"
            );
            assert!(prompt.contains("listener remains unconvinced"), "{id}");
            assert!(
                prompt.contains(played_in(language)),
                "{id}: the DM is told the run's language"
            );
            let russian = language == Language::Ru;
            assert_eq!(prompt.contains("\n## Language\n"), russian, "{id}");
            assert_eq!(
                prompt.contains("Names in Russian:"),
                russian,
                "{id}: a Russian DM is given the pack's Russian names"
            );
            assert_eq!(prompt.contains("«ты»"), russian && seated, "{id}");
        }
    }

    /// At a table with no human and a made hero, the Narrator is told whom the adventure's "the
    /// human" means; at a table with neither, nobody; and a person's table says only who plays.
    #[test]
    fn an_ai_players_hero_is_the_one_the_adventure_calls_the_human() {
        let prompts = prompts();
        let follows = "where the adventure says \"the human\", it means Wren";
        for table in every_table() {
            let id = table.id;
            let human = table.human.clone();
            let mut config = ModelDmConfig::new(human.as_deref(), &["ilsa".into()], "m", "low");
            config.language = table.language;
            config.living_world = table.living;
            let text = |config: &ModelDmConfig| {
                let pieces = dm_prompt(&prompts, &table.pack, config).expect("the prompt");
                prompts.write(&pieces).expect("the text")
            };
            assert!(!text(&config).contains(follows), "{id}: no hero, no story");
            config.hero = Some(("Wren".into(), "bren".into()));
            let told = text(&config);
            assert_eq!(told.contains(follows), human.is_none(), "{id}");
            assert_eq!(
                told.contains("who sits at the handle bren"),
                human.is_none(),
                "{id}"
            );
            assert!(!told.contains("{{"), "{id}: a variable left in the prompt");
        }
    }

    /// The DM's tools fit the table: none twice, none for a human who isn't there, the road's only
    /// on the road.
    #[test]
    fn the_dms_tools_fit_every_table() {
        let prompts = prompts();
        for table in every_table() {
            let (id, living, seated) = (table.id, table.living, table.human.is_some());
            let tools = dm_at(&table, &prompts).function_tools();
            let names: Vec<&str> = tools.iter().map(|t| t.name.as_str()).collect();
            let unique: HashSet<&str> = names.iter().copied().collect();
            assert_eq!(unique.len(), names.len(), "{id}: a tool twice");
            assert_eq!(names.contains(&"ask_human"), seated, "{id}");
            assert_eq!(names.contains(&"load_scene"), !living, "{id}");
            let leaves = names.contains(&"companion_leaves");
            assert_eq!(leaves, seated && !living, "{id}");
            assert_eq!(names.contains(&"pick_card"), living, "{id}");
            for t in &tools {
                assert_eq!(t.parameters["type"], "object", "{id}: {}", t.name);
                assert!(!t.description.contains("undefined"), "{id}: {}", t.name);
            }
        }
    }

    /// The Narrator can close a scene on a written ending only where a scene lists one (MAP-71).
    #[test]
    fn a_pack_with_endings_gives_the_dm_end_scene() {
        let prompts = prompts();
        let mut table = table_of("fair_in_wend");
        let has = |dm: &ModelDm| dm.function_tools().iter().any(|t| t.name == "end_scene");
        let dm = dm_at(&table, &prompts);
        assert!(!has(&dm) && !dm.system_prompt().contains("end_scene"));
        table.pack.text_scenes.insert("quay".into(), quay());
        let dm = dm_at(&table, &prompts);
        assert!(has(&dm) && dm.system_prompt().contains("call end_scene"));
    }

    /// The Mill has no text scene: its endings are in its scenes' files (MAP-94).
    #[test]
    fn endings_in_a_scene_file_give_the_dm_end_scene() {
        let prompts = prompts();
        let table = table_of("the_silent_mill");
        assert!(table.pack.text_scenes.is_empty());
        let dm = dm_at(&table, &prompts);
        assert!(dm.function_tools().iter().any(|t| t.name == "end_scene"));
        assert!(dm.system_prompt().contains("call end_scene"));
    }

    /// So do the prompt and the tools of every AI player at it.
    #[test]
    fn the_players_prompts_and_tools_fit_every_table() {
        let prompts = prompts();
        for table in every_table() {
            let (id, living, language) = (table.id, table.living, table.language);
            for member in &table.pack.adventure.party {
                let Some(card) = &member.card else { continue };
                let who = &member.handle;
                if Some(who) == table.human.as_ref() {
                    continue;
                }
                let card = crate::pack::characters::card_of(
                    &std::fs::read_to_string(table.dir.join(card)).expect("the card"),
                );
                let mut config = ModelPlayerConfig::new(who, &card, "fighter", "m", "low");
                config.living_world = living;
                config.human = table.human.clone().map_or(Human::None, Human::Named);
                config.speech.language = language;
                let player = ModelPlayer::new(config, &prompts).expect("the player");
                let prompt = player.system_prompt();
                assert!(prompt.contains(played_in(language)), "{id}");
                assert_eq!(
                    prompt.contains("How your character sounds in Russian"),
                    language == Language::Ru && card.contains("## Voice in Russian"),
                    "{id}: {who} carries its Russian voice in a Russian run only"
                );
                assert!(prompt.contains("in conversation is no vote"), "{id}");
                assert!(
                    !prompt.contains("{{"),
                    "{id}: a variable left in {who}'s prompt"
                );
                assert!(!prompt.contains("## Voice in Russian"), "{id}: {who}");
                assert_eq!(
                    prompt.contains("\n\n## On the road\n"),
                    living,
                    "{id}: {who}"
                );
                let tools: Vec<String> = player
                    .function_tools()
                    .into_iter()
                    .map(|t| t.name)
                    .collect();
                assert_eq!(tools.contains(&"travel".to_string()), living);
                assert_eq!(tools.last().map(String::as_str), Some("note"));
            }
        }
    }

    fn call(name: &str, arguments: &str) -> ScriptedAnswer {
        let item = json!({"type": "function_call", "call_id": format!("c_{name}"), "name": name, "arguments": arguments});
        ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {"output": [item]}}).to_string(),
            )],
            end: None,
        }
    }

    fn done() -> ScriptedAnswer {
        ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {"output": []}}).to_string(),
            )],
            end: None,
        }
    }

    /// A DM wake on a scripted model: arguments that don't fit a tool's shape come back as zod's
    /// refusal, a narration reaches the table through the tool, and the wake settles on it.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_dm_wake_narrates_through_its_tool() {
        let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("agents", &content, Some(1))
            .await
            .expect("the engine");
        let options = TableOptions::new(
            Arc::new(engine),
            Some(nat20_api_contract::Handle("bren".into())),
            Vec::new(),
        );
        let (game, _emits) = GameState::new(options);
        let tools = Arc::new(DmTools::new(game, None));
        tools.start_wake();
        assert!(
            tools
                .load_scene("m3_s1_green", None)
                .await
                .expect("loaded")
                .ok
        );
        tools.opens_with("m3_s1_green", Some("Two carters (`carter`)."));
        tools.start_wake();
        let fake = Arc::new(FakeTransport::new(|_, n| match n {
            1 => call("narrate", r#"{"audience": 5}"#),
            2 => call(
                "narrate",
                r#"{"audience": "table", "text": "The green is quiet."}"#,
            ),
            _ => done(),
        }));
        let pack =
            read_pack(&crate::pack::studio().join("scenarios/the_silent_mill")).expect("the pack");
        let mut config = ModelDmConfig::new(Some("bren"), &["maren".into()], "m", "medium");
        let wire = AgentWire::here(fake.clone());
        config.wire = Some(wire.clone());
        let dm = ModelDm::new(config, &pack, &prompts()).expect("the DM");
        wire.carry(&prompts().pack(vec![dm.pack_agent()]))
            .expect("the prompt pack");
        let said = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            dm.wake(
                DmWake::Narrate,
                &[data("Narrate these events: nothing.")],
                &tools,
            ),
        )
        .await
        .expect("the wake ends");
        assert_eq!(said, Ok(None));
        let bodies = fake.bodies();
        assert_eq!(
            bodies.len(),
            2,
            "narrate settles and stops the narration wake"
        );
        assert_eq!(bodies[0]["instructions"], dm.system_prompt());
        let refused = bodies[1]["input"].to_string();
        assert!(
            refused.contains("Invalid arguments for narrate: ✖ Invalid input: expected string, received number\\n  → at audience\\n✖ Invalid input: expected string, received undefined\\n  → at text"),
            "{refused}"
        );
        assert_eq!(tools.last_line().as_deref(), Some("The green is quiet."));
        // Nobody chose a voice, so the Narrator hears of none.
        let first = bodies[0]["input"].to_string();
        assert!(!first.contains("voice from now on"));
        // A new session hears who the scene's variant stands here (API-98).
        assert!(first.contains("Two carters (`carter`)."), "{first}");
        dm.close().await;
    }

    /// The Narrator thinks on the model the player chose, and when their sign-in doesn't have it,
    /// tells the scene on the table's own (CON-142).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_model_the_player_cannot_use_costs_no_line() {
        let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("agents", &content, Some(1))
            .await
            .expect("the engine");
        let bren = Some(nat20_api_contract::Handle("bren".into()));
        let (game, _emits) = GameState::new(TableOptions::new(Arc::new(engine), bren, Vec::new()));
        let tools = Arc::new(DmTools::new(game, None));
        tools.start_wake();
        tools.load_scene("m3_s1_green", None).await.expect("loaded");
        let line = r#"{"audience": "table", "text": "The green is quiet."}"#;
        let broken = std::sync::atomic::AtomicUsize::new(0);
        let fake = Arc::new(FakeTransport::new(move |body, _| {
            let model = body["model"].as_str().unwrap_or_default();
            if model == "breaks" && broken.fetch_add(1, Ordering::SeqCst) == 0 {
                return call("legal_actions", "{}");
            }
            if model == "gone" || model == "breaks" {
                let end = nat20_runtime::CallEnd::of(400, Some("model_not_found"));
                return ScriptedAnswer {
                    events: Vec::new(),
                    end: Some(end),
                };
            }
            call("narrate", line)
        }));
        let pack =
            read_pack(&crate::pack::studio().join("scenarios/the_silent_mill")).expect("the pack");
        let wire = AgentWire::here(fake.clone());
        let mut config = ModelDmConfig::new(Some("bren"), &[], "own", "low");
        config.wire = Some(wire.clone());
        let dm = ModelDm::new(config, &pack, &prompts()).expect("the DM");
        wire.carry(&prompts().pack(vec![dm.pack_agent()]))
            .expect("the prompt pack");
        let (choose, minds) = watch::channel(crate::seat::Minds::default());
        wire.follow_minds(minds);
        // A model that answered once is there: what it did stands, and nothing is told twice.
        for (chosen, asked, tells) in [
            ("gone", vec!["gone", "own"], true),
            ("theirs", vec!["theirs"], true),
            ("breaks", vec!["breaks", "breaks"], false),
        ] {
            choose.send_modify(|minds| minds.narrator_model = Some(chosen.into()));
            let before = fake.bodies().len();
            dm.new_scene("").await;
            tools.start_wake();
            let briefing = [data("Narrate.")];
            let told = dm.wake(DmWake::Narrate, &briefing, &tools);
            let told = tokio::time::timeout(std::time::Duration::from_secs(10), told).await;
            assert_eq!(told.expect("the wake ends").is_ok(), tells, "{chosen}");
            let bodies = fake.bodies();
            let models: Vec<_> = bodies[before..].iter().map(|b| &b["model"]).collect();
            assert_eq!(models, asked);
        }
        dm.close().await;
    }

    /// A reply that writes `calls` a few characters at a time, then ends.
    fn written(calls: &[(&str, &str)]) -> ScriptedAnswer {
        let mut events = Vec::new();
        let mut output = Vec::new();
        for (at, (name, args)) in calls.iter().enumerate() {
            let id = format!("fc_{at}");
            let item = json!({"type": "function_call", "id": id, "call_id": format!("c_{at}"), "name": name, "arguments": args});
            events.push(
                json!({"type": "response.output_item.added", "output_index": at, "item": item}),
            );
            let chars: Vec<char> = args.chars().collect();
            events.extend(chars.chunks(5).map(|part| {
                json!({"type": "response.function_call_arguments.delta", "item_id": id, "output_index": at, "delta": part.iter().collect::<String>()})
            }));
            output.push(item);
        }
        events.push(json!({"type": "response.completed", "response": {"output": output}}));
        ScriptedAnswer {
            events: events
                .iter()
                .map(|e| CallItem::Data(e.to_string()))
                .collect(),
            end: None,
        }
    }

    /// The Narrator's line reaches the page while he writes it (CON-125), unless it is one
    /// character's alone or a call before it may still change what is true.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_narration_shows_while_it_is_written() {
        let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("agents", &content, Some(1))
            .await
            .expect("the engine");
        let bren = Some(nat20_api_contract::Handle("bren".into()));
        let mut options = TableOptions::new(Arc::new(engine), bren, Vec::new());
        options.seated = true;
        let (game, mut emits) = GameState::new(options);
        let tools = Arc::new(DmTools::new(game.clone(), None));
        tools.load_scene("m3_s1_green", None).await.expect("loaded");
        let pack =
            read_pack(&crate::pack::studio().join("scenarios/the_silent_mill")).expect("the pack");
        let table = r#"{"audience": "table", "text": "The green is quiet. A cart creaks."}"#;
        let noted = r#"{"audience": "table", "text": "The green is quiet. A cart creaks.", "to_remember": "The cart is Osric's."}"#;
        let told = Some("The green is quiet.".to_string());
        for (calls, shown) in [
            (vec![("narrate", table)], vec![told.clone()]),
            (vec![("narrate", noted)], vec![told.clone()]),
            (
                vec![
                    ("remember", r#"{"fact": "The cart is Osric's."}"#),
                    ("narrate", table),
                ],
                vec![told],
            ),
            (vec![("get_state", "{}"), ("narrate", table)], vec![]),
            (
                vec![(
                    "narrate",
                    r#"{"audience": "bren", "text": "A purse is gone. Yours."}"#,
                )],
                vec![],
            ),
        ] {
            // A fact is kept whether it comes with the narration or in a call of its own.
            let facts = calls.iter().filter(|(_, args)| args.contains("Osric"));
            let kept = vec!["The cart is Osric's."; facts.count()];
            let fake = Arc::new(FakeTransport::new(move |_, _| written(&calls)));
            let mut config = ModelDmConfig::new(Some("bren"), &[], "m", "medium");
            let wire = AgentWire::here(fake);
            config.wire = Some(wire.clone());
            let dm = ModelDm::new(config, &pack, &prompts()).expect("the DM");
            wire.carry(&prompts().pack(vec![dm.pack_agent()]))
                .expect("the prompt pack");
            tools.start_wake();
            game.with(|s| s.dm_wake = Some(DmWake::Narrate));
            dm.wake(DmWake::Narrate, &[data("Narrate it.")], &tools)
                .await
                .expect("a wake");
            dm.close().await;
            let mut previews = Vec::new();
            while let Ok(emit) = emits.try_recv() {
                if let Emit::Preview(text) = emit {
                    previews.push(text);
                }
            }
            assert_eq!(previews, shown);
            assert_eq!(dm.memory(), kept);
        }
    }

    /// A Narrator on the green of a quiet scene, and what its model answers with.
    async fn on_the_green(fake: &Arc<FakeTransport>, model: &str) -> (ModelDm, Arc<DmTools>) {
        let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("agents", &content, Some(1))
            .await
            .expect("the engine");
        let bren = Some(nat20_api_contract::Handle("bren".into()));
        let (game, _emits) = GameState::new(TableOptions::new(Arc::new(engine), bren, Vec::new()));
        let tools = Arc::new(DmTools::new(game, None));
        tools.start_wake();
        tools.load_scene("m3_s1_green", None).await.expect("loaded");
        let pack =
            read_pack(&crate::pack::studio().join("scenarios/the_silent_mill")).expect("the pack");
        let mut config = ModelDmConfig::new(Some("bren"), &[], model, "medium");
        let wire = AgentWire::here(fake.clone());
        config.wire = Some(wire.clone());
        let dm = ModelDm::new(config, &pack, &prompts()).expect("the DM");
        wire.carry(&prompts().pack(vec![dm.pack_agent()]))
            .expect("the prompt pack");
        (dm, tools)
    }

    /// Nothing is asked of the Narrator once it has told the table's turn or opened a scene, asked
    /// the human or loaded the next scene, unless its narration says `more` is coming or is for
    /// one character alone (AGT-213).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn no_call_follows_the_narrators_last_word() {
        let told = ("narrate", r#"{"audience": "table", "text": "Quiet."}"#);
        let more = (
            "narrate",
            r#"{"audience": "table", "more": true, "text": "Quiet."}"#,
        );
        let alone = ("narrate", r#"{"audience": "bren", "text": "Quiet."}"#);
        let asks = ("ask_human", r#"{"question": "Where to?"}"#);
        for (wake, replies, calls) in [
            (DmWake::TableTurn, vec![vec![told]], 1),
            (DmWake::SceneOpen, vec![vec![told]], 1),
            (DmWake::TableTurn, vec![vec![asks]], 1),
            (DmWake::TableTurn, vec![vec![more, asks]], 1),
            (DmWake::TableTurn, vec![vec![more], vec![asks]], 2),
            (DmWake::TableTurn, vec![vec![alone], vec![told]], 2),
            (DmWake::TableTurn, vec![vec![more]], 2),
        ] {
            let case = format!("{wake:?} {replies:?}");
            let fake = Arc::new(FakeTransport::new(move |_, n| {
                replies.get(n - 1).map_or_else(done, |calls| written(calls))
            }));
            let (dm, tools) = on_the_green(&fake, "m").await;
            tools.start_wake();
            dm.wake(wake, &[data("The table has spoken.")], &tools)
                .await
                .expect("a wake");
            // A call that followed would come while the wake drains, so nothing cuts it short.
            let session = lock(&dm.seat.session).clone().expect("its session");
            session.drained().await;
            assert_eq!(fake.bodies().len(), calls, "{case}");
        }
    }

    /// The Narrator's prompt is read by itself once a game: every scene's session begins with the
    /// same prompt, tools and first message, under one key, so the model finds them in its cache
    /// (AGT-214).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn every_scene_opens_on_the_prompt_read_once() {
        let told = r#"{"audience": "table", "text": "Quiet."}"#;
        let fake = Arc::new(FakeTransport::new(move |_, n| match n {
            1 => done(),
            _ => call("narrate", told),
        }));
        let (dm, tools) = on_the_green(&fake, "gpt-6.2-sol").await;
        for _ in 0..2 {
            dm.new_scene("").await;
            tools.start_wake();
            dm.wake(DmWake::SceneOpen, &[data("Open it.")], &tools)
                .await
                .expect("a wake");
        }
        dm.close().await;
        let bodies = fake.bodies();
        let lengths: Vec<_> = bodies
            .iter()
            .map(|b| b["input"].as_array().map_or(0, Vec::len))
            .collect();
        assert_eq!(lengths, [2, 3, 3], "the prompt alone, then a wake a scene");
        for body in &bodies[1..] {
            for same in ["prompt_cache_key", "tools", "model"] {
                assert_eq!(body[same], bodies[0][same], "{same}");
            }
            for at in 0..2 {
                assert_eq!(body["input"][at], bodies[0]["input"][at], "{at}");
            }
        }
    }

    /// A change is said once to a session, and again to the next one; a session that never left Plain
    /// hears nothing.
    #[tokio::test]
    async fn the_chosen_voice_is_told_once() {
        let pack =
            read_pack(&crate::pack::studio().join("scenarios/the_silent_mill")).expect("the pack");
        let (choose, voice) = watch::channel(Some(NarratorVoice::Plain));
        let mut config = ModelDmConfig::new(Some("bren"), &["maren".into()], "m", "medium");
        config.voice = Some(voice);
        let dm = ModelDm::new(config, &pack, &prompts()).expect("the DM");
        let plain = dm.chosen_voice().await.expect("a voice");
        assert_eq!(plain, Some(NarratorVoice::Plain));
        assert_eq!(dm.new_voice(plain), None);
        choose.send_replace(Some(NarratorVoice::Dare));
        let dare = dm.chosen_voice().await.expect("a voice");
        assert_eq!(dm.new_voice(dare), Some(NarratorVoice::Dare));
        // Until the turn that carries it ends well it is still owed: a wake that timed out says it again.
        assert_eq!(dm.new_voice(dare), Some(NarratorVoice::Dare));
        *lock(&dm.told_voice) = NarratorVoice::Dare;
        assert_eq!(dm.new_voice(dare), None);
        // A wake that carried a change and failed leaves the session unsure: going back to the
        // last confirmed voice is still said, or the failed line would stay the latest one.
        *lock(&dm.voice_unsure) = true;
        assert_eq!(dm.new_voice(dare), Some(NarratorVoice::Dare));
        *lock(&dm.voice_unsure) = false;
        // A session opened now begins in Plain, and its first wake says Dare again.
        dm.close_session().await;
        assert_eq!(dm.new_voice(dare), Some(NarratorVoice::Dare));
        *lock(&dm.told_voice) = NarratorVoice::Dare;
        choose.send_replace(Some(NarratorVoice::Plain));
        assert_eq!(
            dm.new_voice(dm.chosen_voice().await.expect("a voice")),
            Some(NarratorVoice::Plain)
        );
    }

    /// A DM prompt with no `# voice` part still makes a Narrator, who tells in Plain.
    #[test]
    fn a_prompt_with_no_voice_part_still_plays_plain() {
        let dir = std::env::temp_dir().join(format!("nat20-no-voice-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        for file in ["clerk.md", "player.md", "suggest.md"] {
            std::fs::copy(repo().join("prompts").join(file), dir.join(file)).expect("a copy");
        }
        let dm = std::fs::read_to_string(repo().join("prompts/dm.md")).expect("the prompt");
        let (start, end) = (
            dm.find("\n# voice\n").expect("the voice part"),
            dm.find("\n# model\n").expect("the model part"),
        );
        std::fs::write(dir.join("dm.md"), format!("{}{}", &dm[..start], &dm[end..]))
            .expect("the prompt without its voice part");
        let prompts = Prompts::from_files(&dir).expect("the prompt files");
        let pack =
            read_pack(&crate::pack::studio().join("scenarios/the_silent_mill")).expect("the pack");
        let config = ModelDmConfig::new(None, &["maren".into()], "m", "medium");
        ModelDm::new(config, &pack, &prompts).expect("a Narrator without the voice part");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A seat that ended before any window said a voice ends the wait, with no model turn.
    #[tokio::test]
    async fn the_wait_for_a_voice_ends_with_the_seat() {
        let pack =
            read_pack(&crate::pack::studio().join("scenarios/the_silent_mill")).expect("the pack");
        let (choose, voice) = watch::channel(None);
        let ended = tokio_util::sync::CancellationToken::new();
        let mut config = ModelDmConfig::new(Some("bren"), &["maren".into()], "m", "medium");
        config.voice = Some(voice);
        config.seat_ended = Some(ended.clone());
        let dm = ModelDm::new(config, &pack, &prompts()).expect("the DM");
        ended.cancel();
        let waited = tokio::time::timeout(std::time::Duration::from_secs(5), dm.chosen_voice())
            .await
            .expect("the wait ended");
        assert!(matches!(waited, Err(WakeError::Timeout(_))), "{waited:?}");
        // A seat that ended drops its sender too: that alone ends the wait the same way.
        drop(choose);
        let waited = tokio::time::timeout(std::time::Duration::from_secs(5), dm.chosen_voice())
            .await
            .expect("the wait ended");
        assert!(matches!(waited, Err(WakeError::Timeout(_))), "{waited:?}");
    }

    /// The Narrator is told once that a trick that works pays in full (AGT-187, decision 0151).
    #[test]
    fn a_trick_that_works_pays_in_full() {
        let pack =
            read_pack(&crate::pack::studio().join("scenarios/the_silent_mill")).expect("the pack");
        let config = ModelDmConfig::new(None, &["maren".into()], "m", "medium");
        let dm = ModelDm::new(config, &pack, &prompts()).expect("the DM");
        let rule = "When a trick works, it pays what you said before the roll, in full, within \
                    what the scene allows.";
        assert_eq!(dm.system_prompt().matches(rule).count(), 1);
    }

    /// The Narrator answers what the 12-23 Mill run left hanging, each rule told once: a talk
    /// handed to a companion, a rest asked for, a plea in a fight (AGT-189).
    #[test]
    fn a_companions_talk_rest_and_plea_get_an_answer() {
        let pack =
            read_pack(&crate::pack::studio().join("scenarios/the_silent_mill")).expect("the pack");
        let config = ModelDmConfig::new(None, &["kit".into()], "m", "medium");
        let dm = ModelDm::new(config, &pack, &prompts()).expect("the DM");
        let prompt = dm.system_prompt();
        for rule in [
            "When a player hands a talk to a companion",
            "When a companion asks for a rest, or the scene offers one",
            "Words in a fight are heard.",
        ] {
            assert_eq!(prompt.matches(rule).count(), 1, "{rule}");
        }
    }

    /// The Narrator is told once that a fight can hold a thing to carry off, and only one the
    /// scene's text has (AGT-202).
    #[test]
    fn a_fight_can_hold_a_thing_worth_carrying_off() {
        let pack =
            read_pack(&crate::pack::studio().join("scenarios/the_silent_mill")).expect("the pack");
        let config = ModelDmConfig::new(None, &["kit".into()], "m", "medium");
        let dm = ModelDm::new(config, &pack, &prompts()).expect("the DM");
        let prompt = dm.system_prompt();
        for rule in [
            "A fight can hold a thing worth carrying off.",
            "Where the text has no such thing, or the engine has no such item, the fight has none",
        ] {
            assert_eq!(prompt.matches(rule).count(), 1, "{rule}");
        }
    }

    /// The Narrator holds a character to their own words, and hears of an oath only from a card
    /// that has one (AGT-188, decision 0151).
    #[test]
    fn an_oath_reaches_the_narrator_in_the_cards_words() {
        let mut pack =
            read_pack(&crate::pack::studio().join("scenarios/the_silent_mill")).expect("the pack");
        for p in &mut pack.adventure.party {
            (p.oath, p.oath_ru) = (None, None);
        }
        let prompt = |pack: &PackText, language| {
            let mut config = ModelDmConfig::new(None, &["torva".into()], "m", "medium");
            config.language = language;
            let dm = ModelDm::new(config, pack, &prompts()).expect("the DM");
            dm.system_prompt().to_string()
        };
        let rule = "Hold a character to the words the party line says they swore";
        assert_eq!(prompt(&pack, Language::En).matches(rule).count(), 1);
        assert!(!prompt(&pack, Language::En).contains("has sworn"));
        let torva = pack
            .adventure
            .party
            .iter_mut()
            .find(|p| p.handle == "torva")
            .expect("Torva");
        torva.oath = Some("I'll carry the sack.".into());
        torva.oath_ru = Some("Мешок понесу я.".into());
        assert!(prompt(&pack, Language::En).contains("torva has sworn: \"I'll carry the sack.\""));
        assert!(prompt(&pack, Language::Ru).contains("torva has sworn: «Мешок понесу я.»"));
    }

    /// Every voice a player can choose has its part in the Narrator's craft.
    #[test]
    fn every_voice_is_in_the_craft() {
        let craft = prompts()
            .part(PromptName::Dm, "voice", &[])
            .expect("the voice part");
        for voice in [
            NarratorVoice::Plain,
            NarratorVoice::Fireside,
            NarratorVoice::Appetite,
            NarratorVoice::Defence,
            NarratorVoice::Dare,
        ] {
            let section = voice_section(&craft, voice);
            assert!(
                section.starts_with(&format!("## {}, ", voice_name(voice))),
                "{voice:?}"
            );
            assert!(
                !section[3..].contains("\n## "),
                "{voice:?}: one section only"
            );
            let line = crate::briefing::render(&[voice_line(voice, section.clone())]);
            assert!(line.contains(&section), "{voice:?}: told with its section");
        }
        let appetite = voice_section(&craft, NarratorVoice::Appetite);
        assert!(
            appetite.contains("rumbling") || appetite.contains("taste"),
            "{appetite}"
        );
    }

    /// Arguments the schema passes but the wire can't carry are a refusal that spends the
    /// decision, never an engine failure that stops the game.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_command_the_wire_cannot_carry_is_refused() {
        let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("agents", &content, Some(1))
            .await
            .expect("the engine");
        let options = TableOptions::new(
            Arc::new(engine),
            None,
            vec![nat20_api_contract::Handle("maren".into())],
        );
        let (game, _emits) = GameState::new(options);
        let cmd = json!({"cmd": "react", "actor": "maren", "prompt_id": "p1", "choice": -1});
        let out = crate::tools::send(&game, "maren", cmd, |_| "taken".into(), None, None)
            .await
            .expect("a refusal, not an error");
        assert!(!out.ok);
        assert_eq!(out.retryable, Some(false));
        assert!(out.text.starts_with("bad_request: "), "{}", out.text);
    }

    fn text(t: &str) -> ScriptedAnswer {
        let item = json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": t}]});
        ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {"output": [item]}}).to_string(),
            )],
            end: None,
        }
    }

    /// A player's declaration on a scripted model: its line goes through `say`, its final answer
    /// loses the hand word, and the new session was seeded with its sheet.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_player_speaks_through_say_and_declares() {
        let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("agents", &content, Some(1))
            .await
            .expect("the engine");
        let options = TableOptions::new(
            Arc::new(engine),
            Some(nat20_api_contract::Handle("bren".into())),
            vec![nat20_api_contract::Handle("maren".into())],
        );
        let (game, _emits) = GameState::new(options);
        let dm = DmTools::new(game.clone(), None);
        dm.start_wake();
        assert!(dm.load_scene("m3_s1_green", None).await.expect("loaded").ok);
        let tools = Arc::new(crate::tools::PlayerTools::new("maren", game));
        let fake = Arc::new(FakeTransport::new(|_, n| match n {
            1 => call("say", r#"{"text": "Stay close.", "extra": 1}"#),
            _ => text("ACT: Maren watches the lane."),
        }));
        let card = crate::pack::characters::read_character("maren")
            .expect("the card")
            .card;
        let mut config = ModelPlayerConfig::new("maren", &card, "cleric", "m", "low");
        let wire = AgentWire::here(fake.clone());
        config.wire = Some(wire.clone());
        let player = ModelPlayer::new(config, &prompts()).expect("the player");
        wire.carry(&prompts().pack(vec![player.pack_agent()]))
            .expect("the prompt pack");
        let said = tokio::time::timeout(
            std::time::Duration::from_secs(20),
            crate::agents::PlayerAgent::wake(
                &player,
                crate::agents::PlayerWake::Declare,
                &[data("Do you raise your hand?")],
                &tools,
            ),
        )
        .await
        .expect("the wake ends");
        assert_eq!(said, Ok(Some("Maren watches the lane.".into())));
        let bodies = fake.bodies();
        assert_eq!(bodies.len(), 2);
        let first = bodies[0]["input"].to_string();
        assert!(
            first.contains("Your character sheet (only you see it):"),
            "{first}"
        );
        let second = bodies[1]["input"].to_string();
        assert!(
            !second.contains("Invalid arguments"),
            "extra keys are stripped: {second}"
        );
        // Its session is gone in the middle of the scene: the new one is told what was said, and
        // what this wake tells it anyway comes once.
        crate::agents::PlayerAgent::close(&player).await;
        dm.narrate("The lane is empty.", None).await.expect("told");
        let heard = tools.said_before(&[]);
        assert_eq!(heard, ["maren says: Stay close."]);
        let now = [BriefingLine::Heard, data("DM: The lane is empty.")];
        let wake = crate::agents::PlayerWake::Declare;
        crate::agents::PlayerAgent::wake(&player, wake, &now, &tools)
            .await
            .expect("the wake");
        let bodies = fake.bodies();
        let told = bodies.last().expect("a call")["input"].to_string();
        assert!(
            told.contains(
                r"What you heard:\nmaren says: Stay close.\n\nWhat you heard:\nDM: The lane is empty."
            ),
            "{told}"
        );
        crate::agents::PlayerAgent::close(&player).await;
    }
}
