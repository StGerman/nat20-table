//! The request and response envelope, every command and the typed result of each.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    Ability, ApiError, Awaiting, CameTo, Carries, Coins, EndRule, Event, Handle, LeftScene,
    LegView, LevelUpChoice, Lodging, MarkKind, NightView, OptionId, Pace, Placement, PointFt,
    PromptId, Resume, RollId, Roster, Sheet, Side, Site, Skill, State, SurrenderCondition,
    TimeSpan, V1, Viewer,
    state::{ActionOption, Driven, TurnBudget, UnavailableOption},
};

/// One request line sent to the engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Request {
    /// Protocol major version.
    pub v: V1,
    /// Client-unique request id. A repeated id returns the stored response and does not execute again.
    pub id: String,
    /// Who the response is for: `dm` or a creature handle. Selects the projection of every state,
    /// sheet and event in the response (`contract/protocol.md` §5). A player agent's tools bind it
    /// to that agent's own handle.
    pub viewer: Viewer,
    /// The command and its fields, tagged by `cmd`.
    #[serde(flatten)]
    pub command: Command,
}

/// Every command the engine accepts, tagged by `cmd`.
///
/// Variants are unit or struct variants, never newtype variants (CLAUDE.md Rule 1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Command {
    /// Handshake: protocol name, versions and the schema hash. Clients refuse to start on a hash mismatch.
    Hello,
    /// Starts a session: an empty log and no scene. Replaces any running session.
    NewSession {
        /// Dice seed. The same seed and the same request stream give an identical log. When
        /// omitted, the engine picks one and logs it in `session_started`; replaying with that
        /// seed reproduces the session. Every value, 0 included, is a real seed.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        seed: Option<u32>,
        /// The party saved by an earlier session's `save_roster` (protocol §4.15). Each scene
        /// pregen creature whose handle is in it is rebuilt as saved, after a Long Rest; a
        /// campaign on the same map takes up its world.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        roster: Option<Roster>,
        /// The place in a world where a pack with no campaign is played (ENG-44, decision 0075):
        /// its scene deeds are written into that world's memory, which `save_roster` saves and a
        /// later campaign on the same map takes up (protocol §4.15). A roster whose world is on
        /// this map with a contract under way is refused with `bad_roster`. DM-side setup; no
        /// view carries it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        site: Option<Site>,
        /// This session goes on with one that was left in the middle, whose `roster` this is
        /// (CON-149, protocol §4.15): its flags stand, and at a `site` the visit is the same one.
        /// DM-side setup; no view carries it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        resume: Option<Resume>,
    },
    /// Loads a scene from the scenario and enters explore mode, in the session's one engine.
    /// Creatures in `party` carry over; every other creature of the previous scene leaves.
    /// Refused with `wrong_mode` while a fight is running.
    LoadScene {
        /// Scene id from the scenario file.
        scene_id: String,
        /// Creatures carried in from the previous scene, with their HP, resources and conditions,
        /// placed at the scene's `party_start` anchors in order. The last anchor takes any extra,
        /// and no two creatures stand in one space: one whose anchor is taken stands in the first
        /// free space beside it, two abreast and 5 feet apart.
        /// Empty for a scene that places its own creatures; required by a scene that places none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        party: Vec<Handle>,
        /// Who sits in the scene's own party seats (CON-92, own-hero design §6.2): each entry
        /// builds the party creature the scene places as `handle` from `pregen` instead of the
        /// scene file's pregen, at the same place. A made hero takes the seat of the companion
        /// who shares its trade. Each handle once, a party creature of the scene file with a
        /// pregen; else `bad_request`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        cast: Vec<CastSeat>,
        /// Party creatures that enter at this scene from a build the scene file does not name
        /// (API-120, prologue party design §5): each entry adds the party creature `handle`,
        /// decided by the client, built from `pregen` and from the session roster's entry of
        /// that handle if there is one. They stand at the scene's `party_start` anchors after
        /// those carried in `party`, in order, the last anchor taking any extra and one whose
        /// anchor is taken standing in the first free space beside it. For `dm` only,
        /// and only in a session with no campaign: a caravan's party is the one
        /// `start_campaign` named. A handle that cannot be a creature's, carried in, defined by
        /// the scene or its spawns, or listed twice is `bad_request`, and so is a scene with no
        /// `party_start`; an unknown build is `bad_scene`. A scene that places no creature of
        /// its own loads with `join` alone.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        join: Vec<CastSeat>,
        /// Captives the party lets go before it leaves, for `dm` only: each a living creature of
        /// the current scene that surrendered or is tied up, and is not in `party`; else
        /// `bad_request`. Every other such creature stays behind as it is. Each gets its
        /// `left_behind` event (API-118).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        released: Vec<Handle>,
    },
    /// The current state, projected for the request's `viewer`.
    GetState,
    /// A creature's full sheet. Only its owner and `dm` may ask; anyone else gets `not_visible`.
    /// Read-only: it rolls nothing and logs no event.
    GetSheet {
        /// Whose sheet.
        actor: Handle,
    },
    /// The options the actor can take at the pending action prompt. Only its owner and `dm` may
    /// ask; anyone else gets `not_visible`. Returns `not_your_turn` when the engine is waiting on
    /// someone else.
    LegalActions {
        /// The creature whose options are listed. In explore mode any creature of the scene:
        /// the options it could take on a turn of its own, as if that turn began now.
        actor: Handle,
    },
    /// Takes one option at the pending action prompt, or, in explore mode, as a turn of the
    /// actor's own.
    Submit {
        /// The acting creature; in combat it must be `awaiting.actor`.
        actor: Handle,
        /// In combat, the pending prompt's id: required, and an old id is rejected with
        /// `stale_prompt` and changes nothing. In explore mode leave it out; a submit that carries
        /// one there is a late combat decision and answers `wrong_mode`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prompt_id: Option<PromptId>,
        /// One of the option ids `legal_actions` returned for this prompt.
        option_id: OptionId,
        /// Targets, for options whose `targeting` is `single` or `multiple`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        targets: Vec<Handle>,
        /// Target point, for options whose `targeting` is `point`. For an `area` option it means
        /// the same as `aim: {kind: point}`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        point: Option<PointFt>,
        /// Where an `area` option is aimed. Required for one; an aim that catches no creature is
        /// rejected with `area_empty` and spends nothing.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        aim: Option<Aim>,
        /// One of the option's `variants`, when it has any (e.g. a spell's casting level).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        variant: Option<String>,
        /// The course a Suggestion tells its target to follow, for an option with `takes_words`:
        /// at most 25 words (`bad_request` over that, or for an option that takes none). Shown to
        /// everyone in the effect's `compelled.words`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        words: Option<String>,
        /// The attack means to leave its target alive (API-119, SRD 5.2.1, Knocking Out a
        /// Creature): a blow that would bring it to 0 Hit Points leaves it at 1 and
        /// `knocked_out` instead. Only a melee attack can: any other damage is `rejected` with
        /// `cannot_spare` and spends nothing.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        spare: bool,
    },
    /// Answers the pending reaction prompt.
    React {
        /// The reacting creature; must be `awaiting.actor`.
        actor: Handle,
        /// The pending prompt's id.
        prompt_id: PromptId,
        /// The `choice` of one of the prompt's options, or absent to decline.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        choice: Option<u32>,
        /// Everybody the actor means to leave alive (see `submit.spare`): the reaction holds back
        /// when the creature it strikes is among them, and means to kill when it is not. A
        /// reaction that harms one of them and is no melee attack is `rejected` with
        /// `cannot_spare` and spends nothing. Absent, the actor's last word on that creature
        /// stands.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spare: Option<Vec<Handle>>,
    },
    /// Ends the actor's turn.
    EndTurn {
        /// The acting creature; must be `awaiting.actor`.
        actor: Handle,
        /// The pending prompt's id.
        prompt_id: PromptId,
    },
    /// Lets go of a creature an effect holds from turn to turn, for an ending the engine can't see
    /// (protocol §4.22). The DM's command.
    Release {
        /// The compelled creature.
        actor: Handle,
        /// Why it is let go.
        why: ReleaseWhy,
    },
    /// Moves a creature along a route on the map. In explore mode the walk costs no movement
    /// and provokes nobody. In combat it is a decision at the actor's action prompt: the whole
    /// route must fit in the movement left, unless `partial` is set, and an opportunity attack
    /// pauses the creature where it provoked one; it walks on once the reaction is resolved
    /// (protocol §4.1). No route answers `rejected` with `no_path`.
    Move {
        /// The creature that moves.
        actor: Handle,
        /// Where to.
        to: MoveTarget,
        /// The pending prompt's id. Required in combat, ignored in explore mode.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prompt_id: Option<PromptId>,
        /// Walk as far as movement allows: a route longer than the movement left is walked to
        /// the last free spot the movement reaches, and the result's `reached` says it stopped
        /// short. Without it (the default) such a move is refused with `insufficient_resource`
        /// and changes nothing; so is a partial move that can't get anywhere. Ignored in explore
        /// mode, where there is no movement to run out of.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        partial: bool,
    },
    /// Asks the engine to roll an ability check or saving throw. The engine rolls and decides
    /// success, and applies the scenario check's consequences. Each scenario check is rolled at
    /// most once per scene, by anyone; a second request answers `rejected` with
    /// `already_attempted`. In a fight an ability check takes the actor's action on its own turn
    /// (protocol §4.3). Advantage comes only from what the engine knows: the caller may name a
    /// fact in `because`, and the engine checks it.
    RequestCheck {
        /// The creature that makes the check.
        actor: Handle,
        /// Which check.
        check: CheckSpec,
        /// The fact that gives this check Advantage. One that does not hold is `rejected` with
        /// `condition_not_met`, and nothing is rolled.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        because: Option<CheckReason>,
    },
    /// A Short Rest, in explore mode only (rolling Initiative interrupts a rest, so combat
    /// answers `wrong_mode`). Every participant needs at least 1 Hit Point (`rejected` with
    /// `condition_prevents` otherwise). Each one spends the Hit Point Dice `hit_dice` gives it,
    /// then short-rest resources recharge. A refused rest changes nothing.
    ///
    /// The hour it takes passes for every creature in the scene before the dice are spent, so an
    /// effect that runs out in it has ended. With a campaign running the world clock moves on too
    /// (`time_passed`); a rest is then `rejected` while a road card waits (`card_pending`) and
    /// when its hour would reach midnight (`night_falls`).
    ShortRest {
        /// The creatures that rest, each listed once.
        participants: Vec<Handle>,
        /// Hit Point Dice to spend per participant, declared up front. A participant not listed
        /// spends none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        hit_dice: Vec<HitDiceSpend>,
    },
    /// Starts one of the scene's encounters: rolls initiative for its participants and enters
    /// combat mode. Participants, surprise, surrender and end reasons come from the scene file,
    /// never from the caller (decision D4). When the encounter's surprise flag is set, the
    /// surprised side rolls initiative with Disadvantage.
    StartCombat {
        /// Encounter id from the scene file.
        encounter_id: String,
        /// The foes were alerted, for `dm` only: the encounter's own `surprise` is not applied
        /// and nobody rolls Initiative with Disadvantage for it (API-118).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        alerted: bool,
    },
    /// Ends the running fight early, only for a reason its encounter allows: `surrender` while
    /// its surrender condition holds, `scenario` or `fled` when it lists that end reason, `truce`
    /// in any fight once a whole round has passed with no blow struck, or at once with `why`. A
    /// fight that ends by itself (nobody of a side is left in it) needs no `end_combat`: the scene
    /// is already back in explore mode.
    EndCombat {
        /// Why combat ends.
        reason: EndCombatReason,
        /// With `truce`, what the two sides agreed on (API-131): the fight then ends at once,
        /// with no quiet round before it. `bad_request` with any other reason.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        why: Option<StandDownWhy>,
    },
    /// Takes some of the foes out of the running fight while the rest fight on, for `dm` only
    /// (API-131; protocol §4.4): they give up, or run on their next turn. The engine's log keeps
    /// `why` with the request; no player's view has it.
    StandDown {
        /// Who: hostile creatures of the fight, on their feet, each once.
        handles: Vec<Handle>,
        /// What they do.
        how: StandDown,
        /// What moved them.
        why: StandDownWhy,
    },
    /// Places the creatures of a spawn the scene declares `when: dm`, each at its own placement.
    /// A spawn is placed at most once per scene (`rejected` / `already_spawned`); one the engine
    /// places on its own trigger answers `rejected` / `automatic`. During a fight the creatures
    /// join it: each rolls initiative and acts at its place in the order, this round if its
    /// count has not come up yet, otherwise from the next. A pending prompt keeps its id. After a
    /// fight they join a later one only if its encounter lists them.
    Spawn {
        /// Spawn id from the scene file.
        spawn_id: String,
    },
    /// The Help action in explore mode; in combat Help is one of the `legal_actions` options.
    /// The helper must be conscious and within 5 feet of the other creature (`rejected` /
    /// `out_of_range` otherwise; `move` there first). The `action` event, the Medicine roll of a
    /// stabilize and any `life_state` change are in `events`. Combat answers `wrong_mode`.
    Help {
        /// The helper.
        actor: Handle,
        /// What kind of help, and for whom.
        help: HelpSpec,
    },
    /// Log entries after `since`, projected for the request's `viewer`.
    Events {
        /// The `seq` to read after; `0` reads from the start.
        since: u64,
    },
    /// Hands coin or one carried item to a creature within 5 feet, in explore mode (protocol
    /// §4.9). The giver pays coin with change, as core makes it; the receiver gets the coins
    /// named. Logs one public `ledger` entry with reason `trade`.
    Give {
        /// The giver.
        actor: Handle,
        /// The receiver.
        to: Handle,
        /// What is handed over.
        what: Goods,
    },
    /// Tries to take coin or one carried item from a creature within 5 feet without being seen,
    /// in explore mode (protocol §4.9). The engine rolls the thief's Dexterity (Sleight of Hand)
    /// against the target's passive Perception. On a success the goods move, with a `ledger`
    /// entry (reason `theft`) only the thief and the DM see; on a failure nothing moves and the
    /// public `theft_noticed` says the target caught the thief.
    Steal {
        /// The thief.
        actor: Handle,
        /// Whom it steals from.
        target: Handle,
        /// What it tries to take.
        what: Goods,
    },
    /// Goes through what a fallen or surrendered creature within 5 feet carries, in explore mode
    /// (protocol §4.9). Nothing moves: the public `searched` names its coins and pack items, and
    /// nothing found is an answer too. The DM's command. A caravan's owner is refused
    /// (`invalid_target`): what becomes of that purse is a road card's to ask.
    Search {
        /// Who searches.
        actor: Handle,
        /// The fallen or surrendered creature.
        from: Handle,
    },
    /// Takes what a fallen or surrendered creature within 5 feet carries, in explore mode
    /// (protocol §4.9): its coins and items, one public `ledger` entry each, reason `loot`.
    Loot {
        /// Who takes.
        actor: Handle,
        /// The fallen or surrendered creature.
        from: Handle,
        /// The coins or the one item taken; everything it carries when left out.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        what: Option<Goods>,
    },
    /// Puts one item a creature carries or wields down at its feet, where it lies as an item on
    /// the ground with a new handle (protocol §4.19). Dropping takes no action, in a fight or out
    /// of one. Logs a public `item_dropped`.
    Drop {
        /// Who drops it.
        actor: Handle,
        /// The item's id, as on the sheet (`scimitar`): a carried one, or else a wielded or worn
        /// one.
        item: String,
    },
    /// Puts on or takes in hand one item a creature carries (protocol §4.20). The engine picks the
    /// slot; what the item displaces goes to the pack. Out of a fight it costs nothing. In a fight,
    /// on the creature's own turn, a Shield put on or taken off costs its Action, anything else its
    /// one free object interaction, and armor is refused (`wrong_mode`). One weapon may go with an
    /// attack of the Attack action instead: one already made this turn, or one still to come, which
    /// then has the Action. The DM's command, and in a fight the creature's own too. Logs a public
    /// `item_unequipped` for each thing displaced, then a public `item_equipped`.
    Equip {
        /// Who puts it on or takes it in hand.
        actor: Handle,
        /// The item's id, as on the sheet (`shield`): a carried one.
        item: String,
    },
    /// Takes off or stows one item a creature wears or wields: it goes to the pack (protocol
    /// §4.20), at the cost `equip` has. Sent by whoever may send `equip`. Logs a public
    /// `item_unequipped`.
    Unequip {
        /// Who takes it off or stows it.
        actor: Handle,
        /// The item's id, as on the sheet (`shield`): a worn or wielded one.
        item: String,
    },
    /// Records that a creature means to attune to a magic item it carries or wears, or to end its
    /// attunement to one, at the end of its next Short Rest (SRD 5.2.1, Attunement; protocol
    /// §4.21). One item per creature per rest: a second wish replaces the first. Out of a fight
    /// only (`wrong_mode`). The DM's command. Logs nothing; the sheet's `attunement` shows it, and
    /// the rest logs `attuned` or `attunement_ended`.
    Attune {
        /// Who attunes.
        actor: Handle,
        /// The item's id, as on the sheet (`cloak_of_protection`).
        item: String,
        /// True to end the attunement instead.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        end: bool,
    },
    /// Lays one item from the registry at one of the scene's anchors, for the scene the story
    /// sets (protocol §4.19): the rope coiled on a post. The DM's command. Logs a public
    /// `item_placed`.
    PlaceItem {
        /// The item's registry id without the namespace (`rope`).
        item: String,
        /// A new handle for it, unique in the scene's creatures and items: a plain name.
        handle: Handle,
        /// The anchor it lies at.
        at: String,
    },
    /// Gives a told illusion its place in the scene (protocol §4.24, decision 0171): a mark at an
    /// anchor or a creature, or some feet from it toward another. The caster must carry the
    /// spell's lasting effect, which holds one mark, and the mark must lie within the spell's
    /// range of the caster (`out_of_range` otherwise). The DM's command. Logs a public
    /// `mark_laid`. The mark goes with the effect and with the scene.
    LayMark {
        /// Whose spell it is.
        by: Handle,
        /// The effect that holds it, as in the caster's `effects` (`spell/minor_illusion`).
        effect: String,
        /// A new handle for it, unique in the scene's creatures, items and marks: a plain name.
        handle: Handle,
        /// What is heard or seen there, as everyone reads it ("a hare's squeal"); never that it
        /// is an illusion.
        name: String,
        /// Whether it is heard or seen.
        kind: MarkKind,
        /// The anchor or the creature it is laid at.
        near: String,
        /// The anchor or the creature it lies toward, seen from `near`; with `ft`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        toward: Option<String>,
        /// How many feet from `near` it lies, at most as far as `toward`; with `toward`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ft: Option<f32>,
    },
    /// Says who notices a mark now (protocol §4.24): the whole list each time, and an empty one
    /// clears it. Out of a fight only (`wrong_mode`). The DM's command. Rolls nothing. Logs a
    /// public `mark_noticed` when the list changed.
    NoticeMark {
        /// The mark, by its handle.
        mark: Handle,
        /// Every creature that notices it, by handle; each conscious and in the scene.
        noticed: Vec<Handle>,
    },
    /// Picks up an item lying within 5 feet into the actor's pack, out of a fight (protocol
    /// §4.19); in a fight the actor's `pick_up` option does it. Logs a public `item_picked_up`.
    PickUp {
        /// Who picks it up.
        actor: Handle,
        /// The item on the ground, by its handle.
        item: Handle,
    },
    /// Every creature the SRD's stat blocks hold, for `place_creature` (API-132; protocol §4.10).
    /// The DM's command. It is the same for the whole session, rolls nothing and logs nothing.
    Bestiary,
    /// Places one monster the scene file doesn't list, for a story beat no authored spawn fits
    /// (API-33, decision 0035; protocol §4.10). The DM's command: the game's DM tool takes the
    /// stat block and its `carries` from the pack's `stat_blocks` list, never from the DM's own
    /// words. The engine refuses an unknown stat block, a taken handle and an anchor the scene
    /// doesn't have, and puts the creature on the nearest free spot within 10 feet of `at`. The
    /// creature takes `side` whatever its faction: the engine sets attitudes to match (MON-11).
    /// During a fight it joins it, as a spawn does. It is gone with the scene, like the scene's
    /// own creatures.
    PlaceCreature {
        /// A new handle, unique in the session and the scene's spawns: a plain name, not `dm`.
        handle: Handle,
        /// A stat block id, as in a scene file's `monster` (`bandit`, or a namespaced id).
        monster: String,
        /// Which side of a fight it is on.
        side: Side,
        /// Where it is placed: an anchor of this scene or a point.
        at: Placement,
        /// A display name instead of the stat block's, such as `Grey-coated bandit`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Coin and items it carries, from the pack's `stat_blocks` entry. DM-only until looted.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        carries: Option<Carries>,
        /// The person of the story this creature is, by id, as a scene creature's `npc`
        /// (API-65, decision 0115): its death writes `killed_<npc>`. A person the world
        /// remembers dead is not placed (`rejected`, `person_dead`). DM-only: no view carries it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        npc: Option<String>,
        /// It holds its place, as a scene creature's `stays` (API-118). DM-only: no view
        /// carries it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        stays: bool,
        /// How hurt or ill it already is, as a scene creature's `hurt` (API-125), from the
        /// pack's `stat_blocks` entry. Never on the party's side.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        hurt: Option<crate::Hurt>,
        /// Refuse it if the party couldn't face it (API-132): a Challenge Rating above the
        /// party's level, or, for a foe, more Experience Points than the SRD's High budget for this
        /// party leaves beside the foes on their feet (`rejected`, `condition_not_met`). For a creature
        /// no pack entry names; never on the party's side.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        capped: bool,
    },
    /// Starts a fight no authored encounter fits, among creatures present (API-34, decision
    /// 0035; protocol §4.4). The DM's command, and the one exception to "participants come from
    /// the scene file". Each participant must be in the scene, conscious and on the party or the
    /// hostile side, listed once; at least one of each side. A creature of an authored encounter
    /// that writes deeds (`on_end`) and has not been started in this scene is refused: that fight
    /// starts with `start_combat` (API-57). Initiative is rolled as for an authored fight. The
    /// fight's terms, all optional, are what a scene file's encounter holds, named by the DM
    /// before Initiative and held by the engine from then on (API-65, decision 0115). With none,
    /// it ends when a side is down. The fight is listed in the DM's `encounters` as `fight_<n>`.
    StartFight {
        /// Every creature in the fight, in any order.
        participants: Vec<Handle>,
        /// The side that is surprised: its participants roll Initiative with Disadvantage
        /// (SRD 5.2.1, Surprise). `party` or `hostile`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        surprised: Option<Side>,
        /// When the DM may end the fight with `end_combat{reason:"surrender"}`, as a scene
        /// encounter's `surrender`: its creatures must be participants.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        surrender: Option<SurrenderCondition>,
        /// Other early ends `end_combat` accepts for this fight: `scenario` or `fled`. Not with
        /// `on_end` (`bad_request`): one by one, foes run with `stand_down`. A `truce` needs no
        /// listing and is never listed.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        end_reasons: Vec<EndCombatReason>,
        /// What the world remembers when the fight ends, as a scene encounter's `on_end`, with
        /// two differences: a `surrender` rule with no `yielded` holds for any surrender, and
        /// the rules are read only at a party win that leaves no hostile creature standing in
        /// the scene, so a first skirmish writes nothing. The game sends them from the scene's
        /// own text header, never from the DM's words.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        on_end: Vec<EndRule>,
    },
    /// Starts the living world from the scenario pack's `campaign.json` (API-41; protocol
    /// §4.11): its map, goods, start place, day and hour, caravan and route. Called once, by the
    /// game loop as `dm`, after the start place's scene is loaded. The party is carried into
    /// every scene a journey loads, as `load_scene` carries it.
    StartCampaign {
        /// The party: every creature in the current scene that travels with the caravan.
        party: Vec<Handle>,
        /// The human's creature, when a human plays: it breaks a tied Blade vote on a road
        /// card (protocol §4.13).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        human: Option<Handle>,
    },
    /// Travels one leg along one road (API-41; protocol §4.11). Only the caravan's owner, or any
    /// party member when an NPC owns it, may call it, as themselves: never `dm`. The leg goes as
    /// far as the day's distance allows and stops on the road when it is spent; the clock moves
    /// on, core's time with it, and the engine loads the place's scene on arrival or the road
    /// scene on the road, with the party.
    Travel {
        /// Who calls it: the viewer's own creature.
        actor: Handle,
        /// A neighbouring place id or a road id. Left out: on along the road, or to the next
        /// place on the route when an NPC owns the caravan.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<String>,
        /// The pace; no faster than the road allows, and Slow when a party member's Speed is
        /// halved.
        pace: Pace,
    },
    /// Spends the night (API-42; protocol §4.12): at the inn of the place the caravan is in, or
    /// in camp. The day ends (food and the Malnutrition save through core), the party takes a
    /// Long Rest through core, the clock moves to dawn and a new day of travel starts. The same
    /// callers as `travel`: the caravan's driver, as itself, never `dm`.
    RestNight {
        /// Who calls it: the viewer's own creature.
        actor: Handle,
        /// Inn or camp.
        #[serde(rename = "where")]
        lodging: Lodging,
    },
    /// Lets time pass out of combat (API-50; protocol §4.18): a meal at the alehouse, a talk,
    /// a search in a place. The world clock, the day's travel and core's time move on as a
    /// road card's lost time moves them; never past midnight, which ends the day with
    /// `rest_night`. The DM's call: sent as `dm` only.
    PassTime {
        /// How long.
        span: TimeSpan,
    },
    /// Ends the scene on one of its written `endings` (API-79; protocol §4.14): logs
    /// `scene_ended`, writes the ending's deed and gives each party character in the scene the
    /// ending's story XP (`xp_awarded`, reason `story`). Out of a fight only. The DM's call:
    /// sent as `dm` only. The scene stays loaded.
    EndScene {
        /// The ending id, from the scene file's `endings`, or a carried scene's.
        ending: String,
    },
    /// What a scene the party passed by was worth happens in the loaded one (API-129, decision
    /// 0182; protocol §2): its checks, their hazards and its endings work here from now on.
    /// Nobody and nothing is placed by it. Once per scene, and never for one the party has been
    /// in. Out of a fight only. The DM's call: sent as `dm` only.
    CarryScene {
        /// The scene whose checks and endings come here.
        scene_id: String,
    },
    /// Speaks on the road card on the table (API-43; protocol §4.13): a Hired Blade's advice
    /// on a caravan card or vote on a Blade card, or a player owner's call on a caravan card
    /// once every Blade has advised. As the actor itself, never `dm`.
    ChooseCard {
        /// Who speaks: the viewer's own creature.
        actor: Handle,
        /// The choice id, from `world.card.choices`.
        choice: String,
    },
    /// Puts one of the offered road cards on the table (API-53; protocol §4.13): the DM's pick
    /// among the two or three cards a draw offered (`world.offered`). DM only.
    PickCard {
        /// The card id, from `world.offered`.
        card: String,
        /// Why this card, in one line: kept in the session log and the run report, DM only.
        reason: String,
        /// The game loop picked the first card rolled because the DM did not answer: the
        /// pick is the engine's, not the DM's. Only the first card in `world.offered` may be
        /// picked so; any other is refused with `card_not_offered`.
        #[serde(default)]
        fallback: bool,
    },
    /// The DM's narration named people of the world's roster (API-58; protocol §4.15). DM
    /// only. A person who is with the party (who lives in the place the party is in, owns the
    /// caravan, or is in the cast of the card on the table) and is not yet in the scene stands
    /// in it from now on; during a fight a mention places nobody.
    Mention {
        /// Roster ids, each once.
        npcs: Vec<String>,
    },
    /// Puts a seat's own move on the road card on the table (API-56; protocol §4.13): the seat
    /// said something else than the card's choices, and the DM turns the words into a ladder
    /// check and names the card's offered choice a success brings and, where one plainly
    /// fits, another a failure brings. The move joins the card as the choice `own_move`, and
    /// the actor's word is given for it; the other seats vote on it like any choice. If the
    /// card is decided on it, the engine rolls the actor's check and runs the named choice's
    /// effects. With no failure named, a fall (a failed roll, a downed actor, or an engine
    /// error at the roll) runs no choice: the words given for `own_move` are taken back and
    /// the card waits for a written choice, unless the words left settle it (decision 0079).
    /// One own move at a time: after a fall the card takes another, by another way (a skill
    /// toward a success choice that was already rolled on this card, or that already fell
    /// twice, is `rejected`, `bad_own_move`; decision 0081). DM only.
    OwnMove {
        /// The seat whose words these are: one with a say on the card that has not spoken yet
        /// (a Hired Blade, or a player owner once every Blade has advised).
        actor: Handle,
        /// The words as said, 1 to 300 characters.
        text: String,
        /// The check's ability; it must be the skill's own.
        ability: Ability,
        /// The check's skill.
        skill: Skill,
        /// The DC: one of 5, 10, 15, 20, 25, 30; anything else is a `bad_request`.
        dc: u8,
        /// The choice a success brings: an id from `world.card.choices`.
        success: String,
        /// The choice a failure brings: another id from `world.card.choices`, never one that
        /// breaks a custom; none when no choice is what a failure brings (decision 0079).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        failure: Option<String>,
    },
    /// Walks ahead of the caravan as the scout (API-54; protocol §4.13): a Hired Blade takes
    /// the role for every leg until another Blade takes it. When a leg's road card names a
    /// skill to scout with, the scout's Wisdom check comes before the card is shown, and a
    /// success opens the card's forewarned choice. As the actor itself, never `dm`; never the
    /// caravan's owner.
    Scout {
        /// Who walks ahead: the viewer's own creature, a Hired Blade.
        actor: Handle,
    },
    /// Saves the party for the next game session (API-45; protocol §4.15): the campaign's
    /// party, else every party character built from a pregen, and the world. DM only.
    SaveRoster,
    /// Opens a level-up (API-44; protocol §4.14) for a character whose sheet says
    /// `xp.can_level_up`, out of combat. Core applies the new level and answers what has one
    /// answer; the result carries the first choice left for the player, if any. Sent again while
    /// the level-up is open, it returns the open choice. As the actor itself, never `dm`.
    LevelUp {
        /// Who levels up: the viewer's own creature.
        actor: Handle,
    },
    /// Opens the morning's change of ready spells (API-111; protocol §4.23), for a character whose
    /// sheet says `can_change_spells`, out of combat. The result carries the first choice, shaped
    /// as a level-up's and answered with `answer_level_up`. Sent again while it is open, it
    /// returns the open choice. As the actor itself, never `dm`.
    PrepareSpells {
        /// Who changes their spells: the viewer's own creature.
        actor: Handle,
    },
    /// Answers the open level-up choice (API-44; protocol §4.14), or the open choice of
    /// `prepare_spells`. As the actor itself.
    AnswerLevelUp {
        /// The levelling creature: the viewer's own.
        actor: Handle,
        /// The choice's `prompt_id`.
        prompt_id: PromptId,
        /// Option ids, as many as the choice's `picks`. Empty takes the choice's `recommended`.
        #[serde(default)]
        picks: Vec<String>,
    },
}

/// What `give`, `steal` and `loot` move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Goods {
    /// Coins.
    Coins {
        /// How many of each denomination.
        coins: Coins,
    },
    /// One carried item, not one worn or wielded.
    Item {
        /// The item's id, as on the sheet (`potion_of_healing`).
        item: String,
    },
}

/// Why `release` lets go of a compelled creature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseWhy {
    /// It has done what it was told to: a Suggestion ends when the course has been run.
    Completed,
    /// Whoever compelled it left it.
    Released,
}

/// Where a `move` goes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MoveTarget {
    /// A named landmark the scene defines, e.g. `millwheel`.
    Anchor {
        /// Anchor id from the scene.
        anchor: String,
    },
    /// Within 5 feet of a creature.
    Creature {
        /// The creature to move next to.
        handle: Handle,
    },
    /// Within 5 feet of a mark (protocol §4.24), out of a fight only (`wrong_mode`).
    Mark {
        /// The mark, by its handle.
        mark: Handle,
    },
    /// An exact point.
    Point {
        /// The point, in feet.
        point: PointFt,
    },
}

/// Where an area is aimed: its centre, or for an area that starts at the actor, the direction it
/// points. For an option that goes to a free space (`targeting: "point"`), what the space is
/// near.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Aim {
    /// At a creature, where it stands.
    Creature {
        /// The creature.
        handle: Handle,
    },
    /// At a named landmark the scene defines.
    Anchor {
        /// Anchor id from the scene.
        anchor: String,
    },
    /// At an exact point.
    Point {
        /// The point, in feet.
        point: PointFt,
    },
    /// As far from the creatures of the other side as the option reaches. Only for an option that
    /// goes to a free space.
    Away,
}

/// Which check `request_check` rolls.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CheckSpec {
    /// A check the scenario defines, with its skill or saving throw and its DC. Rolled at most
    /// once per scene.
    Scenario {
        /// Check id from the scene.
        check_id: String,
        /// The tool the creature makes the check with, by its item id (`thieves_tools`). The roll
        /// then uses the tool's own ability and adds what the creature's training with the tool
        /// gives (protocol §4.3). The creature must carry it (`rejected` / `not_carried`
        /// otherwise). An item that is not a tool, or a tool on a check that is a saving throw,
        /// is a `bad_request`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tool: Option<String>,
    },
    /// A check the DM picks from the SRD DC ladder (5 very easy to 30 nearly impossible) when no
    /// scenario check fits. Not limited per scene.
    Ladder {
        /// The ability; it must be the skill's own ability.
        ability: Ability,
        /// The skill. A check without one answers `not_implemented`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        skill: Option<Skill>,
        /// The DC: one of 5, 10, 15, 20, 25, 30; anything else is a `bad_request`.
        dc: u8,
        /// The tool the creature makes the check with, as on a scenario check. `ability` stays the
        /// skill's own; the roll uses the tool's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tool: Option<String>,
    },
    /// A try at moving one creature that hesitates, in a fight or out of one (SRD 5.2.1,
    /// Influence; decision 0182). The engine sets the DC: 15, or the target's Intelligence if
    /// that is higher. A Hostile target gives Disadvantage and a Friendly one Advantage. After a
    /// failure the same skill does not work on that creature again in this scene, whoever tries
    /// (`rejected` with `already_attempted`).
    Influence {
        /// The creature to be moved: conscious, and no character of a player's.
        target: Handle,
        /// `deception`, `intimidation`, `persuasion`, `performance` or `animal_handling`;
        /// another skill is a `bad_request`.
        skill: Skill,
        /// The creature has much to lose, as a leader has: the DC is at least 20.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        much_to_lose: bool,
    },
}

/// A fact that gives a check Advantage (decision 0182). The engine checks it against its own
/// record and writes it in the roll's `advantage_sources`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CheckReason {
    /// An ability check made with `request_check` in this visit to the scene by somebody of the
    /// actor's side, which succeeded. It serves one later check, of any skill.
    Roll {
        /// The check's roll.
        roll_id: RollId,
    },
    /// One of the target's own side in this scene is down, dead, has given up, or ran from the
    /// last fight here. Only for an
    /// `influence` check.
    Down {
        /// That creature, not the target itself.
        handle: Handle,
    },
    /// The actor's side has twice as many on their feet as the target's. Only for an `influence`
    /// check of a hostile target.
    Outnumbered {},
}

/// What a `help` does (SRD 5.2.1, Rules Glossary, Help).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HelpSpec {
    /// Gives `ally` Advantage on their next ability check with `skill`. The helper needs
    /// proficiency in the skill (`rejected` / `not_proficient` otherwise). The benefit is spent by
    /// that check and ends at the start of the helper's next turn; out of combat that is the
    /// helper's first turn in a fight, or the next scene.
    AssistCheck {
        /// The creature that gets Advantage; not the helper.
        ally: Handle,
        /// The skill of the check.
        skill: Skill,
    },
    /// A DC 10 Wisdom (Medicine) check to make `target`, a creature at 0 Hit Points, Stable.
    /// A target that is not dying answers `rejected` / `invalid_target`.
    Stabilize {
        /// The creature at 0 Hit Points.
        target: Handle,
    },
}

/// Hit Point Dice one creature spends on a short rest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HitDiceSpend {
    /// The creature: one of the rest's participants, listed once.
    pub handle: Handle,
    /// How many dice to spend. More than it has left answers `rejected` with
    /// `insufficient_resource`. The largest die size it has left goes first; each die rolls
    /// plus the Constitution modifier, and regains at least 1 Hit Point.
    pub count: u32,
}

/// Why the DM ends combat early.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EndCombatReason {
    /// The encounter's surrender condition holds and the DM calls the surrender. Its surrendering
    /// creatures that are still conscious become `neutral` and stay in the scene.
    Surrender,
    /// The other side fled; the encounter must list `fled` in its `end_reasons`. Its conscious
    /// creatures leave the scene and the party's side wins.
    Fled,
    /// The story ends the fight; the encounter must list `scenario` in its `end_reasons`.
    Scenario,
    /// Both sides have stood down: a truce, a parley that held, foes that spare the fallen.
    /// Accepted in any fight once a whole round has passed with no blow (an attack, a saving
    /// throw, a damage roll or damage taken), as the DM's `truce_available` shows, or at once when
    /// `end_combat` says `why`; never listed in `end_reasons`. Nobody wins: every participant not on the party's side becomes `neutral`,
    /// and each stays where it is.
    Truce,
}

/// One creature of the [`Command::Bestiary`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BestiaryEntry {
    /// The stat block id, as `place_creature`'s `monster`.
    pub monster: String,
    /// What the stat block calls it.
    pub name: String,
    /// Its Challenge Rating, as the SRD writes it: `1/4`, `2`.
    pub challenge_rating: String,
    /// What it is worth in Experience Points.
    pub xp: u32,
}

/// How foes leave a fight that goes on (API-131).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StandDown {
    /// They give up now: `neutral`, out of the Initiative order, and captives, as after
    /// `end_combat{surrender}`.
    Yield,
    /// They run: on its next turn each goes as far from its enemies as its Speed and a Dash take
    /// it, open to Opportunity Attacks on the way. On its feet with no enemy beside it when that
    /// turn ends, it leaves the scene; else it tries again on its next one.
    Run,
}

/// What moved a foe to stop fighting (API-131): what the DM answers for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StandDownWhy {
    /// An ability check of this session that succeeded.
    Roll {
        /// The check's roll.
        roll_id: RollId,
    },
    /// It was willing without a roll: what it wanted, and what it got.
    Wanted {
        /// In a few words, 200 characters at most.
        text: String,
    },
}

/// One response line written by the engine, answering exactly one [`Request`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Response {
    /// Protocol major version.
    pub v: V1,
    /// The request id this answers; `null` only when the request line was too malformed to read an id.
    pub id: Option<String>,
    /// `true` when the command succeeded and `result` is set; `false` when `error` is set.
    pub ok: bool,
    /// The command's result, tagged by the same `cmd` as the request. Set when `ok` is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<CommandResult>,
    /// Why the command failed. Set when `ok` is false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ApiError>,
    /// The log entries this request produced, projected for the request's `viewer`. Empty on error.
    pub events: Vec<Event>,
    /// Who the engine waits on next. Never projected away: everyone may know whose turn it is.
    pub awaiting: Awaiting,
    /// The session log length after this request; pass it to `events.since` to read on from here.
    pub log_head: u64,
}

/// The typed result of each command, tagged by `cmd`.
///
/// Variants are struct variants, never newtype variants: schemars renders a tagged newtype variant
/// as `$ref` plus sibling keywords, which the TS generator drops, losing the tag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum CommandResult {
    /// What the engine says about itself on `hello`.
    Hello {
        /// Always `nat20-api`.
        protocol: String,
        /// Full contract version (semver), e.g. `1.0.0`.
        version: String,
        /// The `nat20_core` revision the engine was built against.
        engine_rev: String,
        /// SHA-256 over `generated/nat20-api.schema.json` followed by `generated/nat20-scene.schema.json`.
        /// Clients compare it with the hash they were generated from.
        schema_sha256: String,
    },
    /// The new session.
    NewSession {
        /// Session id, logged in `session_started`.
        session_id: String,
        /// The dice seed in use, given or picked.
        seed: u32,
    },
    /// The state after the scene loaded.
    LoadScene {
        /// Projected for the request's `viewer`.
        state: State,
        /// The party was here before, in this session or in the one it goes on with, and the
        /// scene stands as they left it (API-128). For the DM only; left out otherwise.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        again: bool,
    },
    /// The current state.
    GetState {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// A full sheet.
    GetSheet {
        /// The sheet.
        sheet: Sheet,
    },
    /// The actor's options at the pending prompt.
    LegalActions {
        /// The prompt these options belong to; echo it in `submit` and `end_turn`. Empty in
        /// explore mode, where nothing is pending.
        prompt_id: PromptId,
        /// Options the actor can take now.
        options: Vec<ActionOption>,
        /// Options the actor has but cannot take now, with the reason.
        unavailable: Vec<UnavailableOption>,
        /// Whether `end_turn` is accepted now; always false in explore mode, for a creature that
        /// has still to `resist`, and for the owner of one that is `driven`.
        can_end_turn: bool,
        /// What the actor has left of its turn, in combat mode. Absent in explore mode, where
        /// there is no turn.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        budget: Option<TurnBudget>,
        /// Present on a turn that is not the actor's own (protocol §4.22): the DM is given what
        /// the body can do, its owner no options and no budget.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        driven: Option<Driven>,
    },
    /// The option was taken; its rolls and effects are in `events`.
    Submit {},
    /// The reaction was taken or declined; its rolls and effects are in `events`.
    React {},
    /// The turn ended; the next prompt is in `awaiting`.
    EndTurn {},
    /// The creature was let go; `effect_ended` is in `events`.
    Release {},
    /// The move happened.
    Move {
        /// Distance moved by the time of the response, in feet; less than the route while an
        /// opportunity attack holds the creature where it provoked, or when the attack stopped it.
        moved_ft: f32,
        /// Creatures that got an opportunity attack prompt from this move, in prompt order.
        provoked: Vec<Handle>,
        /// Whether the walk set out to end where the creature was sent (next to the creature, at
        /// the anchor or the point). False for a `partial` move that the movement left cut short,
        /// and for a move to a point or an anchor where a creature stands, which ends on the last
        /// free spot before it (`1.0.0-dev.70`); a creature an opportunity attack holds on the way
        /// is still on a walk that reaches.
        reached: bool,
        /// True when the walk got as far as where it was sent and stopped short because a creature
        /// stands there, so a client can say why it didn't get there (`1.0.0-dev.70`). Left out
        /// otherwise, which includes a `partial` move the movement left cut short first.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        taken: bool,
    },
    /// The check's roll and outcome.
    RequestCheck {
        /// The roll, also in `events`.
        roll_id: RollId,
        /// The check total.
        total: i32,
        /// Whether the check succeeded. The engine decides, never the caller.
        success: bool,
    },
    /// Hit Points regained on the short rest.
    ShortRest {
        /// One entry per participant, in `participants` order; `amount` is 0 for one that spent
        /// no dice. Each die's roll and `healed` event are in `events`.
        healed: Vec<HitPointsRegained>,
    },
    /// The state after initiative, in combat mode.
    StartCombat {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The state after combat ended, in explore mode.
    EndCombat {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The state after the foes stood down, in explore mode when that ended the fight.
    StandDown {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The state after the spawn.
    Spawn {
        /// Projected for the request's `viewer`.
        state: State,
        /// Handles of the creatures placed.
        handles: Vec<Handle>,
    },
    /// The help was given; what it rolled and changed is in `events`.
    Help {},
    /// The goods changed hands; the `ledger` entry is in `events`.
    Give {},
    /// The theft's roll and outcome.
    Steal {
        /// The Sleight of Hand roll, also in `events`.
        roll_id: RollId,
        /// Whether the goods were taken unseen. The engine decides, never the caller.
        success: bool,
    },
    /// What was found is in the `searched` event.
    Search {},
    /// What was taken is in `events`: one `ledger` entry for the coins and one per item.
    Loot {},
    /// The item lies on the ground under this handle.
    Drop {
        /// The handle of the item on the ground.
        handle: Handle,
    },
    /// The item is worn or wielded; `item_equipped`, and `item_unequipped` for each thing it
    /// displaced, are in `events`.
    Equip {},
    /// The item is in the pack; `item_unequipped` is in `events`.
    Unequip {},
    /// The wish is held until the creature's next Short Rest.
    Attune {},
    /// The item lies at the anchor; `item_placed` is in `events`.
    PlaceItem {},
    /// The state with the mark in it; `mark_laid` is in `events`.
    LayMark {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The state with who notices the mark; `mark_noticed` is in `events`.
    NoticeMark {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The item is in the actor's pack; `item_picked_up` is in `events`.
    PickUp {},
    /// The state after initiative, in combat mode.
    StartFight {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// What `place_creature` can place.
    Bestiary {
        /// By Challenge Rating, then by id.
        creatures: Vec<BestiaryEntry>,
    },
    /// The state after the creature is placed.
    PlaceCreature {
        /// Projected for the request's `viewer`.
        state: State,
        /// The new creature's handle.
        handle: Handle,
    },
    /// The state with the world in it.
    StartCampaign {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The state after the word, with the card gone once it was decided.
    ChooseCard {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The state with the picked card on the table, or already decided when nobody could
    /// speak on it.
    PickCard {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The state after a mention, with anyone it placed in the scene.
    Mention {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The state with the own move on the card, or the card decided when the actor's word
    /// settled it.
    OwnMove {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The state with the new scout in the world.
    Scout {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The saved party.
    SaveRoster {
        /// Write it to a file as is; `new_session{roster}` reads it back.
        roster: Roster,
        /// The scenes of this session as the party left them, for `new_session{resume}` of a
        /// session that goes on with this one (API-128), by scene id. Empty with a campaign.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        scenes: Vec<LeftScene>,
        /// Who came with the party into the scene now loaded, for the same. Absent when nobody
        /// did.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        came_to: Option<CameTo>,
    },
    /// The level-up's first open choice, or none when core needed no answer from the player.
    LevelUp {
        /// The choice to answer with `answer_level_up`; absent once the level-up is done.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        choice: Option<LevelUpChoice>,
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The first choice of the morning's change of ready spells.
    PrepareSpells {
        /// The choice to answer with `answer_level_up`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        choice: Option<LevelUpChoice>,
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The next open choice of the level-up, or none once it is done.
    AnswerLevelUp {
        /// The choice to answer next; absent once the level-up is done.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        choice: Option<LevelUpChoice>,
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The night and the state at dawn.
    RestNight {
        /// The night, also in the `night` event.
        night: NightView,
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The ending reached and the state after it.
    EndScene {
        /// The ending id, also in the `scene_ended` event.
        ending: String,
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The state with the carried scene's checks in it.
    CarryScene {
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The time that passed and the state after it.
    PassTime {
        /// Minutes passed, also in the `time_passed` event.
        minutes: u32,
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// The leg and the state after it, in the scene the leg ended in.
    Travel {
        /// The leg, also in the `traveled` event.
        leg: LegView,
        /// Projected for the request's `viewer`.
        state: State,
    },
    /// Log entries after `since`.
    Events {
        /// Projected for the request's `viewer`. Entries the viewer may not see are left out.
        events: Vec<Event>,
        /// Pass as `since` to read on from here.
        next: u64,
    },
}

/// Hit Points one creature regained.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HitPointsRegained {
    /// The creature.
    pub handle: Handle,
    /// Hit Points regained.
    pub amount: u32,
}

/// One party seat of a scene and who sits in it (`load_scene.cast`, CON-92), or one party
/// creature that enters at a scene (`load_scene.join`, API-120).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CastSeat {
    /// The party creature's handle: in `cast` the scene file's, e.g. `bren`; in `join` the
    /// handle the new creature takes.
    pub handle: Handle,
    /// The pregen id the creature is built from, e.g. a made hero's: in `cast` instead of the
    /// scene file's.
    pub pregen: String,
}
