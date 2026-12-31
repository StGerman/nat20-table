//! The session log: one append-only list of events per session, and the roll views.
//!
//! The engine stores every event with its [`Visibility`]. Projection drops events the viewer may
//! not see and turns [`RollView::Full`] into [`RollView::Player`] for every player viewer. Hit Points
//! after damage travel only in `hit_points` events, which are DM and owner only.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    Ability, AdvantageState, Binding, CardCame, CardChoiceView, CardDecided, CardTarget, CardWhen,
    CarriedItem, ClockView, Coins, Compelled, CompelledKind, Condition, DamageType, DeedDm, Form,
    Handle, LegView, LifeState, MarkKind, Mode, NightView, OfferedCard, OptionId, PointFt, RollId,
    Side, Skill, state::CombatOverReason,
};

/// How a captive was left behind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LeftHow {
    /// Tied up where it was.
    Bound,
    /// On its word alone: it surrendered and nobody tied it.
    Unbound,
    /// Let go by the party (`load_scene.released`): untied if it was tied, and gone.
    Released,
}

/// One log entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Event {
    /// Position in the session log, from 1. Unique and monotonic for the whole session.
    pub seq: u64,
    /// The combat round, in combat mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<u32>,
    /// The scene the event happened in; absent before the first scene loads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    /// Who may see the event.
    pub visibility: Visibility,
    /// One plain sentence rendered for the viewer. Never carries a number the viewer may not see.
    pub text: String,
    /// What happened, tagged by `kind`.
    #[serde(flatten)]
    pub kind: EventKind,
}

/// Who may see an event, tagged by `scope`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "scope", rename_all = "snake_case")]
pub enum Visibility {
    /// Everyone at the table.
    Public,
    /// The DM only.
    Dm,
    /// The DM and the player of one creature, or of two.
    Owner {
        /// The creature whose player may see it.
        handle: Handle,
        /// A second creature whose player may see it: whoever laid an effect on the first.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        also: Option<Handle>,
    },
}

/// What happened, tagged by `kind`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EventKind {
    /// The session started.
    SessionStarted {
        /// The dice seed in use.
        seed: u32,
        /// Contract version the engine speaks.
        protocol_version: String,
    },
    /// A scene loaded.
    SceneLoaded {
        /// Scene id.
        scene_id: String,
        /// The mode the scene starts in.
        mode: Mode,
    },
    /// The variant of the scene this visit has (API-98), right after `scene_loaded` and the
    /// world roll that picked it, in a scene whose file lists `stands`. DM only: the players
    /// never learn that the scene could have been met another way.
    SceneStands {
        /// The variant's id, one of the scene file's `stands`.
        variant: String,
        /// The roll that picked it.
        roll: RollId,
    },
    /// Initiative was rolled; combat started.
    CombatStarted {
        /// Every creature in the fight, in initiative order.
        participants: Vec<Handle>,
    },
    /// Creatures surrendered: the DM called the surrender while their encounter allowed it. They
    /// are now `neutral` and stay in the scene.
    Surrendered {
        /// The creatures that surrendered, in the encounter's order.
        handles: Vec<Handle>,
    },
    /// Neutral creatures turned hostile: the DM named them in a `start_fight`, so the party has
    /// attacked them or they the party. They are now `hostile`, and stay so after the fight.
    TurnedHostile {
        /// The creatures that turned, in the order `start_fight` listed them.
        handles: Vec<Handle>,
    },
    /// Creatures fled: the DM ended the fight with `end_combat{fled}` while their encounter
    /// allowed it. They have left the scene; creatures of their side at 0 Hit Points stay where
    /// they fell.
    Fled {
        /// The creatures that fled, in scene order.
        handles: Vec<Handle>,
    },
    /// Combat ended.
    CombatOver {
        /// The side left standing, if any.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        winner: Option<Side>,
        /// Why.
        reason: CombatOverReason,
    },
    /// A new combat round started.
    Round {
        /// The round number, from 1.
        number: u32,
    },
    /// A creature's turn started.
    TurnStart {
        /// Whose turn.
        actor: Handle,
    },
    /// A creature's turn ended.
    TurnEnd {
        /// Whose turn.
        actor: Handle,
    },
    /// A creature took an option.
    Action {
        /// Who acted.
        actor: Handle,
        /// The option taken.
        option_id: OptionId,
        /// Its display name.
        name: String,
        /// Its targets.
        targets: Vec<Handle>,
        /// What the option does that the engine records and does not resolve (a disguise, a sound,
        /// a lock that opens), for whoever tells the story: the option's `summary`
        /// (protocol §4.4), or the chosen variant's own rule. Absent when the engine resolves all
        /// of it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        narrated: Option<String>,
    },
    /// A creature walked to reach the target of the option it submitted (one whose target was out
    /// of reach or sight, protocol §4.4) and did not get to take it: an Opportunity Attack the walk
    /// provoked dropped it or left it unable to move (§4.1), or the option could not be taken
    /// where it ended.
    /// Nothing the option costs is spent; the movement is. In a fight the creature's action prompt
    /// stays open. Logged in place of the `action` it did not take.
    ActionDropped {
        /// Who walked.
        actor: Handle,
        /// The option it did not take.
        option_id: OptionId,
        /// Its display name.
        name: String,
        /// The targets it named.
        targets: Vec<Handle>,
    },
    /// The engine rolled dice.
    Roll {
        /// The roll, in the view the viewer may see.
        roll: RollView,
    },
    /// A creature took damage. The amount is said at the table; the Hit Points left are not.
    DamageTaken {
        /// Who took it.
        target: Handle,
        /// Damage after resistances and vulnerabilities.
        amount: u32,
        /// Its type: the first that got through, when the blow had more than one.
        damage_type: DamageType,
        /// Each type with its share of `amount`, in the order of the roll, when more than one got
        /// through. Absent when one did.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parts: Vec<DamagePart>,
        /// The damage roll, when one was made.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_roll: Option<RollId>,
    },
    /// A creature regained Hit Points.
    Healed {
        /// Who.
        target: Handle,
        /// Hit Points regained.
        amount: u32,
        /// The healing roll, when one was made.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_roll: Option<RollId>,
    },
    /// A creature's Hit Points changed. DM and owner only.
    HitPoints {
        /// Whose.
        target: Handle,
        /// Current Hit Points.
        hp: u32,
        /// Hit Point maximum.
        hp_max: u32,
        /// Temporary Hit Points.
        temp_hp: u32,
    },
    /// A creature took the shape of a Beast, went from one to another, or is itself again
    /// (Wild Shape; CON-114). Everyone sees it.
    FormChanged {
        /// Who.
        actor: Handle,
        /// The shape it is in now; absent when it is itself again.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        form: Option<Form>,
        /// The shape it was in; absent when it was itself.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        was: Option<Form>,
        /// Why.
        reason: FormReason,
    },
    /// A condition started.
    ConditionAdded {
        /// On whom.
        target: Handle,
        /// Which.
        condition: Condition,
        /// What caused it, e.g. a spell or feature id.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<String>,
        /// The creature that laid it, when one did: the holder of a grapple, whoever frightens
        /// or charms the target (CON-71). Filled for `grappled`, `frightened` and `charmed`; the
        /// target's `condition_sources` carries the same pair until the condition ends.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<Handle>,
    },
    /// A condition ended.
    ConditionRemoved {
        /// On whom.
        target: Handle,
        /// Which.
        condition: Condition,
        /// What ended it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<String>,
    },
    /// A condition a creature tried to lay on another did not take, because the target is immune to
    /// it, by its nature or by an effect on it. DM only: an immunity is stat-block data.
    ConditionImmune {
        /// Who is as they were.
        target: Handle,
        /// The condition that did not take.
        condition: Condition,
        /// The creature that tried to lay it.
        source: Handle,
    },
    /// A caster started concentrating on a spell. Public: a caster visibly maintains a spell.
    ConcentrationStarted {
        /// The caster.
        actor: Handle,
        /// The spell's id, as in the caster's `spells` (`bless`).
        spell: String,
    },
    /// A caster's concentration ended, and with it the spell's effects. Public.
    ConcentrationEnded {
        /// The caster.
        actor: Handle,
        /// The spell's id, as in the caster's `spells` (`bless`).
        spell: String,
        /// Why it ended.
        reason: ConcentrationEndReason,
    },
    /// A lasting effect began on a creature (Bless, a Help's Advantage, Rage). For the DM,
    /// the target's owner and the source's: the table hears the spell or action, not its numbers. Public
    /// when it compels the creature (`compelled`).
    EffectStarted {
        /// On whom.
        target: Handle,
        /// The effect's id, as in `effects` on the sheet (`spell/bless`).
        effect: String,
        /// Its display name.
        name: String,
        /// The creature whose action put it there.
        source: Handle,
        /// Present when the effect compels the creature: `source` is whoever compels it
        /// (CON-124).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        compelled: Option<Compelled>,
    },
    /// A lasting effect on a creature ended: it ran out, was used, or its Concentration ended.
    /// For the DM, the target's owner and the owner of whoever laid it; public
    /// when it compelled the creature (`reason`).
    EffectEnded {
        /// On whom.
        target: Handle,
        /// The effect's id, as in `effects` on the sheet (`spell/bless`).
        effect: String,
        /// Its display name.
        name: String,
        /// The roll that used it up (a sapped creature's next attack), when one did.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        roll: Option<RollId>,
        /// Why it let go, for an effect that compelled the creature (CON-124).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<CompulsionEndReason>,
    },
    /// A creature's turn is not its own (protocol §4.22): it is compelled and has not shaken it
    /// off. What the body does follows as ordinary events. Public.
    TurnDriven {
        /// Whose turn.
        actor: Handle,
        /// Whoever laid the effect that drives it.
        by: Handle,
        /// What kind of hold it is.
        hold: CompelledKind,
        /// True when the hold takes this one turn only (Command). Left out when the creature may
        /// try again to shake it off on its next turn.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        one_turn: bool,
    },
    /// A creature used up a carried item, e.g. drank a Potion of Healing or gave it to someone.
    /// Public: it is seen at the table. Logged right after the `action` that used it.
    ItemUsed {
        /// Who used it.
        actor: Handle,
        /// The item's id, as on the sheet (`potion_of_healing`).
        item: String,
        /// Who it was used on: the actor itself when drunk.
        target: Handle,
    },
    /// A creature put an item down at its feet (protocol §4.19). Public.
    ItemDropped {
        /// Who dropped it.
        actor: Handle,
        /// The item's id, as on the sheet (`scimitar`).
        item: String,
        /// The handle it lies under on the ground.
        handle: Handle,
    },
    /// An item was laid at an anchor for the scene (protocol §4.19). Public.
    ItemPlaced {
        /// The item's id, as on the sheet (`rope`).
        item: String,
        /// The handle it lies under on the ground.
        handle: Handle,
        /// The anchor it lies at.
        at: String,
    },
    /// Something is heard or seen at a place of the scene now (protocol §4.24). Public: it says
    /// what it pretends to be, never whose it is or that it is an illusion.
    MarkLaid {
        /// The mark's handle.
        mark: Handle,
        /// What is heard or seen there.
        name: String,
        /// Whether it is heard or seen.
        mark_kind: MarkKind,
        /// Where it is, in feet.
        position_ft: PointFt,
    },
    /// Who notices a mark changed (protocol §4.24). Public.
    MarkNoticed {
        /// The mark's handle.
        mark: Handle,
        /// What is heard or seen there.
        name: String,
        /// Everyone who notices it now; empty when nobody does any more.
        noticed: Vec<Handle>,
    },
    /// A mark is gone: nothing is heard or seen there any more (protocol §4.24). Public.
    MarkGone {
        /// The handle it had.
        mark: Handle,
        /// What was heard or seen there.
        name: String,
    },
    /// A creature went through what a fallen or surrendered one carries (protocol §4.9). Public;
    /// nothing has moved yet.
    Searched {
        /// Who searched.
        actor: Handle,
        /// Whose things they are.
        from: Handle,
        /// The coins found, all 0 when there are none.
        coins: Coins,
        /// The pack items found, empty when there are none. What it wears and wields is not
        /// listed: `loot` never takes it.
        items: Vec<CarriedItem>,
    },
    /// A captive the party did not take along to the next scene: a living creature that had
    /// surrendered or was tied up (protocol §2). Public. Logged right before `scene_loaded`:
    /// the scene it stays in is the one before.
    LeftBehind {
        /// The captive.
        handle: Handle,
        /// How it was left.
        how: LeftHow,
        /// Who tied it and with what, when it is left `bound`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bound: Option<Binding>,
    },
    /// A creature picked up an item lying on the ground (protocol §4.19). Public.
    ItemPickedUp {
        /// Who picked it up.
        actor: Handle,
        /// The item's id, as on the sheet (`scimitar`).
        item: String,
        /// The handle it lay under, gone now.
        handle: Handle,
    },
    /// A creature put on an item it carried, or took it in hand (protocol §4.20). Public.
    ItemEquipped {
        /// Who wears or wields it now.
        actor: Handle,
        /// The item's id, as on the sheet (`shield`).
        item: String,
    },
    /// A creature took off an item it wore, or stowed one it wielded: it is in the pack now
    /// (protocol §4.20). Public.
    ItemUnequipped {
        /// Whose it is.
        actor: Handle,
        /// The item's id, as on the sheet (`shield`).
        item: String,
    },
    /// A creature attuned to an item at the end of a Short Rest: its magic works for it now
    /// (protocol §4.21). Its owner and the DM only: a bond is not seen.
    Attuned {
        /// Who is attuned.
        actor: Handle,
        /// The item's id, as on the sheet (`cloak_of_protection`).
        item: String,
    },
    /// A creature's attunement to an item ended (protocol §4.21). Its owner and the DM only.
    AttunementEnded {
        /// Whose attunement.
        actor: Handle,
        /// The item's id, as on the sheet.
        item: String,
        /// Why it ended.
        reason: AttunementEnd,
    },
    /// A magic item is gone for good: its last charge destroyed it, or its own use does (protocol
    /// §4.21). It has left whoever held it. Public.
    ItemDestroyed {
        /// Who held it.
        actor: Handle,
        /// The item's id, as on the sheet (`wand_of_magic_missiles`).
        item: String,
    },
    /// Coin or items changed hands: one entry of the ledger (`nat20-ledger`). Public, except a
    /// theft, which only the thief and the DM see.
    Ledger {
        /// Who gave: a creature handle, or `npc:<id>`, `wagon:<n>`, `market:<place>`, `world`.
        from: String,
        /// Who received, in the same form.
        to: String,
        /// What moved.
        what: LedgerGoods,
        /// Why it moved.
        reason: LedgerReason,
        /// The roll that decided it, for a theft.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        roll_id: Option<RollId>,
    },
    /// A theft failed: the target caught the thief, and nothing moved. Public.
    TheftNoticed {
        /// The thief.
        thief: Handle,
        /// Who caught them.
        target: Handle,
    },
    /// A creature's life state changed.
    LifeState {
        /// Whose.
        target: Handle,
        /// The new state.
        state: LifeState,
    },
    /// A creature moved: by a `move`, or on its own on the way to an option's target (a
    /// `submit` on a target out of reach, a scripted monster's approach), logged once it stopped
    /// and before the `action` it walked for (protocol §4.1). Also when a blow or a spell
    /// shoved it (`forced`), after what is said of the blow.
    Moved {
        /// Who.
        actor: Handle,
        /// From, in feet.
        from: PointFt,
        /// To, in feet.
        to: PointFt,
        /// The anchor it moved to, when it moved to one and got there.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anchor: Option<String>,
        /// The mark it moved to (protocol §4.24), when it moved to one and got there.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mark: Option<Handle>,
        /// True when it did not go by itself: a blow or a spell pushed or pulled it. Absent
        /// otherwise.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        forced: Option<bool>,
        /// True when it was drawn toward whoever moved it (an Ettercap's Reel), beside `forced`.
        /// Absent when it was driven away.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pulled: Option<bool>,
    },
    /// A check resolved. DM only: `check_id` is scenario data.
    CheckResolved {
        /// The scenario check id, for scenario checks.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        check_id: Option<String>,
        /// Who made it.
        actor: Handle,
        /// The roll.
        roll_id: RollId,
        /// Whether it succeeded.
        success: bool,
    },
    /// A scene flag was set for the first time this session. DM only.
    FlagSet {
        /// The flag.
        flag: String,
    },
    /// A scenario hazard was set off; its saving throw follows. DM only: players see the save
    /// and any damage.
    HazardTriggered {
        /// Hazard id from the scene.
        hazard_id: String,
        /// The creature that set it off and makes the save.
        actor: Handle,
    },
    /// A rest finished, after any Hit Point Dice it spent; resources have recharged. Public.
    Rest {
        /// Who rested.
        participants: Vec<Handle>,
        /// Which rest.
        rest: RestKind,
    },
    /// Creatures were placed by a spawn: on `spawn`, or by the engine when a flag spawn's fight
    /// starts or a round spawn's round comes. In a running fight their `initiative` rolls follow.
    /// DM only, because the spawn id is scenario data; players see the creatures in
    /// their state.
    Spawned {
        /// Spawn id from the scene.
        spawn_id: String,
        /// The creatures placed.
        handles: Vec<Handle>,
    },
    /// The DM placed a creature the scene file doesn't list (`place_creature`). DM only, like
    /// `spawned`; players see the creature in their state. In a running fight its `initiative`
    /// roll follows.
    CreaturePlaced {
        /// The new creature.
        handle: Handle,
        /// Its stat block id.
        monster: String,
    },
    /// The caravan travelled one leg (`travel`). Public. On arrival `place_discovered` may
    /// follow, then `scene_loaded` for the scene the leg ended in.
    Traveled {
        /// The leg.
        leg: LegView,
    },
    /// A road card was drawn after a leg or a night in camp (protocol §4.13). Public: the text
    /// and choices only; the card id and the draw roll are DM-only. The card's own words are
    /// `card_text`: a field named `text` here would clash with the event's own `text`, which the
    /// variant is flattened into.
    CardDrawn {
        /// Who decides it.
        target: CardTarget,
        /// What the players read: the card's own words.
        card_text: String,
        /// The choices.
        choices: Vec<CardChoiceView>,
    },
    /// A Hired Blade's advice on a caravan card or vote on a Blade card. Public.
    CardAdvice {
        /// Who spoke.
        actor: Handle,
        /// The choice id.
        choice: String,
    },
    /// The card on the table was decided; its effects follow in the log. Public.
    CardResolved {
        /// The choice id.
        choice: String,
        /// How it was decided.
        decided: CardDecided,
    },
    /// A road card added or took goods from the caravan. Public.
    CargoChanged {
        /// The good id.
        good: String,
        /// Units gained (positive) or lost (negative).
        change: i32,
    },
    /// A character gained Experience Points for a fight its side did not lose (SRD 5.2.1: the XP
    /// of the defeated foes, split evenly; a foe that got away pays half, protocol §4.14). Owner
    /// and DM only.
    XpAwarded {
        /// The character.
        actor: Handle,
        /// Experience Points gained.
        xp: u32,
        /// Experience Points now.
        total: u32,
        /// It has the points for its next level.
        can_level_up: bool,
        /// `story` when a scene's ending gave it (API-79); absent for a won fight's share.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<XpReason>,
        /// The foes that paid only half their worth in this fight: they left it, or stood at its
        /// end. Empty, and left out, when none did.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        half_for: Vec<Handle>,
        /// The foes that paid the rest of their worth in this fight, having paid half in an
        /// earlier one. Empty, and left out, when none did.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        rest_for: Vec<Handle>,
    },
    /// A character reached a new level (`level_up`). Public.
    LeveledUp {
        /// The character.
        actor: Handle,
        /// The level it reached.
        level: u8,
    },
    /// A character changed the spells they have ready after a night (`prepare_spells`). Owner and
    /// DM: what a companion has ready is on that companion's own sheet only.
    SpellsPrepared {
        /// The character.
        actor: Handle,
    },
    /// A road card cost the party time: the clock moved on and the day's travel shrank.
    /// Public.
    TimeLost {
        /// Minutes lost.
        minutes: u32,
    },
    /// Time passed out of combat, at the DM's call (`pass_time`, API-50) or in the hour of a
    /// Short Rest (`short_rest`): the clock moved on and the day's travel shrank, as a road
    /// card's lost time does. Public.
    TimePassed {
        /// Minutes passed.
        minutes: u32,
        /// The world's time after it.
        clock: ClockView,
    },
    /// The DM ended the scene on one of its written endings (API-79), before its deed and its
    /// story XP. DM only.
    SceneEnded {
        /// The ending id.
        ending: String,
    },
    /// The world remembered a deed (Milestone 11, API-52): a road card's choice wrote it, or a
    /// card fight's named NPC died. DM only: deeds never reach a player view, prompt or line
    /// (Rule 3); the players remember what they did through the story.
    DeedRemembered {
        /// The deed id, in snake_case, as the deck names it (`killed_<npc>` for a death).
        deed: String,
        /// Who did it: the seats whose word made the choice, the handles that rolled the check it
        /// sits under, or the creature that dealt the last blow; empty when nobody spoke.
        by: Vec<Handle>,
        /// The day it was done.
        day: u32,
        /// The contract it was done in: 1 for a party's first.
        contract: u32,
    },
    /// A draw offered two or three road cards for the DM's pick (API-53), after their draw
    /// rolls. DM only: the players never learn which cards were passed over.
    CardsOffered {
        /// The cards, in roll order: the first is the one the engine takes when the DM does
        /// not pick.
        cards: Vec<OfferedCard>,
        /// The draw roll behind each card, in the same order.
        rolls: Vec<RollId>,
    },
    /// A new contract took up the world the last one left (API-51, ENG-37), right after
    /// `start_campaign`'s own lines: the party traveled from where the last contract ended to
    /// this one's start. The DM tells the trip in one line. Public.
    TripToStart {
        /// Where the party set out from: the place it was in when the last contract ended,
        /// or, when it ended out on a road, the end of that road nearer this contract's start.
        from: String,
        /// The days the trip took at a normal pace: 0 when the party was already there.
        days: u32,
    },
    /// A Hired Blade walks ahead of the caravan as the scout (API-54), from now until another
    /// takes the role. Public.
    ScoutAhead {
        /// The scout.
        actor: Handle,
    },
    /// The scout looked ahead before a road card was shown (API-54): after the scout's check
    /// roll, right before `card_drawn`. On a success the card offers its forewarned choice.
    /// Public, like the roll.
    ScoutLooked {
        /// The scout.
        actor: Handle,
        /// The check roll.
        roll: RollId,
        /// The check succeeded: the party meets the card forewarned.
        saw: bool,
    },
    /// The DM's narration named people of the roster (API-58; `mention`). DM only. `placed`
    /// lists those it put in the scene, each at their anchor or the scene's first.
    NpcNamed {
        /// The roster ids named, as sent.
        npcs: Vec<String>,
        /// The creatures placed in the scene by this mention; empty, and left out, when none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        placed: Vec<Handle>,
    },
    /// How the next card came to the table (API-53), right before its `card_drawn`. DM only.
    /// Not logged for a zone's only card, whose draw roll alone shows it.
    CardPicked {
        /// The card id.
        card: String,
        /// How it came.
        came: CardCame,
        /// The pick's one-line reason; absent for a soon card.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    /// A seat's own move went on the card on the table (API-56; protocol §4.13): the DM turned
    /// the seat's words into a check. Public: the words were said aloud, and the skill says
    /// what the seats vote for. `own_move_set` comes with it, DM only.
    CardOwnMove {
        /// The seat whose words they are.
        actor: Handle,
        /// The words, as said: `words`, since the event's own `text` is its line.
        words: String,
        /// The check's skill.
        skill: Skill,
    },
    /// The own move's mapping (API-56), right after `card_own_move`: the run record's copy of
    /// what the DM view loses once the card is decided. DM only.
    OwnMoveSet {
        /// The card id.
        card: String,
        /// The seat whose words they are.
        actor: Handle,
        /// The check's ability.
        ability: Ability,
        /// The check's skill.
        skill: Skill,
        /// The check's DC, from the ladder.
        dc: u8,
        /// The choice id a success brings.
        success: String,
        /// The choice id a failure brings; absent when none was named (decision 0079).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        failure: Option<String>,
    },
    /// The card was decided on its own move and the proposer's check is rolled (API-56):
    /// after `card_resolved` and the roll, before the named choice's effects. For a move
    /// with no failure (decision 0079) the roll comes first: on a success `card_resolved`
    /// and then this event; on a fall this event with `choice: null`, the deed, and the card
    /// back on the table. DM only: which choice the roll brought is the DM's; players see
    /// its effects and the narration.
    OwnMoveRan {
        /// The card id.
        card: String,
        /// The choice id whose effects run; null when the move named no failure and fell,
        /// and no choice runs.
        choice: Option<String>,
        /// The proposer's check roll; null when the proposer was down, or, for a move with
        /// no failure, when the engine could not make the roll.
        roll: Option<RollId>,
    },
    /// The card that goes on the table, as the DM sees it (AGT-91), right before its
    /// `card_drawn`, after any `card_picked` and `scout_looked`: logged for every card, so a
    /// run's record names each card, when it came and what it paid off. DM only.
    CardShown {
        /// The card id.
        card: String,
        /// The deck zone it came from: a road zone or a place id.
        zone: String,
        /// When it was drawn: after a leg, after a night, or on arrival.
        when: CardWhen,
        /// The deeds it reads, as in `OfferedCard.reads`: a card that reads one pays off
        /// what the party did. Empty, and left out, when it reads none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        reads: Vec<DeedDm>,
        /// The forewarned choice the scout's look opened (API-54), by choice id; absent when
        /// the scout did not see it, or the card has none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        forewarned: Option<String>,
    },
    /// The caravan reached the escort contract's destination and the Blades' pay was settled
    /// (API-47), after its `wage` ledger entries. Public.
    EscortSettled {
        /// The destination, a place id.
        destination: String,
        /// Whose purse the pay came out of (ENG-49): the owner's, or the purse the Blades
        /// carried in for a dead owner, or none, the Blades having shared it out. Absent in a
        /// log written before 1.0.0-dev.79, where it is the owner's.
        #[serde(default)]
        purse: ArrivalPurse,
    },
    /// A night passed (`rest_night`), after its `ledger`, saving throw and `rest` entries.
    /// Public.
    Night {
        /// The night.
        night: NightView,
    },
    /// The party found a place it did not know: it is in every player's `world.places` from
    /// now on. Public.
    PlaceDiscovered {
        /// The place id.
        place: String,
        /// Its name.
        name: String,
    },
}

/// Which rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RestKind {
    /// A Short Rest.
    Short,
    /// A Long Rest.
    Long,
}

/// A roll, in one of two views, tagged by `view`. `full` goes to the DM only. Every player, the
/// roller's own included, gets `player`, which has no modifiers, target number or DC source;
/// a player reads their own modifiers from their sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "view", rename_all = "snake_case")]
pub enum RollView {
    /// Everything the engine knows about the roll. The audit runs on this view.
    Full {
        /// Session-unique roll id.
        id: RollId,
        /// What kind of roll.
        kind: RollKind,
        /// Short label, e.g. "Longsword attack vs goblin_1".
        label: String,
        /// Who rolled.
        roller: Handle,
        /// The roll's target, if any.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<Handle>,
        /// The dice.
        dice: Vec<DiceRolled>,
        /// Modifiers added to the dice.
        modifiers: Vec<Modifier>,
        /// Dice plus modifiers.
        total: i32,
        /// The number the total was compared with: always present for `attack` (AC),
        /// `saving_throw`, `death_save`, `ability_check` and `skill_check` (DC); absent for
        /// `initiative`, `damage` and `healing`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        against: Option<Against>,
        /// The result.
        outcome: RollOutcome,
        /// Advantage state of the d20.
        advantage: AdvantageState,
        /// Where the DC came from: present on every check and save.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dc_source: Option<DcSource>,
        /// The rules reasons behind `advantage`, as the engine tracked them, e.g. a condition or
        /// a feature. Empty when the roll is normal.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        advantage_sources: Vec<String>,
    },
    /// What another player sees: the dice, the total and the result.
    Player {
        /// Session-unique roll id.
        id: RollId,
        /// What kind of roll.
        kind: RollKind,
        /// Short label, e.g. "Longsword attack vs goblin_1".
        label: String,
        /// Who rolled.
        roller: Handle,
        /// The roll's target, if any.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<Handle>,
        /// The dice.
        dice: Vec<DiceRolled>,
        /// Dice plus modifiers.
        total: i32,
        /// The result.
        outcome: RollOutcome,
        /// Advantage state of the d20.
        advantage: AdvantageState,
    },
}

/// One type of damage in a blow that dealt several.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DamagePart {
    /// The type.
    pub damage_type: DamageType,
    /// How much of it was taken, after resistances and vulnerabilities.
    pub amount: u32,
}

/// What kind of roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RollKind {
    /// An attack roll.
    Attack,
    /// A saving throw.
    SavingThrow,
    /// An ability check without a skill.
    AbilityCheck,
    /// An ability check with a skill.
    SkillCheck,
    /// Initiative.
    Initiative,
    /// Damage.
    Damage,
    /// Healing.
    Healing,
    /// A death saving throw.
    DeathSave,
    /// A roll on a world table, such as a road card draw. Its roller is `world`.
    Table,
    /// The dice an item rolls at dawn for the charges it regains (SRD 5.2.1, Charges). Its roller
    /// is `world`. DM only; the owner reads the charges on the sheet.
    ItemRecharge,
    /// The d20 rolled when an item's last charge is spent, where the item says it may be destroyed
    /// (SRD 5.2.1, Charges): a `failure` destroys it. Public.
    LastCharge,
    /// The d6s rolled for a creature's images when an attack roll hits it (SRD 5.2.1, Mirror
    /// Image), one for each image. `success`: a 3 or higher sent the hit into an image, which is
    /// destroyed. `failure`: none did, and the hit stands. Public.
    MirrorImage,
    /// The dice that take damage off (SRD 5.2.1: Resistance's 1d4, Deflect Attacks, Cutting Words,
    /// the Gloves of Missile Snaring), between the damage's own roll and the `damage_taken`. Its
    /// `total` is what the dice allowed; less comes off when there was less damage. Public.
    DamageReduction,
    /// The d6 a monster rolls at the start of its turn for a spent Recharge X–Y action (SRD
    /// 5.2.1, Parts of a Stat Block). DM only: whether an ability is back is stat-block data.
    Recharge,
}

/// Why an attunement ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AttunementEnd {
    /// The creature chose to end it, at a Short Rest.
    Choice,
    /// A rest ended and the creature no longer had the item.
    NotCarried,
    /// The creature died.
    Death,
}

/// One group of dice in a roll.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DiceRolled {
    /// What the dice are for, e.g. `d20` or `longsword`.
    pub source: String,
    /// Dice notation, e.g. `1d20` or `2d6`.
    pub dice: String,
    /// Every die's face, including dropped ones.
    pub results: Vec<u32>,
    /// The sum the roll kept, after Advantage or Disadvantage.
    pub kept: i32,
}

/// One modifier added to a roll.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Modifier {
    /// What it comes from, e.g. "Strength" or "Proficiency".
    pub source: String,
    /// Its value.
    pub value: i32,
}

/// The number a roll was compared with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Against {
    /// Armor Class or Difficulty Class.
    pub kind: AgainstKind,
    /// The number.
    pub value: i32,
}

/// Armor Class or Difficulty Class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum AgainstKind {
    /// Armor Class.
    #[serde(rename = "AC")]
    Ac,
    /// Difficulty Class.
    #[serde(rename = "DC")]
    Dc,
}

/// A roll's result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RollOutcome {
    /// An attack hit.
    Hit,
    /// An attack hit with a natural 20.
    CriticalHit,
    /// An attack missed.
    Miss,
    /// A check or save succeeded.
    Success,
    /// A check or save failed.
    Failure,
    /// A roll with nothing to compare, such as damage or initiative.
    Value,
}

/// What one ledger entry moves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LedgerGoods {
    /// Coins, as their worth in copper pieces.
    Coins {
        /// Worth in copper pieces.
        copper: u32,
    },
    /// Some of one item.
    Item {
        /// The item's id, as on the sheet.
        item: String,
        /// How many.
        quantity: u32,
    },
}

/// Whose purse paid the Blades at the destination (ENG-49, protocol §4.17).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ArrivalPurse {
    /// The caravan's owner paid them, alive.
    #[default]
    Owner,
    /// The owner is dead, and the Blades carried the purse in: they were paid from it.
    Carried,
    /// The owner is dead, and the Blades shared the purse out on the road: nothing was paid.
    Shared,
}

/// Why something moved in the ledger. A closed set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LedgerReason {
    /// Handed over, bought or sold.
    Trade,
    /// A Hired Blade's pay.
    Wage,
    /// Taken from a fallen or surrendered creature.
    Loot,
    /// A toll.
    Toll,
    /// An inn's fee.
    Inn,
    /// A theft that worked.
    Theft,
    /// A reward.
    Reward,
}

/// Where a DC came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DcSource {
    /// The scenario file.
    Scenario,
    /// The SRD DC ladder, picked by the DM.
    Ladder,
    /// A stat block.
    StatBlock,
    /// A rule of the game: the DC 10 of a death save, or of the Medicine check of a Help that
    /// stabilizes; a Concentration save's DC (10 or half the damage taken).
    Rule,
    /// The caster's spell save DC (8 + spellcasting ability modifier + Proficiency Bonus): a
    /// spell's save, or a class feature that uses it, such as Divine Spark.
    SpellSaveDc,
    /// The target's passive score, as core computes it: passive Perception against a theft.
    Passive,
}

/// Why an effect that compelled a creature ended (decision 0157; protocol §4.22).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompulsionEndReason {
    /// The creature resisted: its save succeeded.
    Resisted,
    /// The creature dropped to 0 Hit Points.
    ZeroHitPoints,
    /// The fight ended.
    FightOver,
    /// Whoever was in the body is dead or gone.
    SourceGone,
    /// Whoever compelled it, or a friend of theirs, hurt it (Suggestion).
    HurtBySource,
    /// It did what it was told to (`release`).
    Completed,
    /// It was let go: whoever compelled it left (`release`), or nobody else of the party stands.
    Released,
    /// Its time, or its caster's Concentration, ran out.
    RanOut,
}

/// Why a creature's shape changed (SRD 5.2.1, Druid, Wild Shape).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FormReason {
    /// It took a Beast's shape.
    Taken,
    /// It chose to be itself again.
    Left,
    /// The shape's hours ran out.
    Expired,
    /// It is Incapacitated or dead, so the shape fell away.
    Dropped,
}

/// Why concentration ended (SRD 5.2.1, Concentration).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConcentrationEndReason {
    /// The caster started concentrating on another spell.
    Replaced,
    /// The caster failed the Constitution save after taking damage.
    FailedSave,
    /// The caster was incapacitated or died.
    Incapacitated,
    /// The spell's duration ran out.
    Expired,
    /// Anything else, such as the caster ending it.
    Ended,
}

/// Why Experience Points were given (API-79).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum XpReason {
    /// A scene's written ending.
    Story,
}
