//! What the seat wire carries inside its `event` and `ask` messages (CON-48): the table's events
//! for the human's viewer, the prompts it asks with, and the data a window draws from them. The TS
//! table declares the same shapes in `game/src/table/types.ts`, `seat-data.ts`, `situation.ts`,
//! `choices.ts` and `game/src/ui/people.ts`; until the cutover (CON-55) the two must agree, checked
//! against the recorded seat tapes.
//!
//! Every value here is already projected for the human's viewer (CLAUDE.md Rule 3): engine types
//! inside an event are the engine's player or owner views, never the DM's.

use std::collections::BTreeMap;

use nat20_api_contract::{
    ActionCost, Aim, CardTarget, Condition, EscortView, Event, Handle, HealthBand, LifeState,
    Lodging, MarkKind, MoveTarget, Pace, PointFt, RoadKnown, Sheet, Side, TripView, TurnBudget,
    WorldPosition,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{PlayerIntent, SeatModel};

/// One thing the table shows the human's seat, tagged by `kind`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TableEvent {
    /// A line of the Narrator's narration (guarded) or a character's spoken line.
    Narration {
        /// Who speaks: `dm` for the Narrator, else a character's handle.
        speaker: String,
        /// The line.
        text: String,
        /// The character it is spoken to, when it is.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<Handle>,
        /// The roll ids the line tells (AGT-140).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rolls: Option<Vec<String>>,
    },
    /// What a character says aloud.
    Speech {
        /// The character who speaks.
        speaker: Handle,
        /// The words.
        text: String,
        /// The character it is spoken to, the human's own included.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<Handle>,
    },
    /// What a character sets out to do out of a fight, as its player declared it.
    Intent {
        /// The character.
        speaker: Handle,
        /// What it sets out to do.
        text: String,
    },
    /// An engine event's own text, rendered for the human's viewer, with its roll id if any.
    Engine {
        /// The event's sentence.
        text: String,
        /// The engine log's `seq` of the event.
        seq: u64,
        /// Its roll's id, when it rolled.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        roll: Option<String>,
        /// `true` when it happened on the human's own turn: shown at once, not held for the
        /// narration (AGT-37). Absent otherwise; never sent as `false`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        own: Option<bool>,
        /// The engine event itself, projected for the human's viewer (a roll in its player view).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        event: Option<Box<Event>>,
        /// The seat's name for each creature the event names, by handle.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        names: Option<BTreeMap<String, String>>,
    },
    /// Numbered decisions the human can pick by number, or a follow-up pick inside one.
    Options {
        /// The follow-up pick's name; absent on the turn's own list.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// The step a follow-up pick goes back to, as its back button reads ("What for"); absent
        /// when the button only says "Back" (CON-111).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        back: Option<String>,
        /// A quiet line under a follow-up pick: who is too far to reach this turn (CON-111).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        note: Option<String>,
        /// The lines as text, in order.
        lines: Vec<String>,
        /// The same list as data.
        choices: Vec<Choice>,
        /// What is left of the human's combat turn.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        budget: Option<Box<TurnBudget>>,
        /// The number an empty answer takes, when one is marked (AGT-80, AGT-87).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        preset: Option<u32>,
        /// The engine's options that are not open now, with why (AGT-140).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unavailable: Option<Vec<SeatUnavailable>>,
        /// What is left of the human's limited uses and spell slots (AGT-140).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        uses: Option<Vec<SeatUse>>,
        /// A road card's list: the card as the human's world view has it (AGT-140).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        card: Option<Box<SeatCard>>,
    },
    /// A reaction the human may take: yes or no.
    Reaction {
        /// What triggers it, in one line.
        summary: String,
        /// The answers' lines.
        options: Vec<String>,
    },
    /// A question the Narrator asks the human (guarded).
    Question {
        /// The question.
        text: String,
    },
    /// The answer to a command (`/sheet`, `/where`, `/log`), already formatted.
    Info {
        /// Its heading.
        title: String,
        /// Its text.
        text: String,
        /// `/sheet`: the human's own sheet as data (AGT-140).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sheet: Option<Box<SeatSheet>>,
        /// A road card's words: the card as the human's world view has it (AGT-140).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        card: Option<Box<SeatCard>>,
    },
    /// What the human's character perceives now, made from the human's own state.
    Situation {
        /// The panel's data; absent when the refresh failed (the panel keeps its last frame).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        situation: Option<Box<Situation>>,
        /// Where everyone stands and the scene's anchors, in feet (AGT-140).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        positions: Option<Box<SeatPositions>>,
        /// The road as data (AGT-140).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        road: Option<Box<SeatRoad>>,
        /// The human's death saves while they are down.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        death_saves: Option<DeathSaves>,
        /// The scene's place, for a window's picture of it (CON-26).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        place: Option<Box<SeatPlace>>,
        /// The party's map as this seat may draw it (MAP-40): sent when a narration changed it,
        /// and with the first situation; absent when it is as last sent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        map: Option<Box<SeatMap>>,
        /// The search line, while out of a fight a fallen foe lies in the place and the human has
        /// not searched (CON-58); absent otherwise.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        search: Option<SeatSearch>,
        /// The light over the place, from the scene's header (API-80): absent is Bright Light.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        light: Option<nat20_api_contract::Light>,
    },
    /// Whose turn it is, the round, the scene.
    Status {
        /// The line.
        text: String,
    },
    /// The run ended or stopped.
    End {
        /// Why, in a line.
        text: String,
        /// What becomes of the story, when it did not come to its end (CON-151). Absent when it did,
        /// and at a table that saves nothing.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        story: Option<StoryLeft>,
        /// The title of the adventure that follows at this same table (CON-155, prologue party
        /// design H3), when one does: the game is not over, so the window shows no end page and
        /// connects again with the link it has, and the new run answers with its own `hello`.
        /// Absent when nothing follows.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        then: Option<String>,
    },
    /// What the human sent, as the seat echoes it (AGT-140).
    Said {
        /// The intent sent.
        intent: PlayerIntent,
        /// How it reads.
        text: String,
    },
    /// The arrivals book's page as it stands (CON-90, own-hero design §4.1 to §4.6): sent after
    /// every move of the visit. The clerk's lines come as `narration` with speaker `clerk` and
    /// the ask as `book`. The answers to his question come after the ask as the `suggest` rows a
    /// scene's ask gets (decision 0147), and what the screen offers besides (own words, "Someone
    /// less common.", the answers to a "but", the strike, "Sign.") as `options`.
    Book {
        /// The page.
        book: BookPage,
    },
    /// A kind this reader does not know: a reader skips it (Rule 2). Never sent.
    #[serde(other)]
    Unknown,
}

/// A story whose `end` line came before its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StoryLeft {
    /// The table stopped it early (the plan's limit, a lost line): it is kept, and goes on when its
    /// player comes back.
    Waits,
    /// This build can't open it any more: it is forgotten.
    Lost,
}

/// The arrivals book's page: the form's seven fields, the description, his observations, the
/// hero's doodle, and whether the book is closed. Every text is in the run's language, written by the table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BookPage {
    /// The seven fields in his usual order: `name`, `pronoun`, `species`, `trade`, `origin`,
    /// `one_thing`, `description`.
    pub fields: Vec<BookField>,
    /// The description's lines as they stand: the body with the species word first, the mark,
    /// and what the hero carries. Empty until he writes it.
    pub description: Vec<String>,
    /// His observations, the "but"s, in order; a struck one stays, marked.
    pub observations: Vec<BookObservation>,
    /// The book is signed and closed.
    pub closed: bool,
    /// The field he asks now (CON-88): one of `fields`' ids, `description` at "That you?" and
    /// while the player writes its lines; absent between questions, at his "but" and at the
    /// signing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asking: Option<String>,
    /// The hero's doodle (CON-110, own-hero design §4.6, decision 0150), as art paths: the pencil
    /// figure that stands where the face will be, one for each people, trade and he / she. Absent
    /// until what the hero is, the trade and how the hero is spoken of are all written; it changes
    /// when one of them does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doodle: Option<SeatThemed>,
}

/// One field of the arrivals book's form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BookField {
    /// The field's id.
    pub field: String,
    /// What is written in it, as the page shows it; absent while it is empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written: Option<String>,
}

/// One observation of the clerk's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BookObservation {
    /// His line.
    pub text: String,
    /// Struck at the reading.
    pub struck: bool,
}

/// Why the table waits on the human, tagged by `kind`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HumanPrompt {
    /// A combat turn: a number, free text or a command.
    CombatTurn {},
    /// A reaction: yes or no, or a command.
    Reaction {},
    /// Out of a fight: what the human's character does or says.
    Explore {},
    /// A question from the Narrator.
    Answer {},
    /// A follow-up pick inside a numbered option: its targets, variants or aims.
    Pick {},
    /// The foes offered a surrender: accept it (1), fight on (2), or say what you do (AGT-30).
    Surrender {},
    /// A road card waits for the human's word (AGT-87).
    Card {
        /// The prompt line in the run's language; it names Enter only when a choice is marked.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        line: Option<String>,
    },
    /// A choice for the human's new level (AGT-80), or of the spells to have ready (API-111).
    LevelUp {},
    /// The Narrator says the party moves on or settles for the night, and the human drives the
    /// caravan (AGT-80).
    Road {},
    /// The arrivals book waits on the hero's answer (CON-90): a row of the suggestions sent after
    /// it, as `text` with the row's number in `suggestion`; an option of the list shown; or own
    /// words where the list offers them.
    Book {},
    /// A kind this reader does not know: a reader answers it as an open question in words
    /// (Rule 2). Never sent.
    #[serde(other)]
    Unknown,
}

/// One numbered line of the human's options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Choice {
    // Field order is the order a choice is written in; new fields go last.
    /// Its number, from 1.
    pub number: u32,
    /// How it reads.
    pub label: String,
    /// The move's own name when `label` also names its target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The command it sends; absent when it opens a follow-up pick.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub act: Option<ChoiceAct>,
    /// The follow-up pick it opens: the option's targets, variants or aims.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<Vec<Choice>>,
    /// The creature it is aimed at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<ChoiceTarget>,
    /// The option it plays, for the seat's action card (AGT-70).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<ChoiceAbout>,
    /// How the pick in `next` is headed; absent when `label` heads it (CON-111).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick: Option<ChoicePick>,
    /// On a line of the "Go" pick: what the walk is for and how it gets there (CON-111).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub go: Option<ChoiceGo>,
}

/// How a follow-up pick is headed (CON-111). Every text is in the run's language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ChoicePick {
    /// Its title: "Go. What for?", "Which one?".
    pub title: String,
    /// The step its back button returns to, as the button reads: "What for"; absent when the
    /// button only says "Back".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back: Option<String>,
    /// A quiet line under it: who is too far to reach this turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A line of the "Go" pick (CON-111): a purpose on its first step, a place on its second. The
/// line's `name` is how the purpose or the place reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ChoiceGo {
    /// What the walk is for.
    pub purpose: GoPurpose,
    /// The line under the name: what the purpose is good for, or where the creature stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub under: Option<String>,
    /// How the walk gets there this turn; absent on a purpose that opens a pick.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reach: Option<GoReach>,
    /// `reach` in words, with what it costs: "on foot", "running: no strike this turn".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reach_line: Option<String>,
}

/// What a walk in a fight is for (CON-111).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum GoPurpose {
    /// Next to a hostile creature.
    Foe,
    /// Next to one of the party.
    Friend,
    /// To a thing that stands in the place: a trough, a woodpile. It gives no cover yet.
    Thing,
    /// To any other named spot, or next to a creature on no side.
    Spot,
    /// Out of a foe's reach with no blow in the back: Disengage, then the walk.
    StepBack,
    /// To a door or an edge of the place.
    WayOut,
}

/// How a walk gets there this turn (CON-111). Distances are straight lines, so a crooked route
/// can still stop short.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum GoReach {
    /// On this turn's movement.
    OnFoot,
    /// Only after a Dash.
    Running,
    /// Not even after a Dash: the walk goes as far as it can.
    PartWay,
}

/// What picking a numbered line does, tagged by `kind`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChoiceAct {
    /// Submit a decision to the engine.
    Submit {
        /// The decision.
        decision: DecisionInput,
    },
    /// Move.
    Move {
        /// Where to.
        to: MoveTarget,
    },
    /// Dash, then walk to `to` on the doubled movement, as far as it goes.
    DashMove {
        /// Where to.
        to: MoveTarget,
    },
    /// Disengage, then walk to `to`, as far as the movement left goes (CON-111).
    DisengageMove {
        /// Where to.
        to: MoveTarget,
    },
    /// End the turn.
    EndTurn {},
    /// Move the caravan on one stretch (AGT-80).
    Travel {
        /// The pace.
        pace: Pace,
        /// The place it heads for, when named.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<String>,
    },
    /// End the day at the inn or in camp (AGT-80).
    RestNight {
        /// Where.
        #[serde(rename = "where")]
        at: Lodging,
    },
    /// Walk ahead of the caravan as the scout (AGT-90).
    Scout {},
    /// Start the next level (AGT-80).
    LevelUp {},
    /// Change the spells the hero has ready, in the morning (API-111).
    PrepareSpells {},
    /// Accept the surrender the foes offer (AGT-30).
    AcceptSurrender {
        /// Who surrenders.
        handles: Vec<Handle>,
    },
    /// The arrivals book (CON-88): the screen opens a field for the player's own words, sent as a
    /// `text` intent; this number alone answers nothing.
    OwnWords {},
    /// The arrivals book's reading (CON-88): strike his observation at this place in the book
    /// page's `observations`, from 0.
    Strike {
        /// The observation's place, from 0.
        observation: u32,
    },
}

/// An option to submit, with its targets, variant or aim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DecisionInput {
    /// The option's id.
    pub option_id: String,
    /// Its targets, by handle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<String>>,
    /// Its variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    /// Where it is aimed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aim: Option<Aim>,
}

/// The creature a choice is aimed at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ChoiceTarget {
    /// The creature.
    pub handle: Handle,
    /// Its side.
    pub side: Side,
    /// Whether it is in range now.
    pub in_range: bool,
    /// How the seat calls it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// The option a choice plays, for the seat's action card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ChoiceAbout {
    /// The option's id, or `move` and `end_turn`.
    pub id: String,
    /// What it costs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<ActionCost>,
    /// The rule's own summary from the engine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// `true` when it heals. Absent otherwise; never sent as `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heals: Option<bool>,
    /// `true` on a level-up option the engine suggests (CON-88), so the app marks it. Absent
    /// otherwise; never sent as `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended: Option<bool>,
}

/// An engine option that is not open now, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatUnavailable {
    /// The option's id.
    pub option: String,
    /// Its name, as the seat calls it.
    pub name: String,
    /// Why it is not open.
    pub message: String,
}

/// A limited use or a spell slot of the human's character.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatUse {
    /// Its id.
    pub id: String,
    /// Its name, as the seat calls it.
    pub name: String,
    /// How many are left.
    pub remaining: u32,
    /// How many there are when full.
    pub max: u32,
}

/// The human's own sheet, with the seat's names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatSheet {
    /// The engine's owner-view sheet.
    pub sheet: Sheet,
    /// The seat's name for each id on the sheet.
    pub shown: BTreeMap<String, String>,
    /// What each spell and feature on the sheet does, by its id: one to three sentences in the
    /// run's language, to open under its name. An id the seat has no words for is left out
    /// (CHR-33).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub told: BTreeMap<String, String>,
    /// The things the human's character has, each in its group with one line of what it is for,
    /// in the run's language and in «ты» (CON-58); left out when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub things: Vec<SeatThing>,
    /// The purse in words, in the run's language: «Кошелёк» / "Purse" (CON-58).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purse: Option<String>,
}

/// One thing the human's character has, as the sheet shows it (CON-58).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatThing {
    /// The engine's item id.
    pub id: String,
    /// How the seat names it.
    pub name: String,
    /// How many.
    pub quantity: u32,
    /// Which group it is in: on the character, or in the pack.
    pub group: SeatThingGroup,
    /// What kind of thing it is, for the buttons a reader offers: a potion can be drunk, a carried
    /// thing can be given, worn and wielded gear never changes hands.
    pub kind: SeatThingKind,
    /// One line of what it is for, in our own words; absent when the seat has none for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
    /// For a thing taken from someone: whom it was taken from, in a line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// What the thing has in it now, in a line: whether it serves its owner, how many more times
    /// it will work, whether the owner has learned the tool. Absent when there is nothing to say
    /// (CON-117).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The buttons its row offers out of a fight, in order; left out when none. A reader draws
    /// each as it comes and needs no list of its own (CON-117).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub moves: Vec<SeatThingMove>,
    /// The hero's words that hand the thing to someone, `{who}` standing for the one it goes to:
    /// «{who}, держи зелье лечения.» A reader asks whom, puts the name in and sends the words as
    /// free text. Absent for a thing worn or in hand, which does not change hands (CON-117).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub give: Option<String>,
}

/// One button on a thing's row (CON-117). It changes nothing by itself: the Narrator answers the
/// words it sends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatThingMove {
    /// The button as the row shows it: «Надеть» / "Put on".
    pub line: String,
    /// The human's own words a tap sends, as free text: «Надеваю плащ.» / "I put on the cloak."
    pub says: String,
}

/// Where a thing is (CON-58).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeatThingGroup {
    /// Equipped or wielded: «При тебе» / "On you".
    OnYou,
    /// Carried: «В мешке» / "In your pack".
    InPack,
}

/// What kind of thing a thing is (CON-58).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeatThingKind {
    /// A potion: drunk, or poured into someone hurt.
    Potion,
    /// A weapon.
    Weapon,
    /// Armour.
    Armour,
    /// A shield.
    Shield,
    /// A light: a torch, a lamp, a lantern, oil.
    Light,
    /// Anything else, a thing taken from a foe included.
    Other,
}

/// The search line: one line for all the fallen, while out of a fight a fallen foe lies in the
/// place and the human has not searched (CON-58).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatSearch {
    /// The line as the dock shows it: «Обыскать павших» / "Search the fallen".
    pub line: String,
    /// The human's own words a tap sends, as free text: «Обыскиваю павших.» / "I search the fallen."
    pub says: String,
}

/// A road card as the human's world view has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatCard {
    /// What the players read.
    pub text: String,
    /// Who decides: the merchant, or the Blades together.
    pub target: CardTarget,
    /// The line that says who decides, as the seat shows it.
    pub decides: String,
    /// The choices.
    pub choices: Vec<SeatCardChoice>,
    /// Who said what, in order.
    pub said: Vec<SeatCardSaid>,
    /// The own move on the card, when one was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_move: Option<SeatCardOwnMove>,
    /// Whose word the card still waits for.
    pub waiting_for: Vec<SeatCardWho>,
    /// The line a move that fell left, when one did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fell: Option<String>,
}

/// One choice of a road card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatCardChoice {
    /// Its id.
    pub id: String,
    /// How it reads.
    pub text: String,
}

/// One word said on a road card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatCardSaid {
    /// Who said it.
    pub who: Handle,
    /// How the seat names them.
    pub name: String,
    /// The choice's id.
    pub choice: String,
    /// The choice's words.
    pub text: String,
}

/// The own move made on a road card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatCardOwnMove {
    /// Whose.
    pub who: Handle,
    /// How the seat names them.
    pub name: String,
    /// Its words, when it had any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
}

/// Someone a road card waits for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatCardWho {
    /// The character.
    pub who: Handle,
    /// How the seat names them.
    pub name: String,
}

/// The road as data: the trip, the roads and places discovered, the contract's terms.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatRoad {
    /// Where the party is.
    pub at: WorldPosition,
    /// The route to the escort's destination, while under way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trip: Option<TripView>,
    /// The roads the party knows.
    pub roads: Vec<RoadKnown>,
    /// The places the party knows.
    pub places: Vec<SeatRoadPlace>,
    /// The escort contract's terms, when the party is hired on one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<SeatContract>,
}

/// A place the party knows, as the road shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatRoadPlace {
    /// Its id.
    pub id: String,
    /// Its name, as the seat calls it.
    pub name: String,
    /// What kind of place.
    pub kind: String,
    /// Whether it has a market.
    pub market: bool,
}

/// The escort contract's terms with the names the seat shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatContract {
    /// The engine's view of the contract.
    #[serde(flatten)]
    pub escort: EscortView,
    /// The merchant's name.
    pub merchant_name: String,
    /// The destination's name.
    pub destination_name: String,
    /// Each Blade's name, by handle.
    pub blade_names: BTreeMap<String, String>,
}

/// Where everyone stands and the scene's anchors, in feet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatPositions {
    /// The human's own character.
    pub me: PointFt,
    /// Every other creature the human perceives, by handle.
    pub creatures: BTreeMap<String, PointFt>,
    /// The scene's named landmarks.
    pub anchors: Vec<SeatAnchor>,
    /// What is heard or seen at a place of the scene (protocol §4.24), as it pretends to be.
    /// Empty, and left out, when there is none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<SeatMark>,
}

/// A sound or a sight at a place of the scene, with who minds it. It never says that it is an
/// illusion or whose.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatMark {
    /// Its handle.
    pub handle: String,
    /// What is heard or seen there, in the Narrator's words.
    pub name: String,
    /// Whether it is heard or seen.
    pub kind: MarkKind,
    /// Where it is.
    pub position_ft: PointFt,
    /// Who notices it now, by handle: the window turns each of them to it.
    pub noticed: Vec<String>,
    /// Who walked to it and stands there, by handle, with where each set out from.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub came: BTreeMap<String, PointFt>,
}

/// A named landmark of the scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatAnchor {
    /// Its id.
    pub id: String,
    /// Its name, as the seat calls it.
    pub name: String,
    /// Where it is.
    pub position_ft: PointFt,
}

/// The human's death saves while they are down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DeathSaves {
    /// Successes so far.
    pub successes: u32,
    /// Failures so far.
    pub failures: u32,
}

/// The scene's place, for a window's picture of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatPlace {
    /// Its name, as the seat calls it.
    pub name: String,
    /// Its plate's key.
    pub plate: String,
    /// Its plan's key.
    pub plan: String,
    /// The place record's id (MAP-39), when the scene names one: never the scene id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// What the party sees on arrival, in the run's language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// The picture the table picked when the scene opened (AGT-159); absent when none fits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<SeatPicture>,
    /// The place's painted plan for this time of day (MAP-39, CON-30), as art paths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_art: Option<SeatPlanArt>,
    /// The ground the painted plan covers, in feet, north up: only with `plan_art`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_frame_ft: Option<SeatPlanFrame>,
    /// The drawing the place's chapter page opens with (MAP-52), as art paths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drawing: Option<SeatThemed>,
    /// Day or night here now (CON-137), by the same rule that picks the picture and the plan;
    /// absent from a table that does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daylight: Option<SeatDaylight>,
    /// The hour here now (CON-159), for the light a window draws the place in; `daylight` is
    /// `night` exactly when this is. Absent from a table that does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hour: Option<SeatHour>,
    /// The place as a model (CON-159): what stands there, for a window that draws it itself.
    /// Absent when the place has none yet; its painted plan stands then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<SeatModel>,
}

/// The hour of a place, as its light is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeatHour {
    /// First light: the watch of dawn.
    Morning,
    /// Full day, and any time nobody states.
    Day,
    /// Low sun: the watch of evening. Still `day` in `daylight`.
    Evening,
    /// The night and the small hours.
    Night,
}

/// Day or night. The evening is day; only the night and the small hours are night.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeatDaylight {
    /// Dawn to evening, and any time in a run with no world clock.
    Day,
    /// The night and the small hours.
    Night,
}

/// A place's picture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatPicture {
    /// Its art path, `places/<world>/<file>`, fetched at the table's art route (`GET /art/…` on the
    /// TS table, `GET /table/{id}/art/…` on the Rust one).
    pub art: String,
    /// Where the eye goes, for a crop, from 0 to 1 on each axis.
    pub focus: SeatFocus,
    /// What it shows, as the Narrator was told.
    pub shows: String,
}

/// Where the eye goes in a picture.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatFocus {
    /// Across, from the left.
    pub x: f64,
    /// Down, from the top.
    pub y: f64,
}

/// A painted plan's art paths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatPlanArt {
    /// The light one.
    pub light: String,
    /// The dark one, where drawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dark: Option<String>,
}

/// The ground a painted plan or a model covers, in feet.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatPlanFrame {
    /// The west edge.
    pub west_ft: f64,
    /// The east edge.
    pub east_ft: f64,
    /// The south edge.
    pub south_ft: f64,
    /// The north edge.
    pub north_ft: f64,
}

/// A picture in the light and the dark theme, as art paths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SeatThemed {
    /// The light one.
    pub light: String,
    /// The dark one.
    pub dark: String,
}

/// Which sheet of the party's map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeatMapSheetId {
    /// The area around the party.
    Area,
    /// The whole region.
    Region,
}

/// The party's map as this seat may draw it (MAP-40).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatMap {
    /// The sheet with the party's mark; the area sheet when the mark is on both or on neither.
    pub open: SeatMapSheetId,
    /// Where the pieces lie, before `/<theme>/<id>.webp`: `map/<world>/pieces/<lang>`.
    pub pieces_art: String,
    /// The sheets.
    pub sheets: Vec<SeatMapSheet>,
    /// The company's pieces this seat sees for the first time this session.
    pub fresh: Vec<String>,
}

/// One sheet of the party's map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatMapSheet {
    /// Which sheet.
    pub id: SeatMapSheetId,
    /// The switch's word, in the seat's language.
    pub name: String,
    /// The bare base pictures, as `map/<world>/<file>` art paths.
    pub base: SeatThemed,
    /// The sheet's size in sheet px.
    pub size: [f64; 2],
    /// Where the party is, in sheet px: absent when its place is not on this sheet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<[f64; 2]>,
    /// The pieces on it.
    pub pieces: Vec<SeatMapPiece>,
}

/// What a map piece is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeatMapPieceKind {
    /// A road.
    Road,
    /// A sign.
    Sign,
    /// A place's name.
    Name,
    /// A leader line.
    Leader,
    /// A drawing.
    Drawing,
    /// A line.
    Line,
    /// A caption.
    Caption,
    /// A strike through a note.
    Strike,
}

/// Whose hand wrote a map piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeatMapHand {
    /// The Dead Man's pencil.
    Stranger,
    /// The company's ink.
    Company,
}

/// One piece of the party's map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatMapPiece {
    /// Its file's name under `pieces_art`, unique on the map.
    pub id: String,
    /// What it is.
    pub kind: SeatMapPieceKind,
    /// Top-left, in sheet px.
    pub at: [f64; 2],
    /// Width and height, in sheet px.
    #[serde(rename = "box")]
    pub size: [f64; 2],
    /// Whose hand wrote it; a strike is in the striker's hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hand: Option<SeatMapHand>,
    /// Its words, for VoiceOver.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The margin note it belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Explore or a fight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SituationMode {
    /// Out of a fight.
    Explore,
    /// In a fight.
    Combat,
}

/// What the human's character perceives now (AGT-36), for the situation panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Situation {
    /// Explore or a fight.
    pub mode: SituationMode,
    /// The fight's round.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<u32>,
    /// Whose turn it is in a fight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn: Option<Handle>,
    /// The creatures after `turn` in initiative order, without the fallen.
    pub next: Vec<Handle>,
    /// How many turns until the human's, in a fight while someone else acts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub up_in: Option<u32>,
    /// The human's own creature (owner view).
    pub me: SituationMe,
    /// Every other creature the human perceives that still stands, or is a fallen ally.
    pub creatures: Vec<SituationCreature>,
    /// Foes and others who are down, by handle.
    pub down: Vec<Handle>,
    /// In the living world (AGT-79): the day and where the caravan is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub road: Option<SituationRoad>,
    /// At a Russian seat (AGT-98): each creature's name as the panel shows it, by handle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<BTreeMap<String, String>>,
    /// Everyone the character knows by name (AGT-107).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub people: Option<Vec<Person>>,
    /// At a Russian seat: the concentration spell's name.
    #[serde(
        default,
        rename = "concentrationName",
        skip_serializing_if = "Option::is_none"
    )]
    pub concentration_name: Option<String>,
}

/// The human's own creature in the situation panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SituationMe {
    /// Its handle.
    pub handle: Handle,
    /// How the seat names it.
    pub name: String,
    /// The engine's name, kept for the glyphs when `name` is the seat's (AGT-98).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Hit Points now.
    pub hp: i32,
    /// Hit Points at full.
    pub hp_max: i32,
    /// Temporary Hit Points.
    pub temp_hp: i32,
    /// Its conditions.
    pub conditions: Vec<Condition>,
    /// Alive, down or dead.
    pub life_state: LifeState,
    /// The spell it concentrates on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub concentration: Option<String>,
    /// The beast whose shape it is in, as the seat names it («волк»); absent when it is itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    /// The effects on it, by name.
    pub effects: Vec<String>,
}

/// Another creature as the situation panel lists it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SituationCreature {
    /// Its handle.
    pub handle: Handle,
    /// How the seat names it.
    pub name: String,
    /// Its side.
    pub side: Side,
    /// Its health band.
    pub health: HealthBand,
    /// Its conditions.
    pub conditions: Vec<Condition>,
    /// The beast whose shape it is in, as the seat names it («волк»); absent when it is itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    /// How far it is, in feet.
    pub distance_ft: f64,
    /// The engine's English name, kept for the turn-order glyphs (AGT-98).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// One of the human's options reaches it without walking first (the human's turn only).
    pub in_reach: bool,
}

/// The day and where the caravan is, for the situation panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SituationRoad {
    /// Where the caravan is.
    #[serde(rename = "where")]
    pub at: String,
    /// The day, as a line.
    pub day: String,
    /// The `/map` sketch, line by line.
    pub map: Vec<String>,
    /// Who scouts ahead, when someone does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scout: Option<String>,
}

/// Where a person stands for the viewer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PersonState {
    /// In the scene.
    Here,
    /// Met, and elsewhere.
    Elsewhere,
    /// One of the party.
    Companion,
    /// Only heard of.
    Heard,
    /// Down in the scene.
    Unconscious,
    /// Dead.
    Dead,
}

/// One person the viewer knows, in the run's language (AGT-107).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Person {
    /// Their id.
    pub id: String,
    /// How the seat names them.
    pub name: String,
    /// Every listed form of the name: the only words the story underlines.
    pub forms: Vec<String>,
    /// Where they stand for the viewer.
    pub state: PersonState,
    /// How they look.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// What is said of someone only heard of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heard: Option<String>,
    /// What they remember of the viewer's doings, newest first.
    pub remembers: Vec<String>,
    /// Their health band, for someone in the scene.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<HealthBand>,
    /// Where the viewer last saw them, as the seat names the place.
    #[serde(default, rename = "lastSeen", skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<String>,
    /// Whether they stand in the scene now.
    #[serde(default, rename = "inScene", skip_serializing_if = "Option::is_none")]
    pub in_scene: Option<bool>,
}
