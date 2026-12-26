//! The DM agent on the table's Responses loop (TS `agents/dm.ts`; M6 spec §3.2, §3.3, §3.6, §3.7).
//! It runs the table through the DM's tools: it narrates, maps the players' words to engine calls,
//! picks checks from the pack or the SRD ladder, moves the story along the skeleton's exits, and
//! remembers what it established in fiction. The engine decides every outcome (Rule 4). One session
//! per scene: the next one starts from the scene's state, its memory and its summaries, with the
//! same system prompt, so the prompt stays cached.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex};

use nat20_seat_contract::{Language, NarratorVoice};
use regex::{NoExpand, Regex};
use serde_json::{Map, Value, json};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

use super::player::{
    OpenSession, close_session, decision, engine_failed, given, handle_prop, lock, refused, reply,
    run_tool, str_arg, strings, wake_error,
};
use super::schema::{
    Prop, Shape, ToolDef, array, boolean, int, nonnegative_int, number, object, one_of,
    positive_int, string, tool,
};
use super::{BoxFuture, DmAgent, WakeError, WakeResult, dm_wake_name, language};
use crate::briefing::BriefingLine;
use crate::pack::adventure::{GOODS_SINCE, PartyMember, StatBlock};
use crate::pack::read::PackText;
use crate::prompts::{PromptName, Prompts};
use crate::responses::{
    FunctionTool, SessionConfig, SessionHandle, ToolResult, ToolSet, ToolsFuture, Written, so_far,
};
use crate::state::{RoadStep, ToolOutcome};
use crate::tools::{DmTools, DriveStep, FightTerms, OwnMoveSpec, SurrenderTerms};
use crate::transcript::DmWake;

/// A DM turn that runs longer falls back to the engine lines alone (spec §6).
pub const DM_TURN_TIMEOUT_MS: u64 = 12_000;
/// The DM's wakes that may run longer: opening a scene, resolving the table's turn, the scene's
/// summary, suggesting cards, picking a road card, and playing a body that is not its owner's.
pub const DM_LONG_WAKE_TIMEOUT_MS: u64 = 30_000;
const DM_LONG_WAKES: [&str; 6] = [
    "scene_open",
    "table_turn",
    "summary",
    "suggest",
    "pick",
    "drive",
];
/// A player's words on a card (AGT-99): a refused own move and its retry rewrite the narration.
const DM_CARD_WORDS_TIMEOUT_MS: u64 = 30_000;

/// What a `drive` call that leaves nothing to decide settles as: any other one goes on.
const DROVE: &str = "drove";

/// The wakes whose settling call also ends the Responses loop with no further call (AGT-149,
/// AGT-137).
pub const DM_STOP_ON: [(&str, &str); 5] = [
    ("drive", DROVE),
    ("narrate", "narrate"),
    ("combat_over", "narrate"),
    ("card", "narrate"),
    ("card_words", "own_move_or_answer"),
];

/// The wakes a successful `narrate` ends for the loop (M10 S2, decision 0053).
pub const DM_SETTLE_ON: [(&str, &str); 7] = [
    ("drive", DROVE),
    ("narrate", "narrate"),
    ("combat_over", "narrate"),
    ("road", "narrate"),
    ("pick", "narrate"),
    ("card", "narrate"),
    ("card_words", "own_move_or_answer"),
];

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

fn ladder() -> String {
    LADDER.map(|n| n.to_string()).join(", ")
}

/// The DM's craft guidance (D10): the craft parts of the `dm` prompt, in file order.
pub fn craft_skills(prompts: &Prompts) -> Result<Vec<(String, String)>, String> {
    prompts
        .part_names(PromptName::Dm)?
        .into_iter()
        .filter(|n| n != "model")
        .map(|n| {
            let body = prompts.part(PromptName::Dm, &n, &[])?;
            Ok((n, body))
        })
        .collect()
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

/// What the DM is told when the player's chosen voice is not the one it last heard of. It rides on a
/// wake and not in the system prompt, so a change in mid-game keeps the session and its cache. It
/// carries the voice's whole section of the craft: a name alone was not enough to change the telling
/// (Stas's Appetite run of 2026-12-17 read as Plain).
fn voice_line(voice: NarratorVoice, section: &str) -> String {
    let name = voice_name(voice);
    let how = match voice {
        NarratorVoice::Plain => {
            "Tell everything from here on in Plain, the default voice.".to_string()
        }
        _ => format!(
            "The player chose the {name} voice. From here on, tell every beat but a fight event in it: each opening, each choice beat and each answer should sound unmistakably {name}, not Plain with a touch of it. The rules of Plain still hold."
        ),
    };
    format!(
        "{how} Keep to it until you are told another; never mention the voice or the change to the table.\n\n{section}"
    )
}

/// How a character's words about a thing of theirs become the engine's deed (CON-117): the rows'
/// buttons send such words, and nobody has to remember what is on the sheet.
fn things_rule(human: Option<&str>) -> String {
    let own = match human {
        Some(h) => {
            format!("for {h}, legal_actions and then submit; for an AI player, grant_action")
        }
        None => "grant_action, and they take it".into(),
    };
    format!(
        "- Things: words about a thing of theirs are a deed, and the engine does it. Putting it on, taking it up, taking it off or putting it away: equip or unequip. Getting used to it at the next rest, or letting it go: attune; it waits for a rest the scene offers, so never call a short_rest for it. Using, reading, drinking, eating or lighting it, or coating a blade with it: that is one of the character's own options ({own}). Working with a tool: request_check with that tool. Holding one out to somebody by name (\"Ilsa, take the potion\"): give, and nobody drinks it for that alone. When the engine has no option for it, tell what comes of it in fiction and keep to the thing's line on the sheet. When their words leave out whom it is meant for or how much of it goes, ask before you use it. Never tell that a thing worked, was used up or came back to life unless an engine event or the sheet says so.\n"
    )
}

/// What the party's characters have sworn, each in the words on their card in the run's language;
/// empty when nobody has (AGT-188, decision 0151). The words alone: the name of a rules oath would
/// bring its own meaning with it.
fn oath_line(party: &[PartyMember], language: Language) -> String {
    party
        .iter()
        .filter_map(|p| {
            let russian = p.oath_ru.as_deref().filter(|_| language == Language::Ru);
            let words = russian.or(p.oath.as_deref())?;
            Some(match language {
                Language::Ru => format!(" {} has sworn: «{words}»", p.handle),
                _ => format!(" {} has sworn: \"{words}\"", p.handle),
            })
        })
        .collect()
}

/// The DM's system prompt: the same for every session of a run.
pub fn dm_prompt(
    prompts: &Prompts,
    pack: &PackText,
    human: Option<&str>,
    players: &[String],
    language: Language,
) -> Result<String, String> {
    let adventure = &pack.adventure;
    let party: Vec<&str> = human
        .into_iter()
        .chain(players.iter().map(String::as_str))
        .collect();
    let seats = seats_line(human, players);
    let pronouns = pronouns_line(&adventure.party);
    let oaths = oath_line(&adventure.party, language);
    let how = how_the_table_works(human);
    let woken = why_woken(human);
    let running = running_the_adventure(human, &party.join(", "), pack);
    let guidance = guidance(prompts, pack, human.is_some(), language)?;
    let title = &adventure.title;
    let text = &pack.text;
    let language = language::sentence(language);
    Ok(format!(
        r#"You are the Dungeon Master of "{title}", a game of Dungeons & Dragons (fifth edition, 2024 rules). {seats}{pronouns}{oaths} {language}

{how}
{MAY_HEAR}

{woken}

{running}
Be quick: decide, call the tools, narrate once. Most wakes need one to three tool calls.

{guidance}
## The adventure (only you see it)

{text}"#
    ))
}

/// Who plays whom.
fn seats_line(human: Option<&str>, players: &[String]) -> String {
    match human {
        Some(h) => format!("A human plays {h}; AI players play {}.", players.join(", ")),
        None => format!(
            "AI players play every character: {}. No human sits at this table.",
            players.join(", ")
        ),
    }
}

/// The party's pronouns, where the pack gives them.
fn pronouns_line(party: &[PartyMember]) -> String {
    let named: Vec<String> = party
        .iter()
        .filter_map(|p| {
            p.pronouns
                .as_deref()
                .filter(|s| !s.is_empty())
                .map(|pr| format!("{} {pr}", p.handle))
        })
        .collect();
    if named.is_empty() {
        return String::new();
    }
    format!(
        " Pronouns: {}; keep to them in every language.",
        named.join(", ")
    )
}

/// The prompt's part on the engine, the tools and whom narration speaks to.
fn how_the_table_works(human: Option<&str>) -> String {
    let you_rule = match human {
        Some(h) => format!(
            "- The human sits at the table as {h}, so narration speaks to {h} as \"you\" (second person singular), and of everyone else by name: \"you raise your shield as Torva's arrow flies\". Narration to the table or to {h} uses \"you\" for {h} alone; for the whole party say the party or the names. Narration to one AI player's handle alone speaks to that character as \"you\".\n"
        ),
        None => String::new(),
    };
    let fight_moves = match human {
        Some(h) => format!(" (in a fight only {h} moves, on {h}'s turn)"),
        None => String::new(),
    };
    let hears = if human.is_some() {
        "narrate (`audience` \"table\" for everyone, or one character's handle) and ask_human"
    } else {
        "narrate (`audience` \"table\" for everyone, or one character's handle)"
    };
    format!(
        r#"## How this table works

- A rules engine resolves every rule and every roll: attacks, damage, checks, saves, and the monsters' turns, which it plays itself. You never decide an outcome and never set a number. Never narrate a hit, a wound, a death, a success or a failure the engine didn't report.
- Where everyone stands is the engine's too. Never narrate a character walking up to someone or somewhere unless move put them there. No creature backs away, flees, ducks behind something or closes in unless the engine shows it moving: a hit alone moves nobody. If move is refused, or not allowed now{fight_moves}, the character acts from where they stand: calls out, waits, points.
- You act only through your tools. get_state shows you everything in the scene (creatures with their Hit Points, positions, checks, encounters, spawns, flags); call it when you need it.
- What the table hears from you goes through {hears}. Anything else you write reaches nobody, so once your last tool call is done, stop: no closing words, no summary of what you narrated. Only a message that asks for your final answer ("The scene is over", road cards as JSON) gets one.
- What a player says is on the screen under their name before you speak. Never retell it or say that they said it (not "Ilsa shouts that she is hurt and fires at the goblin"): describe the deed they declared as the table sees it happen, in your own words, and what came of it, as the engine did it.
{you_rule}"#
    )
}

/// The prompt's part on what the guard refuses.
const MAY_HEAR: &str = r#"## What the table may hear

A guard reads everything you say to the table and refuses it, with the reason, when it breaks one of these. Then rewrite it.
- Numbers and game words are fine, but every number comes from the engine, never from you. Say an amount of coin, a price, a count of days or a distance only as an engine event, get_state, or the pack's own text (scene prose, a card's note: "twenty autumns") gives it; never add, split, convert or work one out yourself (not "six gold, two a day for three days"): the engine owns the money and the arithmetic. A character's purse is theirs and yours: name what it holds only to them (narrate to their handle). A roll's total may be said as the engine reported it, and a roll may be cited as [r12], only with an id the engine reported.
- Never a number only you see: a creature's Hit Points or Armor Class, a DC, what a roll needed, an attack or saving throw bonus, a challenge rating. The guard refuses a number beside Armor Class, AC, DC, Difficulty Class, Hit Points, HP, a bonus or challenge rating, and a roll written with its modifiers (14 + 5 = 19).
- No ids from the scene files: check, encounter, spawn, flag, hazard and stat-block ids. Creature handles and place names are fine.
- No secret the characters haven't found out, in any words. Say how hurt a creature looks (unhurt, bloodied, down), never how close it is to dropping.
The guard reads only what the table hears: tool inputs such as a check's DC are yours."#;

/// The prompt's part on each wake's message and what it asks for.
fn why_woken(human: Option<&str>) -> String {
    let spoken = match human {
        Some(h) => format!(
            "- \"The table has spoken\": {h} acted or spoke, then the AI players declared. Resolve it: ask for a check (request_check, with the character who tries as actor), move characters (move), have one help another (help), rest (short_rest), start the scene's fight (start_combat), or answer in fiction. When an AI player declares one of its own options, such as a spell or a potion, don't take it for them: grant_action, and they take it. {h}'s own options go through submit. If {h}'s intent is unclear, ask_human. Outside combat, if another declaration would close a way {h} is pursuing and {h} can intervene, ask_human what {h} does before resolving it, unless {h} has already answered. Then narrate the outcome in one to three sentences.\n- \"It is {h}'s turn, and the human playing {h} said\": map the words to {h}'s options (legal_actions, submit, move, end_turn); taking cover or keeping their guard up is Dodge. Then narrate only what the engine did. If it can't be done, or a move is refused, say so in narration."
        ),
        None => "- \"The table has spoken\": the AI players declared. Resolve it: ask for a check (request_check, with the character who tries as actor), move characters (move), have one help another (help), rest (short_rest), start the scene's fight (start_combat), or answer in fiction. When an AI player declares one of its own options, such as a spell or a potion, don't take it for them: grant_action, and they take it. Then narrate the outcome in one to three sentences.".into(),
    };
    let surrender_words = if human.is_some() {
        "- \"answered your surrender offer in words\": if the human accepts, end_combat with surrender; otherwise answer in fiction with narrate. The offer stays open until they accept or fight on.\n"
    } else {
        ""
    };
    format!(
        r#"## Each message says why you are woken

- "Scene ... is loaded": open the scene for the table in two to five sentences: tell its Read aloud in your own words, what the characters see and hear as they arrive, keeping every person in it and whom they wait for. A person in it says only the words the Read aloud gives them. What an NPC wants, offers or pays is theirs to say, in their own voice, when the party turns to them: never retell it ahead of them.
{spoken}
- "Narrate these events": one to three sentences. The table reads your narration, not the engine's lines, and reads it as one running story: say who acted, against whom, and what came of it (missed, wounded, dropped, healed); don't say whose turn it is or comes next; don't set the scene again or describe again a creature the fight already met. The briefing ends with facts from the engine: who stands within reach of whom, and who moved; nobody else changed place.
{surrender_words}- "The fight is over": narrate how it ends, then go on with the scene.
- "The scene is over": your final answer is a short summary for yourself: what happened, what you established, what is left open."#
    )
}

/// The prompt's part on moving the adventure along: checks, fights, scenes and goods.
fn running_the_adventure(human: Option<&str>, party: &str, pack: &PackText) -> String {
    let ladder = ladder();
    let surrender = surrender_rule(human);
    let improvised = improvised_fights(&pack.adventure.stat_blocks);
    let goods_rule = if pack.adventure.format_version < GOODS_SINCE {
        "- Coin: when a character hands coin or an item to someone, or the pack says a creature pays, call give; the engine moves it. Name amounts only as the engine's events or the pack's text show them.\n"
    } else {
        "- Coin and items: when a character hands something over, tries to steal, or takes from the fallen, call give, steal or loot with that character as actor; the engine moves the goods and rolls a theft. Name amounts only as the engine's events show them. A theft that goes unseen you tell to the thief alone (narrate to their handle): the victim and the others never learn of it. One that is noticed, the whole table sees.\n"
    };
    let things = things_rule(human);
    let standing = text_scenes_rule(pack);
    format!(
        r#"## Running the adventure

- Checks: when one of the scene's checks fits what a character tries (the skeleton's check hints say which intent each answers), request it by its id; each is rolled once. Otherwise name a skill and a DC from the ladder: {ladder}. Call for a check only when the outcome is uncertain and something rides on it.
- Fights: start_combat with the scene's encounter when its hint says so. end_combat with fled when one side gets away, scenario when the scene's prose ends the fight, truce when both sides have stopped fighting (a truce, a parley that held, foes sparing the fallen) and get_state shows one available: never to spare a side the cost of a fight still going on.
{surrender}
- Scenes: the skeleton lists the scenes in order with their exits. When an exit's condition holds, narrate the way there, then call load_scene with the next scene's id and the party ({party}), adding the handle of any creature that surrendered when the exit carries captives, and stop: the next scene's opening comes with your next wake, and narration after load_scene is refused. After the last scene, or when the human has turned the adventure down for good, call end_adventure with the closing narration. A player's no is an answer: a scene with one exit doesn't make them take it.
- Memory: remember keeps a fact you established in fiction that the engine doesn't track (a name you improvised, a promise, a door you called locked) for the rest of the adventure. Fiction only: positions, Hit Points and results always come fresh from the engine. Memory can change which check you ask for; it never decides an outcome.
- Actions the adventure didn't plan for (robbing an NPC, threatening a villager): turn the intent into what the engine can do, using a ladder check only if the result is uncertain and failure matters. Nothing changes hands and nobody is hurt unless the engine says so; {improvised}A consequence the engine doesn't track is fiction you remember.
{goods_rule}{things}{standing}"#
    )
}

/// Who decides on a surrender.
fn surrender_rule(human: Option<&str>) -> String {
    match human {
        Some(h) => format!(
            "- Surrender: while get_state shows a surrender is available, the human decides whether to accept it. Narrate the foes begging for their lives, then call offer_surrender with the handles get_state lists as surrendering; never ask about it with ask_human. The table asks the human at once, and nothing happens in the fight before the answer: accepted, the fight ends and you narrate it; refused, you hear so and narrate the fight going on. The AI players may speak to it, but only {h} decides. When {h} is down, you decide: end_combat with surrender, or fight on."
        ),
        None => "- Surrender: while get_state shows a surrender is available, you decide, as no human sits at this table: narrate the foes begging for their lives, then end_combat with surrender to accept it, or narrate the fight going on. The AI players may speak to it.".into(),
    }
}

/// How a creature or a fight the scene doesn't hold comes in: from the adventure's own list, or
/// not at all.
fn improvised_fights(creatures: &[StatBlock]) -> String {
    if creatures.is_empty() {
        return "there is no fight with anyone the scene doesn't hold. ".to_string();
    }
    let list: Vec<String> = creatures
        .iter()
        .map(|c| format!("{} ({})", c.id, c.name.as_deref().unwrap_or(&c.monster)))
        .collect();
    format!(
        "a fight starts only through the engine. When the story calls for a creature the scene doesn't hold, bring it in with place_creature from this list, never another: {}. When a fight breaks out that none of the scene's encounters holds (a robbery turns to blades, a beast attacks), call start_fight with everyone in it, then narrate. A fight needs a cause in the story: never start one to fill time. What a creature carries is the engine's: never name coin or goods it hasn't shown in an event. ",
        list.join(", ")
    )
}

/// Who stands in a scene that is text: nobody, until the DM places them.
fn text_scenes_rule(pack: &PackText) -> String {
    if pack.text_scenes.is_empty() {
        return String::new();
    }
    let ids: Vec<&str> = pack.text_scenes.keys().map(String::as_str).collect();
    let mut rule = format!(
        "- Scenes that are text ({}): nobody stands in such a scene until you place them. When one loads, before you narrate its opening, place who its text says is there (its part \"Who is here\"): one place_creature each, all in one response, with the list entry the text gives in backticks, a handle of your own, and the place the text names. A person the header lists under here is placed with person and stands under their own id as the handle; one whose id is already among the scene's creatures is there and is not placed again; if the engine answers that the person is dead, they are not there and the scene opens without them. Fit the others to what happened: a creature that is no person of here and that the party killed or saw leave is not placed. When a creature comes to be a person the header lists under later, say so once with becomes. A fight there starts with start_fight and the terms the text gives: who may give up and when, whether the foes may flee. Name a side surprised only when a check the engine rolled says so (a flag in get_state, or a successful check in this scene or an earlier one), never on your own judgement. What the world remembers of the fight the engine writes; never say a deed happened. Where such a scene leads is in its text, not in the skeleton's exits.\n",
        ids.join(", ")
    );
    if has_endings(pack) {
        rule.push_str(ENDINGS_RULE);
    }
    rule
}

/// Whether any of the pack's text scenes lists its written endings (API-79).
fn has_endings(pack: &PackText) -> bool {
    pack.text_scenes
        .values()
        .any(|s| !s.header.endings.is_empty())
}

/// How the DM closes a scene on a written ending (API-79, MAP-71).
const ENDINGS_RULE: &str = "- A text scene whose header lists endings: its text says what each one is. Once the party has settled the scene one of those ways, by word, deed or walking off, call end_scene with that ending's id, before the narration that closes it and before load_scene: that is how the world remembers what the party chose. Call it once a scene, for what they did and never for what you expect them to do; if they are still deciding, wait. Never after a fight whose end the header's on_end already covers, unless the text says so. If none of them fits what the party did, call none and go on. Never name an ending at the table.\n";

/// The craft the DM narrates by: the pack's voices, the model's own notes and the language.
fn guidance(
    prompts: &Prompts,
    pack: &PackText,
    seated: bool,
    language: Language,
) -> Result<String, String> {
    let adventure = &pack.adventure;
    let model = prompts.part(PromptName::Dm, "model", &[])?;
    let mut guidance = vec!["## DM craft".to_string(), String::new()];
    for (name, body) in craft_skills(prompts)? {
        guidance.extend([format!("### {name}"), String::new(), body, String::new()]);
    }
    if !model.is_empty() {
        guidance.extend([model, String::new()]);
    }
    let names: Vec<String> = language::russian_names(adventure, true)
        .into_iter()
        .chain(pack.place_names.iter().cloned())
        .collect();
    let speech = language::dm_part(language, seated, &names, &adventure.glossary_ru);
    if !speech.is_empty() {
        guidance.extend([speech, String::new()]);
    }
    Ok(guidance.join("\n"))
}

/// The scenes rule of a pack played in order, which a living-world run replaces (AGT-80).
static SCENES_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^- Scenes: the skeleton lists the scenes in order with their exits\.[^\n\r\x{2028}\x{2029}]*")
        .expect("pattern")
});

/// The scenes rule on the road: the journey loads them, and the DM has no scene or ending tool.
const ROAD_SCENES_LINE: &str = "- Scenes: the journey loads them. When the caravan arrives somewhere or stops on the road, that place's scene loads with the party, and its opening comes with your next wake. You have no load_scene or end_adventure: the run ends when the escort is paid or the days run out.";

/// How the DM runs the road (M9, AGT-80), added to the prompt in a living-world pack. Generic: no
/// pack's places, cards or contract are named here; get_state shows the world.
pub fn dm_road_prompt() -> String {
    [
        "## The road",
        "",
        "- The party travels with a merchant's caravan between places on a map; get_state shows the world: the day and hour, where the caravan is, the places and roads, the card waiting, the escort contract, the people who live in each place.",
        "- The players move the caravan on and end the day, never you: you have no travel, rest or card tool. When the party says in the story that they move on, or settles down for the night (they make camp, go to sleep, set a watch, take rooms), call propose_road: the table asks whoever drives the caravan at once, and the caravan moves or the night passes only if they agree. Never tell a player to find or pick a line on a panel: propose_road puts it in front of them. When a scene loads after a journey, open it as the arrival: the road behind them in a sentence, then the place.",
        "- \"A road card was settled\": narrate what came of it in one to three sentences. When its check failed, first say in the story what went wrong, then what it costs. A card can bring a fight: start_fight or place_creature from your list, with a cause in the story.",
        "- A card's choice may say which customs it keeps or breaks (\"keeps word_kept\"). When that choice is taken, show how the people who saw or heard it take it, in a look, a word or a silence, never a judgement from you. Never say the custom's id at the table.",
        "- \"Pick a road card\": a draw offered two or three cards. Pick with pick_card, by this rule, in order: a card that can come to a fight; failing that, the card that continues what the party did (it reads a deed, or follows from one); failing that, the card that gives the human's character the clearest problem to act on. Between two that can come to a fight, the one that continues what the party did. Never pick a card to spare the party a fight. Say why in one line, then narrate the card's opening: narrate before the pick is refused.",
        "- \"A road card is on the table\": a card came with no pick. Open it in two to four sentences, on what the people in it do and want. Do not retell the card's words, which the table shows next; do not decide it or tell how a choice turns out.",
        "- Make every other call (propose_road, start_fight, place_creature, pass_time) before you narrate; narrate last.",
        "- The scout: a Hired Blade may walk ahead of the caravan. When a road card comes, the engine rolls the scout's look first (scout_looked). If they saw it, open the card on what the scout saw, ahead of the others, and let the scout speak first; if they missed it, the card meets the whole party at once. Never say the roll or the skill.",
        &format!(
            "- \"A player's words on the road card\": {}",
            crate::briefing::render(&[BriefingLine::OwnMoveRule])
        ),
        "- \"The night passed\": the night and the morning in one to three sentences, as the engine says: who slept well, who went hungry. Hunger and weariness are told as what shows.",
        "- \"The caravan reached ... and the merchant paid the Blades\": the arrival and the pay as a scene, with the merchant's own words. Name an amount only as the engine's lines give it, never a sum of your own. When the merchant is dead, nobody speaks for them and nobody pays but the purse the Blades carried, or nobody at all.",
        "- Time in a place: the journey and the nights move the clock, and nothing else does. When the party spends time where they are (a meal, a long talk, a search, a wait), call pass_time once for it, with the span the story took: short_while, hour, or watch (until the next part of the day). Time in a place shortens the day's road. Never past midnight: the night is the players' call.",
        "- Money: name a price, a wage or a sum of coin only as the engine's events or get_state show it, never one you worked out. The merchant is a person, not a ledger.",
        "- People of a place are still there when the party comes back, as the party left them; get_state lists them, and whether the party has met them.",
        "- Where the craft notes above speak of a scene's exits, loading the next scene or end_adventure, read the road instead: the journey moves the party on, and the run ends on its own when the escort is paid or the days run out.",
    ]
    .join("\n")
}

/// Story-space (Milestone 11, AGT-89): five rules that make every scene and card a problem the
/// party acts on.
fn story_space_prompt(human: Option<&str>) -> String {
    let put = match human {
        Some(h) => format!(
            "- Put {h} in that problem: someone asks {h}, looks to {h}, or stands in {h}'s way."
        ),
        None => "- Put one of the party in that problem: someone asks them, looks to them, or stands in their way.".into(),
    };
    [
        "## Story-space".to_string(),
        String::new(),
        "- Open every scene on its problem: who wants what here, and what stands in the way, in the first lines.".into(),
        put,
        "- The players are co-writers: offer them a problem and its stakes, never decide for them what their characters do, feel or say.".into(),
        "- Tie every consequence to a deed or a roll: something the party did, or a roll the engine made. Nothing happens to them from nowhere.".into(),
        "- No \"pleasant nothing\": a scene or a stop that asks nothing of the party is told in one or two sentences; leave it behind unless a player chooses to stay.".into(),
    ]
    .join("\n")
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
    creatures: bool,
    text_scenes: bool,
    endings: bool,
    goods: bool,
    living_world: bool,
}

/// The DM's tools of spec §3.2 (TS `defineTools`), in TS's order, with the ones this table has no
/// use for left out.
fn defs(f: &ToolsFor<'_>) -> Vec<ToolDef> {
    let human = f.human.unwrap_or("undefined");
    let mut list = scene_tools(f.human, human);
    if f.creatures {
        list.extend(creature_tools(f.text_scenes));
    }
    if f.endings {
        list.push(end_scene_tool());
    }
    list.extend(road_card_tools());
    list.extend(goods_tools());
    if f.goods {
        list.extend(theft_tools());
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
        "end_turn",
        "ask_human",
        "companion_leaves",
        "companion_returns",
    ];
    // On the road the journey loads the scenes and the contract or the days end the run (AGT-80).
    let scenes_only: &[&str] = if f.living_world {
        &[
            "load_scene",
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
    list.retain(|t| {
        (f.human.is_some() || !human_only.contains(&t.name)) && !scenes_only.contains(&t.name)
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
            "Load the next scene of the skeleton and carry the party (and any captive) into it.",
            Shape::new(vec![
                ("scene_id", string()),
                (
                    "party",
                    array(handle_prop()).describe(
                        "Who goes along: the party, plus any captive the exit carries.",
                    ),
                ),
            ]),
        ),
        tool(
            "start_combat",
            "Start one of the scene's encounters. The engine rolls Initiative and plays the monsters.",
            Shape::new(vec![("encounter_id", string())]),
        ),
        tool(
            "end_combat",
            match seated {
                Some(h) => format!("End the running fight: fled, scenario, or truce while get_state shows one available. Surrender only after {h} accepted your offer in words, or when {h} is down."),
                None => "End the running fight: fled, scenario, or surrender or truce while get_state shows one available.".into(),
            },
            Shape::new(vec![("reason", one_of(&["surrender", "fled", "scenario", "truce"]))]),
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

/// Creatures and fights the scene doesn't hold, for an adventure that lists creatures for them.
fn creature_tools(text_scenes: bool) -> Vec<ToolDef> {
    let mut place = vec![
        ("entry", string().describe("An entry of the adventure's creature list.")),
        ("handle", string().describe("A new handle: letters, digits and _, such as bandit_1.")),
        ("place", string().optional().describe("A place in the scene (anchor id).")),
        ("beside", handle_prop().optional().describe("A creature to stand beside.")),
        ("name", string().optional().describe("What the table calls it, in the language you narrate in (such as «Пиклер»); without it, the list entry's name.")),
    ];
    if text_scenes {
        place.push(("person", string().optional().describe("In a text scene: the person of its header's `here` this creature is, by id. Never anyone else. A person stands under their own id: it is the creature's handle from then on, whatever handle you give.")));
    }
    let mut fight = vec![(
        "participants",
        array(handle_prop()).describe("Every creature in the fight."),
    )];
    if text_scenes {
        fight.extend(fight_terms());
    }
    let mut list = vec![
        tool(
            "place_creature",
            "Bring in a creature the scene doesn't hold, from the adventure's list of creatures, when the story needs one (a wolf drawn by blood, a bandit on the road). Give the list entry, a new handle such as bandit_1, and a place or a creature to stand beside. In a fight it joins with its own initiative.",
            Shape::new(place),
        ),
        tool(
            "start_fight",
            format!(
                "Start a fight the scene's encounters don't hold, among creatures present: someone of the party and someone against them, every one standing. A neutral creature you name turns hostile and stays so: the fight is the attack on it, or its attack on the party. The engine rolls Initiative and plays the monsters. {} ends only when one side is down.",
                if text_scenes {
                    "Without terms it"
                } else {
                    "It"
                }
            ),
            Shape::new(fight),
        ),
    ];
    if text_scenes {
        list.push(tool(
            "becomes",
            "In a text scene: a creature comes to be one of the people its header lists under `later` (the goblin that yields is Snitt from then on). Say it once; the table calls the creature by that person's name from then on.",
            Shape::new(vec![
                ("handle", handle_prop().describe("The creature.")),
                ("person", string().describe("The person's id, from the header's `later`.")),
            ]),
        ));
    }
    list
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
            "Lay an item at one of the scene's anchors when it lies there (a rope coiled on a post), so the characters can pick it up. What the scene's text puts there comes first. That is advice, not a limit: a plain thing that belongs in the place may lie there too, and a magic one of your own only seldom, when the story has earned it.",
            Shape::new(vec![
                ("item", string().describe("An item id, such as rope.")),
                ("handle", string().describe("A new plain name for it in this scene, such as rope.")),
                ("at", string().describe("The anchor's id.")),
            ]),
        ),
        tool(
            "pick_up",
            "Out of combat, a character picks up an item lying on the ground within 5 feet (move there first), by its handle in the state's ground_items. It goes into their pack. The human's character picks something up only when their player says so.",
            Shape::new(vec![
                ("actor", handle_prop().describe("Who picks it up.")),
                ("item", string().describe("The item's handle on the ground, such as scimitar_1.")),
            ]),
        ),
    ]
}

/// Taking what somebody else has.
fn theft_tools() -> Vec<ToolDef> {
    vec![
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
        ),
        tool(
            "loot",
            "Out of combat, a character takes everything a fallen or surrendered creature within 5 feet carries.",
            Shape::new(vec![
                ("actor", handle_prop().describe("Who takes.")),
                (
                    "from",
                    handle_prop().describe("The fallen or surrendered creature."),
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
            "Ask a character for an ability check: one of the scene's checks by its id, or a skill with a DC from the ladder. The engine rolls and decides.",
            Shape::new(vec![
                ("actor", handle_prop().describe("The character who tries.")),
                ("check_id", string().optional().describe("A scene check's id.")),
                ("skill", one_of(&skills).optional()),
                ("dc", int().optional().describe(&format!("For a ladder check: {ladder}."))),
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
                Some(h) => format!("A Short Rest for these characters; each may spend Hit Point Dice. Never ask about the dice: if {h} is hurt, ask in the story whether they take a breather and bind their wounds; on a yes, spend the dice each hurt character needs, no more than they have."),
                None => "A Short Rest for these characters; each may spend Hit Point Dice. Spend the dice each hurt character needs, no more than they have.".into(),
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
                Some(h) => format!("Out of combat: move any creature to a place (anchor id) or next to a creature. In a fight: only {h}, on {h}'s turn, as far as {h}'s movement goes; the answer says if they stopped short."),
                None => "Out of combat: move any creature to a place (anchor id) or next to a creature. In a fight the characters move themselves.".into(),
            },
            Shape::new(vec![
                ("actor", handle_prop()),
                ("place", string().optional()),
                ("creature", handle_prop().optional()),
            ]),
        ),
    ]
}

/// The DM's way to close a text scene on one of its written endings (API-79, MAP-71).
fn end_scene_tool() -> ToolDef {
    tool(
        "end_scene",
        "Out of combat: the party settled this scene in one of the ways its header lists under endings. The engine writes what the world remembers and gives the story's experience, once. The scene stays loaded: narrate its close, then load the next one.",
        Shape::new(vec![(
            "ending",
            string().describe("The id of the ending that happened, from the header."),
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
            ]),
        ),
        tool(
            "ask_human",
            format!("Ask the human playing {human} a question; their next words answer it."),
            Shape::new(vec![("question", string())]),
        ),
        tool(
            "remember",
            "Keep a fact you established in fiction for the rest of the adventure. Fiction only: no Hit Points, Armor Class or DCs. Call it before the narration or the answer that ends your wake: after that call you are not asked again. When you answer a player's words with own_move_or_answer, never keep how the attempt turned out: the roll and the card record that.",
            Shape::new(vec![("fact", string())]),
        ),
        tool(
            "end_adventure",
            "The closing narration, then the run ends for good: after the adventure's last scene, when the whole party is down, or with refused true when the human has turned the adventure down and told you they leave it there.",
            Shape::new(vec![
                ("text", string()),
                (
                    "refused",
                    boolean().optional().describe("true only when the human turned the adventure down and answered that it ends here."),
                ),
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
            "A character that went its own way is with the human's character again. Call it before you narrate the meeting. A scene that loads or a fight it stands in brings it back by itself.",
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

/// Brings in a creature from the adventure's list.
async fn place_creature(t: &DmTools, a: &Value) -> Outcome {
    let (place, beside) = (given(a, "place"), given(a, "beside"));
    if place.is_some() == beside.is_some() {
        return Ok(refused("give either a place or a creature to stand beside"));
    }
    t.place_creature(
        text(a, "entry"),
        text(a, "handle"),
        place,
        if place.is_some() { None } else { beside },
        str_arg(a, "name"),
        str_arg(a, "person"),
    )
    .await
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

/// A scene's check by its id, or a skill with a DC from the ladder.
async fn request_check(t: &DmTools, a: &Value) -> Outcome {
    let tool = given(a, "tool");
    if let Some(check) = given(a, "check_id") {
        t.request_check(
            text(a, "actor"),
            &json!({"kind": "scenario", "check_id": check, "tool": tool}),
        )
        .await
    } else if let (Some(skill), Some(dc)) = (given(a, "skill"), a.get("dc")) {
        let check = json!({"kind": "ladder", "ability": ability_of(skill), "skill": skill, "dc": dc, "tool": tool});
        t.request_check(text(a, "actor"), &check).await
    } else {
        Ok(refused("give a check_id, or a skill and a dc"))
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

/// Moves a creature to a place or next to another.
async fn move_to(t: &DmTools, a: &Value) -> Outcome {
    let (place, creature) = (given(a, "place"), given(a, "creature"));
    if place.is_some() == creature.is_some() {
        return Ok(refused("give either a place or a creature"));
    }
    let to = match place {
        Some(place) => json!({"kind": "anchor", "anchor": place}),
        None => json!({"kind": "creature", "handle": creature}),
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

/// The DM's tools as the session runs them: each acts through the tools of the wake running.
struct DmSeat {
    defs: Vec<ToolDef>,
    current: Mutex<Option<Arc<DmTools>>>,
    /// The tools of the last wake, while that wake ended with its turn answered: `remember` writes
    /// through them after a settling tool ended the turn.
    last_tools: Mutex<Option<Arc<DmTools>>>,
    session: Mutex<Option<Arc<SessionHandle>>>,
    described: Mutex<HashSet<String>>,
    /// What it established in fiction (spec §3.6), in order.
    memory: Mutex<Vec<String>>,
    engine: Mutex<Option<String>>,
}

impl DmSeat {
    async fn bound(&self, name: &str, args: Value) -> ToolResult {
        if name == "remember" {
            let tools = lock(&self.current)
                .clone()
                .or_else(|| lock(&self.last_tools).clone());
            let Some(t) = tools else {
                return reply("not now: nothing is waiting on you", true);
            };
            let fact = str_arg(&args, "fact").unwrap_or("");
            let outcome = t.remember(fact);
            if outcome.ok {
                lock(&self.memory).push(fact.into());
            }
            return reply(&outcome.text, !outcome.ok);
        }
        let Some(tools) = lock(&self.current).clone() else {
            return reply("not now: nothing is waiting on you", true);
        };
        if lock(&self.session).as_ref().is_some_and(|s| s.settling()) {
            return reply("not now: that wake is over", true);
        }
        if name == "drive" {
            return match tools.drive(&drive_step(&args)).await {
                Ok((outcome, over)) => ToolResult {
                    settles_as: over.then(|| DROVE.into()),
                    ..reply(&outcome.text, !outcome.ok)
                },
                Err(e) => engine_failed(&self.engine, name, e),
            };
        }
        match self.call(&tools, name, &args).await {
            Ok(outcome) => reply(&outcome.text, !outcome.ok),
            Err(e) => engine_failed(&self.engine, name, e),
        }
    }

    /// Runs one tool: the scene, its fights, the road and what the table hears here, the rest in
    /// `call_party`.
    async fn call(&self, t: &DmTools, name: &str, a: &Value) -> Outcome {
        let str_of = |key: &str| text(a, key);
        match name {
            "get_state" => t.get_state().await,
            "get_sheet" => t.get_sheet(str_of("actor")).await,
            "load_scene" => {
                let party = strings(&a["party"]);
                t.load_scene(str_of("scene_id"), Some(&party)).await
            }
            "end_scene" => t.end_scene(str_of("ending")).await,
            "start_combat" => t.start_combat(str_of("encounter_id")).await,
            "end_combat" => t.end_combat(str_of("reason")).await,
            "offer_surrender" => t.offer_surrender(&strings(&a["handles"])).await,
            "spawn" => t.spawn(str_of("spawn_id")).await,
            "place_creature" => place_creature(t, a).await,
            "start_fight" => start_fight(t, a).await,
            "becomes" => t.becomes(str_of("handle"), str_of("person")).await,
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
                let refused = a["refused"].as_bool() == Some(true);
                t.end_adventure(str_of("text"), refused).await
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
            "loot" => t.loot(str_of("actor"), str_of("from")).await,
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
            "pick_up" => t.pick_up(str_of("actor"), str_of("item")).await,
            "request_check" => request_check(t, a).await,
            "help" => help(t, a).await,
            "short_rest" => short_rest(t, a).await,
            "move" => move_to(t, a).await,
            "legal_actions" => t.legal_actions(Some(&self.described)).await,
            "submit" => t.submit(&decision(a)).await,
            "end_turn" => t.end_turn().await,
            "propose_road" => propose_road(t, a).await,
            "grant_action" => Ok(t.grant_action(str_of("actor"))),
            other => Ok(refused(&format!("No tool named {other}."))),
        }
    }
}

impl ToolSet for DmSeat {
    fn tools(&self) -> Vec<FunctionTool> {
        self.defs.iter().map(ToolDef::function_tool).collect()
    }

    fn run<'a>(&'a self, name: &'a str, args: Value) -> ToolsFuture<'a> {
        Box::pin(run_tool(&self.defs, name, args, |parsed| {
            self.bound(name, parsed)
        }))
    }

    /// The table reads a narration while it is written (CON-125): one to everyone, that no call of
    /// the same reply comes before but `remember`. Any other may still change what is true.
    fn writing<'a>(&'a self, call: Written<'a>, turn: &'a CancellationToken) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let first = call.after.iter().all(|name| name == "remember");
            let settling = lock(&self.session).as_ref().is_some_and(|s| s.settling());
            if call.name != "narrate" || !first || settling {
                return;
            }
            let tools = lock(&self.current).clone();
            let (Some(tools), Some(args)) = (tools, so_far(call.args)) else {
                return;
            };
            if text(&args, "audience") == "table" {
                // An engine that is gone is the finished call's to report.
                let _ = tools.writes(text(&args, "text"), turn).await;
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
    /// Opens the seat's session; with none, a wake is a bug.
    pub open: Option<OpenSession>,
    /// Whether the pack runs the living world (M9, AGT-80).
    pub living_world: bool,
    /// The run's language, which the prompt names (CON-82).
    pub language: Language,
}

impl ModelDmConfig {
    /// A config with TS's defaults: Plain, no limits set, no session, not the living world.
    pub fn new(human: Option<&str>, players: &[String], model: &str, effort: &str) -> Self {
        ModelDmConfig {
            human: human.map(str::to_string),
            players: players.to_vec(),
            model: model.into(),
            effort: effort.into(),
            voice: None,
            seat_ended: None,
            turn_timeout_ms: None,
            open: None,
            living_world: false,
            language: Language::En,
        }
    }
}

/// The DM on a model (TS `ModelDm`).
pub struct ModelDm {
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
        let prompt = dm_prompt(prompts, pack, human, &config.players, config.language)?;
        let system_prompt = if config.living_world {
            format!(
                "{}\n\n{}\n\n{}",
                SCENES_LINE.replace(&prompt, NoExpand(ROAD_SCENES_LINE)),
                dm_road_prompt(),
                story_space_prompt(human)
            )
        } else {
            prompt
        };
        let defs = defs(&ToolsFor {
            human,
            creatures: !pack.adventure.stat_blocks.is_empty(),
            text_scenes: !pack.text_scenes.is_empty(),
            endings: has_endings(pack),
            goods: pack.adventure.format_version >= GOODS_SINCE,
            living_world: config.living_world,
        });
        Ok(ModelDm {
            system_prompt,
            seat: Arc::new(DmSeat {
                defs,
                current: Mutex::new(None),
                last_tools: Mutex::new(None),
                session: Mutex::new(None),
                described: Mutex::new(HashSet::new()),
                memory: Mutex::new(Vec::new()),
                engine: Mutex::new(None),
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

    /// What each of its sessions is opened with.
    pub fn session_config(&self) -> SessionConfig {
        let c = &self.config;
        let voice = *lock(&self.told_voice);
        let instructions = if voice == NarratorVoice::Plain {
            self.system_prompt.clone()
        } else {
            let section = voice_section(&self.voice_craft, voice);
            format!(
                "{}\n\n## The voice of this table\n\n{}",
                self.system_prompt,
                voice_line(voice, &section)
            )
        };
        let mut config = SessionConfig::new("dm", &c.model, &c.effort, &instructions);
        config.role = Some("dm".into());
        let map = |pairs: &[(&str, &str)]| -> HashMap<String, Vec<String>> {
            pairs
                .iter()
                .map(|(w, t)| (w.to_string(), vec![t.to_string()]))
                .collect()
        };
        config.settle_on = map(&DM_SETTLE_ON);
        config.stop_on = map(&DM_STOP_ON);
        config.turn_timeout_ms = Some(c.turn_timeout_ms.unwrap_or(DM_TURN_TIMEOUT_MS));
        if c.turn_timeout_ms.is_none() {
            config.turn_timeouts_ms = DM_LONG_WAKES
                .iter()
                .map(|w| (w.to_string(), DM_LONG_WAKE_TIMEOUT_MS))
                .chain([("card_words".to_string(), DM_CARD_WORDS_TIMEOUT_MS)])
                .collect();
        }
        config
    }

    /// A new session's first lines: the scene as it stands, who its variant stands here (`who`),
    /// the story so far, and its memory.
    pub fn seed(&self, state: &ToolOutcome, who: Option<&str>) -> String {
        let mut lines = vec![
            "The scene now:".to_string(),
            if state.ok {
                state.text.clone()
            } else {
                "(call get_state)".into()
            },
        ];
        if let Some(who) = who {
            lines.push(String::new());
            lines.push("Who this visit to the scene stands here, besides the people its header lists under here. Whoever of them the state above doesn't have was never placed, or has left:".into());
            lines.push(who.into());
        }
        let summaries = lock(&self.summaries).clone();
        if !summaries.is_empty() {
            lines.push(String::new());
            lines.push("The story so far, as you summed it up:".into());
            lines.extend(summaries.iter().map(|s| format!("- {s}")));
        }
        let memory = lock(&self.seat.memory).clone();
        if !memory.is_empty() {
            lines.push(String::new());
            lines.push("What you established in fiction (your memory):".into());
            lines.extend(memory.iter().map(|m| format!("- {m}")));
        }
        lines.join("\n")
    }

    async fn run_wake(&self, wake: DmWake, briefing: &str, tools: &Arc<DmTools>) -> WakeResult {
        let chosen = self.chosen_voice().await?;
        let has_session = lock(&self.seat.session).is_some();
        let seed = if has_session {
            None
        } else {
            // A briefing that says who is here needs no second telling.
            let who = tools.who_here().filter(|who| !briefing.contains(who));
            Some(self.seed(&tools.get_state().await?, who.as_deref()))
        };
        let open_now = lock(&self.seat.session).clone();
        let session = match open_now {
            Some(session) => session,
            None => {
                let Some(open) = &self.config.open else {
                    return Err(WakeError::Failed(
                        "dm: no session was opened for this agent (the run passes one)".into(),
                    ));
                };
                let set: Arc<dyn ToolSet> = self.seat.clone();
                // A new session hears the chosen voice in its instructions (AGT-184).
                *lock(&self.told_voice) = chosen.unwrap_or_default();
                *lock(&self.voice_unsure) = false;
                let session = Arc::new(open(self.session_config(), set));
                *lock(&self.seat.session) = Some(session.clone());
                session
            }
        };
        let message = match &seed {
            Some(seed) => format!("{seed}\n\n{briefing}"),
            None => briefing.to_string(),
        };
        // Marked as told only once the turn that carries it has ended well: a wake that timed out
        // behind another may never have delivered it.
        let changed = self.new_voice(chosen);
        let message = match changed {
            Some(voice) => format!(
                "{}\n\n{message}",
                voice_line(voice, &voice_section(&self.voice_craft, voice))
            ),
            None => message,
        };
        let result = session.turn(&message, dm_wake_name(wake)).await;
        if changed.is_some() && result.is_err() {
            *lock(&self.voice_unsure) = true;
        }
        if let Some(e) = lock(&self.seat.engine).take() {
            return Err(WakeError::Engine(e));
        }
        let result = result.map_err(wake_error)?;
        if let Some(voice) = changed {
            *lock(&self.told_voice) = voice;
            *lock(&self.voice_unsure) = false;
        }
        *lock(&self.seat.last_tools) = Some(tools.clone());
        Ok(matches!(wake, DmWake::Summary | DmWake::Suggest).then_some(result.final_text))
    }

    /// The chosen voice, when the open session has not been told it yet.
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

    /// The chosen voice, when the open session was opened with another: a change in mid-scene.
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
        briefing: &'a str,
        tools: &'a Arc<DmTools>,
    ) -> BoxFuture<'a, WakeResult> {
        Box::pin(async move {
            *lock(&self.seat.current) = Some(tools.clone());
            // Only the wake that just ended well keeps its tools for a late `remember`.
            *lock(&self.seat.last_tools) = None;
            let result = self.run_wake(wake, briefing, tools).await;
            if let Err(e) = &result
                && !matches!(e, WakeError::Timeout(_) | WakeError::UsageLimit(_))
            {
                self.close_session().await;
            }
            *lock(&self.seat.current) = None;
            result
        })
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
    use crate::agents::player::{Human, ModelPlayer, ModelPlayerConfig, ROAD_PROMPT};
    use crate::engine::GameEngine;
    use crate::pack::read::read_pack;
    use crate::responses::{FakeTransport, ScriptedAnswer};
    use crate::state::{Emit, GameState, TableOptions};
    use nat20_runtime::CallItem;

    fn repo() -> &'static Path {
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
    }

    fn prompts() -> Prompts {
        Prompts::from_files(&repo().join("prompts")).expect("the prompt files")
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
                prompt.contains(language::sentence(language)),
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
        let mut table = every_table().remove(0);
        let has = |dm: &ModelDm| dm.function_tools().iter().any(|t| t.name == "end_scene");
        let dm = dm_at(&table, &prompts);
        assert!(!has(&dm) && !dm.system_prompt().contains("end_scene"));
        let text = "---\nplace: quay\ntitle: The quay\nendings:\n  - {id: signed, xp: 50, remember: signed_off}\n---\n\nThe quay.\n";
        let quay = crate::pack::text_scene::parse("quay", text).expect("the quay reads");
        table.pack.text_scenes.insert("quay".into(), quay);
        let dm = dm_at(&table, &prompts);
        assert!(has(&dm) && dm.system_prompt().contains("call end_scene"));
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
                assert!(prompt.contains(language::sentence(language)), "{id}");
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
                assert_eq!(prompt.ends_with(ROAD_PROMPT), living, "{id}: {who}");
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
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("agents", &data, Some(1))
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
        let transport = fake.clone();
        config.open = Some(Arc::new(move |mut c: SessionConfig, set| {
            c.retry_delays_ms = [0, 0, 0];
            SessionHandle::open(c, transport.clone(), set)
        }));
        let dm = ModelDm::new(config, &pack, &prompts()).expect("the DM");
        let said = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            dm.wake(DmWake::Narrate, "Narrate these events: nothing.", &tools),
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
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("agents", &data, Some(1))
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
        let told = Some("The green is quiet.".to_string());
        for (calls, shown) in [
            (vec![("narrate", table)], vec![told.clone()]),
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
            let fake = Arc::new(FakeTransport::new(move |_, _| written(&calls)));
            let mut config = ModelDmConfig::new(Some("bren"), &[], "m", "medium");
            config.open = Some(Arc::new(move |c: SessionConfig, set| {
                SessionHandle::open(c, fake.clone(), set)
            }));
            let dm = ModelDm::new(config, &pack, &prompts()).expect("the DM");
            tools.start_wake();
            game.with(|s| s.dm_wake = Some(DmWake::Narrate));
            dm.wake(DmWake::Narrate, "Narrate it.", &tools)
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
        }
    }

    /// A mid-scene change is said once, and a session opened after it has the voice in its
    /// instructions; a session that never left Plain hears nothing.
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
        assert!(
            !dm.session_config()
                .system_prompt
                .contains("voice of this table")
        );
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
        // A session opened now hears Dare in its instructions, with Dare's own section.
        let instructions = dm.session_config().system_prompt;
        assert!(
            instructions.contains("## The voice of this table"),
            "{instructions}"
        );
        assert!(instructions.contains("## Dare, the spectator's voice"));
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
        for file in ["clerk.md", "player.md"] {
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
        let dm = ModelDm::new(config, &pack, &prompts).expect("a Narrator without the voice part");
        assert!(
            !dm.session_config()
                .system_prompt
                .contains("voice of this table")
        );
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
        assert_eq!(dm.session_config().system_prompt.matches(rule).count(), 1);
    }

    /// The Narrator answers what the 12-23 Mill run left hanging, each rule told once: a talk
    /// handed to a companion, a rest asked for, a plea in a fight (AGT-189).
    #[test]
    fn a_companions_talk_rest_and_plea_get_an_answer() {
        let pack =
            read_pack(&crate::pack::studio().join("scenarios/the_silent_mill")).expect("the pack");
        let config = ModelDmConfig::new(None, &["kit".into()], "m", "medium");
        let dm = ModelDm::new(config, &pack, &prompts()).expect("the DM");
        let prompt = &dm.session_config().system_prompt;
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
        let prompt = &dm.session_config().system_prompt;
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
            dm_prompt(&prompts(), pack, None, &["torva".into()], language).expect("the prompt")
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
            let line = voice_line(voice, &section);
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
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("agents", &data, Some(1))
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
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let engine = GameEngine::start("agents", &data, Some(1))
            .await
            .expect("the engine");
        let options = TableOptions::new(
            Arc::new(engine),
            Some(nat20_api_contract::Handle("bren".into())),
            Vec::new(),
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
        let transport = fake.clone();
        config.open = Some(Arc::new(move |mut c: SessionConfig, set| {
            c.retry_delays_ms = [0, 0, 0];
            SessionHandle::open(c, transport.clone(), set)
        }));
        let player = ModelPlayer::new(config, &prompts()).expect("the player");
        let said = tokio::time::timeout(
            std::time::Duration::from_secs(20),
            crate::agents::PlayerAgent::wake(
                &player,
                crate::agents::PlayerWake::Declare,
                "Do you raise your hand?",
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
        crate::agents::PlayerAgent::close(&player).await;
    }
}
