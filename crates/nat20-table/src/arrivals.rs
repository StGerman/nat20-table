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

use serde::Deserialize;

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
    fn id(self) -> &'static str {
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
}

#[derive(Debug, Clone, Deserialize)]
struct FieldLines {
    id: String,
    ask: Pair,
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
    #[serde(default)]
    carries: Option<Pair>,
}

#[derive(Debug, Clone, Deserialize)]
struct Question {
    id: String,
    to: String,
    ask: Pair,
    offers: Vec<Says>,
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
    /// Reads the book from a repository checkout.
    pub fn read(repo: &Path) -> Result<Book, String> {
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
    /// "Someone less common": the other species unfold.
    MoreSpecies,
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

/// Where the visit stands.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Stage {
    /// Before he asks anything, or between questions: his turn.
    Between,
    /// He has asked a field (or his own question) and waits for the answer.
    Asked(Asked),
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

/// One visit to the arrivals book.
#[derive(Debug, Clone)]
pub struct Visit<'b> {
    book: &'b Book,
    lang: Lang,
    stage: Stage,
    species_unfolded: bool,
    name: Option<String>,
    pronoun: Option<Pronoun>,
    pronoun_guessed: bool,
    filled: BTreeMap<Field, String>,
    /// The hero's own account: what the player said, objections included, in order.
    own_account: Vec<String>,
    observations: Vec<Observation>,
    /// The written objection waiting after the current "but", if it has one.
    objection: Option<&'b Objection>,
    /// The answers to his own questions, by question id.
    picks: BTreeMap<String, String>,
    description: Option<[String; 2]>,
    carries: Vec<String>,
    /// What he has said, in order: the page's lines.
    said: Vec<String>,
}

impl<'b> Visit<'b> {
    /// A visit opens with his one sentence.
    pub fn open(book: &'b Book, lang: Lang) -> Visit<'b> {
        let mut v = Visit {
            book,
            lang,
            stage: Stage::Between,
            species_unfolded: false,
            name: None,
            pronoun: None,
            pronoun_guessed: false,
            filled: BTreeMap::new(),
            own_account: Vec::new(),
            observations: Vec::new(),
            objection: None,
            picks: BTreeMap::new(),
            description: None,
            carries: Vec::new(),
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

    /// The field whose own words wait for his line, if any.
    pub fn awaiting_line(&self) -> Option<Field> {
        match self.stage {
            Stage::AwaitingOwnLine(field) => Some(field),
            _ => None,
        }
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
        let mut moves: Vec<Move> = self
            .empty_fields()
            .into_iter()
            .filter(|f| *f != Field::Description || self.can_describe())
            .map(Move::Ask)
            .collect();
        if !self.filled.contains_key(&Field::Description) && self.picks.len() < 2 {
            let trade = self.filled.get(&Field::Trade);
            for q in &self.book.questions {
                if Some(&q.to) == trade && !self.picks.contains_key(&q.id) {
                    moves.push(Move::AskOwn(q.id.clone()));
                }
            }
        }
        if self.form_filled() {
            moves.push(Move::Sign);
        }
        moves
    }

    /// He writes the description from what the hero is and what the hero carries, so both come
    /// first (design §4.6).
    fn can_describe(&self) -> bool {
        self.filled.contains_key(&Field::Species) && self.filled.contains_key(&Field::Trade)
    }

    /// What the screen offers the player now. "Sign." is never among them while a field is empty.
    pub fn offers(&self) -> Vec<Offer> {
        let o = &self.book.offers;
        let offer = |move_: Move, says: String| Offer { move_, says };
        let own = || offer(Move::OwnWords, self.say(&o.own_words));
        match &self.stage {
            Stage::Asked(Asked::Field(field)) => {
                let mut list = self.written_offers(*field);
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
                    .filter(|s| s.offered_first || self.species_unfolded)
                    .map(|s| offer(s.key(), self.say(s.said())))
                    .collect();
                if !self.species_unfolded {
                    let more = self.book.field(Field::Species).more.as_ref();
                    if let Some(more) = more {
                        list.push(Offer {
                            move_: Move::MoreSpecies,
                            says: self.say(more),
                        });
                    }
                }
                list
            }
            Field::Trade | Field::Origin => {
                let list = if field == Field::Trade {
                    &self.book.trades
                } else {
                    &self.book.origins
                };
                list.iter()
                    .map(|w| offer(w.key(), self.say(w.said())))
                    .collect()
            }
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
            Stage::AwaitingOwnReply(_) => {
                self.said.push(line.to_string());
                self.stage = Stage::Between;
                return Ok(());
            }
            _ => return Err(Refused("no own words wait for his line".into())),
        };
        self.said.push(line.to_string());
        self.objection = None;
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
            Stage::Asked(Asked::Field(Field::Name)) => self.answer_name(words.to_string(), None),
            // Only the name, the past and the one thing take own words: the pronoun, what the
            // hero is and the trade are chosen from the list, so the field holds an id the build
            // can use.
            Stage::Asked(Asked::Field(field)) if takes_own_words(field) => {
                self.filled.insert(field, words.to_string());
                self.own_account.push(words.to_string());
                self.stage = Stage::AwaitingOwnLine(field);
            }
            Stage::Asked(Asked::Own(id)) => {
                self.picks.insert(id.clone(), format!("own: {words}"));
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

    /// He writes the description: the model's two lines, and by code the species word first and
    /// what the hero carries last, so own words never change either (design §4.6).
    pub fn describe(&mut self, lines: [&str; 2], carries: &[String]) -> Result<(), Refused> {
        if self.stage != Stage::Asked(Asked::Field(Field::Description)) {
            return Err(Refused("he is not writing the description".into()));
        }
        self.description = Some(lines.map(str::to_string));
        self.carries = carries.to_vec();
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
            Some(word) => format!("{word}. {body}"),
            None => body.clone(),
        };
        let mut lines = vec![first, mark.clone()];
        if let Some(carries) = &self.book.field(Field::Description).carries {
            lines.push(
                self.say(carries)
                    .replace("{things}", &self.carries.join(", ")),
            );
        }
        lines
    }

    fn apply(&mut self, m: Move) -> Result<(), Refused> {
        let refuse = |m: &Move| Err(Refused(format!("{m:?} is not on offer now")));
        match (&self.stage.clone(), m) {
            (Stage::Between, Move::Ask(Field::Description)) if !self.can_describe() => {
                return refuse(&Move::Ask(Field::Description));
            }
            (Stage::Between, Move::Ask(field)) => {
                let ask = self.say(&self.book.field(field).ask);
                self.said.push(ask);
                // The description is written from what the hero is and the trade (its arms):
                // reopening either, or the description itself, takes it out of the book to be
                // written again.
                if matches!(field, Field::Species | Field::Trade | Field::Description) {
                    self.description = None;
                    self.filled.remove(&Field::Description);
                }
                self.stage = Stage::Asked(Asked::Field(field));
            }
            (Stage::Between, Move::AskOwn(id)) => {
                if !self.clerk_moves().contains(&Move::AskOwn(id.clone())) {
                    return refuse(&Move::AskOwn(id));
                }
                let ask = self.say(&self.question(&id).ask);
                self.said.push(ask);
                self.stage = Stage::Asked(Asked::Own(id));
            }
            (Stage::Between, Move::Sign) if self.form_filled() => {
                let sign = self.say(&self.book.moments.sign);
                self.said.push(sign);
                self.stage = Stage::AtSign;
            }
            (Stage::Asked(Asked::Field(Field::Species)), Move::MoreSpecies)
                if !self.species_unfolded =>
            {
                self.species_unfolded = true;
            }
            (Stage::Asked(Asked::Field(field)), Move::Written(id)) => {
                if !self
                    .written_offers(*field)
                    .iter()
                    .any(|o| o.move_ == Move::Written(id.clone()))
                {
                    return refuse(&Move::Written(id));
                }
                self.answer_written(*field, &id);
            }
            (Stage::Asked(Asked::Own(q)), Move::Written(id)) => {
                let question = self.question(q);
                let Some(answer) = question.offers.iter().find(|a| a.id == id) else {
                    return refuse(&Move::Written(id));
                };
                let says = self.say(&answer.says);
                self.own_account.push(says);
                if let Some(clerk) = &answer.clerk {
                    let line = self.say(clerk);
                    self.said.push(line);
                }
                self.picks.insert(q.clone(), id);
                self.stage = Stage::Between;
            }
            (Stage::But(_), Move::Object) => {
                let Some(obj) = self.objection.take() else {
                    return refuse(&Move::Object);
                };
                let says = self.say(&obj.says);
                self.own_account.push(says);
                let line = self.say(&obj.clerk);
                self.said.push(line.clone());
                // His answer to an objection is his observation too: it is read, and may be struck.
                let at = match self.stage {
                    Stage::But(field) => field,
                    _ => Field::Name,
                };
                self.observations.push(Observation {
                    at,
                    text: line,
                    struck: false,
                });
                self.pronoun_guessed = false;
                self.stage = Stage::Between;
            }
            (Stage::But(_), Move::CorrectHim(p)) if self.pronoun_guessed => {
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
            (Stage::But(_), Move::SayNothing) => {
                self.objection = None;
                self.pronoun_guessed = false;
                self.stage = Stage::Between;
            }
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
            (Stage::AtSign, Move::Sign) if self.form_filled() => self.close(),
            (Stage::AtSign, Move::ReadFirst) => self.read_aloud(),
            (Stage::Read, Move::Strike(i)) if i < self.observations.len() => {
                self.observations[i].struck = true;
                let struck = self.say(&self.book.pen.struck);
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

    fn answer_written(&mut self, field: Field, id: &str) {
        match field {
            Field::Name => {
                let f = self.book.field(Field::Name);
                let names: Vec<NameOffer> =
                    serde_json::from_value(f.offers.clone()).unwrap_or_default();
                let n = names.iter().find(|n| n.id == id).expect("offered");
                let name = self.say(&n.name);
                self.answer_name(name, n.pronoun);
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
                let noted = self.say(&self.book.pen.as_you_say);
                self.said.push(noted);
                self.stage = Stage::Between;
            }
            _ => {
                let w = self.book.written(field, id).expect("offered");
                let said = self.say(w.said());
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
    fn answer_name(&mut self, name: String, plain: Option<Pronoun>) {
        let f = self.book.field(Field::Name);
        self.name = Some(name.clone());
        self.filled.insert(Field::Name, name.clone());
        self.own_account.push(name);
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
            .push(format!("{own}: {}", self.own_account.join("; ")));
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
        parts.push(format!("{own}: {}", self.own_account.join("; ")));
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

/// The fields whose question takes the player's own words (design §4.1's table): the name, the
/// past and the one thing. The description takes them only at "No. Write: …".
fn takes_own_words(field: Field) -> bool {
    matches!(field, Field::Name | Field::Origin | Field::OneThing)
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
