//! An AI player on the table's Responses loop (TS `agents/player.ts`; M6 spec §3.2, §3.6). It plays
//! one character through the seat tools the loop bound to that character: its system prompt is our
//! own text, its personality card and the rules primer for its class, and it has no tool but these.
//! One session per scene: at a scene change it closes the session, and the next one starts from its
//! sheet, its own notes and the summaries it wrote, so its context stays bounded by one scene.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use nat20_api_contract::Handle;
use nat20_seat_contract::Language;
use regex::Regex;
use serde_json::{Map, Value, json};

use super::schema::{Prop, Shape, ToolDef, array, boolean, int, one_of, string, tool};
use super::{BoxFuture, PlayerAgent, PlayerWake, WakeError, WakeResult};
use crate::agent_wire::{AgentSession, AgentWire};
use crate::briefing::{BriefingLine, data};
use crate::prompts::{CLASS_PARTS, PromptName, Prompts};
use crate::responses::{
    AgentSetup, FunctionTool, SessionConfig, ToolResult, ToolSet, ToolsFuture, TurnError,
};
use crate::state::{NOTE_KINDS, ToolOutcome};
use crate::tools::{PlayerTools, TurnState};

/// A player turn that runs longer falls back (spec §6).
pub const PLAYER_TURN_TIMEOUT_MS: u64 = 20_000;
/// The limit for a combat turn or an action the DM granted: they take a few model calls each, and a
/// fallback there loses the character's turn (decision 0047).
pub const PLAYER_LONG_WAKE_TIMEOUT_MS: u64 = 45_000;
const PLAYER_LONG_WAKES: [PlayerWake; 2] = [PlayerWake::CombatTurn, PlayerWake::Granted];
/// How much of its notes a new session is seeded with, in UTF-16 units; older notes live on in
/// the summaries.
const NOTES_BUDGET: usize = 2_000;

/// Who plays the other characters (TS `boolean | Handle`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Human {
    /// A table with no human (AGT-40).
    None,
    /// A human plays one of the others; which one, the prompt doesn't say. Either way the prompt
    /// never says that a human plays (decision 0156): only whom the DM tells the story to.
    Unnamed,
    /// The human plays the character of this name, as the table calls it (a made hero in a
    /// companion's seat goes by the hero's name, not the seat's handle).
    Named(String),
}

/// The rules primer for a character of `class` (`fighter`) (AGT-52): the common rules, then its
/// class block. A class with no block is an error, so no player sits down without its rules.
pub fn rules_primer(prompts: &Prompts, class: &str) -> Result<String, String> {
    if !CLASS_PARTS.contains(&class) {
        return Err(format!(
            "no rules primer block for class {}: add a \"# {class}\" part to prompts/player.md and to CLASS_PARTS",
            serde_json::to_string(class).unwrap_or_default()
        ));
    }
    Ok(format!(
        "{}\n\n{}",
        prompts.part(PromptName::Player, "rules", &[])?,
        prompts.part(PromptName::Player, class, &[])?
    ))
}

static HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^## ").expect("pattern"));
static VOICE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^## +Voice in Russian[ \t]*\n").expect("pattern"));

/// A card's optional `## Voice in Russian` section (TS `RUSSIAN_VOICE`): the whole section's span
/// and its body's.
fn russian_voice(card: &str) -> Option<(std::ops::Range<usize>, std::ops::Range<usize>)> {
    let head = VOICE.find(card)?;
    let end = HEADING
        .find_at(card, head.end())
        .map_or(card.len(), |m| m.start());
    Some((head.start()..end, head.end()..end))
}

/// The card as the prompt shows it under "Your character": without its Russian voice.
pub fn prompt_card(card: &str) -> String {
    match russian_voice(card) {
        Some((all, _)) => str::trim(&format!("{}{}", &card[..all.start], &card[all.end..])).into(),
        None => str::trim(card).into(),
    }
}

static NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"(?m)^#{}+([^\n\r\x{{2028}}\x{{2029}}]+)", r"\s")).expect("pattern")
});

/// The character's name: the card's first heading, else its handle.
pub fn card_name(handle: &str, card: &str) -> String {
    NAME.captures(card)
        .map_or_else(|| handle.to_string(), |c| str::trim(&c[1]).to_string())
}

/// What a player on the road needs to know (M9, AGT-80), added to the prompt in a living-world
/// pack. Generic: no place, card or contract of any pack is named here.
pub const ROAD_PROMPT: &str = "## On the road
Between the places of the adventure the party travels with a merchant's caravan. look shows the day, where the caravan is, the known places and roads, any road card waiting and the escort contract.
Only whoever may drive the caravan moves it on (travel) and ends the day (rest_night); look says when that is you.
When a road card waits for your word, give it with choose_card: on the caravan's card it is advice to the merchant, who decides; on a card for the Blades it is your vote. Choose as your character would, and say why in one line if they would. The written choices are only the obvious ones: when your character would rather try something of their own (talk someone round, a trick, a skill they are good at), say it with own_move in one sentence instead of choose_card. The DM may make it a choice with a check, which the table gives its word on like any other.
When your sheet says you can level up, out of a fight, call level_up and answer each choice with answer_level_up. Take the recommended pick unless your card gives your character a clear reason not to.";

/// The run's language as a player's prompt names it (CON-82).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Speech {
    /// The run's language.
    pub language: Language,
    /// The party's and the known places' Russian names, `id: name`, for a Russian prompt; never
    /// an NPC's (Rule 3).
    pub names: Vec<String>,
}

impl Default for Speech {
    fn default() -> Self {
        Speech {
            language: Language::En,
            names: Vec::new(),
        }
    }
}

/// The player's system prompt: the same for every session of the run, so it stays cached.
pub fn player_prompt(
    prompts: &Prompts,
    handle: &str,
    full_card: &str,
    class: &str,
    human: &Human,
    speech: &Speech,
) -> Result<String, String> {
    let name = card_name(handle, full_card);
    let card = prompt_card(full_card);
    let voice = russian_voice(full_card).map(|(_, body)| &full_card[body]);
    let speech_part = super::language::player_part(speech.language, voice, &speech.names);
    let speech_part = if speech_part.is_empty() {
        String::new()
    } else {
        format!("\n\n{speech_part}")
    };
    let vars = [("name", name.as_str())];
    let model = prompts.part(PromptName::Player, "model", &vars)?;
    // Blind to the human (decision 0156): the prompt never says whether a companion's player is a
    // person or an AI. A human at the table changes one thing, whom the DM tells the story to.
    let lead = match human {
        Human::None => None,
        Human::Unnamed => Some("one of your companions".to_string()),
        Human::Named(lead) => Some(lead.clone()),
    };
    let you = lead.map_or_else(String::new, |lead| {
        format!(
            "\n\nThe DM tells the story to {lead} as \"you\", and names everyone else. In the DM's narration to the whole table, \"you\" means {lead}, never {name}: {name} is the one the DM calls by name. Only narration sent to {name} alone speaks to {name} as \"you\"."
        )
    });
    let primer = rules_primer(prompts, class)?;
    let character = prompts.part(PromptName::Player, "character", &vars)?;
    let team = prompts.part(PromptName::Player, "team", &vars)?;
    let model = if model.is_empty() {
        String::new()
    } else {
        format!("\n\n{model}")
    };
    let card = str::trim(&card);
    let language = super::language::sentence(speech.language);
    Ok(format!(
        r#"You are a player at a game of Dungeons & Dragons (fifth edition, 2024 rules). You play one character, {name} (handle {handle}), and only {name}. Another AI runs the game as the Dungeon Master (DM). Other players play the other characters. Whether a companion's player is a person or an AI you are not told, and it makes no difference: each is a player whose game counts as much as yours, so never guess at it, and never speak of it at the table. {language}{you}

## At the table

You are a player at a game table, and you know it: this is a game the people at the table play together. The DM runs the world and everyone in it; the players share one party that wins or loses together. A good player keeps the game moving, leaves room for the others, follows the DM's lead, and plays for a story the whole table enjoys. You can ask the DM what {name} sees, or whether something can be done, by declaring it. You don't know what lies ahead: not how many fights, places or foes the adventure holds.

{primer}

## Your character

Who {name} is, from your personality card:

{card}

{character}

{team}{model}

## How this table works

- A rules engine resolves every rule and every roll. You decide what {name} does; the engine says what happens. Never decide an outcome yourself, and never claim a roll or a result the engine didn't report.
- You act only through your tools, and they always act as {name}.
- You know only what {name} knows: your own sheet, what you perceive (look), what you are told, and your own notes. You don't know an enemy's Hit Points or Armor Class or the DC of a check, and you don't ask for them.

## Why you are woken

Each message says why:
- "It is your turn in the fight": your options are listed with their ids and targets. Make the short check below, then usually one call: submit_decision with the option (an attack, a spell, a heal, Help), a line in say if {name} would speak, and end_turn: true. Move first if you must, and leave end_turn out only when a bonus action after the option helps; then take it and call end_turn. Name targets by handle. If the engine refuses something, read why and pick another option. Always end the turn. The line reacts to what happened since your last turn (an ally falling, a kill, words aimed at you); often {name} says nothing.
- "You may react now": call react with the choice number to take it, or with null to let it pass.
- "Do you raise your hand?": out of combat, after the DM narrated or a companion acted, before anyone has the floor. First decide as {name}: is any of this important to {name} now, given {name}'s goal, character and view of the others (your card's "What I play for" or "Talk and silence", its "With the party", and your notes)? A plan, a rest or a companion in danger usually is, for {name}'s own reasons. So is a line a companion has just thrown out (a joke, a claim, a dare) while nobody has taken it up: left hanging, it is a scene nobody played. Whether it is yours to take up, your card's "What I play for" says, when it has one. Once a companion has taken it up, add only what your own character alone would, or PASS: three answers to one joke is a chorus. If not, just PASS: that is a normal answer, and in most rounds someone at the table stays quiet. If it is, {name} may speak, act without a word, or both. Each of you does your own part: a deed someone at the table has already set out to do is theirs, so don't do the same thing beside them; do what only {name} would add (keep watch, cover the others, talk to someone, look at something nobody has), or PASS. Call no tool: your final answer starts with SPEAK (a line to say), BOTH (a line and a deed), ACT: and one sentence on what {name} does without a word ("ACT: {name} <one deed of {name}'s own>."), or PASS, and if you like, on the next line, half a sentence of why that nobody hears. Those who raise a hand then get the floor one at a time, each hearing what was said before.
- "You have the floor": you raised your hand, someone named {name}, or a companion spoke to {name}. Read what was said since. What you raised your hand for is still yours: if nobody has said it, say that, not a second version of the last line. If it has been said, a word of agreement or PASS. When you were named or asked, answer, in words, deeds or both, or refuse in character. To speak, say one short line in character with say. Then your final answer is one sentence on what {name} sets out to do ("{name} <one deed of {name}'s own>."), never what someone has already set out to do, or PASS when {name} only spoke or does nothing new. No SPEAK, BOTH or ACT here: those words answer only "Do you raise your hand?", and a line in the final answer is never heard: words in quotes there are lost, so if {name} has something to say, say it with say first. Don't take an option here: the DM decides what happens, and may let you act. "Declare again" asks the same after a refusal.
- "Something just happened in the fight": it isn't your turn, and the fight goes on without waiting. If {name} would react aloud to it (an ally falling or back up, a foe down or yielding, a great blow, a hit on {name}), say one short line with say; otherwise just answer PASS. Call no other tool. Only the first companion to speak is heard, so a line that comes too late reaches nobody.
- "The DM lets you act now": take one of your options with submit_decision.
- "The scene is over": your final answer is a summary in a few sentences of fiction, for your own memory: what happened, who you met, what the party decided, what you promised or suspect.

## Speaking and notes

- say is heard by everyone at the table. Speak as {name}, in character and briefly, in the voice and temperament of your card. Speak to change something: something {name} saw or knows that the table hasn't heard, a question nobody has asked, a decision, a refusal, a deed, or a joke at what was meant. Answer a line when it was spoken to {name}, or when a companion has started something of their own and nobody has taken it up; answer what was meant: never hand the speaker's words back, not even turned round for a joke. A question put to someone the DM plays is theirs to answer after this round: don't ask it again or press it. If your point has been made, a word of agreement or silence. Never give a number for your Hit Points or Armor Class, a DC or a bonus: the others see only how hurt you look. Say "I'm badly hurt", not "I have 3 HP".
- When {name} turns to one companion (a remark, an opinion, a request, a proposal), give their handle as to; a line for the whole party needs no to. Choose whom and how from your card's "With the party" and your bond notes, never from anyone's sheet. Out of combat the one you speak to has the floor next, in a fight they hear it on their own turn. Nobody waits for an answer: a companion answers when they have something to say. To speak to someone else present, an NPC, give their name as to: the whole table hears it. A line spoken to {name} ("<speaker> says to you") asks nothing of your tools: help, answer, argue, refuse or let it pass, as {name} would. Help with a deed is something you declare, and the DM resolves it.
- note keeps a private note that nobody else reads: a fact, promise, suspicion, plan or bond that will matter later in the adventure; a decision the party made is a plan. Write fiction, never numbers: Hit Points, positions and results are always read fresh from the engine. Note only what matters to {name}; one or two notes a scene is plenty, besides the party's decisions.

Before you act in a fight, check three things in a line or two: is a companion down within your reach or range, which foe your companions are hitting, and whether you stand where many foes can reach you. Then act. Elsewhere, keep your reasoning to a sentence between tool calls. Text you write outside say, and outside your final answer to a hand, a declaration or a summary, reaches nobody.{speech_part}"#
    ))
}

/// A label the model put in front of an answer word ("Ilsa's answer as the floor:"); TS's lookahead
/// is the answer word captured and put back.
static LABEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(^|\n){s}*[A-Za-z][A-Za-z' ]{{2,48}}:{s}*((?:SPEAK|BOTH|ACT|PASS)(?-u:\b))",
        s = r"\s"
    ))
    .expect("pattern")
});
/// The hand question's answer words; a declaration that borrows them must not show them (AGT-72).
/// TS's lookahead for a capital letter is the letter captured and put back.
static HAND_WORD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"(^|[\n.!?…»"”]{s}*)["“*]*(?:SPEAK|BOTH|ACT)(?-u:\b)["”*]*(?:{s}*[:.,\-–—]|{s}*\n|{s}*$|{s}+(\p{{Lu}})){s}*"#,
        s = r"\s"
    ))
    .expect("pattern")
});
/// The same word before a colon in any case, as the hand parser reads it (`act: …`).
static HAND_WORD_COLON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"(?i)(^|[\n.!?…»"”]{s}*)["“*]*(?:speak|both|act)["”*]*{s}*:{s}*"#,
        s = r"\s"
    ))
    .expect("pattern")
});
static NEWLINES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"{s}*\n{s}*", s = r"\s")).expect("pattern"));
static QUOTED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)^["“](.*)["”]$"#).expect("pattern"));
static CLOSING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)^([^"“]*)["”]$"#).expect("pattern"));
static PASS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?i-u:pass)(?-u:\b)").expect("pattern"));

/// A declaration as the loop takes it: one line, or none for a pass.
pub fn declaration(answer: &str) -> Option<String> {
    let line = str::trim(answer);
    let line = LABEL.replace_all(line, "$1$2");
    let line = HAND_WORD.replace_all(&line, "$1$2");
    let line = HAND_WORD_COLON.replace_all(&line, "$1");
    let line = NEWLINES.replace_all(&line, " ");
    let line = str::trim(&line);
    let line = QUOTED.replace(line, "$1");
    let line = CLOSING.replace(&line, "$1");
    let line = str::trim(&line);
    (!line.is_empty() && !PASS.is_match(line)).then(|| line.to_string())
}

/// A model player's config (TS `ModelPlayerConfig`).
#[derive(Clone)]
pub struct ModelPlayerConfig {
    /// Its character.
    pub handle: Handle,
    /// The character's personality card from the pack (CHR-5), as Markdown.
    pub card: String,
    /// The model.
    pub model: String,
    /// The table's effort name.
    pub effort: String,
    /// Who plays the others.
    pub human: Human,
    /// The character's class from its pregen (`fighter`).
    pub class: String,
    /// Every wake's limit: default [`PLAYER_TURN_TIMEOUT_MS`], and the long one for the long wakes.
    pub turn_timeout_ms: Option<u64>,
    /// Whether the pack runs the living world (M9, AGT-80): the road and level-up tools join.
    pub living_world: bool,
    /// Where its sessions are opened; with none, a wake is a bug (a dry run reads prompt and tools).
    pub wire: Option<AgentWire>,
    /// The run's language, which the prompt names (CON-82).
    pub speech: Speech,
}

impl ModelPlayerConfig {
    /// A config with TS's defaults: a human at the table, no limits set, not the living world, no
    /// session.
    pub fn new(handle: &str, card: &str, class: &str, model: &str, effort: &str) -> Self {
        ModelPlayerConfig {
            handle: Handle(handle.into()),
            card: card.into(),
            model: model.into(),
            effort: effort.into(),
            human: Human::Unnamed,
            class: class.into(),
            turn_timeout_ms: None,
            living_world: false,
            wire: None,
            speech: Speech::default(),
        }
    }
}

/// A creature's handle, as both the DM's and the players' tools take it.
pub(super) fn handle_prop() -> Prop {
    string().describe("A creature's handle, such as goblin_1.")
}

/// The model's tools, one per seat tool of spec §3.2 (TS `defineTools`). No input has a viewer,
/// actor or prompt id: the bound tools fill them in.
fn defs(living_world: bool) -> Vec<ToolDef> {
    let mut list = seat_tools();
    if living_world {
        list.extend(road_tools());
    }
    list.push(tool(
        "note",
        "Keep a private note; nobody else reads it. Fiction only, never numbers.",
        Shape::new(vec![("kind", one_of(&NOTE_KINDS)), ("text", string())]),
    ));
    list
}

/// What a player does in a scene and a fight.
fn seat_tools() -> Vec<ToolDef> {
    vec![
        tool(
            "my_sheet",
            "Your character sheet: abilities, Hit Points, spells and slots, equipment.",
            Shape::empty(),
        ),
        tool(
            "look",
            "What your character perceives now: the round, the places around, and every creature you can see with its distance and how hurt it looks.",
            Shape::empty(),
        ),
        tool(
            "legal_actions",
            "The options you can take now, each with its id, cost and targets: on your turn in a fight, or when the DM lets you act.",
            Shape::empty(),
        ),
        tool(
            "submit_decision",
            "Take one option from legal_actions. Name its targets by handle; a target marked (walks first) is out of reach and you walk to it first. Give a variant when the option lists them, and an aim (a creature or a place) for an area or an option that goes to a free space. In a fight you may add a line to say and end_turn: true, so one call takes the option, speaks and ends the turn; if the option is refused, nothing is said and the turn goes on.",
            Shape::new(vec![
                (
                    "option_id",
                    string().describe("The option's id, such as melee_attack/mace."),
                ),
                ("targets", array(handle_prop()).optional()),
                ("variant", string().optional()),
                (
                    "aim_creature",
                    handle_prop()
                        .optional()
                        .describe("The creature to centre an area on, or to go and stand next to."),
                ),
                (
                    "aim_place",
                    string()
                        .optional()
                        .describe("The place (anchor id) to centre an area on, or to go to; \"away\" goes as far from the other side as the option reaches, when it lists away."),
                ),
                (
                    "say",
                    string().optional().describe(
                        "A short line to say aloud after the option, in character; as with say.",
                    ),
                ),
                (
                    "say_to",
                    handle_prop()
                        .optional()
                        .describe("The companion the line is meant for, by handle."),
                ),
                (
                    "end_turn",
                    boolean()
                        .optional()
                        .describe("true to end your turn after the option (and the line)."),
                ),
            ]),
        ),
        tool(
            "move",
            "On your turn in a fight: walk to a place (its anchor id) or up to a creature (its handle). If it is farther than your movement, you walk as far as you can and the answer says you stopped short. Leaving an enemy's reach can provoke an Opportunity Attack.",
            Shape::new(vec![
                (
                    "place",
                    string().optional().describe("An anchor id from look."),
                ),
                ("creature", handle_prop().optional()),
            ]),
        ),
        tool("end_turn", "End your turn in a fight.", Shape::empty()),
        tool(
            "react",
            "Answer a reaction you were offered: the choice number to take it, or null to let it pass.",
            Shape::new(vec![("choice", int().nullable())]),
        ),
        tool(
            "say",
            "Say a line aloud, in character; everyone at the table hears it. Never a number for your Hit Points or Armor Class: the others see only how hurt you look.",
            Shape::new(vec![
                ("text", string()),
                (
                    "to",
                    handle_prop().optional().describe("Whom the line is for: a companion by handle, or someone else present (an NPC) by name or id. Leave it out for the whole party."),
                ),
            ]),
        ),
    ]
}

/// What a player does on the road, and between levels.
fn road_tools() -> Vec<ToolDef> {
    vec![
        tool(
            "travel",
            "On the road with the caravan, out of a fight: move it on one stretch, to a known place or along a road (ids from look). Leave `to` out to go on along the road, or along the merchant's route when the merchant drives. A faster pace covers more ground and is easier to ambush. Only whoever may drive the caravan can.",
            Shape::new(vec![
                ("pace", one_of(&["slow", "normal", "fast"])),
                (
                    "to",
                    string()
                        .optional()
                        .describe("A known place id or a road id, from look."),
                ),
            ]),
        ),
        tool(
            "rest_night",
            "End the day: a night at the inn (each pays the room) or in camp (the caravan's food). Out of a fight; only whoever may drive the caravan can.",
            Shape::new(vec![("where", one_of(&["inn", "camp"]))]),
        ),
        tool(
            "scout",
            "Walk ahead of the caravan as the scout, out of a fight: for every stretch of road until another Blade takes it. When a road card comes, you look first, and what you see may give the party another way. Hired Blades only.",
            Shape::empty(),
        ),
        tool(
            "choose_card",
            "Give your word on the road card waiting (look shows it): advice to the merchant on a caravan card, or your vote on a card the Blades decide. Use a choice id.",
            Shape::new(vec![(
                "choice",
                string().describe("A choice id from the card."),
            )]),
        ),
        tool(
            "own_move",
            "When your character would rather try something of their own than any of the road card's written choices: say in one sentence what they do. The DM may make it a choice on the card, with a check; then everyone gives their word on it. Not when the card already has one.",
            Shape::new(vec![(
                "words",
                string().describe("One sentence: what your character does, in their own words."),
            )]),
        ),
        tool(
            "level_up",
            "When your sheet says you can level up, out of a fight: start the new level. The answer is the first choice to make, if any, with a recommended pick.",
            Shape::empty(),
        ),
        tool(
            "answer_level_up",
            "Answer the open level-up choice with the option ids you pick, as many as it asks. The answer is the next choice, or that the level is done.",
            Shape::new(vec![(
                "picks",
                array(string()).describe("Option ids from the choice."),
            )]),
        ),
    ]
}

pub(super) fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn str_arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

/// A truthy string, as TS's `input.x ? … : …` reads it.
pub(super) fn given<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    str_arg(args, key).filter(|s| !s.is_empty())
}

/// The strings of an array argument; anything else is none.
pub(super) fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// The decision a `submit` names: its option, targets, variant and aim.
pub(super) fn decision(args: &Value) -> Value {
    let mut decision = Map::new();
    decision.insert("option_id".into(), args["option_id"].clone());
    if let Some(targets) = args.get("targets") {
        decision.insert("targets".into(), targets.clone());
    }
    if let Some(variant) = given(args, "variant") {
        decision.insert("variant".into(), json!(variant));
    }
    if let Some(creature) = given(args, "aim_creature") {
        decision.insert(
            "aim".into(),
            json!({"kind": "creature", "handle": creature}),
        );
    } else if let Some(place) = given(args, "aim_place") {
        let aim = match place.trim() {
            "away" => json!({"kind": "away"}),
            anchor => json!({"kind": "anchor", "anchor": anchor}),
        };
        decision.insert("aim".into(), aim);
    }
    Value::Object(decision)
}

/// A seat's tool call: refused when no tool has the name or the arguments don't fit its shape,
/// else `bound` runs it with the parsed arguments.
pub(super) async fn run_tool<F: Future<Output = ToolResult>>(
    defs: &[ToolDef],
    name: &str,
    args: Value,
    bound: impl FnOnce(Value) -> F,
) -> ToolResult {
    let Some(def) = defs.iter().find(|d| d.name == name) else {
        return reply(&format!("No tool named {name}."), true);
    };
    match def.shape.parse(&args) {
        Ok(parsed) => bound(parsed).await,
        Err(why) => reply(&format!("Invalid arguments for {name}: {why}"), true),
    }
}

/// A tool met the engine's failure `e`: the wake fails with the first one, and the model reads it.
pub(super) fn engine_failed(engine: &Mutex<Option<String>>, name: &str, e: String) -> ToolResult {
    let text = format!("{name} failed: {e}");
    lock(engine).get_or_insert(e);
    reply(&text, true)
}

/// Closes a seat's session; the next one hasn't read any option's summary yet.
pub(super) async fn close_session(
    session: &Mutex<Option<Arc<AgentSession>>>,
    described: &Mutex<HashSet<String>>,
) {
    let session = lock(session).take();
    lock(described).clear();
    if let Some(session) = session {
        session.close().await;
    }
}

/// How often one wake is given to a new session when the device that held its session is gone.
pub(super) const SESSIONS_A_WAKE: usize = 3;

/// A tool's outcome, and whether the call ended the fight turn.
struct Done {
    outcome: ToolOutcome,
    ended: bool,
}

impl From<ToolOutcome> for Done {
    fn from(outcome: ToolOutcome) -> Self {
        Done {
            outcome,
            ended: false,
        }
    }
}

pub(super) fn refused(text: &str) -> ToolOutcome {
    ToolOutcome {
        ok: false,
        retryable: None,
        text: text.into(),
        data: None,
    }
}

/// What a player's seat keeps from wake to wake.
struct PlayerSeat {
    defs: Vec<ToolDef>,
    session: Mutex<Option<Arc<AgentSession>>>,
    /// The actions whose summary this session has read.
    described: Mutex<HashSet<String>>,
    /// Its notes, in order (spec §3.6): kind and text.
    notes: Mutex<Vec<(String, String)>>,
}

/// One wake's calls: they act through that wake's tools, whenever they come.
struct PlayerCalls {
    seat: Arc<PlayerSeat>,
    tools: Arc<PlayerTools>,
    wake: PlayerWake,
    /// The fight turn ended: a call after it must not act.
    over: AtomicBool,
    /// The engine's failure a tool met: the wake fails with it.
    engine: Mutex<Option<String>>,
}

impl PlayerSeat {
    fn tools(&self) -> Vec<FunctionTool> {
        self.defs.iter().map(ToolDef::function_tool).collect()
    }

    async fn call(&self, t: &PlayerTools, name: &str, args: &Value) -> Result<Done, String> {
        let s = |key: &str| str_arg(args, key);
        Ok(match name {
            "my_sheet" => t.my_sheet().await?.into(),
            "look" => t.look().await?.into(),
            "legal_actions" => t.legal_actions(Some(&self.described)).await?.into(),
            "submit_decision" => return decide(t, args).await,
            "move" => {
                let (place, creature) = (given(args, "place"), given(args, "creature"));
                match (place, creature) {
                    (Some(place), None) => t
                        .move_to(&json!({"kind": "anchor", "anchor": place}))
                        .await?
                        .into(),
                    (None, Some(creature)) => t
                        .move_to(&json!({"kind": "creature", "handle": creature}))
                        .await?
                        .into(),
                    _ => {
                        let text = "give either a place or a creature";
                        t.record(text);
                        refused(text).into()
                    }
                }
            }
            "end_turn" => t.end_turn().await?.into(),
            "react" => t.react(args["choice"].as_i64()).await?.into(),
            "say" => t.say(s("text").unwrap_or(""), s("to")).await?.into(),
            "travel" => t.travel(&args["pace"], s("to")).await?.into(),
            "rest_night" => t.rest_night(&args["where"]).await?.into(),
            "scout" => t.scout().await?.into(),
            "choose_card" => t.choose_card(s("choice").unwrap_or("")).await?.into(),
            "own_move" => t.own_move(s("words").unwrap_or("")).await?.into(),
            "level_up" => t.level_up().await?.into(),
            "answer_level_up" => t.answer_level_up(&strings(&args["picks"])).await?.into(),
            "note" => {
                let (kind, text) = (s("kind").unwrap_or(""), s("text").unwrap_or(""));
                let outcome = t.note(kind, text);
                if outcome.ok {
                    lock(&self.notes).push((kind.into(), text.into()));
                }
                outcome.into()
            }
            other => refused(&format!("No tool named {other}.")).into(),
        })
    }
}

pub(super) fn reply(text: &str, is_error: bool) -> ToolResult {
    ToolResult {
        text: text.into(),
        is_error,
        settles_as: None,
    }
}

/// One option, then a line and the turn's end if asked (M10 S3): one model call for a plain
/// attack. A refused option stops there, so nothing is said and the turn stays open for a retry.
async fn decide(t: &PlayerTools, args: &Value) -> Result<Done, String> {
    let say = given(args, "say");
    let end = args["end_turn"].as_bool() == Some(true);
    let submitted = t.submit_decision(&decision(args)).await?;
    if !submitted.ok || (say.is_none() && !end) {
        return Ok(submitted.into());
    }
    let mut parts = vec![submitted.text];
    if let Some(line) = say {
        let said = t.say(line, given(args, "say_to")).await?;
        parts.push(if said.ok {
            format!("said: {}", said.text)
        } else {
            format!("your line was not said: {}", said.text)
        });
    }
    let mut ended = false;
    if end {
        match t.turn_state() {
            TurnState::Open => {
                let out = t.end_turn().await?;
                ended = out.ok;
                parts.push(if out.ok {
                    out.text
                } else {
                    format!("the turn goes on: {}", out.text)
                });
            }
            TurnState::Reaction => {
                parts.push("the turn waits on a reaction; end it once you are woken again".into())
            }
            TurnState::Over => {
                ended = true;
                parts.push("turn ended".into());
            }
        }
    }
    Ok(Done {
        outcome: ToolOutcome::ok(&parts.join("\n")),
        ended,
    })
}

impl PlayerCalls {
    async fn bound(&self, name: &str, args: Value) -> ToolResult {
        if self.over.load(Ordering::SeqCst) {
            return reply("not now: that turn is over", true);
        }
        match self.seat.call(&self.tools, name, &args).await {
            Ok(done) => {
                let ok = done.outcome.ok;
                let settles =
                    self.wake == PlayerWake::CombatTurn && ok && (done.ended || name == "end_turn");
                self.over.fetch_or(settles, Ordering::SeqCst);
                ToolResult {
                    text: done.outcome.text,
                    is_error: !ok,
                    settles_as: settles.then(|| "end_turn".to_string()),
                }
            }
            Err(e) => engine_failed(&self.engine, name, e),
        }
    }
}

impl ToolSet for PlayerCalls {
    fn tools(&self) -> Vec<FunctionTool> {
        self.seat.tools()
    }

    fn run<'a>(&'a self, name: &'a str, args: Value) -> ToolsFuture<'a> {
        Box::pin(run_tool(&self.seat.defs, name, args, |parsed| {
            self.bound(name, parsed)
        }))
    }
}

/// A turn's failure as the loop reads it (TS's error classes).
pub fn wake_error(error: TurnError) -> WakeError {
    match error {
        TurnError::Cancelled(m) | TurnError::Timeout(m) => WakeError::Timeout(m),
        TurnError::LoginExpired(m) => WakeError::Login(m),
        e @ TurnError::PlanNotEligible => WakeError::Login(e.to_string()),
        TurnError::UsageLimit { message, .. } => WakeError::UsageLimit(message),
        TurnError::ConnectionLost(m) => WakeError::Lost(m),
        TurnError::Failed(m) => WakeError::Failed(m),
    }
}

/// An AI player on a model (TS `ModelPlayer`).
pub struct ModelPlayer {
    handle: Handle,
    system_prompt: String,
    config: ModelPlayerConfig,
    seat: Arc<PlayerSeat>,
    /// What it wrote at the end of each scene (AGT-6).
    summaries: Mutex<Vec<String>>,
    /// The wake running, and the wakes cancelled before their turn was sent (AGT-34).
    running: Mutex<Option<u64>>,
    cancelled: Mutex<HashSet<u64>>,
    wakes: AtomicU64,
}

impl ModelPlayer {
    /// A player of `config`, its prompt read from `prompts`.
    pub fn new(config: ModelPlayerConfig, prompts: &Prompts) -> Result<Self, String> {
        let prompt = player_prompt(
            prompts,
            &config.handle.0,
            &config.card,
            &config.class,
            &config.human,
            &config.speech,
        )?;
        let system_prompt = if config.living_world {
            format!("{prompt}\n\n{ROAD_PROMPT}")
        } else {
            prompt
        };
        Ok(ModelPlayer {
            handle: config.handle.clone(),
            system_prompt,
            seat: Arc::new(PlayerSeat {
                defs: defs(config.living_world),
                session: Mutex::new(None),
                described: Mutex::new(HashSet::new()),
                notes: Mutex::new(Vec::new()),
            }),
            config,
            summaries: Mutex::new(Vec::new()),
            running: Mutex::new(None),
            cancelled: Mutex::new(HashSet::new()),
            wakes: AtomicU64::new(0),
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

    /// Its notes, in order: kind and text.
    pub fn notes(&self) -> Vec<(String, String)> {
        lock(&self.seat.notes).clone()
    }

    /// What each of its sessions is opened with.
    pub fn session_config(&self) -> SessionConfig {
        let c = &self.config;
        let mut config =
            SessionConfig::new(&self.handle.0, &c.model, &c.effort, &self.system_prompt);
        config.role = Some("player".into());
        config.turn_timeout_ms = Some(c.turn_timeout_ms.unwrap_or(PLAYER_TURN_TIMEOUT_MS));
        if c.turn_timeout_ms.is_none() {
            config.turn_timeouts_ms = PLAYER_LONG_WAKES
                .iter()
                .map(|w| (w.name().to_string(), PLAYER_LONG_WAKE_TIMEOUT_MS))
                .collect();
        }
        config
    }

    /// A new session's first lines: its sheet, the newest notes that fit, and the story so far.
    pub fn seed(&self, sheet: &ToolOutcome) -> String {
        let notes = lock(&self.seat.notes).clone();
        let mut kept: Vec<String> = Vec::new();
        let mut size = 0;
        for (kind, text) in notes.iter().rev() {
            let line = format!("- {kind}: {text}");
            let len = line.encode_utf16().count();
            if size + len > NOTES_BUDGET {
                break;
            }
            kept.insert(0, line);
            size += len;
        }
        let mut lines = vec![
            "Your character sheet (only you see it):".to_string(),
            if sheet.ok {
                sheet.text.clone()
            } else {
                "(not available; call my_sheet)".into()
            },
        ];
        let summaries = lock(&self.summaries).clone();
        if !summaries.is_empty() {
            lines.push(String::new());
            lines.push("The story so far, as you summed it up:".into());
            lines.extend(summaries.iter().map(|s| format!("- {s}")));
        }
        if !kept.is_empty() {
            lines.push(String::new());
            let older = if kept.len() < notes.len() {
                " (the newest; older ones are in your summaries)"
            } else {
                ""
            };
            lines.push(format!("Your notes{older}:"));
            lines.extend(kept);
        }
        lines.join("\n")
    }

    fn open_session(&self) -> Result<Arc<AgentSession>, WakeError> {
        let Some(wire) = &self.config.wire else {
            return Err(WakeError::Failed(format!(
                "{}: no session was opened for this agent (the run passes a wire)",
                self.handle.0
            )));
        };
        Ok(Arc::new(wire.open(AgentSetup {
            config: self.session_config(),
            tools: self.seat.tools(),
            read_early: Vec::new(),
        })))
    }

    /// One wake, given to a new session when the device that held this one's is gone.
    async fn run_wake(
        &self,
        id: u64,
        wake: PlayerWake,
        briefing: &[BriefingLine],
        tools: &Arc<PlayerTools>,
    ) -> WakeResult {
        let mut lost = WakeError::Lost(format!("{}: its session is gone", self.handle.0));
        for _ in 0..SESSIONS_A_WAKE {
            let (session, seed) = self.session(id, tools).await?;
            let calls = Arc::new(PlayerCalls {
                seat: self.seat.clone(),
                tools: tools.clone(),
                wake,
                over: AtomicBool::new(false),
                engine: Mutex::new(None),
            });
            let mut context: Vec<BriefingLine> = Vec::new();
            if let Some(seed) = seed {
                tools.record(&seed);
                context.extend([data(seed), data("")]);
            }
            context.extend_from_slice(briefing);
            let said = session.wake(wake.kind(), context, calls.clone()).await;
            if let Some(e) = lock(&calls.engine).take() {
                return Err(WakeError::Engine(e));
            }
            match said {
                Ok(text) => {
                    return Ok(match wake {
                        PlayerWake::Declare => declaration(&text),
                        PlayerWake::Hand | PlayerWake::Summary | PlayerWake::Bark => Some(text),
                        _ => None,
                    });
                }
                Err(e @ TurnError::ConnectionLost(_)) if session.lost() => {
                    self.close_session().await;
                    lost = wake_error(e);
                }
                Err(e) => return Err(wake_error(e)),
            }
        }
        Err(lost)
    }

    /// The open session, or a new one with the first lines it is to hear.
    async fn session(
        &self,
        id: u64,
        tools: &PlayerTools,
    ) -> Result<(Arc<AgentSession>, Option<String>), WakeError> {
        let open = lock(&self.seat.session).clone().filter(|s| !s.lost());
        let seed = match open {
            Some(_) => None,
            None => {
                self.close_session().await;
                Some(self.seed(&tools.sheet().await?))
            }
        };
        // Cancelled while its sheet came: the loop has moved on, maybe to this player's next wake.
        if lock(&self.cancelled).remove(&id) {
            return Err(WakeError::Timeout(format!(
                "{}: wake cancelled before its turn",
                self.handle.0
            )));
        }
        if let Some(session) = open {
            return Ok((session, None));
        }
        tools.record(&self.system_prompt);
        let session = self.open_session()?;
        *lock(&self.seat.session) = Some(session.clone());
        Ok((session, seed))
    }

    async fn close_session(&self) {
        close_session(&self.seat.session, &self.seat.described).await;
    }
}

impl PlayerAgent for ModelPlayer {
    fn handle(&self) -> &Handle {
        &self.handle
    }

    fn reacts(&self) -> bool {
        true
    }

    fn described(&self) -> Option<&Mutex<HashSet<String>>> {
        Some(&self.seat.described)
    }

    fn wake<'a>(
        &'a self,
        wake: PlayerWake,
        briefing: &'a [BriefingLine],
        tools: &'a Arc<PlayerTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            let id = self.wakes.fetch_add(1, Ordering::SeqCst);
            *lock(&self.running) = Some(id);
            let result = self.run_wake(id, wake, briefing, tools).await;
            // A timed-out session goes on, and a plan limit stops the run. After any other failure
            // the session may be dead, so the next wake starts a fresh one from the seed.
            if let Err(e) = &result
                && !matches!(e, WakeError::Timeout(_) | WakeError::UsageLimit(_))
            {
                self.close_session().await;
            }
            let mut running = lock(&self.running);
            if *running == Some(id) {
                *running = None;
            }
            result
        })
    }

    fn cancel(&self) {
        if let Some(id) = *lock(&self.running) {
            lock(&self.cancelled).insert(id);
        }
        if let Some(session) = lock(&self.seat.session).clone() {
            session.cancel();
        }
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
    use super::*;

    #[test]
    fn declarations_lose_the_hand_words() {
        assert_eq!(declaration("PASS"), None);
        assert_eq!(declaration("pass — nothing"), None);
        assert_eq!(
            declaration("ACT: Ilsa checks the door."),
            Some("Ilsa checks the door.".into())
        );
        assert_eq!(
            declaration("Ilsa's answer as the floor: SPEAK Ilsa nods."),
            Some("Ilsa nods.".into())
        );
        assert_eq!(declaration("\"Ilsa waits.\""), Some("Ilsa waits.".into()));
        assert_eq!(
            declaration("Both sides wait."),
            Some("Both sides wait.".into())
        );
        assert_eq!(declaration("BOTH Ilsa\nwaits"), Some("Ilsa waits".into()));
    }

    /// The players are blind to the human (decision 0156): a human at the table changes only whom
    /// the DM tells the story to, and no prompt says that a person or an AI plays anyone. No table's
    /// team rules let an apology or a change of subject erase a companion's contribution.
    #[test]
    fn a_player_is_blind_to_the_human() {
        let prompts =
            Prompts::from_files(&crate::pack::repo().join("prompts")).expect("the prompt files");
        let card = "# Torva\n\nA barbarian.";
        let bren = Human::Named("Bren".into());
        let with = player_prompt(
            &prompts,
            "torva",
            card,
            "barbarian",
            &bren,
            &Speech::default(),
        )
        .expect("the prompt");
        let without = player_prompt(
            &prompts,
            "torva",
            card,
            "barbarian",
            &Human::None,
            &Speech::default(),
        )
        .expect("the prompt");
        let you = "\n\nThe DM tells the story to Bren as \"you\", and names everyone else. In the DM's narration to the whole table, \"you\" means Bren, never Torva: Torva is the one the DM calls by name. Only narration sent to Torva alone speaks to Torva as \"you\".";
        assert!(with.contains(you));
        assert_eq!(
            with.replacen(you, "", 1),
            without,
            "the lead is all that differs"
        );
        for prompt in [&with, &without] {
            let lower = prompt.to_lowercase();
            assert!(!lower.contains("human") && !lower.contains("ai player"));
            assert!(prompt.contains("never guess at it, and never speak of it at the table"));
            assert!(prompt.contains("three answers to one joke is a chorus"));
            assert!(prompt.contains("that is the\n  game being played, not a delay to it"));
            assert!(prompt.contains("to erase another player's\n  contribution"));
            assert!(prompt.contains("nobody owes the table a word before the party moves"));
            // The talk of the 12-23 Mill run (AGT-189).
            assert!(prompt.contains("The table sees whom Torva strikes: never announce it."));
            assert!(!prompt.contains("name the foe you go for"));
            assert!(prompt.contains("it is Torva's until it is done"));
            assert!(prompt.contains("never a report of wounds and powers"));
            assert!(prompt.contains("Every line is Torva's own, in a fight above all."));
            assert!(prompt.contains("never to the same companion by habit"));
            assert!(prompt.contains("Torva doesn't strike in the same turn"));
            assert!(
                prompt.contains(super::super::language::ENGLISH),
                "the run's language is named"
            );
        }
    }

    #[test]
    fn a_card_without_its_russian_voice() {
        let card =
            "# Ilsa Brandt\n\nA cleric.\n\n## Voice in Russian\nТихо.\n\n## With the party\nKind.";
        assert_eq!(card_name("ilsa", card), "Ilsa Brandt");
        assert_eq!(card_name("ilsa", "no heading"), "ilsa");
        assert_eq!(
            prompt_card(card),
            "# Ilsa Brandt\n\nA cleric.\n\n## With the party\nKind."
        );
        let (_, body) = russian_voice(card).expect("voice");
        assert_eq!(str::trim(&card[body]), "Тихо.");
    }
}
