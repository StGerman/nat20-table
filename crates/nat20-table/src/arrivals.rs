//! The arrivals book: the visit that makes the hero (CON-90, own-hero design §4.1 to §4.6, §7 E17,
//! exit row 4). The form of seven fields and the check that each is filled before "Sign." is
//! offered, whatever the order; the clerk's written lines from `arrivals/lines.json` (AGT-182);
//! the answers the screen offers after every question, every "but" and every answer he gives for
//! the hero; the reading in two parts; the one strike; and the entry the book holds when it
//! closes.
//!
//! This module holds no model. The model's clerk (his prompt is `prompts/clerk.md`) chooses the
//! order, asks, and speaks his own line on the player's own words; everything here is the table's
//! side: what he may do next, what the screen offers, what is written down. A written answer
//! always gets its written line, said exactly.

use std::collections::BTreeMap;
use std::path::Path;

use nat20_seat_contract::{
    BookField, BookObservation, BookPage, Choice, ChoiceAct, HumanPrompt, Language, PlayerIntent,
    SeatCommand, SeatThemed, SuggestState, SuggestionUsed, TableEvent,
};
use serde::Deserialize;

use nat20_api_server::template::{self, ArmsSet, Picks};

use crate::choices::blank;
use crate::seat::SeatHandle;

/// The book's language: the run's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// English.
    En,
    /// Russian.
    Ru,
}

/// How the story speaks of the hero. A Russian run offers he and she only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pronoun {
    /// He / он.
    He,
    /// She / она.
    She,
    /// They (English only).
    They,
}

impl Pronoun {
    /// Its id in the book: `he`, `she`, `they`.
    pub fn id(self) -> &'static str {
        match self {
            Pronoun::He => "he",
            Pronoun::She => "she",
            Pronoun::They => "they",
        }
    }
}

/// A text of the book: one string, or one form per pronoun.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Text {
    /// The same for everyone.
    Plain(String),
    /// One form per pronoun; Russian has he and she.
    Forms(BTreeMap<Pronoun, String>),
}

impl Text {
    fn form(&self, pronoun: Option<Pronoun>) -> &str {
        match self {
            Text::Plain(s) => s,
            Text::Forms(forms) => {
                // Before the pronoun is written, and for "they" in Russian, the masculine form
                // stands, as Russian grammar does with an unknown person.
                let want = pronoun.unwrap_or(Pronoun::He);
                forms
                    .get(&want)
                    .or_else(|| forms.get(&Pronoun::He))
                    .map_or("", String::as_str)
            }
        }
    }
}

/// A text in both languages; an English-only one (the "they" offers) has no Russian.
#[derive(Debug, Clone, Deserialize)]
pub struct Pair {
    /// English.
    pub en: Text,
    /// Russian.
    pub ru: Option<Text>,
}

impl Pair {
    /// The text in `lang` for `pronoun`, with `{name}` filled.
    pub fn say(&self, lang: Lang, pronoun: Option<Pronoun>, name: &str) -> String {
        let text = match lang {
            Lang::En => &self.en,
            Lang::Ru => self.ru.as_ref().unwrap_or(&self.en),
        };
        text.form(pronoun).replace("{name}", name)
    }
}

/// Which way an answer cuts (design §4.3): a trouble, nothing, or a kindness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// In the hero's favour: a trouble came bundled with it.
    Favour,
    /// Neither: "Noted." and nothing added.
    Neutral,
    /// Against the hero: what came bundled is to the hero's good.
    Against,
}

/// The one written objection offered after a "but".
#[derive(Debug, Clone, Deserialize)]
pub struct Objection {
    /// What the hero says.
    pub says: Pair,
    /// His line to it.
    pub clerk: Pair,
}

/// A written answer with his line: a species, a trade, an origin, one of the thirteen.
#[derive(Debug, Clone, Deserialize)]
struct Written {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    n: Option<u32>,
    #[serde(default)]
    at: Option<u32>,
    #[serde(default)]
    offered_first: bool,
    #[serde(default)]
    word: Option<Pair>,
    #[serde(default)]
    line: Option<Pair>,
    #[serde(default)]
    says: Option<Pair>,
    kind: Kind,
    clerk: Pair,
    #[serde(default)]
    objection: Option<Objection>,
    /// An origin's background, by core's short id (`soldier`, `criminal`, …; design §4.8).
    #[serde(default)]
    background: Option<String>,
}

impl Written {
    fn key(&self) -> String {
        self.id
            .clone()
            .unwrap_or_else(|| self.n.map_or_else(String::new, |n| n.to_string()))
    }

    /// What the hero says choosing it: the offer's words.
    fn said(&self) -> &Pair {
        self.says
            .as_ref()
            .or(self.line.as_ref())
            .or(self.word.as_ref())
            .expect("a written answer has its words")
    }
}

#[derive(Debug, Clone, Deserialize)]
struct NameOffer {
    id: String,
    name: Pair,
    #[serde(default)]
    pronoun: Option<Pronoun>,
}

#[derive(Debug, Clone, Deserialize)]
struct NameLine {
    kind: Kind,
    clerk: Pair,
    objection: Objection,
}

#[derive(Debug, Clone, Deserialize)]
struct Says {
    id: String,
    says: Pair,
    #[serde(default)]
    clerk: Option<Pair>,
    #[serde(default)]
    en_only: bool,
    /// The hero keeps the word to themself: there is one, and nobody writes it down.
    #[serde(default)]
    unsaid: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct FieldLines {
    id: String,
    ask: Pair,
    /// The question asked a second time, narrower, after own words that did not answer it.
    #[serde(default)]
    ask_again: Option<Pair>,
    #[serde(default)]
    offers: serde_json::Value,
    #[serde(default)]
    line: Option<NameLine>,
    #[serde(default)]
    plain_from_name: Option<Pair>,
    #[serde(default)]
    correct_him: Vec<Says>,
    #[serde(default)]
    more: Option<Pair>,
    #[serde(default)]
    that_you: Option<Pair>,
    /// The description's last line: what the hero carries, `{things}` the chosen arms.
    #[serde(default)]
    carries: Option<Pair>,
    /// A thing carried more than once, as he says it ("four handaxes"): one line for each
    /// thing and count a trade's arms hold.
    #[serde(default)]
    carries_counted: Vec<Counted>,
    /// A thing carried more than once that has no line of its own: `{thing}` and `{n}`.
    #[serde(default)]
    carries_many: Option<Pair>,
    /// What stands for `{things}` when the arms are empty hands.
    #[serde(default)]
    carries_nothing: Option<Pair>,
}

/// How the carried line says one thing carried more than once.
#[derive(Debug, Clone, Deserialize)]
struct Counted {
    /// The item's short id (`handaxe`).
    thing: String,
    /// How many.
    n: u32,
    says: Pair,
}

#[derive(Debug, Clone, Deserialize)]
struct Question {
    id: String,
    to: String,
    ask: Pair,
    offers: Vec<Says>,
    /// What the hero keeps of the answer.
    #[serde(default)]
    keeps: Option<Keeps>,
}

/// What an answer to a question of his own leaves with the hero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Keeps {
    /// The words the hero has sworn: the Narrator holds the hero to them (decision 0151). He
    /// always asks for them, and copies them as they were said.
    Oath,
}

#[derive(Debug, Clone, Deserialize)]
struct Pen {
    as_you_say: Pair,
    noted: Pair,
    struck: Pair,
}

#[derive(Debug, Clone, Deserialize)]
struct Moments {
    opening: Pair,
    sign: Pair,
    asked_to_read: Pair,
    reading_own_account: Pair,
    reading_observations: Pair,
    after_strike: Pair,
    leaving: Pair,
}

#[derive(Debug, Clone, Deserialize)]
struct Offers {
    sign: Pair,
    read_first: Pair,
    strike: Pair,
    sign_as_it_stands: Pair,
    say_nothing: Pair,
    own_words: Pair,
}

/// The book's written lines, `arrivals/lines.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct Book {
    pen: Pen,
    moments: Moments,
    offers: Offers,
    fields: Vec<FieldLines>,
    species: Vec<Written>,
    trades: Vec<Written>,
    origins: Vec<Written>,
    answers: Vec<Written>,
    questions: Vec<Question>,
}

impl Book {
    /// Reads the book from a repository checkout, with the trades the writers' content can build: a
    /// trade with no template yet is not offered (New trades rule H1).
    pub fn read(repo: &Path) -> Result<Book, String> {
        let mut book = Self::whole(repo)?;
        let present = nat20_api_server::template::present();
        book.trades
            .retain(|t| present.iter().any(|p| *p == t.key()));
        Ok(book)
    }

    /// Reads the book with every trade it has lines for.
    pub fn whole(repo: &Path) -> Result<Book, String> {
        let file = repo.join("arrivals/lines.json");
        let raw = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        serde_json::from_str(&raw).map_err(|e| format!("{}: {e}", file.display()))
    }

    fn field(&self, field: Field) -> &FieldLines {
        self.fields
            .iter()
            .find(|f| f.id == field.id())
            .expect("the book has all seven fields")
    }

    fn written(&self, field: Field, id: &str) -> Option<&Written> {
        let list = match field {
            Field::Species => &self.species,
            Field::Trade => &self.trades,
            Field::Origin => &self.origins,
            Field::OneThing | Field::Description => &self.answers,
            Field::Name | Field::Pronoun => return None,
        };
        let at = match field {
            Field::OneThing => Some(6),
            Field::Description => Some(7),
            _ => None,
        };
        list.iter()
            .find(|w| w.key() == id && (at.is_none() || w.at == at))
    }
}

/// The seven fields of the form (design §4.1), in his usual order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Field {
    /// 1, the name.
    Name,
    /// 2, he / she / they.
    Pronoun,
    /// 3, what the hero is.
    Species,
    /// 4, the trade.
    Trade,
    /// 5, where the hero was before.
    Origin,
    /// 6, one thing about the hero.
    OneThing,
    /// 7, the description he writes.
    Description,
}

impl Field {
    /// All seven, in his usual order.
    pub const ALL: [Field; 7] = [
        Field::Name,
        Field::Pronoun,
        Field::Species,
        Field::Trade,
        Field::Origin,
        Field::OneThing,
        Field::Description,
    ];

    /// The field's id in the book.
    pub fn id(self) -> &'static str {
        match self {
            Field::Name => "name",
            Field::Pronoun => "pronoun",
            Field::Species => "species",
            Field::Trade => "trade",
            Field::Origin => "origin",
            Field::OneThing => "one_thing",
            Field::Description => "description",
        }
    }
}

impl Move {
    /// What the screen does with an offer besides sending its number: own words open a field, and
    /// a strike names the observation it strikes (CON-88).
    fn act(&self) -> Option<ChoiceAct> {
        match self {
            Move::OwnWords => Some(ChoiceAct::OwnWords {}),
            Move::Strike(i) => Some(ChoiceAct::Strike {
                observation: u32::try_from(*i).unwrap_or(u32::MAX),
            }),
            _ => None,
        }
    }
}

/// An answer the screen offers, with the words it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// What choosing it does.
    pub move_: Move,
    /// The words on the screen.
    pub says: String,
}

/// What the player (or, for [`Move::Ask`], [`Move::AskOwn`] and [`Move::Sign`] between
/// questions, the clerk's turn) does next. [`Move::Describe`] and [`Move::OwnLine`] only name what
/// his turn owes in [`Visit::clerk_moves`]; they are played through [`Visit::describe`] and
/// [`Visit::own_line`], which carry the model's words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Move {
    /// He asks for a field.
    Ask(Field),
    /// He asks one of his own written questions (by id).
    AskOwn(String),
    /// A written answer to the field or question being asked, by its id.
    Written(String),
    /// An answer he wrote for this hero to the field being asked (design §4.1, decision 0147),
    /// by its place among those kept.
    Offered(usize),
    /// "Someone less common", "None of these": the rest of the species or the trades unfold.
    More,
    /// The player's own words to the question being asked.
    OwnWords,
    /// The written objection after a "but".
    Object,
    /// Correct his guess of the pronoun.
    CorrectHim(Pronoun),
    /// Say nothing to the "but".
    SayNothing,
    /// He writes the description's first two lines (the model's), and code adds the species word
    /// and what the hero carries.
    Describe,
    /// "That's me."
    ThatsMe,
    /// "No. Write: …": the player's own words for the description's two lines.
    WriteIt,
    /// "Look again": he strikes the two lines and writes others.
    LookAgain,
    /// His own line on the player's own words (from the model), with which way it cut.
    OwnLine,
    /// "Sign." (also "Sign as it stands." after the reading).
    Sign,
    /// "Read it to me first."
    ReadFirst,
    /// Strike his observation at this index.
    Strike(usize),
}

/// An answer he wrote for this hero, as his turn gives it (design §4.1, decision 0147): the
/// words the screen offers, in the player's voice, and what the book writes for them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    /// What the book writes: a pronoun, a species, a trade or an origin by the book's id; at the
    /// one thing the kind (`favour`, `neutral`, `against`); none at the name.
    pub id: Option<String>,
    /// The words, one line.
    pub text: String,
}

/// An answer of his the visit kept for the open question: checked, with its kind at the one
/// thing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    /// What the book writes (see [`Answered::id`]); none at the name and the one thing.
    pub id: Option<String>,
    /// The words on the screen, which the page, the hero's own account and the reading keep.
    pub text: String,
    /// Which way he meant it: the one thing's alone.
    pub kind: Option<Kind>,
}

/// The longest answer he may write, in characters.
pub const MAX_ANSWER: usize = 160;
/// The longest name, in characters (his `name` tool's limit too).
pub const MAX_NAME: usize = 60;

/// An observation of his: a "but", which the reading offers to strike.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    /// The field it was written at.
    pub at: Field,
    /// His line, as said.
    pub text: String,
    /// Struck at the reading.
    pub struck: bool,
}

/// Why a move is refused: it is not on offer now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused(pub String);

fn refuse(m: &Move) -> Result<(), Refused> {
    Err(Refused(format!("{m:?} is not on offer now")))
}

/// Where the visit stands.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Stage {
    /// Before he asks anything, or between questions: his turn.
    Between,
    /// He has asked a field (or his own question) and waits for the answer.
    Asked(Asked),
    /// The player said the name in their own words ("Call me Cornelius the Second"): the name
    /// itself is his to take out of them before the book holds it.
    AwaitingName(String),
    /// The player said how the story should speak of them in their own words ("She, mostly"):
    /// which word the book writes is his to take out of them.
    AwaitingPronoun(String),
    /// The player answered in own words: his line comes from the model.
    AwaitingOwnLine(Field),
    /// The player answered one of his own questions in own words: his reply comes from the
    /// model, and it is no observation (his questions are not fields of the form).
    AwaitingOwnReply(String),
    /// After a "but": objection, own words, or nothing.
    But(Field),
    /// He wrote the description and asked "That you?".
    ThatYou,
    /// "No. Write: …": the player's own words for the two lines.
    Dictating,
    /// He turned the book round: "Sign." or "Read it to me first."
    AtSign,
    /// He read it aloud: one strike, or sign as it stands.
    Read,
    /// He struck one: only "Sign." is left.
    Struck,
    /// Signed; the book is closed.
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Asked {
    Field(Field),
    Own(String),
}

/// What stands before an answer in own words among [`Visit::picks`].
const OWN: &str = "own: ";
/// The pick of a hero who was asked for the word they gave and did not say it.
const UNSAID: &str = "unsaid";

/// The look a trade's figure is drawn in (New trades rule H0): figures go by look, not by trade.
pub fn look_of(trade: &str) -> &str {
    match trade {
        "paladin" => "fighter",
        "sorcerer" | "warlock" => "wizard",
        "ranger" | "rogue" => "leather",
        own => own,
    }
}

/// The pencil figure of a hero, by the studio's file name (`halfling-she-wizard`): a hero spoken of
/// as "they" is one of the two figures, by their name.
#[must_use]
pub fn figure(species: &str, pronoun: Pronoun, name: &str, trade: &str) -> String {
    let who = match pronoun {
        Pronoun::He => "he",
        Pronoun::She => "she",
        Pronoun::They if name.bytes().fold(0u8, u8::wrapping_add) % 2 == 0 => "he",
        Pronoun::They => "she",
    };
    format!("{species}-{who}-{}", look_of(trade))
}

/// One visit to the arrivals book.
#[derive(Debug, Clone)]
pub struct Visit<'b> {
    book: &'b Book,
    lang: Lang,
    stage: Stage,
    /// The fields whose whole written list is on the screen.
    unfolded: std::collections::BTreeSet<Field>,
    name: Option<String>,
    pronoun: Option<Pronoun>,
    pronoun_guessed: bool,
    filled: BTreeMap<Field, String>,
    /// The fields answered in the player's own words: the page shows them as said, never as an
    /// id of the book.
    own: std::collections::BTreeSet<Field>,
    /// The hero's own account: what the player said, objections included, in order.
    own_account: Vec<String>,
    observations: Vec<Observation>,
    /// The written objection waiting after the current "but", if it has one.
    objection: Option<&'b Objection>,
    /// The answers to his own questions, by question id.
    picks: BTreeMap<String, String>,
    description: Option<[String; 2]>,
    /// The set of arms he chose with the description, by its id in the trade's template: the
    /// build takes it (design §4.9).
    arms: Option<String>,
    /// What that set holds, as the description's last line names it; `None` while no set is
    /// chosen, empty for empty hands.
    carries: Option<Vec<String>>,
    /// What he has said, in order: the page's lines.
    said: Vec<String>,
    /// The answers he wrote for the question that is open (decision 0147); empty when the
    /// written pool answers it.
    offered: Vec<Kept>,
    /// The fields answered with one of his answers that carries an id: the words the page shows
    /// for them (the field itself holds the id the build reads).
    worded: BTreeMap<Field, String>,
    /// The answer of his the player took, until his line on it is said.
    taken: Option<Kept>,
}

impl<'b> Visit<'b> {
    /// A visit opens with his one sentence.
    pub fn open(book: &'b Book, lang: Lang) -> Visit<'b> {
        let mut v = Visit {
            book,
            lang,
            stage: Stage::Between,
            unfolded: std::collections::BTreeSet::new(),
            name: None,
            pronoun: None,
            pronoun_guessed: false,
            filled: BTreeMap::new(),
            own: std::collections::BTreeSet::new(),
            own_account: Vec::new(),
            observations: Vec::new(),
            offered: Vec::new(),
            worded: BTreeMap::new(),
            taken: None,
            objection: None,
            picks: BTreeMap::new(),
            description: None,
            arms: None,
            carries: None,
            said: Vec::new(),
        };
        let opening = v.say(&book.moments.opening);
        v.said.push(opening);
        v
    }

    fn say(&self, pair: &Pair) -> String {
        pair.say(self.lang, self.pronoun, self.name.as_deref().unwrap_or(""))
    }

    /// Every field is filled: the only condition for "Sign." (design §4.1).
    pub fn form_filled(&self) -> bool {
        Field::ALL.iter().all(|f| self.filled.contains_key(f))
    }

    /// The fields still empty.
    pub fn empty_fields(&self) -> Vec<Field> {
        Field::ALL
            .into_iter()
            .filter(|f| !self.filled.contains_key(f))
            .collect()
    }

    /// What is written in a field.
    pub fn field(&self, field: Field) -> Option<&str> {
        self.filled.get(&field).map(String::as_str)
    }

    /// What he has said so far, in order.
    pub fn said(&self) -> &[String] {
        &self.said
    }

    /// His observations, struck ones included.
    pub fn observations(&self) -> &[Observation] {
        &self.observations
    }

    /// The answers to his own questions, by question id.
    pub fn picks(&self) -> &BTreeMap<String, String> {
        &self.picks
    }

    /// Whether the player is dictating the description's lines ("No. Write: …").
    pub fn dictating(&self) -> bool {
        self.stage == Stage::Dictating
    }

    /// The run's language.
    pub fn lang(&self) -> Lang {
        self.lang
    }

    /// His pen word to anything the hero says of themself: "Just as you say."
    pub fn as_you_say(&self) -> String {
        self.say(&self.book.pen.as_you_say)
    }

    /// The page as the seat sends it.
    pub fn page(&self) -> BookPage {
        BookPage {
            fields: Field::ALL
                .into_iter()
                .map(|f| BookField {
                    field: f.id().to_string(),
                    written: self.written_text(f),
                })
                .collect(),
            description: self.description_lines(),
            observations: self
                .observations
                .iter()
                .map(|o| BookObservation {
                    text: o.text.clone(),
                    struck: o.struck,
                })
                .collect(),
            closed: self.closed(),
            asking: match &self.stage {
                Stage::Asked(Asked::Field(f)) => Some(f.id().to_string()),
                Stage::AwaitingName(_) => Some(Field::Name.id().to_string()),
                Stage::AwaitingPronoun(_) => Some(Field::Pronoun.id().to_string()),
                Stage::ThatYou | Stage::Dictating => Some(Field::Description.id().to_string()),
                _ => None,
            },
            doodle: self.doodle(),
        }
    }

    /// The hero's doodle (design §4.6, decision 0150) as art paths, once what the hero is, the
    /// trade and how the hero is spoken of are written: `heroes/<theme>/<species>-<he|she>-<look>.webp`.
    /// Only he and she were drawn, so a hero spoken of as "they" takes one of the two by the
    /// hero's name, the same one every time, and has none until the name is written.
    fn doodle(&self) -> Option<SeatThemed> {
        let species = self.filled.get(&Field::Species)?;
        let trade = self.filled.get(&Field::Trade)?;
        let pronoun = self.pronoun?;
        let name = match pronoun {
            Pronoun::They => self.name.as_deref()?,
            Pronoun::He | Pronoun::She => "",
        };
        let figure = figure(species, pronoun, name, trade);
        let art = |theme: &str| format!("heroes/{theme}/{figure}.webp");
        Some(SeatThemed {
            light: art("light"),
            dark: art("dark"),
        })
    }

    /// A field as the page shows it: a written answer's words, not its id.
    fn written_text(&self, field: Field) -> Option<String> {
        let value = self.filled.get(&field)?;
        if self.own.contains(&field) {
            return Some(value.clone());
        }
        if let Some(words) = self.worded.get(&field) {
            return Some(words.clone());
        }
        let shown = match field {
            Field::Pronoun => serde_offers(&self.book.field(Field::Pronoun).offers)
                .into_iter()
                .find(|s| &s.id == value)
                .map(|s| self.say(&s.says)),
            Field::Species => self
                .book
                .species
                .iter()
                .find(|s| &s.key() == value)
                .and_then(|s| s.word.as_ref())
                .map(|w| self.say(w)),
            Field::Description => Some(self.description_lines().join("\n")),
            _ => self.book.written(field, value).map(|w| self.say(w.said())),
        };
        Some(shown.unwrap_or_else(|| value.clone()))
    }

    /// The field whose own words wait for his line, if any.
    pub fn awaiting_line(&self) -> Option<Field> {
        match self.stage {
            Stage::AwaitingOwnLine(field) => Some(field),
            _ => None,
        }
    }

    /// Where the player stands, as a script names it: a field's id while he asks it (`own` for
    /// one of his own questions), `<field>.but` after a "but", `that_you`, `dictate`, `sign`,
    /// `read`, `struck`; empty on his turn or once the book is closed.
    pub fn moment(&self) -> String {
        match &self.stage {
            Stage::Asked(Asked::Field(f)) => f.id().to_string(),
            Stage::Asked(Asked::Own(_)) => "own".into(),
            Stage::But(f) => format!("{}.but", f.id()),
            Stage::ThatYou => "that_you".into(),
            Stage::Dictating => "dictate".into(),
            Stage::AtSign => "sign".into(),
            Stage::Read => "read".into(),
            Stage::Struck => "struck".into(),
            _ => String::new(),
        }
    }

    /// The own question whose own-words answer waits for his reply, if any.
    pub fn awaiting_reply(&self) -> Option<&str> {
        match &self.stage {
            Stage::AwaitingOwnReply(id) => Some(id),
            _ => None,
        }
    }

    /// The hero's own account so far: what the player said, objections included, in order.
    pub fn own_account(&self) -> &[String] {
        &self.own_account
    }

    /// One of his own questions as he asks it, by id.
    pub fn own_question(&self, id: &str) -> Option<String> {
        self.book
            .questions
            .iter()
            .find(|q| q.id == id)
            .map(|q| self.say(&q.ask))
    }

    /// The hero's pronoun, once chosen.
    pub fn pronoun(&self) -> Option<Pronoun> {
        self.pronoun
    }

    /// His pen word to an objection or a plain detail: "Noted."
    pub fn noted(&self) -> String {
        self.say(&self.book.pen.noted)
    }

    /// Whether the book is closed.
    pub fn closed(&self) -> bool {
        self.stage == Stage::Closed
    }

    /// What the clerk's turn may do now: ask an empty field (or, his leave, one he has filled), or
    /// one of his own questions; "Sign." once the form is filled. Empty while it is the player's
    /// turn.
    pub fn clerk_moves(&self) -> Vec<Move> {
        if self.stage != Stage::Between {
            return match self.stage {
                Stage::AwaitingOwnLine(_) | Stage::AwaitingOwnReply(_) => vec![Move::OwnLine],
                Stage::Asked(Asked::Field(Field::Description)) => vec![Move::Describe],
                _ => Vec::new(),
            };
        }
        // He has just promised to copy the word out, so he asks for it at once.
        if let Some(q) = self.own_questions_left().find(|q| q.keeps.is_some()) {
            return vec![Move::AskOwn(q.id.clone())];
        }
        let mut moves: Vec<Move> = self
            .empty_fields()
            .into_iter()
            .filter(|f| *f != Field::Description || self.can_describe())
            .map(Move::Ask)
            .collect();
        if !self.filled.contains_key(&Field::Description) && self.picks.len() < 2 {
            moves.extend(
                self.own_questions_left()
                    .map(|q| Move::AskOwn(q.id.clone())),
            );
        }
        if self.form_filled() {
            moves.push(Move::Sign);
        }
        moves
    }

    /// His own questions to this hero's trade that he has not asked.
    fn own_questions_left(&self) -> impl Iterator<Item = &'b Question> {
        let trade = self.filled.get(&Field::Trade);
        self.book
            .questions
            .iter()
            .filter(move |q| Some(&q.to) == trade && !self.picks.contains_key(&q.id))
    }

    /// He writes the description from what the hero is and what the hero carries, so both come
    /// first (design §4.6), and so does a word the hero keeps.
    fn can_describe(&self) -> bool {
        self.filled.contains_key(&Field::Species)
            && self.filled.contains_key(&Field::Trade)
            && !self.own_questions_left().any(|q| q.keeps.is_some())
    }

    /// The words the hero has sworn, as they were said; `None` for a trade he does not ask, and
    /// for a hero who kept them to themself.
    pub fn oath(&self) -> Option<String> {
        let trade = self.filled.get(&Field::Trade)?;
        let q = self
            .book
            .questions
            .iter()
            .find(|q| q.to == *trade && q.keeps == Some(Keeps::Oath))?;
        let answer = self.picks.get(&q.id)?;
        match q.offers.iter().find(|o| o.id == *answer) {
            Some(o) => (!o.unsaid).then(|| self.say(&o.says)),
            None => answer.strip_prefix(OWN).map(str::to_owned),
        }
    }

    /// Whether his own question `id` asks for words the hero is held to.
    pub fn asks_an_oath(&self, id: &str) -> bool {
        self.question(id).keeps == Some(Keeps::Oath)
    }

    /// What the screen offers the player now. "Sign." is never among them while a field is empty.
    pub fn offers(&self) -> Vec<Offer> {
        let o = &self.book.offers;
        let offer = |move_: Move, says: String| Offer { move_, says };
        let own = || offer(Move::OwnWords, self.say(&o.own_words));
        match &self.stage {
            Stage::Asked(Asked::Field(field)) => {
                let mut list = if self.answers_are_his(*field) {
                    self.offered_offers(*field)
                } else {
                    self.written_offers(*field)
                };
                if takes_own_words(*field) {
                    list.push(own());
                }
                list
            }
            Stage::Asked(Asked::Own(id)) => {
                let q = self.question(id);
                let mut list: Vec<Offer> = q
                    .offers
                    .iter()
                    .map(|a| offer(Move::Written(a.id.clone()), self.say(&a.says)))
                    .collect();
                list.push(own());
                list
            }
            Stage::But(_) => {
                let mut list = Vec::new();
                if let Some(obj) = self.objection {
                    list.push(offer(Move::Object, self.say(&obj.says)));
                }
                if self.pronoun_guessed {
                    list.extend(self.correct_offers());
                }
                list.push(own());
                list.push(offer(Move::SayNothing, self.say(&o.say_nothing)));
                list
            }
            // "No. Write: …": the marks of §4.4 as written answers, or the player's own lines.
            Stage::Dictating => {
                let mut list: Vec<Offer> = self
                    .book
                    .answers
                    .iter()
                    .filter(|a| a.at == Some(7))
                    .map(|a| offer(Move::Written(a.key()), self.say(a.said())))
                    .collect();
                list.push(own());
                list
            }
            Stage::ThatYou => {
                let d = self.book.field(Field::Description);
                serde_offers(&d.offers)
                    .into_iter()
                    .map(|s| {
                        let m = match s.id.as_str() {
                            "yes" => Move::ThatsMe,
                            "write" => Move::WriteIt,
                            _ => Move::LookAgain,
                        };
                        offer(m, self.say(&s.says))
                    })
                    .collect()
            }
            Stage::AtSign if self.form_filled() => vec![
                offer(Move::Sign, self.say(&o.sign)),
                offer(Move::ReadFirst, self.say(&o.read_first)),
            ],
            Stage::Read => {
                let mut list: Vec<Offer> = self
                    .observations
                    .iter()
                    .enumerate()
                    .map(|(i, ob)| {
                        offer(
                            Move::Strike(i),
                            self.say(&o.strike).replace("{line}", &ob.text),
                        )
                    })
                    .collect();
                list.push(offer(Move::Sign, self.say(&o.sign_as_it_stands)));
                list
            }
            Stage::Struck => vec![offer(Move::Sign, self.say(&o.sign))],
            _ => Vec::new(),
        }
    }

    /// Whether the book has a written answer with this id to the field he asks, on the screen or
    /// folded away.
    fn writes(&self, id: &str) -> bool {
        match &self.stage {
            Stage::Asked(Asked::Field(field)) => self.book.written(*field, id).is_some(),
            _ => false,
        }
    }

    /// Whether the open question is answered by what he wrote for this hero. A list unfolded is the
    /// written one.
    fn answers_are_his(&self, field: Field) -> bool {
        !self.offered.is_empty() && !self.unfolded.contains(&field)
    }

    fn offered_offers(&self, field: Field) -> Vec<Offer> {
        let mut list: Vec<Offer> = self
            .offered
            .iter()
            .enumerate()
            .map(|(i, a)| Offer {
                move_: Move::Offered(i),
                says: a.text.clone(),
            })
            .collect();
        list.extend(self.more(field));
        list
    }

    /// The offer that unfolds the rest of a field's written answers, when some are folded away.
    fn more(&self, field: Field) -> Option<Offer> {
        let folded = match field {
            Field::Species => self.book.species.iter().any(|w| !w.offered_first),
            Field::Trade => self.book.trades.iter().any(|w| !w.offered_first),
            _ => false,
        };
        let more = self.book.field(field).more.as_ref()?;
        (folded && !self.unfolded.contains(&field)).then(|| Offer {
            move_: Move::More,
            says: self.say(more),
        })
    }

    /// Whether the words of `answer` stand on the screen before its list unfolds.
    fn shown_first(&self, answer: &Written) -> bool {
        if self.offered.is_empty() {
            answer.offered_first
        } else {
            self.offered
                .iter()
                .any(|o| o.id.as_deref() == Some(&answer.key()))
        }
    }

    /// How many answers of his a question takes: three, as many trades as the book offers first,
    /// and one per pronoun the run's language has.
    pub fn answers_wanted(&self, field: Field) -> usize {
        match field {
            Field::Description => 0,
            Field::Trade => self.book.trades.iter().filter(|t| t.offered_first).count(),
            Field::Pronoun if self.lang == Lang::Ru => 2,
            _ => 3,
        }
    }

    /// The ids an answer of his may carry at a field, each with the book's words for it; empty
    /// at the name, which carries none.
    pub fn answer_ids(&self, field: Field) -> Vec<(String, String)> {
        let of = |list: &[Written]| {
            list.iter()
                .map(|w| (w.key(), self.say(w.said())))
                .collect::<Vec<_>>()
        };
        match field {
            Field::Pronoun => serde_offers(&self.book.field(Field::Pronoun).offers)
                .into_iter()
                .filter(|s| self.lang == Lang::En || !s.en_only)
                .map(|s| (s.id.clone(), self.say(&s.says)))
                .collect(),
            Field::Species => of(&self.book.species),
            Field::Trade => of(&self.book.trades),
            Field::Origin => of(&self.book.origins),
            Field::OneThing => ["favour", "neutral", "against"]
                .into_iter()
                .map(|k| (k.to_string(), String::new()))
                .collect(),
            Field::Name | Field::Description => Vec::new(),
        }
    }

    /// Keeps the answers he wrote for the question he has just asked (design §4.1): one line
    /// each, an id from the field's list and no id twice (at the one thing the id is the kind,
    /// which may repeat, and one at least is against the hero). With fewer good ones than the
    /// question takes, none is kept and the written pool answers it. Says whether they were kept.
    pub fn offer(&mut self, answers: &[Answered]) -> bool {
        self.offered.clear();
        let Stage::Asked(Asked::Field(field)) = self.stage else {
            return false;
        };
        let wanted = self.answers_wanted(field);
        if wanted == 0 {
            return false;
        }
        let ids = self.answer_ids(field);
        let longest = if field == Field::Name {
            MAX_NAME
        } else {
            MAX_ANSWER
        };
        let mut kept: Vec<Kept> = Vec::new();
        for a in answers {
            let text = a.text.trim();
            if text.is_empty() || text.contains('\n') || text.chars().count() > longest {
                continue;
            }
            let id = a.id.as_deref().map(str::trim).filter(|id| !id.is_empty());
            let answer = match field {
                Field::Name => Kept {
                    id: None,
                    text: text.to_string(),
                    kind: None,
                },
                Field::OneThing => {
                    let kind = match id {
                        Some("favour") => Kind::Favour,
                        Some("neutral") => Kind::Neutral,
                        Some("against") => Kind::Against,
                        _ => continue,
                    };
                    Kept {
                        id: None,
                        text: text.to_string(),
                        kind: Some(kind),
                    }
                }
                _ => {
                    let Some(id) = id.filter(|id| ids.iter().any(|(known, _)| known == id)) else {
                        continue;
                    };
                    if kept.iter().any(|k| k.id.as_deref() == Some(id)) {
                        continue;
                    }
                    Kept {
                        id: Some(id.to_string()),
                        text: text.to_string(),
                        kind: None,
                    }
                }
            };
            if kept.iter().any(|k| k.text == answer.text) {
                continue;
            }
            kept.push(answer);
        }
        // The first against the hero is never the one cut off the end.
        if field == Field::OneThing
            && let Some(at) = kept.iter().position(|k| k.kind == Some(Kind::Against))
            && at >= wanted
        {
            let against = kept.remove(at);
            kept.insert(wanted - 1, against);
        }
        kept.truncate(wanted);
        let whole = kept.len() == wanted
            && (field != Field::OneThing || kept.iter().any(|k| k.kind == Some(Kind::Against)));
        if whole {
            self.offered = kept;
        }
        whole
    }

    /// The answer of his the player took, while his line on it is owed.
    pub fn taken(&self) -> Option<&Kept> {
        self.taken.as_ref()
    }

    fn correct_offers(&self) -> Vec<Offer> {
        let field = self.book.field(Field::Pronoun);
        field
            .correct_him
            .iter()
            .filter(|c| self.lang == Lang::En || !c.en_only)
            .filter_map(|c| {
                let p = pronoun_of(&c.id)?;
                (Some(p) != self.pronoun).then(|| Offer {
                    move_: Move::CorrectHim(p),
                    says: self.say(&c.says),
                })
            })
            .collect()
    }

    fn question(&self, id: &str) -> &'b Question {
        self.book
            .questions
            .iter()
            .find(|q| q.id == id)
            .expect("an asked question is in the book")
    }

    fn written_offers(&self, field: Field) -> Vec<Offer> {
        let offer = |id: String, says: String| Offer {
            move_: Move::Written(id),
            says,
        };
        match field {
            Field::Name => {
                let f = self.book.field(Field::Name);
                let names: Vec<NameOffer> =
                    serde_json::from_value(f.offers.clone()).unwrap_or_default();
                names
                    .iter()
                    .map(|n| offer(n.id.clone(), self.say(&n.name)))
                    .collect()
            }
            Field::Pronoun => serde_offers(&self.book.field(Field::Pronoun).offers)
                .into_iter()
                .filter(|s| self.lang == Lang::En || !s.en_only)
                .map(|s| offer(s.id.clone(), self.say(&s.says)))
                .collect(),
            Field::Species => {
                let mut list: Vec<Offer> = self
                    .book
                    .species
                    .iter()
                    .filter(|s| s.offered_first || self.unfolded.contains(&field))
                    .map(|s| offer(s.key(), self.say(s.said())))
                    .collect();
                list.extend(self.more(field));
                list
            }
            // "None of these" brings the trades that were not on the screen, then those that were.
            Field::Trade => {
                let (first, rest): (Vec<&Written>, Vec<&Written>) =
                    self.book.trades.iter().partition(|t| self.shown_first(t));
                let rest = rest.into_iter().filter(|_| self.unfolded.contains(&field));
                let mut list: Vec<Offer> = rest
                    .chain(first)
                    .map(|t| offer(t.key(), self.say(t.said())))
                    .collect();
                list.extend(self.more(field));
                list
            }
            Field::Origin => self
                .book
                .origins
                .iter()
                .map(|w| offer(w.key(), self.say(w.said())))
                .collect(),
            Field::OneThing => self
                .book
                .answers
                .iter()
                .filter(|a| a.at == Some(6))
                .map(|a| offer(a.key(), self.say(a.said())))
                .collect(),
            Field::Description => Vec::new(),
        }
    }

    /// Plays one move: the clerk's turn's or the player's. Returns what he says to it, if
    /// anything. A move that is not on offer now is refused and changes nothing.
    pub fn play(&mut self, m: Move) -> Result<Vec<String>, Refused> {
        let before = self.said.len();
        self.apply(m)?;
        Ok(self.said[before..].to_vec())
    }

    /// His line on the player's own words, from the model: what he says, and which way it cut.
    /// A "but" (favour or against) becomes an observation and opens the objection offers.
    pub fn own_line(&mut self, line: &str, kind: Kind) -> Result<(), Refused> {
        let field = match self.stage.clone() {
            Stage::AwaitingOwnLine(field) => field,
            Stage::AwaitingOwnReply(q) => {
                // Asked for the word they gave, a player may type a refusal: it is no oath.
                if self.asks_an_oath(&q) && kind == Kind::Neutral {
                    self.picks.insert(q, UNSAID.to_string());
                }
                self.said.push(line.to_string());
                self.stage = Stage::Between;
                return Ok(());
            }
            _ => return Err(Refused("no own words wait for his line".into())),
        };
        self.said.push(line.to_string());
        self.objection = None;
        // An answer he wrote keeps the kind he wrote it with.
        let kind = self.taken.take().and_then(|t| t.kind).unwrap_or(kind);
        self.after_line(field, line, kind);
        Ok(())
    }

    /// The player's own words, to the question being asked, or after a "but". The words go into
    /// the hero's own account; the field holds them.
    pub fn own_words(&mut self, words: &str) -> Result<(), Refused> {
        let words = words.trim();
        if words.is_empty() {
            return Err(Refused("own words are empty".into()));
        }
        match self.stage.clone() {
            // He takes the name out of the words first (`naming`, then `write_name`).
            Stage::Asked(Asked::Field(Field::Name)) => {
                self.stage = Stage::AwaitingName(words.to_string());
            }
            // He takes the book's word out of the words (`pronoun_said`, then `write_pronoun`).
            Stage::Asked(Asked::Field(Field::Pronoun)) => {
                self.stage = Stage::AwaitingPronoun(words.to_string());
            }
            // The name, the pronoun, the past and the one thing take own words: what the hero is
            // and the trade are chosen from the list, so the field holds an id the build can use.
            Stage::Asked(Asked::Field(field)) if takes_own_words(field) => {
                self.worded.remove(&field);
                self.own.insert(field);
                self.filled.insert(field, words.to_string());
                self.own_account.push(words.to_string());
                self.stage = Stage::AwaitingOwnLine(field);
            }
            Stage::Asked(Asked::Own(id)) => {
                self.picks.insert(id.clone(), format!("{OWN}{words}"));
                self.own_account.push(words.to_string());
                self.stage = Stage::AwaitingOwnReply(id);
            }
            Stage::But(field) => {
                self.own_account.push(words.to_string());
                self.pronoun_guessed = false;
                self.stage = Stage::AwaitingOwnLine(field);
            }
            Stage::Dictating => {
                return Err(Refused(
                    "the description's own words come through `dictate`".into(),
                ));
            }
            _ => return Err(Refused("no question waits for own words".into())),
        }
        Ok(())
    }

    /// The player's own words for the name while he takes the name out of them; `None` at any
    /// other time.
    pub fn naming(&self) -> Option<&str> {
        match &self.stage {
            Stage::AwaitingName(words) => Some(words),
            _ => None,
        }
    }

    /// He writes the name he took out of the player's own words. An empty name keeps the words
    /// as they were said.
    pub fn write_name(&mut self, name: &str) -> Result<(), Refused> {
        let Stage::AwaitingName(words) = self.stage.clone() else {
            return Err(Refused("no name waits to be written".into()));
        };
        let name = name.trim();
        let name = if name.is_empty() {
            words.clone()
        } else {
            name.to_string()
        };
        // The hero's own account keeps the words as they were said; the field holds the name.
        self.answer_name(name, words, None);
        Ok(())
    }

    /// The player's own words on how the story should speak of them, while he takes the book's
    /// word out of them; `None` at any other time.
    pub fn pronoun_said(&self) -> Option<&str> {
        match &self.stage {
            Stage::AwaitingPronoun(words) => Some(words),
            _ => None,
        }
    }

    /// He writes the pronoun he took out of the player's own words, with his pen word; the words
    /// themselves go into the hero's own account either way. With none plain from them (or one
    /// the run's language does not offer) he notes the words and asks again: the answers stand
    /// as they were.
    pub fn write_pronoun(&mut self, pronoun: Option<Pronoun>) -> Result<(), Refused> {
        let Stage::AwaitingPronoun(words) = self.stage.clone() else {
            return Err(Refused("no pronoun waits to be written".into()));
        };
        self.own_account.push(words);
        match pronoun.filter(|p| self.lang == Lang::En || *p != Pronoun::They) {
            Some(p) => {
                self.pronoun = Some(p);
                self.filled.insert(Field::Pronoun, p.id().to_string());
                let pen = quoted(self.lang, &self.say(&self.book.pen.as_you_say));
                self.said.push(pen);
                self.stage = Stage::Between;
            }
            None => {
                let pen = quoted(self.lang, &self.say(&self.book.pen.noted));
                self.said.push(pen);
                // The second ask names the words he can write, so the same question is not put
                // again as if nothing had been said (Vera's read, table #851).
                let field = self.book.field(Field::Pronoun);
                let ask = self.say(field.ask_again.as_ref().unwrap_or(&field.ask));
                self.said.push(ask);
                self.stage = Stage::Asked(Asked::Field(Field::Pronoun));
            }
        }
        Ok(())
    }

    /// He writes the description: the model's two lines, and by code the species word first and
    /// what the hero carries last, so own words never change either (design §4.6). The carried
    /// line names what is in `arms`, the set he chose for the hero from the trade's template
    /// ([`arms_of`]), and the build takes that set, so the line is the inventory (design §4.9).
    /// With no set there is no carried line.
    pub fn describe(&mut self, lines: [&str; 2], arms: Option<&ArmsSet>) -> Result<(), Refused> {
        if self.stage != Stage::Asked(Asked::Field(Field::Description)) {
            return Err(Refused("he is not writing the description".into()));
        }
        self.description = Some(lines.map(str::to_string));
        self.arms = arms.map(|set| set.id.clone());
        self.carries = arms.map(|set| self.carried(set));
        for line in self.description_lines() {
            self.said.push(line);
        }
        let d = self.book.field(Field::Description);
        if let Some(that_you) = &d.that_you {
            let q = self.say(that_you);
            self.said.push(q);
        }
        self.stage = Stage::ThatYou;
        Ok(())
    }

    /// "No. Write: …": the player's own two lines. The species word and the carried line stay
    /// as code wrote them.
    pub fn dictate(&mut self, lines: [&str; 2]) -> Result<(), Refused> {
        if self.stage != Stage::Dictating {
            return Err(Refused("nothing is being dictated".into()));
        }
        let lines = lines.map(|l| l.trim().to_string());
        self.own_account
            .extend(lines.iter().filter(|l| !l.is_empty()).cloned());
        self.description = Some(lines);
        let written = self.description_lines().join("\n");
        self.filled.insert(Field::Description, written);
        // What the player dictates is the hero's own account, taken by the three kinds: his line
        // comes from the model, a claim gets its "but" (design §4.6).
        self.stage = Stage::AwaitingOwnLine(Field::Description);
        Ok(())
    }

    /// The description as it stands: the species word on line 1, the carried line last.
    pub fn description_lines(&self) -> Vec<String> {
        let Some([body, mark]) = &self.description else {
            return Vec::new();
        };
        let species = self
            .filled
            .get(&Field::Species)
            .and_then(|id| self.book.species.iter().find(|s| &s.key() == id))
            .and_then(|s| s.word.as_ref())
            .map(|w| self.say(w));
        let first = match species {
            Some(word) if body.is_empty() => format!("{word}."),
            Some(word) => format!("{word}. {body}"),
            None => body.clone(),
        };
        let mut lines = vec![first];
        if !mark.is_empty() {
            lines.push(mark.clone());
        }
        let d = self.book.field(Field::Description);
        if let (Some(things), Some(carries)) = (&self.carries, &d.carries) {
            let things = match &d.carries_nothing {
                Some(nothing) if things.is_empty() => self.say(nothing),
                _ => things.join(", "),
            };
            lines.push(self.say(carries).replace("{things}", &things));
        }
        lines
    }

    /// The set of arms he chose with the description, by its id in the trade's template.
    pub fn arms(&self) -> Option<&str> {
        self.arms.as_deref()
    }

    /// What a set of arms holds, as the carried line names it: each thing once, in the set's
    /// order, by the name the seat calls it in small letters (`things/lines.json`); more than
    /// one of a thing by the book's line for that count, or the name with the count after it.
    fn carried(&self, set: &ArmsSet) -> Vec<String> {
        let mut things: Vec<(&str, u32)> = Vec::new();
        for item in &set.items {
            let id = item.item.rsplit('.').next().unwrap_or_default();
            match things.iter_mut().find(|(known, _)| *known == id) {
                Some((_, n)) => *n += u32::from(item.quantity),
                None => things.push((id, u32::from(item.quantity))),
            }
        }
        let language = match self.lang {
            Lang::En => Language::En,
            Lang::Ru => Language::Ru,
        };
        let d = self.book.field(Field::Description);
        things
            .into_iter()
            .map(|(id, n)| {
                let counted = d.carries_counted.iter().find(|c| c.thing == id && c.n == n);
                if let Some(counted) = counted {
                    return self.say(&counted.says);
                }
                let thing = crate::things::name_of(id, language)
                    .unwrap_or_else(|| id.replace('_', " "))
                    .to_lowercase();
                match &d.carries_many {
                    Some(many) if n > 1 => self
                        .say(many)
                        .replace("{thing}", &thing)
                        .replace("{n}", &n.to_string()),
                    _ => thing,
                }
            })
            .collect()
    }

    fn apply(&mut self, m: Move) -> Result<(), Refused> {
        match self.stage.clone() {
            Stage::Between => self.between(m),
            Stage::Asked(Asked::Field(field)) => self.asked(field, m),
            Stage::Asked(Asked::Own(question)) => self.asked_own(question, m),
            Stage::But(at) => self.but(at, m),
            Stage::ThatYou | Stage::Dictating => self.described(m),
            Stage::AtSign | Stage::Read | Stage::Struck => self.signing(m),
            _ => refuse(&m),
        }
    }

    /// His turn: he asks a field or a question of his own, or gives the book to sign.
    fn between(&mut self, m: Move) -> Result<(), Refused> {
        match m {
            Move::Ask(Field::Description) if !self.can_describe() => return refuse(&m),
            Move::Ask(field) => {
                self.offered.clear();
                let ask = self.say(&self.book.field(field).ask);
                self.said.push(ask);
                // The description is written from what the hero is and the trade (its arms):
                // reopening either, or the description itself, takes it out of the book to be
                // written again.
                if matches!(field, Field::Species | Field::Trade | Field::Description) {
                    self.description = None;
                    self.arms = None;
                    self.carries = None;
                    self.filled.remove(&Field::Description);
                }
                self.stage = Stage::Asked(Asked::Field(field));
            }
            Move::AskOwn(id) => {
                if !self.clerk_moves().contains(&Move::AskOwn(id.clone())) {
                    return refuse(&Move::AskOwn(id));
                }
                let ask = self.say(&self.question(&id).ask);
                self.said.push(ask);
                self.stage = Stage::Asked(Asked::Own(id));
            }
            Move::Sign if self.form_filled() => {
                let sign = self.say(&self.book.moments.sign);
                self.said.push(sign);
                self.stage = Stage::AtSign;
            }
            m => return refuse(&m),
        }
        Ok(())
    }

    /// An answer to the field he asked, or the rest of its list.
    fn asked(&mut self, field: Field, m: Move) -> Result<(), Refused> {
        match m {
            Move::More if self.more(field).is_some() => {
                self.unfolded.insert(field);
            }
            Move::Written(id) => {
                if !self
                    .written_offers(field)
                    .iter()
                    .any(|o| o.move_ == Move::Written(id.clone()))
                {
                    return refuse(&Move::Written(id));
                }
                self.answer_written(field, &id);
            }
            Move::Offered(i) => {
                let answer = self
                    .answers_are_his(field)
                    .then(|| self.offered.get(i).cloned())
                    .flatten();
                let Some(answer) = answer else {
                    return refuse(&Move::Offered(i));
                };
                self.answer_offered(field, answer);
            }
            m => return refuse(&m),
        }
        Ok(())
    }

    /// An answer to a question of his own.
    fn asked_own(&mut self, q: String, m: Move) -> Result<(), Refused> {
        let Move::Written(id) = m else {
            return refuse(&m);
        };
        let question = self.question(&q);
        let Some(answer) = question.offers.iter().find(|a| a.id == id) else {
            return refuse(&Move::Written(id));
        };
        let says = self.say(&answer.says);
        self.own_account.push(says);
        if let Some(clerk) = &answer.clerk {
            let line = self.say(clerk);
            self.said.push(line);
        }
        self.picks.insert(q, id);
        self.stage = Stage::Between;
        Ok(())
    }

    /// What the player says to his "but" on the field `at`.
    fn but(&mut self, at: Field, m: Move) -> Result<(), Refused> {
        match m {
            Move::Object => {
                let Some(obj) = self.objection.take() else {
                    return refuse(&Move::Object);
                };
                let says = self.say(&obj.says);
                self.own_account.push(says);
                let line = self.say(&obj.clerk);
                self.said.push(line.clone());
                // His answer to an objection is his observation too: it is read, and may be struck.
                self.observations.push(Observation {
                    at,
                    text: line,
                    struck: false,
                });
                self.pronoun_guessed = false;
                self.stage = Stage::Between;
            }
            Move::CorrectHim(p) if self.pronoun_guessed => {
                let c = self
                    .book
                    .field(Field::Pronoun)
                    .correct_him
                    .iter()
                    .find(|c| c.id == p.id())
                    .filter(|c| self.lang == Lang::En || !c.en_only);
                let Some(c) = c else {
                    return refuse(&Move::CorrectHim(p));
                };
                self.pronoun = Some(p);
                self.filled.insert(Field::Pronoun, p.id().to_string());
                if let Some(clerk) = &c.clerk {
                    let line = self.say(clerk);
                    self.said.push(line);
                }
                self.pronoun_guessed = false;
                // The name's "but" still waits for its objection, if it had one.
                if self.objection.is_none() {
                    self.stage = Stage::Between;
                }
            }
            Move::SayNothing => {
                self.objection = None;
                self.pronoun_guessed = false;
                self.stage = Stage::Between;
            }
            m => return refuse(&m),
        }
        Ok(())
    }

    /// What the player says to his description, or their own.
    fn described(&mut self, m: Move) -> Result<(), Refused> {
        match (&self.stage, m) {
            (Stage::ThatYou, Move::ThatsMe) => {
                let written = self.description_lines().join("\n");
                self.filled.insert(Field::Description, written);
                self.stage = Stage::Between;
            }
            (Stage::ThatYou, Move::WriteIt) => self.stage = Stage::Dictating,
            (Stage::Dictating, Move::Written(id)) => {
                let Some(w) = self.book.written(Field::Description, &id) else {
                    return refuse(&Move::Written(id));
                };
                let said = self.say(w.said());
                if let Some(d) = &mut self.description {
                    d[1] = said.clone();
                }
                let written = self.description_lines().join("\n");
                self.filled.insert(Field::Description, written);
                self.own_account.push(said);
                let text = self.say(&w.clerk);
                self.said.push(text.clone());
                self.objection = w.objection.as_ref();
                self.after_line(Field::Description, &text, w.kind);
            }
            (Stage::ThatYou, Move::LookAgain) => {
                self.description = None;
                self.stage = Stage::Asked(Asked::Field(Field::Description));
            }
            (_, m) => return refuse(&m),
        }
        Ok(())
    }

    /// The end of the visit: his page read, a line struck, the book signed.
    fn signing(&mut self, m: Move) -> Result<(), Refused> {
        match (&self.stage, m) {
            (Stage::AtSign, Move::Sign) if self.form_filled() => self.close(),
            (Stage::AtSign, Move::ReadFirst) => self.read_aloud(),
            (Stage::Read, Move::Strike(i)) if i < self.observations.len() => {
                self.observations[i].struck = true;
                let struck = quoted(self.lang, &self.say(&self.book.pen.struck));
                let left: Vec<&str> = self
                    .observations
                    .iter()
                    .filter(|o| !o.struck)
                    .map(|o| o.text.as_str())
                    .collect();
                self.said
                    .push(format!("{struck} {}", left.join(" ")).trim().to_string());
                let after = self.say(&self.book.moments.after_strike);
                self.said.push(after);
                self.stage = Stage::Struck;
            }
            (Stage::Read | Stage::Struck, Move::Sign) => self.close(),
            (_, m) => return refuse(&m),
        }
        Ok(())
    }

    /// One of his answers, taken as it stands: the id goes where a written answer's goes, and
    /// the words where own words go (the page, the hero's own account, the reading). His line on
    /// it is the model's; a name gets its namesake line and a pronoun his pen word, as always.
    fn answer_offered(&mut self, field: Field, answer: Kept) {
        let text = answer.text.clone();
        match (field, answer.id.clone()) {
            (Field::Name, _) => self.answer_name(text.clone(), text, None),
            (Field::Pronoun, Some(id)) => {
                self.pronoun = pronoun_of(&id);
                // The page keeps the book's short word ("She."): it is written beside the name.
                // The words taken go into the hero's own account, and so into the reading.
                self.filled.insert(Field::Pronoun, id);
                self.own_account.push(text);
                let noted = quoted(self.lang, &self.say(&self.book.pen.as_you_say));
                self.said.push(noted);
                self.stage = Stage::Between;
            }
            (_, id) => {
                match id {
                    Some(id) => {
                        self.own.remove(&field);
                        self.filled.insert(field, id);
                        // The page keeps the words taken, what the hero is too: the book's word
                        // for it opens the description.
                        self.worded.insert(field, text.clone());
                    }
                    None => {
                        self.own.insert(field);
                        self.filled.insert(field, text.clone());
                    }
                }
                self.own_account.push(text);
                self.taken = Some(answer);
                self.stage = Stage::AwaitingOwnLine(field);
            }
        }
    }

    fn answer_written(&mut self, field: Field, id: &str) {
        self.worded.remove(&field);
        match field {
            Field::Name => {
                let f = self.book.field(Field::Name);
                let names: Vec<NameOffer> =
                    serde_json::from_value(f.offers.clone()).unwrap_or_default();
                let n = names.iter().find(|n| n.id == id).expect("offered");
                let name = self.say(&n.name);
                self.answer_name(name.clone(), name, n.pronoun);
            }
            Field::Pronoun => {
                let p = pronoun_of(id).expect("offered");
                self.pronoun = Some(p);
                self.filled.insert(Field::Pronoun, id.to_string());
                let said = serde_offers(&self.book.field(Field::Pronoun).offers)
                    .into_iter()
                    .find(|s| s.id == id)
                    .map(|s| self.say(&s.says))
                    .unwrap_or_default();
                self.own_account.push(said);
                let noted = quoted(self.lang, &self.say(&self.book.pen.as_you_say));
                self.said.push(noted);
                self.stage = Stage::Between;
            }
            _ => {
                let w = self.book.written(field, id).expect("offered");
                let said = self.say(w.said());
                self.own.remove(&field);
                self.filled.insert(field, id.to_string());
                self.own_account.push(said);
                let text = self.say(&w.clerk);
                self.said.push(text.clone());
                self.objection = w.objection.as_ref();
                self.after_line(field, &text, w.kind);
            }
        }
    }

    /// The name, written or in own words: it always gets the namesake line (field 1's own), and
    /// a written name that makes the pronoun plain gets his joke and the way to correct him
    /// (design §4.1).
    fn answer_name(&mut self, name: String, said: String, plain: Option<Pronoun>) {
        let f = self.book.field(Field::Name);
        self.name = Some(name.clone());
        self.filled.insert(Field::Name, name);
        self.own_account.push(said);
        if let (Some(p), None) = (plain, self.pronoun)
            && (self.lang == Lang::En || p != Pronoun::They)
        {
            self.pronoun = Some(p);
            self.filled.insert(Field::Pronoun, p.id().to_string());
            self.pronoun_guessed = true;
        }
        let line = f.line.as_ref().expect("the name has its line");
        let text = self.say(&line.clerk);
        self.said.push(text.clone());
        if self.pronoun_guessed
            && let Some(plain) = &self.book.field(Field::Pronoun).plain_from_name
        {
            let joke = self.say(plain);
            self.said.push(joke);
        }
        self.objection = Some(&line.objection);
        self.after_line(Field::Name, &text, line.kind);
    }

    /// After his line: a "but" is an observation and opens the objection offers; a neutral
    /// answer is "Noted." and nothing (design §4.3).
    fn after_line(&mut self, field: Field, text: &str, kind: Kind) {
        if kind == Kind::Neutral && !self.pronoun_guessed {
            self.objection = None;
            self.stage = Stage::Between;
            return;
        }
        if kind != Kind::Neutral {
            self.observations.push(Observation {
                at: field,
                text: text.to_string(),
                struck: false,
            });
        }
        self.stage = Stage::But(field);
    }

    fn read_aloud(&mut self) {
        let asked = self.say(&self.book.moments.asked_to_read);
        self.said.push(asked);
        let own = self.say(&self.book.moments.reading_own_account);
        self.said
            .push(format!("{own}: {}", account(&self.own_account)));
        let obs = self.say(&self.book.moments.reading_observations);
        let lines: Vec<&str> = self.observations.iter().map(|o| o.text.as_str()).collect();
        self.said.push(format!("{obs}: {}", lines.join(" ")));
        self.stage = Stage::Read;
    }

    fn close(&mut self) {
        let leaving = self.say(&self.book.moments.leaving);
        self.said.push(leaving);
        self.stage = Stage::Closed;
    }

    /// The entry the book holds (design §4.6), stored with the hero as `look`: the name and the
    /// species word, the description as left, the hero's own account, and his observations that
    /// were not struck.
    pub fn look(&self) -> String {
        let mut parts = Vec::new();
        parts.extend(self.description_lines());
        let own = self.say(&self.book.moments.reading_own_account);
        parts.push(format!("{own}: {}", account(&self.own_account)));
        let kept: Vec<&str> = self
            .observations
            .iter()
            .filter(|o| !o.struck)
            .map(|o| o.text.as_str())
            .collect();
        if !kept.is_empty() {
            let obs = self.say(&self.book.moments.reading_observations);
            parts.push(format!("{obs}: {}", kept.join(" ")));
        }
        parts.join("\n")
    }
}

/// His words as spoken: in quotes, the run's own.
pub fn quoted(lang: Lang, words: &str) -> String {
    match lang {
        Lang::En => format!("\"{words}\""),
        // A Russian full stop goes after the closing quote, as the book's own lines have it.
        Lang::Ru => match words.strip_suffix('.').filter(|w| !w.ends_with('.')) {
            Some(bare) => format!("«{bare}»."),
            None => format!("«{words}»"),
        },
    }
}

/// The hero's own account read aloud: each thing said, one after another.
fn account(parts: &[String]) -> String {
    parts
        .iter()
        .map(|p| p.trim().trim_end_matches('.'))
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("; ")
        + "."
}

/// The fields whose question takes the player's own words (design §4.1's table): the name, the
/// pronoun, the past and the one thing. The description takes them only at "No. Write: …".
fn takes_own_words(field: Field) -> bool {
    matches!(
        field,
        Field::Name | Field::Pronoun | Field::Origin | Field::OneThing
    )
}

/// The pronoun plain from the player's own words with no model: the one whose word stands in
/// them ("she", «она»), when no other does.
pub fn plain_pronoun(words: &str) -> Option<Pronoun> {
    const WORDS: [(Pronoun, &[&str]); 3] = [
        (Pronoun::He, &["he", "him", "his", "он"]),
        (Pronoun::She, &["she", "her", "hers", "она"]),
        (Pronoun::They, &["they", "them", "their", "theirs"]),
    ];
    let lower = words.to_lowercase();
    let mut found = lower
        .split(|c: char| !c.is_alphabetic())
        .filter_map(|w| WORDS.iter().find(|(_, list)| list.contains(&w)))
        .map(|(p, _)| *p);
    let first = found.next()?;
    found.all(|p| p == first).then_some(first)
}

fn pronoun_of(id: &str) -> Option<Pronoun> {
    match id {
        "he" => Some(Pronoun::He),
        "she" => Some(Pronoun::She),
        "they" => Some(Pronoun::They),
        _ => None,
    }
}

fn serde_offers(value: &serde_json::Value) -> Vec<Says> {
    serde_json::from_value(value.clone()).unwrap_or_default()
}

impl From<Language> for Lang {
    fn from(language: Language) -> Lang {
        match language {
            Language::En => Lang::En,
            Language::Ru => Lang::Ru,
        }
    }
}

/// The sets of arms the hero's trade can start with, the default first (design §4.9): the
/// template's. None while no trade is written, or when its template is not in the content.
pub fn arms_of(visit: &Visit<'_>) -> Vec<ArmsSet> {
    visit
        .field(Field::Trade)
        .and_then(|trade| template::read(trade).ok())
        .map(|t| t.arms)
        .unwrap_or_default()
}

/// The set he chose when the trade has it, else the trade's first.
pub fn chosen<'s>(sets: &'s [ArmsSet], id: Option<&str>) -> Option<&'s ArmsSet> {
    sets.iter()
        .find(|set| Some(set.id.as_str()) == id)
        .or_else(|| sets.first())
}

/// The clerk's turn: what he asks next, his line on own words, and the description's two lines.
/// The model's clerk plays it with `prompts/clerk.md`; [`ByTheBook`] plays it with no model.
pub trait Clerk: Send {
    /// His next move between questions: one of [`Visit::clerk_moves`].
    /// With a field's question he may write its answers for this hero (decision 0147); none
    /// leaves the question to the written pool.
    fn next(&mut self, visit: &Visit<'_>) -> impl Future<Output = (Move, Vec<Answered>)> + Send;
    /// The name the player gave in their own words, as it goes into the book: "Call me Cornelius
    /// the Second, please" is "Cornelius the Second".
    fn name_of(&mut self, visit: &Visit<'_>, words: &str) -> impl Future<Output = String> + Send;
    /// The pronoun the book writes for the player's own words ("She, mostly" is she); `None`
    /// when they name none.
    fn pronoun_of(
        &mut self,
        visit: &Visit<'_>,
        words: &str,
    ) -> impl Future<Output = Option<Pronoun>> + Send;
    /// His line on the player's own words, and which way it cut.
    fn own_line(&mut self, visit: &Visit<'_>) -> impl Future<Output = (String, Kind)> + Send;
    /// The description's two lines (body, mark) and the set of arms he chooses for the hero, by
    /// its id in the trade's template ([`arms_of`]); `None`, or an id the trade does not have,
    /// takes the trade's first.
    fn describe(
        &mut self,
        visit: &Visit<'_>,
    ) -> impl Future<Output = ([String; 2], Option<String>)> + Send;
    /// His build of the hero once the book is closed (AGT-183, design §4.9): every pick he
    /// makes, each with the line of the entry it rests on. Code checks them (`template::fit`).
    fn build(&mut self, visit: &Visit<'_>) -> impl Future<Output = Picks> + Send;
}

/// What a closed book leaves: the entry, who the hero is by the form, and the clerk's build.
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    /// The entry (`look`).
    pub entry: String,
    /// The name.
    pub name: String,
    /// He, she or they.
    pub pronoun: Option<Pronoun>,
    /// What the hero is, by the book's id (`human`, `goblin`, …).
    pub species: String,
    /// The trade, by the book's id (`fighter`, …).
    pub trade: String,
    /// The background of the written origin chosen (design §4.8), by core's short id; `None` for
    /// an origin in the hero's own words, where the trade's follows.
    pub background: Option<String>,
    /// The words the hero has sworn, as said at the book, when they were asked and gave them.
    pub oath: Option<String>,
    /// His picks, unchecked.
    pub picks: Picks,
}

impl Visit<'_> {
    /// What the closed book leaves, with his picks. The arms are the set the description's
    /// carried line was written from, whatever the build says (design §4.9).
    pub fn made(&self, mut picks: Picks) -> Made {
        if self.arms.is_some() {
            picks.arms.clone_from(&self.arms);
        }
        Made {
            entry: self.look(),
            name: self.name.clone().unwrap_or_default(),
            pronoun: self.pronoun,
            species: self.field(Field::Species).unwrap_or_default().to_string(),
            trade: self.field(Field::Trade).unwrap_or_default().to_string(),
            background: self.background(),
            oath: self.oath(),
            picks,
        }
    }

    /// The background of the written origin chosen (design §4.8), by core's short id; `None`
    /// while no origin is written or for one in the hero's own words.
    pub fn background(&self) -> Option<String> {
        self.field(Field::Origin)
            .and_then(|id| self.book.written(Field::Origin, id))
            .and_then(|w| w.background.clone())
    }
}

/// The clerk with no model: he asks in his usual order and nothing of his own, answers own words
/// with his pen word alone, and leaves the description to the species word and the trade's first
/// set of arms. The fallback of the model's clerk, and the seat fixtures' clerk.
#[derive(Debug, Default)]
pub struct ByTheBook;

impl Clerk for ByTheBook {
    async fn next(&mut self, visit: &Visit<'_>) -> (Move, Vec<Answered>) {
        let moves = visit.clerk_moves();
        let m = moves
            .iter()
            .find(|m| matches!(m, Move::Ask(_)))
            .or(moves.iter().find(|m| **m == Move::Sign))
            // The word a Paladin gave, which he asks for at once.
            .or(moves.first())
            .cloned()
            .unwrap_or(Move::Sign);
        (m, Vec::new())
    }

    /// With no model the words are the name, as they were said.
    async fn name_of(&mut self, _visit: &Visit<'_>, words: &str) -> String {
        words.to_string()
    }

    /// With no model the pronoun is the one whose word stands in the words.
    async fn pronoun_of(&mut self, _visit: &Visit<'_>, words: &str) -> Option<Pronoun> {
        plain_pronoun(words)
    }

    async fn own_line(&mut self, visit: &Visit<'_>) -> (String, Kind) {
        let pen = if visit.awaiting_line() == Some(Field::Description) {
            visit.noted()
        } else {
            visit.as_you_say()
        };
        // The word a hero gave is kept as said: nobody here can tell a refusal from an oath.
        let oath = visit
            .awaiting_reply()
            .is_some_and(|q| visit.asks_an_oath(q));
        let kind = if oath { Kind::Favour } else { Kind::Neutral };
        (quoted(visit.lang(), &pen), kind)
    }

    async fn describe(&mut self, _visit: &Visit<'_>) -> ([String; 2], Option<String>) {
        ([String::new(), String::new()], None)
    }

    /// No picks: the template's for all.
    async fn build(&mut self, _visit: &Visit<'_>) -> Picks {
        Picks::default()
    }
}

/// Runs one visit at the seat: his lines as `narration` from `clerk`, the page after every move,
/// the offers as `options`, and a `book` ask until the book closes; then his build. Returns what
/// the book made, or `None` when the player quit.
pub async fn run<C: Clerk>(
    seat: &SeatHandle,
    book: &Book,
    lang: Lang,
    clerk: &mut C,
) -> Option<Made> {
    let mut visit = Visit::open(book, lang);
    let mut shown = 0;
    let mut page = None;
    // Options went out after the last `book`: the seat holds them until the next one.
    let mut options_out = false;
    loop {
        for line in &visit.said()[shown..] {
            seat.show(TableEvent::Narration {
                speaker: "clerk".into(),
                text: line.clone(),
                to: None,
                rolls: None,
            })
            .await;
        }
        shown = visit.said().len();
        let now = visit.page();
        if page.as_ref() != Some(&now) {
            seat.show(TableEvent::Book { book: now.clone() }).await;
            page = Some(now.clone());
            options_out = false;
        }
        if visit.closed() {
            let picks = clerk.build(&visit).await;
            let text = match lang {
                Lang::En => "The book is closed.",
                Lang::Ru => "Книга закрыта.",
            };
            let (text, story, then) = (text.into(), None, None);
            seat.show(TableEvent::End { text, story, then }).await;
            return Some(visit.made(picks));
        }
        if his_turn(&mut visit, clerk).await {
            continue;
        }
        let offers = visit.offers();
        // The answers to the question come as the seat's suggestions, the rows a scene's "what
        // to say or do" uses (design §4.1); what is no answer stays an option.
        let (rows, options): (Vec<&Offer>, Vec<&Offer>) = offers
            .iter()
            .partition(|o| matches!(o.move_, Move::Written(_) | Move::Offered(_)));
        if options.is_empty() && options_out {
            // A move that leaves the page as it was and the offers all answers ("Someone less
            // common.") sends neither a new page nor new options: the page goes again, so the
            // seat lets the old options go.
            seat.show(TableEvent::Book { book: now.clone() }).await;
            options_out = false;
        }
        if !options.is_empty() {
            options_out = true;
            show_options(seat, &options).await;
        }
        if !answer(seat, &mut visit, &offers, &rows, &options).await {
            return None;
        }
    }
}

/// What only he can do now: a name or a pronoun taken out of the player's own words, his line on
/// them, the description, his next question. Returns whether he did something.
async fn his_turn<C: Clerk>(visit: &mut Visit<'_>, clerk: &mut C) -> bool {
    // The name in own words: he takes the name out of them before the book holds it.
    if let Some(words) = visit.naming().map(str::to_string) {
        let name = clerk.name_of(visit, &words).await;
        visit.write_name(&name).expect("a name waits to be written");
        return true;
    }
    // The pronoun in own words: he takes the book's word out of them.
    if let Some(words) = visit.pronoun_said().map(str::to_string) {
        let pronoun = clerk.pronoun_of(visit, &words).await;
        visit
            .write_pronoun(pronoun)
            .expect("a pronoun waits to be written");
        return true;
    }
    match visit.clerk_moves().first() {
        Some(Move::OwnLine) => {
            let (line, kind) = clerk.own_line(visit).await;
            visit
                .own_line(&line, kind)
                .expect("own words wait for his line");
        }
        Some(Move::Describe) => {
            let ([body, mark], arms) = clerk.describe(visit).await;
            let sets = arms_of(visit);
            visit
                .describe([&body, &mark], chosen(&sets, arms.as_deref()))
                .expect("he is writing the description");
        }
        Some(_) => {
            let (m, answers) = clerk.next(visit).await;
            if visit.play(m).is_ok() {
                visit.offer(&answers);
            } else {
                // A move off the list falls back to the first he may make.
                let first = visit.clerk_moves()[0].clone();
                visit.play(first).expect("a move on his list");
            }
        }
        None => return false,
    }
    true
}

/// What is no answer to his question, as the seat's numbered options.
async fn show_options(seat: &SeatHandle, options: &[&Offer]) {
    seat.show(TableEvent::Options {
        title: None,
        back: None,
        note: None,
        lines: options
            .iter()
            .enumerate()
            .map(|(i, o)| format!("{}. {}", i + 1, o.says))
            .collect(),
        choices: options
            .iter()
            .enumerate()
            .map(|(i, o)| Choice {
                number: u32::try_from(i + 1).unwrap_or(u32::MAX),
                label: o.says.clone(),
                act: o.move_.act(),
                ..blank()
            })
            .collect(),
        budget: None,
        preset: None,
        unavailable: None,
        uses: None,
        card: None,
    })
    .await;
}

/// Asks the seat until the visit takes an answer. Returns `false` when the player quit.
async fn answer(
    seat: &SeatHandle,
    visit: &mut Visit<'_>,
    offers: &[Offer],
    rows: &[&Offer],
    options: &[&Offer],
) -> bool {
    let nth = |list: &[&Offer], n: u32| {
        usize::try_from(n)
            .ok()
            .and_then(|n| n.checked_sub(1))
            .and_then(|i| list.get(i))
            .map(|o| o.move_.clone())
    };
    loop {
        let asked = seat.ask_open(HumanPrompt::Book {}).await;
        if !rows.is_empty() {
            let texts = rows.iter().map(|o| o.says.clone()).collect();
            seat.suggest(SuggestState::Rows, Some(texts)).await;
        }
        match asked.wait().await {
            PlayerIntent::Option { number } => {
                let Some(m) = nth(options, number) else {
                    continue;
                };
                // "In my own words" waits for the words themselves.
                if m == Move::OwnWords {
                    continue;
                }
                if visit.play(m).is_ok() {
                    return true;
                }
            }
            // A row sent as it stands is that answer; one changed first is own words.
            PlayerIntent::Text {
                suggestion: Some(SuggestionUsed { n, edited: false }),
                ..
            } => {
                if let Some(m) = nth(rows, n)
                    && visit.play(m).is_ok()
                {
                    return true;
                }
            }
            PlayerIntent::Text { text, .. } => {
                if in_words(visit, offers, &text) {
                    return true;
                }
            }
            PlayerIntent::Command {
                name: SeatCommand::Quit,
            } => return false,
            _ => {}
        }
    }
}

/// The player's own words: the description dictated, its mark after a line break, or an answer
/// where one is on offer. Returns whether the visit took them.
fn in_words(visit: &mut Visit<'_>, offers: &[Offer], text: &str) -> bool {
    if visit.dictating() {
        let mut parts = text.splitn(2, '\n');
        let body = parts.next().unwrap_or("").to_string();
        let mark = parts.next().unwrap_or("").to_string();
        visit.dictate([&body, &mark]).is_ok()
    } else {
        offers.iter().any(|o| o.move_ == Move::OwnWords) && visit.own_words(text).is_ok()
    }
}

/// A written answer by its id (a trade's, a species'), wherever it stands. The clerk's own
/// answers to a question differ at every visit, so a number does not name one of them: when the
/// answer is not on the screen, "None of these" unfolds the written list first. Returns the
/// words of the answer taken.
fn written(visit: &mut Visit<'_>, offers: &[Offer], id: &str) -> Option<String> {
    let wanted = Move::Written(id.to_owned());
    let words = |offers: &[Offer]| {
        let found = offers.iter().find(|o| o.move_ == wanted);
        found.map(|o| o.says.clone())
    };
    if let Some(says) = words(offers) {
        return visit.play(wanted).is_ok().then_some(says);
    }
    // An id the book does not have leaves the list folded: the skipped answer changes nothing.
    if !visit.writes(id) || !offers.iter().any(|o| o.move_ == Move::More) {
        return None;
    }
    visit.play(Move::More).ok()?;
    let says = words(&visit.offers())?;
    visit.play(wanted).is_ok().then_some(says)
}

/// One answer of a scripted player: an offer by its number from 1, a written answer by its id,
/// or own words (for "No. Write: …", the two lines joined by a newline).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// The offer with this number.
    Pick(usize),
    /// The written answer with this id (`fighter`, `goblin`), unfolded first when it is folded
    /// away or the answers on the screen are the clerk's own.
    Written(String),
    /// The player's own words.
    Words(String),
}

/// What a scripted player does where the script says nothing: the first written answer to a
/// question, nothing to a "but", "That's me.", and "Sign.".
fn default_offer(offers: &[Offer]) -> Option<&Offer> {
    [Move::SayNothing, Move::ThatsMe, Move::Sign]
        .iter()
        .find_map(|m| offers.iter().find(|o| &o.move_ == m))
        .or_else(|| offers.iter().find(|o| o.move_ != Move::OwnWords))
}

/// Plays one visit with no seat. The script is a list of (moment, answer), the moment as
/// [`Visit::moment`] names it (`origin`, `trade.but`, `dictate`, …): at each moment the player
/// takes the first unused answer for it, and where there is none, the default (the first written
/// answer, nothing to a "but", "That's me.", "Sign."), so the visit closes whatever order the
/// clerk asks in and whichever way his lines cut. Returns the visit's lines as a reader sees them
/// (his, and `> ` before the player's) and what the book made (with his build), or an error when
/// the book is still open after 200 steps (a script that loops). An answer not on offer is
/// skipped and said so (exit row 7's live run reads it).
pub async fn script<C: Clerk>(
    book: &Book,
    lang: Lang,
    clerk: &mut C,
    answers: &[(String, Answer)],
) -> Result<(Vec<String>, Made), String> {
    let mut visit = Visit::open(book, lang);
    let mut out = Vec::new();
    let mut shown = 0;
    let mut used = vec![false; answers.len()];
    for _ in 0..200 {
        out.extend(visit.said()[shown..].iter().cloned());
        shown = visit.said().len();
        if visit.closed() {
            break;
        }
        if his_turn(&mut visit, clerk).await {
            continue;
        }
        let offers = visit.offers();
        let moment = visit.moment();
        let scripted = answers
            .iter()
            .zip(used.iter_mut())
            .find(|((at, _), used)| !**used && *at == moment)
            .map(|((_, answer), used)| {
                *used = true;
                answer
            });
        let played = match scripted {
            Some(Answer::Pick(n)) => match n.checked_sub(1).and_then(|i| offers.get(i)) {
                Some(o) if o.move_ != Move::OwnWords => {
                    out.push(format!("> {}", o.says));
                    visit.play(o.move_.clone()).is_ok()
                }
                _ => false,
            },
            Some(Answer::Written(id)) => match written(&mut visit, &offers, id) {
                Some(says) => {
                    out.push(format!("> {says}"));
                    true
                }
                None => false,
            },
            Some(Answer::Words(words)) => {
                out.push(format!("> {}", words.replace('\n', " / ")));
                in_words(&mut visit, &offers, words)
            }
            None => match default_offer(&offers) {
                Some(o) => {
                    out.push(format!("> {}", o.says));
                    visit.play(o.move_.clone()).is_ok()
                }
                None => false,
            },
        };
        if !played {
            out.push(format!(
                "(the script's answer at {moment} was not on offer; skipped)"
            ));
        }
    }
    if !visit.closed() {
        return Err(format!(
            "the visit did not close in 200 steps; it stands at {:?}:\n{}",
            visit.moment(),
            out.join("\n")
        ));
    }
    let picks = clerk.build(&visit).await;
    Ok((out, visit.made(picks)))
}
