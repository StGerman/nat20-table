//! The clerk of the arrivals book on the model (CON-90 part 3): `prompts/clerk.md` as his
//! instructions, one agent of the table like the Narrator, so he thinks where they do, on the
//! player's device (CON-129), one session for the whole visit, and his tools, one per thing his turn owes the
//! visit: `choose` (what he asks next, from [`Visit::clerk_moves`]), `name` (the name the player
//! gave in their own words), `pronoun` (the book's word for how the player said the story should
//! speak of them), `say` (his line on the player's own words, and which way it cut) and
//! `describe` (the description's two lines). The visit stays the table's: a move off his list, a line that breaks his voice's hard rules, or a
//! turn that fails falls back to [`ByTheBook`] for that one turn, so the book always closes.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use nat20_api_contract::Ability;
use nat20_api_server::template::{self, BOOK_CHOICE, Picks, SPELLS_CHOICE};
use nat20_seat_contract::{AgentPack, PACK_VERSIONS, PackAgent, WakeKind};

use crate::agent_wire::{AgentSession, AgentWire, WakeRules};
use crate::agents::prompt::{pack_tools, paragraph};
use crate::arrivals::{
    Answered, ByTheBook, Clerk, Field, Kind, Lang, MAX_ANSWER, MAX_NAME, Move, Pronoun, Visit,
    arms_of, quoted,
};
use crate::briefing::data;
use crate::prompts::{PromptName, Prompts};
use nat20_runtime::wake_name;

use crate::responses::{FunctionTool, ToolResult, ToolSet, ToolsFuture, TurnError};

/// Who he is on the agent wire.
const AGENT: &str = "clerk";

/// The part of the pack's `clerk` file that is his instructions: all of `prompts/clerk.md`, whose
/// own headings are a reader's and no parts.
const PART: &str = "clerk";

/// A clerk's turn runs no longer than this; then the turn falls back to the book.
pub const CLERK_TURN_TIMEOUT_MS: u64 = 60_000;

/// The longest line he may say: his pen word and two short sentences fit well inside it.
const MAX_LINE: usize = 320;

/// Words his voice never uses (design §4.2 rule 7), checked in any case. An English entry is
/// whole words (with its plural); a Russian entry is stems, each matching the start of a word,
/// so every case form is caught («мелким шрифтом», «душу»).
const NEVER: [&str; 25] = [
    "devil",
    "deal",
    "bargain",
    "contract",
    "soul",
    "fine print",
    "small print",
    "advantage",
    "proficiency",
    "hit points",
    "armor class",
    "saving throw",
    "spell slot",
    "дьявол",
    "сделк",
    "договор",
    "контракт",
    "душ",
    "мелк шрифт",
    "спасброс",
    "преимуществ",
    "бонус мастерств",
    "ячейк заклин",
    "класс доспех",
    "хиты",
];

/// The most sentences a line of his may have: the pen word and two short sentences (design §4.2
/// rule 2).
const MAX_SENTENCES: usize = 3;
/// A description line (`describe`'s body or mark): two sentences at most.
const MAX_LINE_SENTENCES: usize = 2;

/// The tool call his turn ended on: its name and arguments.
type Slot = Arc<Mutex<Option<(String, Value)>>>;

/// The never-word a line holds, if any.
pub fn never_word(line: &str) -> Option<&'static str> {
    let lower = line.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    NEVER.into_iter().find(|never| {
        let parts: Vec<&str> = never.split(' ').collect();
        let cyrillic = never.chars().any(|c| ('а'..='я').contains(&c));
        words.windows(parts.len()).any(|run| {
            run.iter().zip(&parts).all(|(w, p)| {
                if cyrillic {
                    w.starts_with(p)
                } else {
                    w == p || w.strip_suffix('s') == Some(p)
                }
            })
        })
    })
}

/// How many sentences a line has: runs of words ended by `.`, `!`, `?` or `…`.
pub fn sentences(line: &str) -> usize {
    line.split(['.', '!', '?', '…'])
        .filter(|s| s.chars().any(char::is_alphanumeric))
        .count()
}

/// His line as the table says it: the words alone, with any quotes he put round them taken off.
fn bare(line: &str) -> String {
    line.trim()
        .trim_matches(|c| matches!(c, '"' | '«' | '»' | '“' | '”'))
        .trim()
        .to_string()
}

/// The three tools. Each checks its arguments' shape and his voice's hard rules; what a call
/// carries is the turn's answer, read by [`ModelClerk`].
struct ClerkTools {
    slot: Slot,
    /// The one this turn asks for.
    wanted: &'static str,
}

fn text_arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// The shape of the answers `choose` carries (design §4.1): a field's question brings them, one
/// line each in his voice's hard rules, and no other move does. Whether an id is on the field's
/// list, and how many are left, is the visit's to check ([`Visit::offer`]).
fn check_answers(m: &str, answers: Option<&Value>) -> Result<(), String> {
    let list = match answers {
        None | Some(Value::Null) => &[][..],
        Some(Value::Array(list)) => list.as_slice(),
        Some(_) => return Err("`answers` is a list of {id, text}.".into()),
    };
    let field = m.strip_prefix("ask:").filter(|f| *f != "description");
    let Some(field) = field else {
        return if list.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "`answers` go with a field's question only; leave them out with {m}."
            ))
        };
    };
    if list.is_empty() {
        return Err(format!(
            "{m} needs `answers`: the answers the screen offers, written for this hero."
        ));
    }
    let longest = if field == "name" {
        MAX_NAME
    } else {
        MAX_ANSWER
    };
    for a in list {
        let text = text_arg(a, "text").ok_or("Each answer needs `text`, one line.")?;
        if text.contains('\n') || text.chars().count() > longest {
            return Err(format!(
                "Too long: each answer is one line under {longest} characters."
            ));
        }
        if field != "name" && id_arg(a).is_none() {
            return Err("Each answer needs its `id`, from the field's list.".into());
        }
        if let Some(word) = never_word(text) {
            return Err(format!(
                "\"{word}\" is a word nobody says here. Write it again."
            ));
        }
    }
    Ok(())
}

/// An answer's id as he wrote it: a word, or an origin's number.
fn id_arg(answer: &Value) -> Option<String> {
    match answer.get("id") {
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => text_arg(answer, "id").map(String::from),
    }
}

fn refused(text: String) -> ToolResult {
    ToolResult {
        text,
        is_error: true,
        settles_as: None,
    }
}

impl ClerkTools {
    fn check(name: &str, args: &Value) -> Result<(), String> {
        match name {
            "choose" => {
                let m = text_arg(args, "move")
                    .ok_or("choose needs `move`, one of the moves listed.")?;
                check_answers(m, args.get("answers"))
            }
            "name" => {
                let name = text_arg(args, "name").ok_or("name needs `name`, the name alone.")?;
                if name.trim().is_empty() || name.contains('\n') || name.chars().count() > MAX_NAME
                {
                    return Err(format!(
                        "Only the name, as the player gave it (under {MAX_NAME} characters, no sentence round it)."
                    ));
                }
                Ok(())
            }
            "pronoun" => match text_arg(args, "pronoun") {
                Some("he" | "she" | "they" | "unclear") => Ok(()),
                _ => Err("pronoun needs `pronoun`: he, she, they or unclear.".into()),
            },
            "say" => {
                let line = text_arg(args, "line").ok_or("say needs `line`, your words.")?;
                if !matches!(
                    text_arg(args, "kind"),
                    Some("favour" | "neutral" | "against")
                ) {
                    return Err("say needs `kind`: favour, neutral or against.".into());
                }
                if line.chars().count() > MAX_LINE || sentences(line) > MAX_SENTENCES {
                    return Err(format!(
                        "Too long: your pen word and at most two short sentences (under {MAX_LINE} characters)."
                    ));
                }
                if let Some(word) = never_word(line) {
                    return Err(format!("\"{word}\" is a word you never use. Say it again."));
                }
                Ok(())
            }
            "describe" => {
                let body = text_arg(args, "body").ok_or("describe needs `body`.")?;
                let mark = text_arg(args, "mark").ok_or("describe needs `mark`.")?;
                for line in [body, mark] {
                    if line.chars().count() > MAX_LINE || sentences(line) > MAX_LINE_SENTENCES {
                        return Err(format!(
                            "Too long: one short line each, two sentences at most (under {MAX_LINE} characters)."
                        ));
                    }
                    if let Some(word) = never_word(line) {
                        return Err(format!(
                            "\"{word}\" is a word you never use. Write it again."
                        ));
                    }
                }
                Ok(())
            }
            "build" => serde_json::from_value::<Picks>(args.clone())
                .map(|_| ())
                .map_err(|e| format!("build: {e}. Use the ids exactly as listed.")),
            other => Err(format!("No tool {other}.")),
        }
    }
}

impl ToolSet for ClerkTools {
    fn tools(&self) -> Vec<FunctionTool> {
        let text = |about: &str| json!({"type": "string", "description": about});
        vec![
            FunctionTool {
                name: "choose".into(),
                description: "Your turn between questions: what you do next, one of the moves the message lists.".into(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "move": text("The move, exactly as listed: ask:<field>, own:<question>, or sign."),
                        "answers": {
                            "type": "array",
                            "description": "With ask:<field> (never ask:description): the answers the screen offers the player to that question, written for this hero as the message says. With any other move, leave it out.",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "id": {"type": ["string", "number"], "description": "What the book writes for this answer, from the field's list in the message. No id at the name."},
                                    "text": text("The answer in the player's voice, one line."),
                                },
                                "required": ["text"],
                            },
                        },
                    },
                    "required": ["move"],
                }),
            },
            FunctionTool {
                name: "name".into(),
                description: "The name the player gave in their own words, as it goes into the book: the name alone, with any title or number that is part of it, in the player's own spelling.".into(),
                parameters: json!({
                    "type": "object",
                    "properties": {"name": text("The name alone: \"Call me Cornelius the Second, please\" is \"Cornelius the Second\".")},
                    "required": ["name"],
                }),
            },
            FunctionTool {
                name: "pronoun".into(),
                description: "The word the book writes for how the player, in their own words, said the story should speak of them.".into(),
                parameters: json!({
                    "type": "object",
                    "properties": {"pronoun": {"type": "string", "enum": ["he", "she", "they", "unclear"], "description": "The one the words plainly mean, from those the message lists; unclear when they name none of them."}},
                    "required": ["pronoun"],
                }),
            },
            FunctionTool {
                name: "say".into(),
                description: "Your line on the player's own words: your pen word and at most two short sentences, and which kind of answer it was.".into(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "line": text("What you say, in the run's language, without quotes."),
                        "kind": {"type": "string", "enum": ["favour", "neutral", "against"], "description": "favour: a claim in the hero's favour, with its trouble; neutral: noted, nothing added; against: a claim against the hero, with what came bundled to their good."},
                    },
                    "required": ["line", "kind"],
                }),
            },
            FunctionTool {
                name: "describe".into(),
                description: "The description's first two lines and the set of arms you choose for the hero. The table puts what the hero is before the first line and, from the set, what they carry after the second.".into(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "body": text("Line 1: the body and face."),
                        "mark": text("Line 2: the mark the past left."),
                        "arms": {"type": "string", "description": "The id of one set of arms from the message's list."},
                    },
                    "required": ["body", "mark", "arms"],
                }),
            },
            FunctionTool {
                name: "build".into(),
                description: "Once the book is closed: your picks for the hero, from the lists in the message, each with the line of the entry it rests on in `because`. Leave out what you would not change.".into(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "order": {"type": "array", "items": {"type": "string"}, "description": "The six abilities, best first: they take 15, 14, 13, 12, 10, 8."},
                        "plus_2": {"type": "string", "description": "The background's +2: one of its three abilities."},
                        "plus_1": {"type": "string", "description": "The background's +1: another of its three."},
                        "skills": {"type": "array", "items": {"type": "string"}},
                        "choices": {"type": "object", "additionalProperties": {"type": "array", "items": {"type": "string"}}, "description": "By prompt id, the ids picked."},
                        "because": {"type": "object", "additionalProperties": {"type": "string"}, "description": "For each pick's key (order, plus_2, skills, a prompt id), the line of the entry it rests on."},
                    },
                }),
            },
        ]
    }

    fn run<'a>(&'a self, name: &'a str, args: Value) -> ToolsFuture<'a> {
        Box::pin(async move {
            if let Err(why) = Self::check(name, &args) {
                return refused(why);
            }
            if name != self.wanted {
                return refused(format!("This turn is for `{}`.", self.wanted));
            }
            // The first good call of a turn is its answer; a second in the same response is not.
            if let Ok(mut slot) = self.slot.lock()
                && slot.is_none()
            {
                *slot = Some((name.to_string(), args));
            }
            ToolResult {
                text: "Written.".into(),
                is_error: false,
                settles_as: Some(name.into()),
            }
        })
    }
}

/// The model's clerk: one session for the visit, a fallback to the book for any turn that fails.
pub struct ModelClerk {
    wire: AgentWire,
    session: Option<AgentSession>,
    book: ByTheBook,
    /// Turns that fell back to the book, for the run's console.
    pub fell_back: u32,
}

impl ModelClerk {
    /// The prompt pack of a visit, with nobody but him in it: `prompts/clerk.md` whole, each turn
    /// ending on the tool it asked for.
    pub fn pack(prompts: &Prompts, model: &str, effort: &str) -> AgentPack {
        let clerk = PromptName::Clerk;
        let any = ClerkTools {
            slot: Slot::default(),
            wanted: "",
        };
        let tools = any.tools();
        let names = tools.iter().map(|tool| tool.name.clone()).collect();
        let text = &prompts.get(clerk).text;
        AgentPack {
            versions: PACK_VERSIONS,
            files: BTreeMap::from([
                (clerk.as_str().into(), format!("# {PART}\n\n{text}")),
                (
                    "briefing".into(),
                    include_str!("../../../../prompts/briefing.md").into(),
                ),
            ]),
            agents: vec![PackAgent {
                agent: AGENT.into(),
                role: clerk.as_str().into(),
                model: model.into(),
                effort: effort.into(),
                prompt: vec![paragraph(clerk.as_str(), PART, &[])],
                tools: pack_tools(tools, &[]),
                ends_on: BTreeMap::from([(wake_name(WakeKind::Book), names)]),
            }],
        }
    }

    /// A clerk who thinks where the agents of `wire` do; it carries his [`ModelClerk::pack`].
    pub fn new(wire: AgentWire) -> Self {
        ModelClerk {
            wire,
            session: None,
            book: ByTheBook,
            fell_back: 0,
        }
    }

    /// Closes his session.
    pub async fn close(&self) {
        if let Some(session) = &self.session {
            session.close().await;
        }
    }

    /// His session; a new one when the device that held it is another now. Every message of his
    /// says the whole book, so a new session misses nothing but his own turns.
    fn session(&mut self) -> &AgentSession {
        if self.session.as_ref().is_some_and(AgentSession::lost) {
            self.session = None;
        }
        let wire = &self.wire;
        self.session.get_or_insert_with(|| {
            let any = ClerkTools {
                slot: Slot::default(),
                wanted: "",
            };
            let rules = WakeRules {
                tools: any.tools().into_iter().map(|tool| tool.name).collect(),
                limit_ms: Some(CLERK_TURN_TIMEOUT_MS),
                limits_ms: HashMap::new(),
            };
            wire.open_own(AGENT, rules)
        })
    }

    /// One turn: the call of `tool` it ended on, if any.
    async fn turn(&mut self, message: String, tool: &'static str) -> Option<Value> {
        let mut answered = Ok(String::new());
        // Once more when his device went away in the middle of it.
        for _ in 0..2 {
            let slot = Slot::default();
            let tools = Arc::new(ClerkTools {
                slot: slot.clone(),
                wanted: tool,
            });
            let context = vec![data(message.clone())];
            answered = self.session().wake(WakeKind::Book, context, tools).await;
            // A turn cut after its tool call still answered: the call is what counts.
            let call = slot.lock().ok().and_then(|mut s| s.take());
            if let Some((_, args)) = call {
                return Some(args);
            }
            if !matches!(answered, Err(TurnError::ConnectionLost(_))) {
                break;
            }
        }
        // One line per lost turn, so a run that fell back says why (a dead sign-in, a timeout).
        let why = answered.map_or_else(|why| format!("{why:?}"), |_| "no such call".into());
        eprintln!("nat20: the clerk's `{tool}` turn fell back to the book: {why}");
        None
    }
}

/// The answers a `choose` call carries, as written; the visit checks them.
fn answers_of(args: &Value) -> Vec<Answered> {
    args["answers"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|a| {
                    Some(Answered {
                        id: id_arg(a),
                        text: bare(text_arg(a, "text")?),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// What his message says of the answers a field's question brings: how many, and the ids.
fn answers_brief(visit: &Visit<'_>, field: Field) -> Option<String> {
    let wanted = visit.answers_wanted(field);
    if wanted == 0 {
        return None;
    }
    let ids = visit.answer_ids(field);
    let list = |with_words: bool| {
        ids.iter()
            .map(|(id, words)| {
                if with_words && !words.is_empty() {
                    format!("{id} (\"{words}\")")
                } else {
                    id.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    Some(match field {
        Field::Name => format!(
            "{wanted} answers, no id: each `text` is a name alone, one this hero might carry, under {MAX_NAME} characters."
        ),
        Field::Pronoun => format!("{wanted} answers, one for each id: {}.", list(false)),
        Field::Trade if wanted == ids.len() => {
            format!("{wanted} answers, one for each id: {}.", list(true))
        }
        Field::OneThing => format!(
            "{wanted} answers. The id is the kind you will take it by: {}. One at least is against the hero.",
            list(false)
        ),
        _ => format!(
            "{wanted} answers, {wanted} different ids that suit this hero, out of: {}.",
            list(true)
        ),
    })
}

/// A move as his message lists it, and back.
pub fn move_id(m: &Move) -> Option<String> {
    match m {
        Move::Ask(field) => Some(format!("ask:{}", field.id())),
        Move::AskOwn(id) => Some(format!("own:{id}")),
        Move::Sign => Some("sign".into()),
        _ => None,
    }
}

fn field_name(field: Field) -> &'static str {
    match field {
        Field::Name => "the name",
        Field::Pronoun => "he, she or they",
        Field::Species => "what the hero is",
        Field::Trade => "the trade",
        Field::Origin => "where the hero was before",
        Field::OneThing => "one thing about the hero",
        Field::Description => "the description",
    }
}

/// The book as it stands, for his message: the form, the hero's own account, his observations,
/// and what he said last.
pub fn the_book_now(visit: &Visit<'_>) -> String {
    let mut lines = vec![match visit.lang() {
        Lang::En => "The run is in English.".to_string(),
        Lang::Ru => "The run is in Russian: say every line in Russian, to the hero on «ты».".into(),
    }];
    if let Some(p) = visit.pronoun() {
        let word = match (visit.lang(), p) {
            (Lang::Ru, Pronoun::He) => "он",
            (Lang::Ru, _) => "она",
            _ => p.id(),
        };
        lines.push(format!("The hero is \"{word}\"."));
    }
    lines.push("The form:".into());
    let page = visit.page();
    for (field, entry) in Field::ALL.into_iter().zip(&page.fields) {
        let value = entry.written.as_deref().unwrap_or("(empty)");
        lines.push(format!("- {}: {value}", field_name(field)));
    }
    let own = visit.own_account();
    if !own.is_empty() {
        lines.push(format!("The hero's own account: {}", own.join(" / ")));
    }
    let obs: Vec<&str> = visit
        .observations()
        .iter()
        .filter(|o| !o.struck)
        .map(|o| o.text.as_str())
        .collect();
    if !obs.is_empty() {
        lines.push(format!("Your observations: {}", obs.join(" ")));
    }
    let said = visit.said();
    let last: Vec<&str> = said
        .iter()
        .skip(said.len().saturating_sub(3))
        .map(String::as_str)
        .collect();
    lines.push(format!("Your last words: {}", last.join(" ")));
    lines.join("\n")
}

/// His message between questions.
pub fn next_message(visit: &Visit<'_>) -> String {
    let mut lines = vec![the_book_now(visit), String::new()];
    lines.push("Your turn between questions. Call `choose` with one of these moves (the table says a written question as written):".into());
    for m in visit.clerk_moves() {
        let Some(id) = move_id(&m) else { continue };
        let about = match &m {
            Move::Ask(field) => format!("ask for {}", field_name(*field)),
            Move::AskOwn(q) => format!(
                "your own question: {}",
                visit.own_question(q).unwrap_or_default()
            ),
            _ => "\"Sign.\": the form is full".to_string(),
        };
        lines.push(format!("- {id}: {about}"));
    }
    let asks: Vec<String> = visit
        .clerk_moves()
        .into_iter()
        .filter_map(|m| match m {
            Move::Ask(field) => Some(format!(
                "- ask:{}: {}",
                field.id(),
                answers_brief(visit, field)?
            )),
            _ => None,
        })
        .collect();
    if !asks.is_empty() {
        lines.push(String::new());
        lines.push(format!("With a field's question, write in `answers` what the screen will offer the player to it, for this hero and no other: each from what the book already holds and what the hero has said, each a different direction, in the player's own voice (\"I\"), one line under {MAX_ANSWER} characters, in the run's language, never a word of rules. The words in brackets are the book's own answer for that id: yours say it this hero's way. By the move you choose:"));
        lines.extend(asks);
    }
    lines.join("\n")
}

/// His message when the player said the name in their own words.
pub fn name_message(words: &str) -> String {
    format!(
        "The player answered the name in their own words: \"{words}\". Take the name out of them as it goes into the book, the name alone, with any title or number that is part of it, spelled as they said it. Call `name`."
    )
}

/// His message when the player said in their own words how the story should speak of them.
pub fn pronoun_message(visit: &Visit<'_>, words: &str) -> String {
    let offered = match visit.lang() {
        Lang::En => "he, she or they",
        Lang::Ru => "he or she (this run's language has no they)",
    };
    format!(
        "The player answered how the story should speak of them in their own words: \"{words}\". The book writes one word: {offered}. Call `pronoun` with the one the words plainly mean, or `unclear` when they name none of these; never guess it from the name or from anything else in the book."
    )
}

/// His message when own words wait for his line.
pub fn own_line_message(visit: &Visit<'_>) -> String {
    let words = visit.own_account().last().cloned().unwrap_or_default();
    let oath = visit.awaiting_reply().filter(|q| visit.asks_an_oath(q));
    let what = if let Some(q) = oath {
        format!(
            "You asked {} and the player answered in their own words: \"{words}\". The book holds the hero to these words, copied as said. Answer them in one short line, taken literally. Call it favour when they are the word the hero gave; call it neutral when the player does not say the word (they refuse, or put it off), and then nothing is copied.",
            visit.own_question(q).unwrap_or_default()
        )
    } else if let Some(q) = visit.awaiting_reply() {
        format!(
            "The player answered your own question {} in their own words: \"{words}\". Answer it in one short line; it is no observation, so call it neutral.",
            visit.own_question(q).unwrap_or_default()
        )
    } else if visit.awaiting_line() == Some(Field::Description) {
        format!(
            "The player said \"No. Write: …\" and dictated the description's lines: \"{words}\". Take it by the three kinds."
        )
    } else if let Some(taken) = visit.taken() {
        let field = visit.awaiting_line().map_or("what you asked", field_name);
        let kind = match taken.kind {
            Some(Kind::Favour) => " You wrote it as one in the hero's favour: answer by that kind.",
            Some(Kind::Against) => " You wrote it as one against the hero: answer by that kind.",
            Some(Kind::Neutral) => " You wrote it as a neutral one: answer by that kind.",
            None => " Decide which kind it is and answer by it.",
        };
        let writes = taken
            .id
            .as_ref()
            .map(|id| format!(" (the book writes {id})"))
            .unwrap_or_default();
        format!(
            "To {field} the player took one of the answers you wrote: \"{words}\"{writes}.{kind}"
        )
    } else {
        let field = visit.awaiting_line().map_or("what you asked", field_name);
        format!(
            "The player answered {field} in their own words (or objected): \"{words}\". Decide which kind it is and answer by it."
        )
    };
    let pen = format!(
        "Your pen words here: {} {}",
        quoted(visit.lang(), &visit.as_you_say()),
        quoted(visit.lang(), &visit.noted())
    );
    [
        the_book_now(visit),
        String::new(),
        what,
        pen,
        "Call `say` with your line and its kind.".into(),
    ]
    .join("\n")
}

/// His message when he writes the description: the two lines are his, and so is the choice of
/// arms, from the trade's sets (design §4.9); the table writes the carried line from it.
pub fn describe_message(visit: &Visit<'_>) -> String {
    let sets = arms_of(visit);
    let arms = if sets.is_empty() {
        "No set of arms is on the list: give `arms` as an empty string.".to_owned()
    } else {
        format!(
            "Choose the hero's arms, the set the entry so far fits best, and give its id as `arms`: {}. The table writes what the hero carries from that set; you never write it.",
            sets.iter().map(arms_words).collect::<Vec<_>>().join("; ")
        )
    };
    [
        the_book_now(visit),
        String::new(),
        "Write the description: call `describe` with line 1, the body and face (the table puts what the hero is before it), and line 2, the mark the past left.".into(),
        arms,
    ]
    .join("\n")
}

/// A set of arms as his message lists it: its id and what is in it, each thing once with how
/// many when there is more than one (`handaxe x4`), as the carried line will count them.
fn arms_words(set: &template::ArmsSet) -> String {
    let mut things: Vec<(String, u32)> = Vec::new();
    for i in &set.items {
        let name = i
            .item
            .rsplit('.')
            .next()
            .unwrap_or_default()
            .replace('_', " ");
        match things.iter_mut().find(|(known, _)| *known == name) {
            Some((_, n)) => *n += u32::from(i.quantity),
            None => things.push((name, u32::from(i.quantity))),
        }
    }
    let items: Vec<String> = things
        .into_iter()
        .map(|(name, n)| if n > 1 { format!("{name} x{n}") } else { name })
        .collect();
    // The Monk's empty hands.
    let items = if items.is_empty() {
        "nothing".to_owned()
    } else {
        items.join(", ")
    };
    format!("{} ({items})", set.id)
}

/// His message once the book is closed: what the trade leaves open, from its template.
pub fn build_message(visit: &Visit<'_>) -> String {
    let mut lines = vec![the_book_now(visit), String::new()];
    lines.push(format!("The book is closed. Now build the hero the entry describes, so that the hero is good to play as written. Nothing you pick is said aloud. The entry:\n{}", visit.look()));
    for (q, a) in visit.picks() {
        lines.push(format!("Your own question {q}: they answered {a}."));
    }
    let trade = visit.field(Field::Trade).unwrap_or_default();
    let template = template::read(trade).and_then(|t| match visit.background() {
        Some(bg) => template::with_background(&t, &template::read_backgrounds()?, &bg),
        None => Ok(t),
    });
    match template {
        Ok(t) => {
            let o = &t.open;
            lines.push(format!(
                "- order: the six abilities best first (strength, dexterity, constitution, intelligence, wisdom, charisma). Two limits on the scores with the bonus added: {} is first or second (a tie counts); constitution is never last or tied for last.",
                ability_id(o.ability)
            ));
            lines.push(format!(
                "- plus_2 and plus_1: two different ones of {}.",
                o.background_abilities
                    .iter()
                    .map(|a| ability_id(*a))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            lines.push(format!(
                "- skills: {} of {}.",
                o.skills.count,
                o.skills
                    .from
                    .iter()
                    .map(|s| json!(s).as_str().unwrap_or_default().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            for (prompt, list) in &o.choices {
                lines.push(format!(
                    "- choices.{prompt}: {} of {}.",
                    list.count,
                    list.from.join(", ")
                ));
            }
            if o.choices.contains_key(BOOK_CHOICE) {
                lines.push(format!(
                    "The spells of {SPELLS_CHOICE} are the ones ready at once: each is one of those you write into the book, {BOOK_CHOICE}."
                ));
            }
            // The arms were chosen with the description, whose carried line names them.
            if let Some(set) = t.arms.iter().find(|a| Some(a.id.as_str()) == visit.arms()) {
                lines.push(format!(
                    "The arms are chosen already and stay: {}.",
                    arms_words(set)
                ));
            }
        }
        Err(why) => lines.push(format!("(No template: {why}. Call `build` with nothing.)")),
    }
    lines.push("Call `build`.".into());
    lines.join("\n")
}

fn ability_id(a: Ability) -> String {
    json!(a).as_str().unwrap_or_default().to_string()
}

impl Clerk for ModelClerk {
    async fn next(&mut self, visit: &Visit<'_>) -> (Move, Vec<Answered>) {
        let moves = visit.clerk_moves();

        let chosen = self
            .turn(next_message(visit), "choose")
            .await
            .and_then(|args| {
                let id = args["move"].as_str()?.trim();
                let m = moves
                    .iter()
                    .find(|m| move_id(m).as_deref() == Some(id))
                    .cloned()?;
                Some((m, answers_of(&args)))
            });
        match chosen {
            Some(turn) => turn,
            None => {
                self.fell_back += 1;
                self.book.next(visit).await
            }
        }
    }

    async fn name_of(&mut self, visit: &Visit<'_>, words: &str) -> String {
        let name = self
            .turn(name_message(words), "name")
            .await
            .and_then(|args| text_arg(&args, "name").map(|n| bare(n.trim())))
            .filter(|n| !n.is_empty());
        match name {
            Some(name) => name,
            None => {
                self.fell_back += 1;
                self.book.name_of(visit, words).await
            }
        }
    }

    async fn pronoun_of(&mut self, visit: &Visit<'_>, words: &str) -> Option<Pronoun> {
        let said = self.turn(pronoun_message(visit, words), "pronoun").await;
        match said.as_ref().and_then(|args| text_arg(args, "pronoun")) {
            Some("he") => Some(Pronoun::He),
            Some("she") => Some(Pronoun::She),
            Some("they") => Some(Pronoun::They),
            Some(_) => None,
            None => {
                self.fell_back += 1;
                self.book.pronoun_of(visit, words).await
            }
        }
    }

    async fn own_line(&mut self, visit: &Visit<'_>) -> (String, Kind) {
        let said = self
            .turn(own_line_message(visit), "say")
            .await
            .and_then(|args| {
                let line = bare(args["line"].as_str()?);
                let kind = match args["kind"].as_str()?.trim() {
                    "favour" => Kind::Favour,
                    "against" => Kind::Against,
                    _ => Kind::Neutral,
                };
                (!line.is_empty()).then_some((line, kind))
            });
        match said {
            Some((line, kind)) => {
                // His reply to his own question is never a "but".
                let kind = if visit.awaiting_reply().is_some() {
                    Kind::Neutral
                } else {
                    kind
                };
                (quoted(visit.lang(), &line), kind)
            }
            None => {
                self.fell_back += 1;
                self.book.own_line(visit).await
            }
        }
    }

    async fn describe(&mut self, visit: &Visit<'_>) -> ([String; 2], Option<String>) {
        let lines = self
            .turn(describe_message(visit), "describe")
            .await
            .and_then(|args| {
                let body = text_arg(&args, "body")?.to_string();
                let mark = text_arg(&args, "mark")?.to_string();
                let arms = text_arg(&args, "arms").map(str::to_string);
                Some(([body, mark], arms))
            });
        match lines {
            Some(described) => described,
            None => {
                self.fell_back += 1;
                self.book.describe(visit).await
            }
        }
    }

    async fn build(&mut self, visit: &Visit<'_>) -> Picks {
        let picks = self
            .turn(build_message(visit), "build")
            .await
            .and_then(|args| serde_json::from_value::<Picks>(args).ok());
        match picks {
            Some(picks) => picks,
            None => {
                self.fell_back += 1;
                self.book.build(visit).await
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_words_are_whole_words_and_russian_stems() {
        assert_eq!(never_word("No deal."), Some("deal"));
        assert_eq!(never_word("An ideal hand."), None);
        assert_eq!(never_word("Read the fine print."), Some("fine print"));
        assert_eq!(never_word("Это наша сделка."), Some("сделк"));
        assert_eq!(never_word("Так и запишем."), None);
        assert_eq!(never_word("Twin souls."), Some("soul"));
        assert_eq!(never_word("Твоя душа остаётся здесь."), Some("душ"));
        assert_eq!(never_word("Записано мелким шрифтом."), Some("мелк шрифт"));
        assert_eq!(
            never_word("Бонус мастерства поможет."),
            Some("бонус мастерств")
        );
        assert_eq!(
            never_word("Ячейка заклинания пригодится."),
            Some("ячейк заклин")
        );
        assert_eq!(never_word("Мелкий торговец."), None);
    }

    #[test]
    fn a_line_counts_its_sentences() {
        assert_eq!(
            sentences("Noted. The river rises. The quay floods. The boats wait."),
            4
        );
        assert_eq!(sentences("Noted: a mole, left cheek."), 1);
        assert_eq!(sentences("«Так и запишем». Пишет. «Ну...»"), 3);
    }

    #[test]
    fn a_say_too_long_in_sentences_or_with_a_never_word_is_refused() {
        let say = |line: &str| ClerkTools::check("say", &json!({"line": line, "kind": "favour"}));
        assert!(say("Noted. The river rises. The quay floods. The boats wait.").is_err());
        assert!(say("Записано мелким шрифтом.").is_err());
        assert!(say("Just as you say. The cats came with it.").is_ok());
        let kind = ClerkTools::check("say", &json!({"line": "Noted.", "kind": " against "}));
        assert!(kind.is_ok());
        let describe = ClerkTools::check(
            "describe",
            &json!({"body": "Душа нараспашку.", "mark": "Шрам."}),
        );
        assert!(describe.is_err());
        let describe = |body: &str| {
            ClerkTools::check(
                "describe",
                &json!({"body": body, "mark": "Ink on the nose."}),
            )
        };
        assert!(describe("Narrow shoulders. Red hair. Pale cheeks. Ink on the nose.").is_err());
        assert!(describe("Narrow shoulders, red hair. Pale cheeks.").is_ok());
    }

    /// The list he chooses his arms from counts what the carried line will count.
    #[test]
    fn a_set_of_arms_is_listed_with_how_many_of_each_thing() {
        let words = |trade: &str, id: &str| {
            let t = template::read(trade).expect("the template");
            arms_words(t.arms.iter().find(|a| a.id == id).expect("the set"))
        };
        assert_eq!(
            words("barbarian", "greataxe"),
            "greataxe (greataxe, handaxe x4)"
        );
        assert_eq!(
            words("rogue", "two_daggers"),
            "two_daggers (leather armor, dagger x2)"
        );
        assert_eq!(words("monk", "empty_hands"), "empty_hands (nothing)");
    }

    #[test]
    fn quotes_he_put_round_his_line_come_off() {
        assert_eq!(bare("\"Just as you say.\""), "Just as you say.");
        assert_eq!(bare("«Так и запишем»"), "Так и запишем");
    }
}
