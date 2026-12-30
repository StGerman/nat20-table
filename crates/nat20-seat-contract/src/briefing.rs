//! What a wake tells its agent (CON-97, design `docs/design/agents-on-device-design.md` §2): facts,
//! line by line. The table says which line stands where and with what values; the sentence of each
//! is a template of the same name in `prompts/briefing.md`, and the agent's runtime writes it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One line of a wake's briefing. `line` names the template; the other fields are its variables. A
/// list is written with commas between its items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "line", rename_all = "snake_case")]
pub enum BriefingLine {
    /// Data as it stands, with no template: an engine event's line, what someone said, a list of
    /// options. Never a sentence that tells an agent what to do.
    Text {
        /// The data.
        text: String,
    },
    /// Heads the lines said to a player since its last wake.
    Heard,
    /// Heads the engine's events since the agent's last wake.
    Happened,
    /// Heads what was said at the table since the Narrator's last wake.
    TableSaid,
    /// Heads the events a player may react to aloud.
    JustHappened,
    /// The scene is over: the agent sums it up for itself.
    SceneOver,
    /// Heads the summaries of the scenes before, for a new session.
    StorySoFar,

    /// The Narrator, in a new session: the scene as it stands.
    SceneNow {
        /// Its state.
        state: String,
    },
    /// The Narrator, in a new session: the scene's state did not come.
    SceneUnread,
    /// The Narrator, in a new session: who this visit to the scene stands here.
    StandHere {
        /// Each with where they stand.
        who: String,
    },
    /// The Narrator: a fight it called waits for the party's last quick deeds.
    FightWaits {
        /// The call that starts it.
        call: String,
    },
    /// The Narrator: a spell was said aloud before a fight the foes don't expect.
    SpellHeard {
        /// Who said it.
        caster: String,
    },
    /// Heads the facts the Narrator established, for a new session.
    Established,
    /// The Narrator: the player chose one of the voices.
    VoiceChosen {
        /// Its name, as the craft's headings spell it.
        name: String,
        /// Its section of the craft.
        section: String,
    },
    /// The Narrator: the player went back to the default voice.
    VoicePlain {
        /// Its section of the craft.
        section: String,
    },
    /// A player, in a new session: its character sheet.
    Sheet {
        /// The sheet.
        sheet: String,
    },
    /// A player, in a new session: its sheet did not come.
    SheetUnread,
    /// Heads a player's own notes, for a new session.
    Notes,
    /// Heads a player's newest notes, where the older ones no longer fit.
    NewestNotes,

    /// The Narrator: who went their own way.
    Away {
        /// Each with the place and what they do there.
        who: Vec<String>,
    },
    /// The Narrator: no two creatures stand within reach.
    NobodyInReach,
    /// The Narrator: who stands within reach of whom.
    InReach {
        /// The pairs, `a and b`, with semicolons between.
        pairs: String,
    },
    /// The Narrator: nobody changed place in the events told.
    NobodyMoved,
    /// The Narrator: who changed place in the events told.
    Moved {
        /// Their handles.
        movers: Vec<String>,
    },
    /// The Narrator: who was shoved in the events told, where nobody walked.
    Shoved {
        /// Their handles.
        shoved: Vec<String>,
    },
    /// The Narrator: who was shoved and who walked in the events told.
    ShovedAndMoved {
        /// The handles of the shoved.
        shoved: Vec<String>,
        /// The handles of those who moved by themselves.
        movers: Vec<String>,
    },
    /// The Narrator: the people drawn for this scene, to be placed before anything is told.
    WhoIsHere {
        /// Who they are, a line each.
        who: String,
    },
    /// The Narrator: the next scene is loaded, and its opening waits for a card on the way.
    SceneHeld,

    /// The Narrator opens a scene: its last words before it.
    LastWords {
        /// The words.
        words: String,
    },
    /// The Narrator opens a scene: the ones the run passed over.
    PassedOver {
        /// Their ids.
        scenes: Vec<String>,
    },
    /// The Narrator opens a scene: whom the party left behind on the way, by the engine's record.
    LeftEarlier {
        /// Each with the scene and how: tied, by whom and with what, not tied, or let go.
        who: Vec<String>,
    },
    /// The Narrator opens this scene.
    OpenScene {
        /// Its id.
        scene: String,
    },
    /// The Narrator opens a scene: the picture the human sees beside it.
    PlacePicture {
        /// What it shows.
        shows: String,
    },
    /// The Narrator opens a scene: the pay is told after it, on its own.
    PayComesNext,

    /// The Narrator: a round out of combat.
    TableTurn,
    /// The Narrator: a round out of combat at a table with no human.
    TableTurnNoHuman,
    /// The Narrator: who still waits for the floor.
    WaitingForFloor {
        /// Each with who spoke to them, with semicolons between.
        who: String,
    },
    /// The Narrator tells what the players just did.
    NarrateActions,
    /// The Narrator: a cast that lasts and may be heard or seen somewhere has no place yet
    /// (AGT-209, decision 0171).
    LayIllusion {
        /// The caster's handle.
        by: String,
        /// The spell's name.
        spell: String,
        /// How far from the caster it can be put, in feet.
        feet: u32,
    },
    /// A player: raise a hand or pass.
    RaiseHand,
    /// A player has the floor: it was named.
    FloorNamed,
    /// A player has the floor: it owes a companion an answer.
    FloorUnanswered,
    /// A player has the floor: the Narrator asked it by name.
    FloorAsked,
    /// A player has the floor: it raised its hand.
    FloorRaised,
    /// A player's first floor after a night, before the line that gives it: the morning lets it
    /// change the spells it has ready (API-111).
    MorningSpells,
    /// A player has the floor: a companion spoke to it.
    FloorSpokenTo {
        /// The companion's handle.
        by: String,
    },
    /// A player has the floor: a companion spoke to it, and it had raised its hand.
    FloorSpokenToAndRaised {
        /// The companion's handle.
        by: String,
    },
    /// A player's declaration was refused: once more.
    DeclareAgain {
        /// The refusal.
        refusal: String,
    },
    /// A player: the Narrator lets it act.
    Granted {
        /// Its options.
        options: String,
    },

    /// A player: its turn in a fight.
    CombatTurn {
        /// Its options.
        options: String,
    },
    /// A player, on its first turn: what it declared before the fight and could not do.
    Undone {
        /// Its own words.
        words: String,
    },
    /// A player: it is still its turn.
    StillYourTurn,
    /// A player: what it may add to what it just did; its choices follow.
    MayAdd,
    /// A player: what it may react to; its choices follow.
    MayReact {
        /// What happens.
        trigger: String,
    },
    /// A player: how to answer the reaction.
    AnswerReaction,
    /// A player: one short line aloud, off its turn, or pass.
    ReactAloud,
    /// The Narrator tells a fight's events.
    NarrateEvents,
    /// The Narrator: the words its lines in this fight have worn out.
    UsedWords {
        /// The words.
        words: Vec<String>,
    },
    /// The Narrator: a whole round passed with no blow; have both sides stopped?
    AskTruce,
    /// The Narrator: the fight is over.
    FightOver {
        /// The engine's line.
        event: String,
    },
    /// The Narrator tells how the fight ends and goes on.
    TellFightEnd,
    /// The Narrator tells how the fight ends, and nothing after: a scene's opening waits.
    TellFightEndOnly,
    /// The Narrator maps the human's words to their options.
    MapCombat {
        /// The human's handle.
        human: String,
        /// Their options.
        options: String,
    },
    /// The Narrator: the human answered an offer of surrender in words.
    SurrenderAnswered {
        /// The human's handle.
        human: String,
        /// Who would surrender.
        foes: String,
    },
    /// A player: the human may have left the answer to a surrender to it.
    SurrenderLeftToYou {
        /// Who would surrender.
        foes: String,
    },

    /// The Narrator plays a held body: its turn begins.
    DriveTurn {
        /// Whose body.
        actor: String,
    },
    /// The Narrator plays a held body: its turn goes on.
    DriveOn {
        /// Whose body.
        actor: String,
    },
    /// The body does what was said.
    DriveByWords {
        /// Whose body.
        actor: String,
        /// Who holds it.
        by: String,
        /// The words.
        words: String,
    },
    /// The body does what its holder wants of it.
    DriveByWord {
        /// Whose body.
        actor: String,
        /// Who holds it.
        by: String,
    },
    /// Its holder is in the body.
    DriveByPossession {
        /// Whose body.
        actor: String,
        /// Who holds it.
        by: String,
    },
    /// A curse moves the body.
    DriveByCurse {
        /// Who left the curse.
        by: String,
    },
    /// How a held body's turn is played.
    DriveHow,
    /// What a held body can do.
    DriveOptions {
        /// Whose body.
        actor: String,
        /// Its options.
        options: String,
    },
    /// The Narrator tells a turn one word commanded.
    TellCommand {
        /// Whose turn.
        actor: String,
        /// Who spoke the word.
        by: String,
    },
    /// The Narrator tells a possessed turn.
    TellPossession {
        /// Whose turn.
        actor: String,
        /// Who was in the body.
        by: String,
    },
    /// The Narrator tells a cursed turn.
    TellCurse {
        /// Whose turn.
        actor: String,
        /// Who left the curse.
        by: String,
    },
    /// The Narrator tells a turn done as someone told it.
    TellWord {
        /// Whose turn.
        actor: String,
        /// Who told it.
        by: String,
    },
    /// The Narrator: a held hero has no thoughts or words of their own there.
    HeldVoice {
        /// Whose turn.
        actor: String,
        /// Who holds them.
        by: String,
    },

    /// The Narrator: the merchant paid at the destination.
    PaidByMerchant {
        /// The destination.
        place: String,
        /// The engine's line.
        event: String,
    },
    /// The Narrator: the merchant is dead, and the purse the Blades carried paid them.
    PaidFromPurse {
        /// The destination.
        place: String,
        /// The engine's line.
        event: String,
    },
    /// The Narrator: the merchant is dead, and the Blades shared the purse on the road.
    PurseShared {
        /// The destination.
        place: String,
        /// The engine's line.
        event: String,
    },
    /// The Narrator tells the arrival and the merchant's pay.
    TellMerchantPay,
    /// The Narrator tells the arrival and the pay out of the dead merchant's purse.
    TellPursePay,
    /// The Narrator tells the arrival where nobody pays.
    TellNoPay,
    /// The arrival is told: the Narrator tells the merchant's pay alone.
    TellMerchantPayOnly,
    /// The arrival is told: the Narrator tells the pay out of the purse alone.
    TellPursePayOnly,
    /// The arrival is told: the Narrator tells alone that nobody pays.
    TellNoPayOnly,
    /// The Narrator: the night passed.
    NightPassed {
        /// The engine's line.
        event: String,
    },
    /// The Narrator: a road card comes after this.
    CardFollows,
    /// The Narrator closes the journey.
    JourneyOver,
    /// A player drives the caravan: the party settles for the night.
    RestOrGoOn {
        /// Where: `inn` or `camp`.
        at: String,
    },
    /// A player drives the caravan: the party is ready to go.
    TravelOrWait,
    /// The Narrator suggests road cards after the journey.
    SuggestCards,

    /// The Narrator picks between the road cards that follow.
    PickCard,
    /// The Narrator: no deeds are remembered yet.
    NoDeeds,
    /// The Narrator: the deeds the world remembers.
    Deeds {
        /// Their ids.
        deeds: Vec<String>,
    },
    /// The Narrator: how to pick a card and open it.
    PickThenOpen,
    /// The Narrator: the road card that follows is on the table.
    CardOnTable,
    /// The Narrator: the scene's opening told the arrival.
    ArrivalTold,
    /// The Narrator: how to open a card.
    OpenCard,
    /// The Narrator: a road card was settled.
    CardSettled {
        /// The engine's line.
        event: String,
    },
    /// The Narrator tells what comes of the settled card.
    TellCardOutcome,
    /// The Narrator: after the fall, how the card was settled.
    TellCardSettled,
    /// The Narrator: a player's own words on the road card.
    PlayerWords {
        /// The player's handle.
        actor: String,
        /// The words.
        words: String,
    },
    /// The Narrator answers the words: an own move already waits on the card.
    WordsWhileMoveWaits,
    /// The Narrator answers the words: they name a number no player may see.
    WordsNameNumber,
    /// The Narrator: when a player's words become a move, and when they are only answered.
    OwnMoveRule,
    /// The Narrator: the own moves that fell on this card.
    EarlierFalls {
        /// Each with its words, way and end, with semicolons between.
        moves: String,
    },
    /// The Narrator: another try must be another way.
    AnotherWay,
    /// The Narrator: an own move failed its roll.
    OwnMoveFailed {
        /// Whose move, and its words.
        attempt: String,
    },
    /// The Narrator: an own move was never tried, its player being down or gone.
    OwnMoveDown {
        /// Whose move, and its words.
        attempt: String,
        /// The player's handle.
        actor: String,
    },
    /// The Narrator: an own move could not be made.
    OwnMoveImpossible {
        /// Whose move, and its words.
        attempt: String,
    },
    /// The Narrator: the card still waits.
    CardStillWaits,

    /// A player: a road card that is its call to make.
    CardYourCall {
        /// The card.
        text: String,
    },
    /// A player: a road card that is the merchant's call.
    CardMerchants {
        /// The card.
        text: String,
    },
    /// A player: a road card the Blades vote on.
    CardVote {
        /// The card.
        text: String,
    },
    /// A player: the card's choices.
    CardChoices {
        /// Each with its id, with bars between.
        choices: String,
    },
    /// A player: the words given on the card so far.
    CardSaid {
        /// Each player's handle and choice.
        said: Vec<String>,
    },
    /// A player: an own move fell, and one more may be tried.
    OneMoveFell,
    /// A player: an own move fell, and the card waits for a written choice.
    LastMoveFell,
    /// A player: own moves fell, and the card waits for a written choice.
    MovesFell {
        /// How many.
        moves: u32,
    },
    /// A player: it may try something of its own.
    OwnMoveInvite,
    /// A player gives its word on a card.
    GiveWord,
    /// A player gives its word on a card, or tries something of its own.
    GiveWordOrMove,
    /// A player gives its word on a card, or tries another way.
    GiveWordOrAnotherMove,
    /// A player makes the caravan's call.
    MakeCall,
    /// A player makes the caravan's call, or tries something of its own.
    MakeCallOrMove,
    /// A player makes the caravan's call, or tries another way.
    MakeCallOrAnotherMove,
    /// A player: the Narrator's answer to its words on the card.
    WordsAnswered {
        /// The answer.
        answer: String,
    },
    /// A player's words made no choice: its word, once more.
    GiveWordAgain,
    /// A player's words made no choice: the caravan's call, once more.
    MakeCallAgain,
}
