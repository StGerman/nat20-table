//! One engine session: the session log, roll ids, prompt ids, and the loaded scene.
//!
//! The log holds every event in full (DM) form with its visibility and is never cleared or
//! rewritten: `seq` (from 1) and roll ids (`r<seq>`) are unique for the whole session.
//! Projection happens on the way out.

use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
};

use nat20_world as world;

use nat20_ledger::{Asset, Entry, Holder, Holdings, Journal, Reason};

use nat20_api_contract::{
    ApiError, ArrivalPurse, Awaiting, CameTo, CarriedScene, CastSeat, CheckReason, CheckSpec,
    Command, CommandResult, EndCombatReason, ErrorCode, Event, EventKind, Goods, Handle, HelpSpec,
    HitDiceSpend, LedgerGoods, LedgerReason, LeftCreature, LeftLife, LeftScene, Lodging, Mode,
    MoveTarget, NightView, OptionId, Pace, PromptId, ROSTER_FORMAT, ReactionTrigger, RejectReason,
    RollId, RollView, Roster, RosterStart, RosterWorld, SceneFile, Side, StandDown, StandDownWhy,
    State, TimeSpan, Visibility,
};

mod cards;
mod driven;
mod level_up;

use crate::{
    adapter::{
        events::Pending,
        game::{
            DAYS_FOOD_QUARTER_LB, Fact, FightTerms, Game, NewMark, SHORT_REST_MINUTES,
            TriggerCause, Wait, With,
        },
    },
    campaign::{Campaign, SiteWorld, clock_view},
    errors::{error, rejected, with_awaiting},
    projection::{self, FullState, Viewer, WorldFull},
    render, scene,
};

/// The pending prompt and the id the client must echo.
struct Prompt {
    wait: Wait,
    id: String,
    /// The event a reaction answers (the log head for an action prompt).
    event_seq: u64,
}

/// The longest `why` a foe's change of heart may take, in characters.
const WHY_MAX: usize = 200;

pub struct Session {
    data_dir: PathBuf,
    game: Option<Game>,
    log: Vec<Event>,
    prompt: Option<Prompt>,
    prompts_issued: u64,
    /// Set when an accepted decision or a load may have changed what the engine waits on, so
    /// the next prompt gets a new id even if it looks the same.
    decided: bool,
    /// The last damage and healing roll ids, for `source_roll`.
    /// The adapter's local roll keys (`#n`) to logged roll ids, for the current scene.
    roll_keys: HashMap<String, RollId>,
    /// Every movement of coin and items this session, as the `ledger` entries log it.
    ledger: Journal,
    /// Every time the coin trial balance failed: a creature whose purse in core differs from what
    /// the journal says it holds (AGT-78). Each is also logged on stderr. Empty in a sound run.
    ledger_mismatches: Vec<String>,
    /// The living world, once `start_campaign` ran (API-41).
    campaign: Option<Campaign>,
    /// The party an earlier session saved, from `new_session{roster}` (API-45).
    roster: Option<Roster>,
    /// The party and the world when the contract under way began (API-51): the roster's own,
    /// until `start_campaign` starts a new contract and takes them as they are then.
    contract_start: Option<RosterStart>,
    /// The place NPCs placed in the current scene (API-48), written back when it is left.
    npcs_here: Vec<String>,
    /// The roster people on the card whose effects run now (API-59): a deed they write is
    /// seen by them. None outside a card's resolution
    card_cast: Option<Vec<String>>,
    /// A card fight's or the scene's named NPCs by handle, until they die (ENG-36, API-57)
    card_npcs: HashMap<String, String>,
    /// The card's wagon fight under way (ENG-48): its Blades and its allies
    wagon_fight: Option<cards::WagonFight>,
    /// Who rolled each logged roll, by roll id (ENG-36)
    rollers: HashMap<String, String>,
    /// Who dealt the last damage to each creature, by handle (ENG-36)
    last_blow: HashMap<String, String>,
    /// The Hit Points each person of the story was left with, by npc id, while below their
    /// maximum (API-126)
    wounds: HashMap<String, u32>,
    /// The creature that took the last option (ENG-36): the blow's dealer when no roll is cited
    last_actor: Option<String>,
    /// Whose turn is not their own now, and whose were not in this fight (CON-124).
    driven: driven::DrivenTurns,
    /// The place a leg just reached, whose arrival pile waits for the leg's road card to be
    /// decided and any fight it started to be over (ENG-35). Not saved in a roster: a roster
    /// saved with the road card on the table loses the arrival card, never the pay.
    arrival_due: Option<String>,
    /// The world memory of a session played at a site (ENG-44): a pack with no campaign
    /// writes its scene deeds here. Never beside a campaign.
    site: Option<SiteWorld>,
    /// The scene endings reached this session, as `scene/ending` (API-79).
    endings_reached: std::collections::HashSet<String>,
    /// What the session this one goes on with left, until the first scene has it.
    left: Option<nat20_api_contract::Resume>,
    /// The party's dead who are in no scene, as the roster keeps them (API-122): the ones the
    /// session's roster came with, and the ones a load of this session left where they fell.
    /// No scene builds their seat again, and `save_roster` keeps them.
    fallen: Vec<nat20_api_contract::RosterCharacter>,
    /// The dead of a caravan whose escort contract is under way, until the first scene has
    /// them (API-122): the journey is its Blades', so each is built there and is dead, as the
    /// session that saw them fall left them.
    rides: Vec<Handle>,
    /// Each scene as the party left it last, by scene id (API-128). Always empty with a
    /// campaign: its road is laid afresh.
    left_scenes: BTreeMap<String, LeftScene>,
    /// The characters built again from a scene as it was left, as the record had them: what they
    /// chose since is counted from there, not from the session's roster (API-128).
    rebuilt: Vec<nat20_api_contract::RosterCharacter>,
    /// The people of the story who came with the party into the loaded scene, sorted.
    came: Vec<String>,
    /// The scenes carried into the loaded one with `carry_scene` (API-129), in order.
    carried: Vec<String>,
    /// Who came into the scene the session this one goes on with was left in, until the party
    /// is there or has gone elsewhere.
    came_to: Option<CameTo>,
}

/// The dead of `roster`: those no scene builds again, and those a caravan on the road carries.
fn dead_of(roster: Option<&Roster>) -> (Vec<nat20_api_contract::RosterCharacter>, Vec<Handle>) {
    let Some(roster) = roster else {
        return Default::default();
    };
    let dead: Vec<_> = roster
        .characters
        .iter()
        .filter(|c| c.dead)
        .cloned()
        .collect();
    let on_the_road = roster.world.as_ref().is_some_and(|saved| {
        let state = serde_json::from_value::<world::SavedWorld>(saved.state.clone());
        let state = state.ok().and_then(|state| state.resume().ok());
        state.is_some_and(|state| !state.escort.as_ref().is_some_and(|e| e.done))
    });
    if on_the_road {
        (Vec::new(), dead.into_iter().map(|c| c.handle).collect())
    } else {
        (dead, Vec::new())
    }
}

/// The people of the story in `left`, as they are `now` where the party has them: their wounds
/// and what they carry. Where they stood in that scene stays; the dead stay dead. Nobody is tied
/// or gave up in two scenes: what holds somebody is told where it holds them.
fn left_as_they_are(left: &mut LeftScene, now: &[LeftCreature]) {
    let living = left.creatures.iter_mut();
    for was in living.filter(|c| c.life != LeftLife::Dead && c.placed.npc.is_some()) {
        let same = now.iter().find(|p| p.placed.npc == was.placed.npc);
        if let Some(now) = same {
            let stood = std::mem::replace(was, now.clone()).placed;
            was.placed.handle = stood.handle;
            was.placed.at = stood.at;
            was.placed.stays = stood.stays;
            was.placed.bound = None;
            was.yielded = false;
        }
    }
}

impl Session {
    /// This session goes on with another, left in the middle (CON-149).
    pub fn goes_on(&mut self, resume: &nat20_api_contract::Resume) {
        self.left_scenes = resume
            .scenes
            .iter()
            .map(|left| (left.scene_id.clone(), left.clone()))
            .collect();
        for left in &resume.scenes {
            let own = left.endings.iter().map(|e| (&left.scene_id, e));
            let carried = left.carried.iter();
            let carried = carried.flat_map(|c| c.endings.iter().map(|e| (&c.scene_id, e)));
            self.endings_reached
                .extend(own.chain(carried).map(|(scene, e)| format!("{scene}/{e}")));
        }
        self.came_to = resume.came_to.clone();
        self.left = Some(resume.clone());
    }

    pub fn new(
        data_dir: PathBuf,
        protocol_version: &str,
        seed: u32,
        roster: Option<Roster>,
        site: Option<SiteWorld>,
    ) -> Self {
        let (fallen, rides) = dead_of(roster.as_ref());
        let mut session = Self {
            data_dir,
            game: None,
            log: Vec::new(),
            prompt: None,
            prompts_issued: 0,
            decided: false,
            roll_keys: HashMap::new(),
            ledger: Journal::default(),
            ledger_mismatches: Vec::new(),
            campaign: None,
            contract_start: roster.as_ref().and_then(|r| r.contract_start.clone()),
            fallen,
            rides,
            roster,
            npcs_here: Vec::new(),
            card_cast: None,
            card_npcs: HashMap::new(),
            wagon_fight: None,
            arrival_due: None,
            rollers: HashMap::new(),
            last_blow: HashMap::new(),
            wounds: HashMap::new(),
            last_actor: None,
            driven: Default::default(),
            site,
            endings_reached: std::collections::HashSet::new(),
            left: None,
            left_scenes: BTreeMap::new(),
            rebuilt: Vec::new(),
            came: Vec::new(),
            carried: Vec::new(),
            came_to: None,
        };
        session.push(Pending {
            round: None,
            visibility: Visibility::Dm,
            kind: EventKind::SessionStarted {
                seed,
                protocol_version: protocol_version.to_owned(),
            },
        });
        session
    }

    /// The `seq` of the last event; 0 for an empty log.
    pub fn log_head(&self) -> u64 {
        self.log.len() as u64
    }

    /// Whether `viewer` names `dm` or a creature in the loaded scene.
    pub fn has_scene(&self) -> bool {
        self.game.is_some()
    }

    pub fn knows_viewer(&self, viewer: &Viewer) -> bool {
        match viewer {
            Viewer::Dm => true,
            Viewer::Creature(handle) => self.game.as_ref().is_some_and(|g| g.has_creature(handle)),
        }
    }

    /// Log entries after `since`, projected for `viewer`.
    pub fn events(&self, since: u64, viewer: &Viewer) -> Vec<Event> {
        self.log
            .iter()
            .skip(since as usize)
            .filter_map(|event| projection::event(viewer, event))
            .collect()
    }

    pub fn load_scene(
        &mut self,
        scene_id: &str,
        party: &[Handle],
        (cast, join): (&[CastSeat], &[CastSeat]),
        released: &[Handle],
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        if let Some(game) = &self.game
            && game.mode() == Mode::Combat
        {
            return Err(error(
                ErrorCode::WrongMode,
                format!(
                    "A fight is running in scene {}; another scene can load once it is over.",
                    game.scene_id()
                ),
            ));
        }
        let mut scene = scene::read(&self.data_dir, scene_id)?;
        seat_cast(&mut scene, cast)?;
        self.people_as_they_are();
        let Some(left) = self.left_scenes.get(scene_id).cloned() else {
            return self.load_as(scene, None, party, join, released, viewer);
        };
        let stands = self.as_left(&scene, &left, party);
        match self.load_as(stands, Some(&left), party, join, released, viewer) {
            // The pack changed since the scene was left: it is as its file has it now.
            Err(e) if matches!(e.code, ErrorCode::BadScene | ErrorCode::BadRoster) => {
                self.load_as(scene, None, party, join, released, viewer)
            }
            loaded => loaded,
        }
    }

    /// `scene` with whoever and whatever `left` says is there, in place of what its file places
    /// (API-128). In a session's first scene the party stands where the file has it: nobody
    /// carried it in, and the record has nobody who went on.
    fn as_left(&self, scene: &SceneFile, left: &LeftScene, party: &[Handle]) -> SceneFile {
        let was_left = |c: &nat20_api_contract::SceneCreature| {
            let mut left = left.creatures.iter().map(|l| &l.placed);
            left.any(|l| l.handle == c.handle || c.npc.is_some() && l.npc == c.npc)
        };
        let mut stands = scene.clone();
        let first = self.game.is_none();
        if stands.party_start.is_empty() && !party.is_empty() {
            stands.party_start = crate::scene::way_back(scene);
        }
        // Nor has it whoever waits for somebody who had not come yet (`with`).
        stands.creatures.retain(|c| {
            let waits = c.with.is_some() && !party.contains(&c.handle);
            (waits || first && c.side == Side::Party) && !was_left(c)
        });
        let stayed = left.creatures.iter().map(|c| c.placed.clone());
        stands
            .creatures
            .extend(stayed.filter(|c| !party.contains(&c.handle)));
        stands.spawns.retain(|s| !left.spawns.contains(&s.id));
        for carried in &left.carried {
            if let Ok(file) = scene::read(&self.data_dir, &carried.scene_id) {
                scene::take_in(&mut stands.checks, &mut stands.hazards, &file);
            }
        }
        stands
    }

    /// Loads `scene`, as its file has it or as `left` left it.
    fn load_as(
        &mut self,
        mut scene: SceneFile,
        left: Option<&LeftScene>,
        party: &[Handle],
        join: &[CastSeat],
        released: &[Handle],
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        let scene_id = scene.id.clone();
        // A caravan's party is the one `start_campaign` named: its pay, its travel and its
        // saved roster go by that list, so nobody joins it at a scene.
        if !join.is_empty() && self.campaign.is_some() {
            return Err(error(
                ErrorCode::BadRequest,
                "Nobody joins a caravan's party at a scene: start_campaign names it. join is \
                 for a session with no campaign.",
            ));
        }
        join_party(&mut scene, party, join)?;
        let mut seen = std::collections::HashSet::new();
        for handle in party {
            if !seen.insert(handle) {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!("The party lists {} twice.", handle.0),
                ));
            }
            if !self
                .game
                .as_ref()
                .is_some_and(|g| g.has_creature(&handle.0))
            {
                return Err(error(
                    ErrorCode::UnknownCreature,
                    format!(
                        "There is no creature {} in the current scene to carry over.",
                        handle.0
                    ),
                ));
            }
        }
        // The viewer is looked for in the scene as it will stand, without its dead (API-122):
        // a load that would leave the viewer out is refused before anything changes.
        let left_here = match &self.game {
            Some(game) => game.fallen_left(party),
            None => Vec::new(),
        };
        let leaving = self.leaving(&scene.id, party, released);
        let standing = self.without_the_dead(&scene, left, leaving.as_ref(), &left_here, &[]);
        if let Viewer::Creature(handle) = viewer
            && !standing.creatures.iter().any(|c| c.handle.0 == *handle)
            && !party.iter().any(|h| h.0 == *handle)
        {
            return Err(error(
                ErrorCode::UnknownCreature,
                format!("The viewer {handle} is not a creature in scene {scene_id}."),
            ));
        }
        self.leave_for(&scene, left, party, released)?;
        Ok(CommandResult::LoadScene {
            state: self.state_for(viewer)?,
            again: projection::again(viewer, left.is_some()),
        })
    }

    /// Loads a scene file already read and checked, carrying `party` in, and logs
    /// `scene_loaded`. Nothing changes on a refusal.
    fn enter_scene(&mut self, scene: &SceneFile, party: &[Handle]) -> Result<(), ApiError> {
        self.leave_for(scene, None, party, &[])
    }

    /// Whether the party healed this person whole, so they are placed whole wherever they are
    /// met again (`healed_<npc>`, API-124).
    fn was_healed(&self, npc: Option<&str>) -> bool {
        npc.is_some_and(|npc| self.remembers(&world::healed_deed(npc)))
    }

    /// `scene` without those who are not there. A person of the story the world remembers dead
    /// (their `killed_<npc>` deed, or a roster person dead to the campaign's world) is left
    /// out: a later scene that places them again (the Silent Mill's reeve, on the green and at
    /// the wrap-up) has no them. A fight the scene is built around keeps its participants, as
    /// before. So is a seat of the party's dead (API-122), the scene file's or a `join`'s:
    /// those in `left_here`, whom this load leaves where they fell, and those no scene has
    /// already. Somebody the scene places hurt whom the world remembers healed is whole
    /// (API-124). A person the party brings along is that person, with the Hit Points and the
    /// knots they have, so the scene places no second one (API-126). The body a session left in
    /// the middle lies in the scene it goes on with (`resume.dead`), so the first scene builds
    /// it.
    fn without_the_dead<'a>(
        &self,
        scene: &'a SceneFile,
        left: Option<&LeftScene>,
        leaving: Option<&LeftScene>,
        left_here: &[nat20_api_contract::RosterCharacter],
        party: &[Handle],
    ) -> std::borrow::Cow<'a, SceneFile> {
        // The body the party left here lies here (API-128).
        let body = |c: &nat20_api_contract::SceneCreature| {
            let mut stayed = left.iter().flat_map(|left| &left.creatures);
            stayed.any(|was| was.placed.handle == c.handle && was.life == LeftLife::Dead)
        };
        let came = self.coming(&scene.id, party);
        let not_along = |c: &nat20_api_contract::SceneCreature| {
            c.with.as_ref().is_some_and(|with| !came.contains(with))
        };
        let fights = |handle: &str| {
            let fighters = scene.encounters.iter().flat_map(|e| &e.participants);
            fighters.into_iter().any(|p| p.0 == handle)
        };
        let of_the_story = |c: &nat20_api_contract::SceneCreature| {
            !fights(&c.handle.0)
                && c.npc.as_deref().is_some_and(|npc| {
                    self.remembers(&world::killed_deed(npc))
                        || self
                            .campaign
                            .as_ref()
                            .is_some_and(|c| c.world.state.npcs.get(npc).is_some_and(|n| !n.alive))
                })
        };
        let lies_here = |handle: &Handle| {
            let left = self.left.as_ref();
            left.is_some_and(|left| left.dead.contains(handle))
        };
        let fallen = |c: &nat20_api_contract::SceneCreature| {
            let mut gone = self.fallen.iter().chain(left_here);
            c.pregen.is_some() && gone.any(|f| f.handle == c.handle) && !lies_here(&c.handle)
        };
        let comes_along = |c: &nat20_api_contract::SceneCreature| {
            let same = c.npc.is_some() && self.card_npcs.get(&c.handle.0) == c.npc.as_ref();
            same && party.contains(&c.handle)
        };
        let kept_elsewhere = |c: &nat20_api_contract::SceneCreature| {
            let npc = c.npc.as_ref().filter(|_| !fights(&c.handle.0));
            npc.is_some_and(|npc| self.kept_elsewhere(&scene.id, leaving, npc))
        };
        let dead = |c: &nat20_api_contract::SceneCreature| {
            let gone = of_the_story(c) || fallen(c) || not_along(c) || kept_elsewhere(c);
            comes_along(c) || (gone && !body(c))
        };
        let healed = |c: &nat20_api_contract::SceneCreature| {
            c.hurt.is_some() && self.was_healed(c.npc.as_deref())
        };
        let spawned = scene.spawns.iter().flat_map(|s| &s.creatures);
        if !scene
            .creatures
            .iter()
            .chain(spawned)
            .any(|c| dead(c) || healed(c))
        {
            return std::borrow::Cow::Borrowed(scene);
        }
        let mut kept = scene.clone();
        let placed = kept.spawns.iter_mut().flat_map(|s| &mut s.creatures);
        for c in kept.creatures.iter_mut().chain(placed) {
            if healed(c) {
                c.hurt = None;
            }
        }
        kept.creatures.retain(|c| !dead(c));
        for spawn in &mut kept.spawns {
            spawn.creatures.retain(|c| !dead(c));
        }
        std::borrow::Cow::Owned(kept)
    }

    /// The people of the story who come into `scene_id` with this `party`, by `npc` id, sorted
    /// (API-128). A session that goes on with another builds nobody but the party, so for the
    /// scene that one was left in its word stands.
    fn coming(&self, scene_id: &str, party: &[Handle]) -> Vec<String> {
        let came_to = self.came_to.as_ref();
        if let Some(came_to) = came_to.filter(|c| c.scene_id == scene_id) {
            return came_to.people.clone();
        }
        let along = party.iter().filter_map(|h| self.card_npcs.get(&h.0));
        let mut people: Vec<String> = along.cloned().collect();
        people.sort();
        people
    }

    /// The scene the party leaves for `scene_id`, as it leaves it (API-128). None with a
    /// campaign, whose road is laid afresh each time (trust-the-narrator design R9), and for a
    /// load of the scene the party stands in, which starts the same visit over.
    fn leaving(&self, scene_id: &str, party: &[Handle], released: &[Handle]) -> Option<LeftScene> {
        let leaves = |g: &&Game| self.campaign.is_none() && g.scene_id() != scene_id;
        let game = self.game.as_ref().filter(leaves)?;
        let mut left = game.as_left(party, released);
        left.creatures
            .retain(|c| !self.goes_home(&left.scene_id, c));
        self.tells_what_ended(&mut left);
        Some(left)
    }

    /// Writes into the record of the scene being played what the session keeps of it: its endings
    /// reached and the scenes carried into it, with theirs (API-129).
    fn tells_what_ended(&self, left: &mut LeftScene) {
        left.endings = self.reached(&left.scene_id);
        let carried = self.carried.iter();
        left.carried = carried
            .map(|scene_id| CarriedScene {
                scene_id: scene_id.clone(),
                endings: self.reached(scene_id),
            })
            .collect();
    }

    /// Whether a person the DM brought into this scene goes home when the party leaves it
    /// (trust-the-narrator design R4): they are free and on their feet, and neither the scene's
    /// file nor an earlier visit has them here, nor did they come with the party.
    fn goes_home(&self, scene_id: &str, c: &LeftCreature) -> bool {
        let Some(npc) = &c.placed.npc else {
            return false;
        };
        if c.life != LeftLife::Up || c.placed.bound.is_some() || c.yielded {
            return false;
        }
        let is_them = |def: &nat20_api_contract::SceneCreature| def.npc.as_ref() == Some(npc);
        let before = self.left_scenes.get(scene_id);
        let was_here = before.is_some_and(|l| l.creatures.iter().any(|c| is_them(&c.placed)));
        let lives_here = scene::read(&self.data_dir, scene_id).is_ok_and(|file| {
            let spawned = file.spawns.iter().flat_map(|s| &s.creatures);
            file.creatures.iter().chain(spawned).any(is_them)
        });
        !(was_here || lives_here || self.came.contains(npc))
    }

    /// The endings of `scene_id` reached so far, by id, sorted.
    fn reached(&self, scene_id: &str) -> Vec<String> {
        let keys = self.endings_reached.iter();
        let mut ids: Vec<String> = keys
            .filter_map(|key| key.split_once('/').filter(|(scene, _)| *scene == scene_id))
            .map(|(_, ending)| ending.to_owned())
            .collect();
        ids.sort();
        ids
    }

    /// The checks rolled where `scene_id` was carried before the party ever came to it
    /// (API-129).
    fn rolled_elsewhere(&self, scene_id: &str, leaving: Option<&LeftScene>) -> Vec<String> {
        let now = leaving.map(|l| l.scene_id.as_str());
        let others = self.left_scenes.values();
        others
            .filter(|l| Some(l.scene_id.as_str()) != now)
            .chain(leaving)
            .filter(|l| l.carried.iter().any(|c| c.scene_id == scene_id))
            .flat_map(|l| l.checks.iter().cloned())
            .collect()
    }

    /// Brings the checks and endings of a scene the party passed by into the loaded one
    /// (API-129). Nothing is logged. Nothing changes on a refusal.
    pub fn carry_scene(
        &mut self,
        scene_id: &str,
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        let refused = |why: String| Err(error(ErrorCode::BadRequest, why));
        if *viewer != Viewer::Dm {
            return Err(error(
                ErrorCode::NotVisible,
                "carry_scene is the DM's call; send it as dm.",
            ));
        }
        let game = self.game.as_ref();
        let game = game.ok_or_else(|| error(ErrorCode::NoScene, "Load a scene first."))?;
        if game.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "A fight is running; a scene is carried once it is over.",
            ));
        }
        if self.campaign.is_some() {
            return refused("A caravan's road decides its scenes; none is carried.".into());
        }
        if game.scene_id() == scene_id || self.left_scenes.contains_key(scene_id) {
            return refused(format!(
                "The party has been in {scene_id}, so it is not carried."
            ));
        }
        let away = self.left_scenes.values().flat_map(|l| &l.carried);
        let mut carried = self.carried.iter().chain(away.map(|c| &c.scene_id));
        if carried.any(|c| c == scene_id) {
            return refused(format!("{scene_id} was carried already."));
        }
        let file = scene::read(&self.data_dir, scene_id)?;
        if scene::hazards_differ(game.hazards(), &file) {
            return Err(error(
                ErrorCode::BadScene,
                format!("{scene_id} has a hazard by the id of another one here."),
            ));
        }
        self.game_mut()?.take_in(&file);
        self.carried.push(file.id);
        self.decided = true;
        Ok(CommandResult::CarryScene {
            state: self.state_for(viewer)?,
        })
    }

    /// A person two scenes have is one person: what was healed or hurt here is so wherever an
    /// earlier visit left them (API-128).
    fn people_as_they_are(&mut self) {
        let Some(game) = &self.game else { return };
        let people = game.people_now();
        for left in self.left_scenes.values_mut() {
            left_as_they_are(left, &people);
        }
    }

    /// The scenes as the party left them, for a session that goes on with this one (API-128).
    /// The one it stands in is as it is now, when it was there before: a thing picked up on this
    /// visit is in the roster and lies there no more. At a first visit it is written down only
    /// for what the scene's file doesn't know: an ending reached, a scene carried into it
    /// (API-129), or a prisoner the party brought, whom no roster keeps.
    fn scenes_to_go_on(&self) -> Vec<LeftScene> {
        let Some(game) = &self.game else {
            return self.left_scenes.values().cloned().collect();
        };
        let here = game.scene_id();
        let people = game.people_now();
        let others = self.left_scenes.values().filter(|l| l.scene_id != here);
        let mut scenes: Vec<LeftScene> = others.cloned().collect();
        for left in &mut scenes {
            left_as_they_are(left, &people);
        }
        let was = self.left_scenes.get(here);
        let told = !self.carried.is_empty()
            || !self.reached(here).is_empty()
            || self.somebody_brought(game);
        if was.is_some() || told && self.campaign.is_none() {
            let mut now = game.as_it_stands(was);
            self.tells_what_ended(&mut now);
            scenes.push(now);
        }
        scenes.sort_by(|a, b| a.scene_id.cmp(&b.scene_id));
        scenes
    }

    /// Whether somebody stands in `game`'s scene whom its file doesn't place and who is not of
    /// the party: a prisoner the party led in, say.
    fn somebody_brought(&self, game: &Game) -> bool {
        scene::read(&self.data_dir, game.scene_id()).is_ok_and(|file| {
            let spawned = file.spawns.iter().flat_map(|s| &s.creatures);
            let placed: std::collections::HashSet<&str> = file
                .creatures
                .iter()
                .chain(spawned)
                .map(|c| c.handle.0.as_str())
                .collect();
            game.strangers().any(|who| !placed.contains(who))
        })
    }

    /// Whether the party left this person tied, given up or down in another scene, so they can't
    /// be in `scene_id` (API-128). The scene the party is `leaving` counts as it is now, not as
    /// an earlier visit left it.
    fn kept_elsewhere(&self, scene_id: &str, leaving: Option<&LeftScene>, npc: &str) -> bool {
        let now = leaving.map(|l| l.scene_id.as_str());
        let others = self
            .left_scenes
            .values()
            .filter(|l| l.scene_id != scene_id && Some(l.scene_id.as_str()) != now);
        others.chain(leaving).flat_map(|l| &l.creatures).any(|c| {
            c.placed.npc.as_deref() == Some(npc)
                && (c.placed.bound.is_some() || c.yielded || c.life != LeftLife::Up)
        })
    }

    /// The characters a load builds from: those the party left in the scene it comes back to, as
    /// they were then (API-128), those built so before, and the roster's. Whoever comes with the
    /// `party` was built already, and an earlier visit's record of them is older than that.
    fn characters(
        &self,
        again: Option<&LeftScene>,
        party: &[Handle],
    ) -> Vec<nat20_api_contract::RosterCharacter> {
        let stayed = again.iter().flat_map(|left| &left.creatures);
        let stayed = stayed.filter(|c| !party.contains(&c.placed.handle));
        let mut all: Vec<_> = stayed.filter_map(|c| c.character.clone()).collect();
        let roster = self.roster.iter().flat_map(|r| &r.characters);
        for saved in self.rebuilt.iter().chain(roster) {
            if !all.iter().any(|c| c.handle == saved.handle) {
                all.push(saved.clone());
            }
        }
        all
    }

    /// The session keeps `left`, the party's dead a load left where they fell (API-122), for
    /// its roster. In a caravan only its own Blades are the party: an ally who fought beside it
    /// is not saved.
    fn keep_fallen(&mut self, left: Vec<nat20_api_contract::RosterCharacter>) {
        for gone in left {
            let ours = self.campaign.as_ref().is_none_or(|c| {
                let saved = self.roster.iter().flat_map(|r| &r.characters);
                c.party.contains(&gone.handle) || saved.into_iter().any(|r| r.handle == gone.handle)
            });
            if ours {
                self.fallen.retain(|f| f.handle != gone.handle);
                self.fallen.push(gone);
            }
        }
    }

    /// The Hit Points of every person of the story as the party leaves the scene (API-126), on
    /// top of those left in earlier ones.
    fn wounds_now(&self) -> HashMap<String, u32> {
        let mut wounds = self.wounds.clone();
        let Some(game) = &self.game else {
            return wounds;
        };
        for (handle, npc) in &self.card_npcs {
            match game.npc_now(handle).filter(|now| now.alive) {
                Some(now) if now.hp < now.max_hp => wounds.insert(npc.clone(), now.hp),
                Some(_) => wounds.remove(npc),
                None => None,
            };
        }
        wounds
    }

    /// Gives each person the new scene places the Hit Points they were left with. Whoever came
    /// with the `party` has them already.
    fn keep_wounds(&mut self, party: &[Handle]) {
        let Some(game) = self.game.as_mut() else {
            return;
        };
        game.remember_wounds(self.wounds.clone());
        for (handle, npc) in &self.card_npcs {
            if !party.iter().any(|p| p.0 == *handle) {
                game.keep_wound(handle, Some(npc));
            }
        }
    }

    /// A night heals the people of the story as it heals the `party` (API-126): those left in
    /// earlier scenes, and those here.
    fn sleep_wounds_off(&mut self, party: &[Handle]) {
        self.wounds.clear();
        let rested = |c: &&mut LeftCreature| c.life == LeftLife::Up && c.injury.is_none();
        let away = self.left_scenes.values_mut();
        for c in away.flat_map(|l| &mut l.creatures).filter(rested) {
            c.hp = None;
        }
        let Some(game) = self.game.as_mut() else {
            return;
        };
        game.remember_wounds(HashMap::new());
        for handle in self.card_npcs.keys() {
            if !party.iter().any(|p| p.0 == *handle) {
                game.sleep_wound_off(handle);
            }
        }
    }

    /// Keeps the scene just left, and who was built again from the record of the one entered
    /// (API-128).
    fn keep_left(
        &mut self,
        leaving: Option<LeftScene>,
        again: Option<&LeftScene>,
        party: &[Handle],
    ) {
        let built = again.iter().flat_map(|left| &left.creatures);
        let built = built.filter(|c| !party.contains(&c.placed.handle));
        for character in built.filter_map(|c| c.character.clone()) {
            self.rebuilt.retain(|r| r.handle != character.handle);
            self.rebuilt.push(character);
        }
        let carried = again.iter().flat_map(|left| &left.carried);
        self.carried = carried.map(|c| c.scene_id.clone()).collect();
        if let Some(leaving) = leaving {
            self.came_to = None;
            self.left_scenes.insert(leaving.scene_id.clone(), leaving);
        }
    }

    /// `enter_scene`, with the captives in `released` let go first. Every captive the party
    /// does not take along gets its `left_behind` (API-118).
    fn leave_for(
        &mut self,
        scene: &SceneFile,
        again: Option<&LeftScene>,
        party: &[Handle],
        released: &[Handle],
    ) -> Result<(), ApiError> {
        let left = match &self.game {
            Some(game) => game.left_behind(party, released)?,
            None => Vec::new(),
        };
        let leaving = self.leaving(&scene.id, party, released);
        let came = self.coming(&scene.id, party);
        let from = self.game.as_ref().map(|g| g.scene_id().to_owned());
        // The party's dead whom this load leaves where they fell (API-122).
        let left_here = match &self.game {
            Some(game) => game.fallen_left(party),
            None => Vec::new(),
        };
        let scene = self.without_the_dead(scene, again, leaving.as_ref(), &left_here, party);
        let rolled = self.rolled_elsewhere(&scene.id, leaving.as_ref());
        let wounds = self.wounds_now();
        let scene = scene.as_ref();
        // The place NPCs stay as the party leaves them (API-48); a refused load puts the
        // campaign back as it was.
        let campaign_before = self.campaign.clone();
        self.npcs_leave();
        match Game::load(
            self.game.take(),
            scene,
            party,
            &self.characters(again, party),
            again,
        ) {
            Ok(mut game) => {
                if let Some(left) = &mut self.left {
                    game.keep_flags(std::mem::take(&mut left.flags));
                }
                game.rolled_before(&rolled);
                self.game = Some(game);
                self.npcs_here.clear();
                self.keep_fallen(left_here);
                self.keep_left(leaving, again, party);
                self.came = came;
            }
            Err((previous, e)) => {
                self.game = previous;
                self.campaign = campaign_before;
                return Err(e);
            }
        }
        // What ran out on the way (ten minutes pass between scenes) is logged right before
        // `scene_loaded`.
        self.push_entries();
        for captive in left {
            self.push_in(from.clone(), Pending::public(None, captive));
        }
        // Roll keys are per scene; the old scene's rolls are never cited again.
        self.roll_keys.clear();
        // So are creature handles: a card fight's named NPC who lived through it stays behind,
        // and a new creature with the same handle here is not them (ENG-36). One carried in
        // with the party is still that person, and their death here is still theirs.
        self.card_npcs
            .retain(|handle, _| party.iter().any(|p| p.0 == *handle));
        self.wagon_fight = None;
        // A scene creature that is a person of the story writes `killed_<npc>` as a card
        // fight's does (API-57).
        self.card_npcs.extend(
            scene
                .creatures
                .iter()
                .chain(scene.spawns.iter().flat_map(|s| s.creatures.iter()))
                .filter_map(|c| c.npc.clone().map(|npc| (c.handle.0.clone(), npc))),
        );
        self.last_blow.clear();
        self.wounds = wounds;
        self.keep_wounds(party);
        self.last_actor = None;
        self.driven = Default::default();
        self.decided = true;
        self.push(Pending::public(
            None,
            EventKind::SceneLoaded {
                scene_id: scene.id.clone(),
                mode: Mode::Explore,
            },
        ));
        if again.is_none() {
            self.pick_variant(&scene.stands);
        }
        self.npcs_arrive()?;
        // What every way into the scene shares, by the party carried in, after the people here
        // have arrived so they are the ones who saw it. A captive or a rescued neighbour brought
        // along did none of it.
        let game = self.game_mut()?;
        let by: Vec<String> = party
            .iter()
            .filter(|h| game.is_of_the_party(&h.0))
            .map(|h| h.0.clone())
            .collect();
        let missing = |who: &String| !self.came.contains(who);
        let withheld = scene.on_load_unless.iter().any(|d| self.remembers(d))
            || scene.on_load_with.as_ref().is_some_and(missing);
        for deed in scene.on_load.iter().filter(|_| !withheld) {
            self.remember(deed, by.clone());
        }
        // The days since the party's last session at a site pass once, with its first scene.
        let dawns = self
            .site
            .as_mut()
            .map_or(0, |s| std::mem::take(&mut s.dawns));
        self.game_mut()?.dawn(dawns);
        if let Some(left) = self.left.take() {
            self.game_mut()?.keep_dead(&left.dead);
        }
        let rides = std::mem::take(&mut self.rides);
        self.game_mut()?.keep_dead(&rides);
        self.push_entries();
        Ok(())
    }

    /// Pays the escort's wages from the merchant's purse (API-47): one `wage` ledger entry per
    /// Blade, each logged before the next. The world has already taken the coin from the purse.
    pub(super) fn pay_wages(
        &mut self,
        wages: Vec<nat20_world::Wage>,
        reason: LedgerReason,
    ) -> Result<(), ApiError> {
        let Some((merchant, purse_now)) = self.campaign.as_ref().and_then(|c| c.merchant_purse())
        else {
            return Ok(());
        };
        if wages.is_empty() {
            return Ok(());
        }
        // The merchant's account opens with what the purse held before this batch.
        let batch: u64 = wages.iter().map(|w| u64::from(w.copper)).sum();
        if let Ok(holder) = merchant.parse::<Holder>() {
            self.ledger.open_account(
                holder,
                Holdings {
                    copper: i64::try_from(purse_now + batch).unwrap_or(i64::MAX),
                    ..Holdings::default()
                },
            );
        }
        for wage in wages {
            self.game_mut()?
                .receive(&merchant, &wage.blade, wage.copper, reason)?;
            self.push_entries();
        }
        self.check_merchant();
        Ok(())
    }

    /// Once no card is on the table and no fight is running (ENG-35): draws the arrival pile of
    /// a place the last leg reached, if it waits, and then, with that card decided too, settles
    /// the escort when the caravan stands at its destination. Called right after the arriving
    /// leg, and once a card is decided or its fight is over. Returns whether this call settled it.
    pub(super) fn settle_if_arrived(&mut self) -> Result<bool, ApiError> {
        if !self.card_free() {
            return Ok(false);
        }
        // A fight ended with the caravan's NPC owner dead: the death card comes before any
        // travel, rest or pay (ENG-49, rule M1).
        if self
            .campaign
            .as_mut()
            .and_then(|c| c.world.put_death_card())
            .is_some()
        {
            self.show_card()?;
            if !self.card_free() {
                return Ok(false);
            }
        }
        if let Some(place) = self.arrival_due.take() {
            self.draw_card(|world, dice| world.draw_on_arrival(&place, dice))?;
            if !self.card_free() {
                return Ok(false);
            }
        }
        let Some(campaign) = self.campaign.as_ref() else {
            return Ok(false);
        };
        let Some(place) = campaign.world.place_here().map(str::to_owned) else {
            return Ok(false);
        };
        self.escort_arrive(&place)
    }

    /// Whether no card is offered or on the table and no fight is running.
    fn card_free(&self) -> bool {
        self.campaign
            .as_ref()
            .is_some_and(|c| !c.world.state.deck.waiting())
            && !self.game.as_ref().is_some_and(|g| g.mode() == Mode::Combat)
    }

    /// Whether the escort contract is done.
    fn escort_done(&self) -> bool {
        self.campaign
            .as_ref()
            .and_then(|c| c.world.state.escort.as_ref())
            .is_some_and(|e| e.done)
    }

    /// The caravan arrived at `place`: at the escort's destination, the Blades are paid what
    /// they are owed and `escort_settled` is logged. Returns whether this arrival settled the
    /// contract.
    fn escort_arrive(&mut self, place: &str) -> Result<bool, ApiError> {
        let Some(campaign) = self.campaign.as_mut() else {
            return Ok(false);
        };
        let settled_before = campaign.world.state.escort.as_ref().is_some_and(|e| e.done);
        let game = self.game.as_ref();
        let wages = campaign.escort_arrive(place, |b| game.is_some_and(|g| g.is_dead(b)));
        let settled = campaign.world.state.escort.as_ref().is_some_and(|e| e.done);
        // Whose purse paid (ENG-49, rule M4): the owner's, a dead owner's carried in, or none.
        let purse = if !campaign.world.owner_dead() {
            ArrivalPurse::Owner
        } else if campaign
            .world
            .state
            .escort
            .as_ref()
            .is_some_and(|e| e.purse_shared)
        {
            ArrivalPurse::Shared
        } else {
            ArrivalPurse::Carried
        };
        self.pay_wages(wages, LedgerReason::Wage)?;
        if settled && !settled_before {
            self.push(Pending::public(
                None,
                EventKind::EscortSettled {
                    destination: place.to_owned(),
                    purse,
                },
            ));
        }
        Ok(settled && !settled_before)
    }

    /// Writes back every place NPC placed in the current scene, as core holds them now.
    fn npcs_leave(&mut self) {
        let (Some(campaign), Some(game)) = (self.campaign.as_mut(), self.game.as_ref()) else {
            return;
        };
        for id in &self.npcs_here {
            if let Some(now) = game.npc_now(id) {
                campaign.left(id, now);
            }
        }
    }

    /// Places the living NPCs of the place the party is in, when the scene is that place's
    /// (API-48), and marks them met. An NPC with no free spot near their anchor is not there
    /// this time: the scene has already loaded, so nothing is refused.
    fn npcs_arrive(&mut self) -> Result<(), ApiError> {
        let (Some(campaign), Some(game)) = (self.campaign.as_mut(), self.game.as_mut()) else {
            return Ok(());
        };
        // A scene creature that is a roster person of the world (the Mill's reeve on a Wend
        // campaign) is met and kept as the place NPCs are: the world writes back how they
        // leave. In handle order, so a replay meets them in the same order.
        let mut placed: Vec<&String> = self
            .card_npcs
            .iter()
            .filter(|(handle, npc)| handle == npc && game.has_creature(handle))
            .map(|(handle, _)| handle)
            .filter(|h| campaign.world.state.npcs.contains_key(h.as_str()))
            .filter(|h| !self.npcs_here.contains(h))
            .collect();
        placed.sort();
        for handle in placed {
            campaign.met(handle);
            self.npcs_here.push(handle.clone());
        }
        for npc in campaign.npcs_to_place(game.scene_id()) {
            if game.has_creature(&npc.id) {
                continue;
            }
            if let Err(e) = game.place_npc(
                &npc.id,
                &npc.monster,
                npc.side,
                &npc.anchor,
                &npc.name,
                &npc.carries,
                npc.hp,
            ) {
                crate::log::log_line!("npc: {} is not placed: {}", npc.id, e.message);
                continue;
            }
            campaign.met(&npc.id);
            self.npcs_here.push(npc.id);
        }
        self.push_entries();
        Ok(())
    }

    /// Starts the living world from the pack's `campaign.json` (API-41). The DM's command, once,
    /// with the party in the current scene.
    pub fn start_campaign(
        &mut self,
        party: &[Handle],
        human: Option<&Handle>,
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        self.check_campaign_start(party, human, viewer)?;
        self.campaign = Some(Campaign::read(
            &self.data_dir,
            party.to_vec(),
            human.map(|h| h.0.clone()),
            self.roster.as_ref().and_then(|r| r.world.as_ref()),
        )?);
        self.go_to_start(party)?;
        self.keep_contract_start();
        self.tell_trip()?;
        // The escort's advance (API-47).
        let due = self
            .campaign
            .as_mut()
            .map(|c| std::mem::take(&mut c.due))
            .unwrap_or_default();
        self.pay_wages(due, LedgerReason::Wage)?;
        // A roster saved with the NPC owner dead and the death card never put (a save from
        // before ENG-49): it comes now, before any travel or rest (rule M1).
        if self
            .campaign
            .as_mut()
            .and_then(|c| c.world.put_death_card())
            .is_some()
        {
            self.show_card()?;
        }
        Ok(CommandResult::StartCampaign {
            state: self.state_for(viewer)?,
        })
    }

    /// Why the campaign can't start now, if it can't.
    fn check_campaign_start(
        &mut self,
        party: &[Handle],
        human: Option<&Handle>,
        viewer: &Viewer,
    ) -> Result<(), ApiError> {
        if *viewer != Viewer::Dm {
            return Err(error(
                ErrorCode::NotVisible,
                "start_campaign is the game's setup command; send it as dm.",
            ));
        }
        if let Some(site) = &self.site {
            return Err(error(
                ErrorCode::BadRequest,
                format!(
                    "This session is played at {} on the {} map, with no campaign; save the roster and start the campaign in a new session.",
                    site.place, site.map
                ),
            ));
        }
        if self.campaign.is_some() {
            return Err(error(
                ErrorCode::BadRequest,
                "A campaign is already running in this session.",
            ));
        }
        let game = self.game_mut()?;
        if game.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "A fight is running; the campaign starts out of combat.",
            ));
        }
        if party.is_empty() {
            return Err(error(
                ErrorCode::BadRequest,
                "The party needs at least one creature.",
            ));
        }
        let mut seen = std::collections::HashSet::new();
        for handle in party {
            if !seen.insert(&handle.0) {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!("The party lists {} twice.", handle.0),
                ));
            }
            if !game.has_creature(&handle.0) {
                return Err(error(
                    ErrorCode::UnknownCreature,
                    format!("There is no creature {} in this scene.", handle.0),
                ));
            }
        }
        if let Some(human) = human
            && !party.contains(human)
        {
            return Err(error(
                ErrorCode::BadRequest,
                format!("The human's creature {} is not in the party.", human.0),
            ));
        }
        Ok(())
    }

    /// Brings the party to the scene of the place the campaign starts at. Nothing starts on a
    /// refusal.
    fn go_to_start(&mut self, party: &[Handle]) -> Result<(), ApiError> {
        // A roster's world may have left the caravan elsewhere (API-45): the party goes to the
        // scene of where it is. Otherwise the start place's NPCs join the scene the party is in,
        // when it is the place's.
        let here = self
            .campaign
            .as_ref()
            .map(|c| c.scene_at(&c.world.state.at))
            .unwrap_or_default();
        if self.game.as_ref().is_none_or(|g| g.scene_id() == here) {
            return self.npcs_arrive();
        }
        let entered =
            scene::read(&self.data_dir, &here).and_then(|scene| self.enter_scene(&scene, party));
        if entered.is_err() {
            self.campaign = None;
        }
        entered
    }

    /// A new contract keeps the party and the world it started from (API-51), before the
    /// advance is paid, so playing it again pays it again.
    fn keep_contract_start(&mut self) {
        if let Some(campaign) = self.campaign.as_ref()
            && !campaign.resumed
        {
            let characters = self
                .game
                .as_ref()
                .map(|g| g.roster_characters(Some(campaign.party.as_slice())))
                .unwrap_or_default();
            self.contract_start = Some(RosterStart {
                characters,
                // A saved world of another map was not taken up (`Campaign::read`), so this
                // contract started from its own file: keep none.
                world: self
                    .roster
                    .as_ref()
                    .and_then(|r| r.world.clone())
                    .filter(|w| w.map == campaign.map_id),
            });
        }
    }

    /// The trip from where the last contract ended, told in one line (API-51, ENG-37).
    fn tell_trip(&mut self) -> Result<(), ApiError> {
        if let Some(carried) = self.campaign.as_ref().and_then(|c| c.carried.clone()) {
            self.push(Pending::public(
                None,
                EventKind::TripToStart {
                    from: carried.from,
                    days: carried.days,
                },
            ));
            // The contract starts in the morning of the day after the trip.
            self.game_mut()?.dawn(carried.days + 1);
            self.sleep_wounds_off(&[]);
            self.push_entries();
        }
        Ok(())
    }

    /// The checks `travel` and `rest_night` share: a campaign runs, the viewer is the actor and
    /// drives the caravan, no fight runs, and the whole party is in the scene.
    fn driver_check(
        &self,
        actor: &str,
        viewer: &Viewer,
        command: &str,
    ) -> Result<&Campaign, ApiError> {
        let Some(campaign) = self.campaign.as_ref() else {
            return Err(error(
                ErrorCode::NoCampaign,
                "No campaign is running; the game starts one with start_campaign.",
            ));
        };
        if *viewer != Viewer::Creature(actor.to_owned()) {
            return Err(rejected(
                RejectReason::NotDriver,
                format!("{command} is the caravan's call: its driver sends it as themselves."),
            ));
        }
        if !campaign.world.state.deck.offered.is_empty() {
            return Err(rejected(
                RejectReason::CardPending,
                format!(
                    "A road card is being chosen; {command} waits until the DM picks it (pick_card)."
                ),
            ));
        }
        if campaign.world.state.deck.pending.is_some() {
            return Err(rejected(
                RejectReason::CardPending,
                format!(
                    "A road card waits for its decision; {command} waits until every seat has spoken (choose_card)."
                ),
            ));
        }
        if !campaign.drives(actor) {
            return Err(rejected(
                RejectReason::NotDriver,
                format!(
                    "{actor} does not decide where the caravan goes; the caravan owner {} does.",
                    campaign.world.state.caravan.owner
                ),
            ));
        }
        let game = self
            .game
            .as_ref()
            .ok_or_else(|| error(ErrorCode::NoScene, "Load a scene first."))?;
        if game.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "A fight is running; the caravan moves on once it is over.",
            ));
        }
        if let Some(open) = game.open_choice() {
            return Err(rejected(
                RejectReason::LevelUpOpen,
                format!("{open} is open; {command} waits until it is answered."),
            ));
        }
        if let Some(missing) = campaign.party.iter().find(|h| !game.has_creature(&h.0)) {
            return Err(error(
                ErrorCode::UnknownCreature,
                format!("{} of the party is not in this scene.", missing.0),
            ));
        }
        Ok(campaign)
    }

    /// Spends the night (API-42): pays the inn or eats the caravan's rations, ends the day
    /// through core (the Malnutrition save), takes the Long Rest through core, and moves the
    /// clock to dawn. Nothing changes on a refusal.
    pub fn rest_night(
        &mut self,
        actor: &str,
        lodging: Lodging,
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        let campaign = self.driver_check(actor, viewer, "rest_night")?;
        let party = campaign.party.clone();
        let mut next = campaign.clone();
        let fed = match lodging {
            Lodging::Inn => {
                let Some(price) = campaign.inn_here() else {
                    return Err(rejected(
                        RejectReason::NoInn,
                        "There is no inn here; make camp instead.",
                    ));
                };
                let game = self
                    .game
                    .as_ref()
                    .ok_or_else(|| error(ErrorCode::NoScene, "Load a scene first."))?;
                for handle in &party {
                    if game.purse_total_cp(&handle.0)? < u64::from(price) {
                        return Err(rejected(
                            RejectReason::InsufficientFunds,
                            format!(
                                "{} cannot pay the inn's {price} cp for the night; make camp instead.",
                                handle.0
                            ),
                        ));
                    }
                }
                party.len()
            }
            Lodging::Camp => {
                let held = campaign.world.state.caravan.total(world::RATIONS) as usize;
                let eaten = held.min(party.len());
                next.world
                    .state
                    .caravan
                    .unload_anywhere(world::RATIONS, eaten as u32)
                    .map_err(|e| error(ErrorCode::Internal, format!("{e:?}")))?;
                eaten
            }
        };
        let minutes = next.world.night_minutes();
        next.world.pass_night(minutes);
        let price = campaign.inn_here().unwrap_or(0);
        if lodging == Lodging::Inn {
            // One payment at a time, each logged before the next, so the coin trial balance
            // (AGT-78) holds after every entry.
            for handle in &party {
                self.game_mut()?
                    .pay_world(&handle.0, price, LedgerReason::Inn)?;
                self.push_entries();
            }
        }
        let game = self.game_mut()?;
        let mut hungry = Vec::new();
        for (i, handle) in party.iter().enumerate() {
            let food = if i < fed { DAYS_FOOD_QUARTER_LB } else { 0 };
            if !game.end_of_day(&handle.0, food)? {
                hungry.push(handle.clone());
            }
        }
        let (rested, not_rested) = game.night(&party, minutes, world::LONG_REST_MINUTES)?;
        game.dawn(1);
        // A day of service for each Blade who is not dead (API-47).
        next.escort_night(|b| game.is_dead(b));
        self.sleep_wounds_off(&party);
        self.campaign = Some(next);
        self.push_entries();
        let night = NightView {
            actor: Handle(actor.to_owned()),
            lodging,
            minutes,
            rested,
            not_rested,
            hungry,
        };
        self.push(Pending::public(
            None,
            EventKind::Night {
                night: night.clone(),
            },
        ));
        if lodging == Lodging::Camp {
            self.draw_card(|world, dice| world.draw_at_night(dice))?;
        }
        Ok(CommandResult::RestNight {
            night,
            state: self.state_for(viewer)?,
        })
    }

    /// Ends the scene on one of its written endings at the DM's call (API-79): `scene_ended`
    /// (DM only), the ending's deed by the party in the scene, then each party character's
    /// story XP. Each ending once per session, and never once the world remembers its deed.
    /// Nothing changes on a refusal.
    pub fn end_scene(&mut self, ending: &str, viewer: &Viewer) -> Result<CommandResult, ApiError> {
        if *viewer != Viewer::Dm {
            return Err(error(
                ErrorCode::NotVisible,
                "end_scene is the DM's call; send it as dm.",
            ));
        }
        let game = self
            .game
            .as_ref()
            .ok_or_else(|| error(ErrorCode::NoScene, "Load a scene first."))?;
        if game.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "A fight is running; the scene ends once it is over.",
            ));
        }
        let here = game.scene_id().to_owned();
        let Some((scene_id, written)) = self.written_ending(&here, ending)? else {
            return Err(error(
                ErrorCode::UnknownEnding,
                format!("The scene {here} has no ending {ending}."),
            ));
        };
        let key = format!("{scene_id}/{ending}");
        if self.endings_reached.contains(&key)
            || written
                .remember
                .as_deref()
                .is_some_and(|d| self.remembers(d))
        {
            return Err(rejected(
                RejectReason::EndingTaken,
                format!("The ending {ending} was already reached; its story XP is given once."),
            ));
        }
        self.endings_reached.insert(key);
        self.push(Pending {
            round: None,
            visibility: Visibility::Dm,
            kind: EventKind::SceneEnded {
                ending: ending.to_owned(),
            },
        });
        let (xp, party) = self.game_mut()?.award_story_xp(written.xp);
        if let Some(deed) = &written.remember {
            self.remember(deed, party);
        }
        for entry in xp {
            self.push(entry);
        }
        self.decided = true;
        Ok(CommandResult::EndScene {
            ending: ending.to_owned(),
            state: self.state_for(viewer)?,
        })
    }

    /// The ending `id` of the scene `here`, or of one carried into it (API-129), with the scene
    /// whose ending it is.
    fn written_ending(
        &self,
        here: &str,
        id: &str,
    ) -> Result<Option<(String, nat20_api_contract::SceneEnding)>, ApiError> {
        for scene_id in std::iter::once(here).chain(self.carried.iter().map(String::as_str)) {
            let file = scene::read(&self.data_dir, scene_id)?;
            if let Some(written) = file.endings.into_iter().find(|e| e.id == id) {
                return Ok(Some((scene_id.to_owned(), written)));
            }
        }
        Ok(None)
    }

    /// Lets time pass out of combat at the DM's call (API-50): the world clock and the day's
    /// travel move as a road card's lost time moves them, and core's time with them, so
    /// effects that run out end. Never past midnight. Nothing changes on a refusal.
    pub fn pass_time(
        &mut self,
        span: TimeSpan,
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        if *viewer != Viewer::Dm {
            return Err(error(
                ErrorCode::NotVisible,
                "pass_time is the DM's call; send it as dm.",
            ));
        }
        let Some(campaign) = self.campaign.as_ref() else {
            return Err(error(
                ErrorCode::NoCampaign,
                "No campaign is running; the game starts one with start_campaign.",
            ));
        };
        if campaign.world.state.deck.waiting() {
            return Err(rejected(
                RejectReason::CardPending,
                "A road card waits for its decision; time passes once it is picked (pick_card) and every seat has spoken (choose_card).",
            ));
        }
        let clock = campaign.world.state.clock;
        let game = self
            .game
            .as_ref()
            .ok_or_else(|| error(ErrorCode::NoScene, "Load a scene first."))?;
        if game.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "A fight is running; inside it time goes by turns.",
            ));
        }
        if let Some(open) = game.open_choice() {
            return Err(rejected(
                RejectReason::LevelUpOpen,
                format!("{open} is open; pass_time waits until it is answered."),
            ));
        }
        // Time passes for the whole party or not at all, as on travel and rest_night (Copilot on
        // table #295): a party member left out of the scene would keep a stale core clock.
        if let Some(missing) = campaign.party.iter().find(|h| !game.has_creature(&h.0)) {
            return Err(error(
                ErrorCode::UnknownCreature,
                format!("{} of the party is not in this scene.", missing.0),
            ));
        }
        let minutes = match span {
            TimeSpan::ShortWhile => 30,
            TimeSpan::Hour => 60,
            TimeSpan::Watch => clock.minutes_to_next_watch(),
        };
        if minutes >= clock.minutes_to_midnight() {
            return Err(rejected(
                RejectReason::NightFalls,
                "That runs past midnight: the day is over, and the party spends the night with rest_night.",
            ));
        }
        let campaign = self.campaign.as_mut().expect("checked above");
        campaign.world.delay(minutes);
        let clock = clock_view(campaign.world.state.clock);
        self.game_mut()?.pass_minutes(minutes);
        self.push_entries();
        self.push(Pending::public(
            None,
            EventKind::TimePassed { minutes, clock },
        ));
        Ok(CommandResult::PassTime {
            minutes,
            state: self.state_for(viewer)?,
        })
    }

    /// Travels one leg (API-41): the world moves on, core's time with it, and the scene the
    /// leg ends in loads with the party.
    pub fn travel(
        &mut self,
        actor: &str,
        to: Option<&str>,
        pace: Pace,
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        let campaign = self.driver_check(actor, viewer, "travel")?;
        let (next, leg) = campaign.plan_leg(to, pace)?;
        let party = campaign.party.clone();
        let mut moved = campaign.clone();
        moved.world = next;
        let scene = scene::read(&self.data_dir, &moved.scene_at(&moved.world.state.at))?;
        // The scene change's own ten minutes count toward the leg.
        let on_the_way = leg.minutes.saturating_sub(10);
        let view = moved.leg_view(actor, &leg);
        let found = leg
            .discovered
            .then(|| moved.world.map.place(&leg.toward).map(|p| p.name.clone()))
            .flatten();
        self.campaign = Some(moved);
        if let Some(game) = self.game.as_mut() {
            game.morning_over();
            game.pass_minutes(on_the_way);
        }
        self.push_entries();
        self.push(Pending::public(
            None,
            EventKind::Traveled { leg: view.clone() },
        ));
        if let Some(name) = found {
            self.push(Pending::public(
                None,
                EventKind::PlaceDiscovered {
                    place: leg.toward.clone(),
                    name,
                },
            ));
        }
        self.enter_scene(&scene, &party)?;
        // A leg's road card comes first, on the road; a leg that ends at a place then draws the
        // place's arrival card, in its scene and before the pay, once the road card is decided
        // and any fight it started is over (ENG-35, `settle_if_arrived`). At the destination the
        // escort settles only once both are, so a roster saved in between keeps the contract
        // under way with the card on the table. After the contract, the caravan goes nowhere.
        if !self.escort_done() {
            let road = leg.road.clone();
            if leg.arrived {
                self.arrival_due = Some(leg.toward.clone());
            }
            self.draw_card(|world, dice| world.draw_after_leg(&road, dice))?;
        }
        if leg.arrived {
            self.settle_if_arrived()?;
        }
        Ok(CommandResult::Travel {
            leg: view,
            state: self.state_for(viewer)?,
        })
    }

    pub fn start_combat(
        &mut self,
        encounter_id: &str,
        alerted: bool,
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        let game = self.game_mut()?;
        let result = if alerted {
            game.start_combat_alerted(encounter_id)
        } else {
            game.start_combat(encounter_id)
        };
        self.after_decision(result)?;
        Ok(CommandResult::StartCombat {
            state: self.state_for(viewer)?,
        })
    }

    /// `mention`: the DM's narration named people of the roster (API-58). Each one with the
    /// party who is not yet in the scene stands in it from now on; a fight places nobody.
    /// Logs `npc_named` (DM only).
    pub fn mention(&mut self, npcs: &[String], viewer: &Viewer) -> Result<CommandResult, ApiError> {
        if *viewer != Viewer::Dm {
            return Err(error(
                ErrorCode::NotVisible,
                "mention is the DM's word; send it as dm.",
            ));
        }
        let Some(campaign) = self.campaign.as_ref() else {
            return Err(error(
                ErrorCode::NoCampaign,
                "No campaign is running, so the world has no roster to name.",
            ));
        };
        if npcs.is_empty() {
            return Err(error(
                ErrorCode::BadRequest,
                "A mention names at least one person.",
            ));
        }
        for (i, id) in npcs.iter().enumerate() {
            if npcs[..i].contains(id) {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!("{id} is named twice."),
                ));
            }
            if !campaign.knows_npc(id) {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!("{id} is not a person of the world's roster."),
                ));
            }
        }
        let mut placed = Vec::new();
        let (Some(campaign), Some(game)) = (self.campaign.as_mut(), self.game.as_mut()) else {
            return Err(error(ErrorCode::NoScene, "No scene is loaded."));
        };
        if game.mode() != Mode::Combat {
            let first = game.anchors().first().map(|a| a.id.clone());
            for id in npcs {
                if game.has_creature(id) {
                    continue;
                }
                let Some(npc) = first
                    .as_deref()
                    .and_then(|first| campaign.mention_placement(id, game.scene_id(), first))
                else {
                    continue;
                };
                if let Err(e) = game.place_npc(
                    &npc.id,
                    &npc.monster,
                    npc.side,
                    &npc.anchor,
                    &npc.name,
                    &npc.carries,
                    npc.hp,
                ) {
                    crate::log::log_line!("mention: {id} is not placed: {}", e.message);
                    continue;
                }
                self.npcs_here.push(id.clone());
                placed.push(Handle(id.clone()));
            }
        }
        // Everyone at the table now knows them (rule N4): seen if they stand here, else heard of.
        for id in npcs {
            if game.has_creature(id) {
                campaign.met(id);
            } else {
                campaign.heard_of(id);
            }
        }
        self.push_entries();
        self.push(Pending {
            round: None,
            visibility: Visibility::Dm,
            kind: EventKind::NpcNamed {
                npcs: npcs.to_vec(),
                placed,
            },
        });
        Ok(CommandResult::Mention {
            state: self.state_for(viewer)?,
        })
    }

    /// Starts a fight among creatures present that no authored encounter fits (API-34), under
    /// the terms the DM names (API-65).
    pub fn start_fight(
        &mut self,
        command: &Command,
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        let Command::StartFight {
            participants,
            surprised,
            surrender,
            end_reasons,
            on_end,
        } = command
        else {
            unreachable!("the server dispatches start_fight here");
        };
        let result = self.game_mut()?.start_fight(
            participants,
            FightTerms {
                surprised: *surprised,
                surrender: surrender.clone(),
                end_reasons: end_reasons.clone(),
                on_end: on_end.clone(),
            },
        );
        self.after_decision(result)?;
        Ok(CommandResult::StartFight {
            state: self.state_for(viewer)?,
        })
    }

    /// Ends the running fight for a reason its encounter allows. Outside combat, including after
    /// a fight ended by itself, there is nothing to end.
    pub fn end_combat(
        &mut self,
        reason: EndCombatReason,
        why: Option<&StandDownWhy>,
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        if let Some(why) = why {
            if reason != EndCombatReason::Truce {
                return Err(error(
                    ErrorCode::BadRequest,
                    "Only a truce says why: the other ends are the scene's.",
                ));
            }
            self.check_why(why)?;
        }
        let game = self.game_mut()?;
        if game.mode() == Mode::Explore {
            let message = if matches!(game.wait(), Wait::CombatOver { .. }) {
                "Combat is already over; the scene is back in explore mode."
            } else {
                "There is no combat in this scene to end."
            };
            return Err(error(ErrorCode::WrongMode, message));
        }
        let result = game.end_combat(reason, why.is_some());
        self.after_decision(result)?;
        Ok(CommandResult::EndCombat {
            state: self.state_for(viewer)?,
        })
    }

    /// Takes some foes out of the running fight, for what the DM says moved them (API-131).
    pub fn stand_down(
        &mut self,
        handles: &[Handle],
        how: StandDown,
        why: &StandDownWhy,
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        self.check_why(why)?;
        let result = self.game_mut()?.stand_down(handles, how);
        self.after_decision(result)?;
        Ok(CommandResult::StandDown {
            state: self.state_for(viewer)?,
        })
    }

    /// Checks what the DM answers for: a check that did succeed, or what the foe wanted, in words.
    fn check_why(&self, why: &StandDownWhy) -> Result<(), ApiError> {
        match why {
            StandDownWhy::Roll { roll_id: id } => {
                let worked = self.log.iter().any(|event| {
                    matches!(&event.kind, EventKind::CheckResolved { roll_id, success: true, .. } if roll_id == id)
                });
                if worked {
                    return Ok(());
                }
                Err(rejected(
                    RejectReason::ConditionNotMet,
                    format!("{} is no check of this session that succeeded.", id.0),
                ))
            }
            StandDownWhy::Wanted { text } => {
                let length = text.trim().chars().count();
                if (1..=WHY_MAX).contains(&length) {
                    return Ok(());
                }
                Err(error(
                    ErrorCode::BadRequest,
                    format!("Say what they wanted and got, in 1 to {WHY_MAX} characters."),
                ))
            }
        }
    }

    pub fn state(&self, viewer: &Viewer) -> Result<CommandResult, ApiError> {
        Ok(CommandResult::GetState {
            state: self.state_for(viewer)?,
        })
    }

    /// `actor`'s full sheet, for its owner or the DM; anyone else gets `not_visible`.
    pub fn sheet(&mut self, actor: &str, viewer: &Viewer) -> Result<CommandResult, ApiError> {
        let sheet = self.game_mut()?.sheet(actor)?;
        let sheet = projection::sheet(viewer, sheet).ok_or_else(|| {
            error(
                ErrorCode::NotVisible,
                format!("Only {actor}'s player and the DM can see {actor}'s sheet."),
            )
        })?;
        Ok(CommandResult::GetSheet { sheet })
    }

    /// The options at `actor`'s pending action prompt. In explore mode, the options it could
    /// take on a turn of its own, with no prompt id. Only `actor`'s owner and the DM may list
    /// them; anyone else gets `not_visible`.
    pub fn legal_actions(
        &mut self,
        actor: &str,
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        if !projection::lists_options(viewer, actor) {
            return Err(error(
                ErrorCode::NotVisible,
                format!("Only {actor}'s player and the DM can see {actor}'s options."),
            ));
        }
        if self.game_mut()?.mode() == Mode::Explore {
            let (options, unavailable) = self.game_mut()?.explore_legal_actions(actor)?;
            return Ok(CommandResult::LegalActions {
                prompt_id: PromptId(String::new()),
                options,
                unavailable,
                can_end_turn: false,
                budget: None,
                driven: None,
            });
        }
        let prompt_id = PromptId(self.require_prompt(actor, None, false)?);
        let game = self.game_mut()?;
        let driven = game.driven(actor);
        // A driven turn is the DM's to play: its owner reads who has it, and nothing to do.
        if driven.is_some() && *viewer != Viewer::Dm {
            return Ok(CommandResult::LegalActions {
                prompt_id,
                options: Vec::new(),
                unavailable: Vec::new(),
                can_end_turn: false,
                budget: None,
                driven,
            });
        }
        let (options, unavailable) = game.legal_actions(actor)?;
        Ok(CommandResult::LegalActions {
            prompt_id,
            options,
            unavailable,
            can_end_turn: !game.owes_resist(actor),
            budget: Some(game.turn_budget(actor)?),
            driven,
        })
    }

    /// Takes an option at `actor`'s pending action prompt. In explore mode, without a prompt id,
    /// it is a turn of `actor`'s own (protocol §4.8); with one, it is a late combat decision.
    pub fn submit(
        &mut self,
        actor: &str,
        prompt_id: Option<&str>,
        option_id: &OptionId,
        targets: &[Handle],
        with: With<'_>,
    ) -> Result<CommandResult, ApiError> {
        let targets: Vec<String> = targets.iter().map(|t| t.0.clone()).collect();
        if self.game_mut()?.mode() == Mode::Explore && prompt_id.is_none() {
            let result = self
                .game_mut()?
                .explore_submit(actor, &option_id.0, &targets, with);
            self.after_decision(result)?;
            return Ok(CommandResult::Submit {});
        }
        if self.game_mut()?.mode() == Mode::Explore
            && !matches!(self.game_mut()?.wait(), Wait::CombatOver { .. })
        {
            return Err(error(
                ErrorCode::WrongMode,
                "There is no combat in this scene, so no prompt is pending; leave prompt_id out to act out of combat.",
            ));
        }
        let Some(prompt_id) = prompt_id else {
            return Err(error(
                ErrorCode::BadRequest,
                "In combat, submit needs the pending prompt_id.",
            ));
        };
        self.require_prompt(actor, Some(prompt_id), false)?;
        let result = self.game_mut()?.submit(actor, &option_id.0, &targets, with);
        self.after_decision(result)?;
        Ok(CommandResult::Submit {})
    }

    pub fn react(
        &mut self,
        actor: &str,
        prompt_id: &str,
        choice: Option<u32>,
        spare: Option<&[Handle]>,
    ) -> Result<CommandResult, ApiError> {
        self.require_prompt(actor, Some(prompt_id), true)?;
        let result = self.game_mut()?.react(actor, choice, spare);
        self.after_decision(result)?;
        Ok(CommandResult::React {})
    }

    pub fn end_turn(&mut self, actor: &str, prompt_id: &str) -> Result<CommandResult, ApiError> {
        self.require_prompt(actor, Some(prompt_id), false)?;
        let result = self.game_mut()?.end_turn(actor);
        self.after_decision(result)?;
        Ok(CommandResult::EndTurn {})
    }

    /// Moves `actor`. In combat it is a decision at the actor's action prompt, so it needs that
    /// prompt's id; in explore mode any creature may be moved and `prompt_id` is ignored.
    pub fn move_creature(
        &mut self,
        actor: &str,
        to: &MoveTarget,
        prompt_id: Option<&str>,
        partial: bool,
    ) -> Result<CommandResult, ApiError> {
        if self.game_mut()?.mode() == Mode::Combat {
            let Some(prompt_id) = prompt_id else {
                return Err(error(
                    ErrorCode::BadRequest,
                    "In combat, move needs the pending prompt_id.",
                ));
            };
            self.require_prompt(actor, Some(prompt_id), false)?;
        }
        let result = self.game_mut()?.move_to(actor, to, partial);
        self.after_decision(result.as_ref().map(|_| ()).map_err(Clone::clone))?;
        let (moved_ft, provoked, reached, taken) = result.expect("errors returned above");
        Ok(CommandResult::Move {
            moved_ft,
            provoked,
            reached,
            taken,
        })
    }

    /// Rolls a check and applies a scenario check's consequences.
    pub fn request_check(
        &mut self,
        actor: &str,
        check: &CheckSpec,
        because: Option<&CheckReason>,
    ) -> Result<CommandResult, ApiError> {
        let key = match because {
            Some(CheckReason::Roll { roll_id }) => self.key_of(roll_id),
            _ => None,
        };
        let because = because.map(|because| match because {
            CheckReason::Roll { roll_id } => Fact::Roll {
                id: &roll_id.0,
                key: key.as_deref(),
            },
            CheckReason::Down { handle } => Fact::Down { handle: &handle.0 },
            CheckReason::Outnumbered {} => Fact::Outnumbered,
        });
        let result = self.game_mut()?.request_check(actor, check, because);
        self.after_decision(result.as_ref().map(|_| ()).map_err(Clone::clone))?;
        let outcome = result.expect("errors returned above");
        Ok(CommandResult::RequestCheck {
            roll_id: self
                .roll_keys
                .get(&outcome.key)
                .cloned()
                .expect("the check's roll was logged"),
            total: outcome.total,
            success: outcome.success,
        })
    }

    /// The local key of the roll `id`, if the log has one.
    fn key_of(&self, id: &RollId) -> Option<String> {
        let found = self.roll_keys.iter().find(|(_, logged)| *logged == id);
        found.map(|(key, _)| key.clone())
    }

    /// A short rest; the dice rolled and Hit Points regained are in the log. Its hour moves the
    /// world clock too, when there is one, as `pass_time` does (API-105).
    pub fn short_rest(
        &mut self,
        participants: &[Handle],
        hit_dice: &[HitDiceSpend],
    ) -> Result<CommandResult, ApiError> {
        let minutes = SHORT_REST_MINUTES;
        if self.game_mut()?.mode() != Mode::Combat
            && let Some(campaign) = &self.campaign
        {
            if campaign.world.state.deck.waiting() {
                return Err(rejected(
                    RejectReason::CardPending,
                    "A road card waits for its decision; the party rests once it is picked (pick_card) and every seat has spoken (choose_card).",
                ));
            }
            if minutes >= campaign.world.state.clock.minutes_to_midnight() {
                return Err(rejected(
                    RejectReason::NightFalls,
                    "A short rest takes an hour, and that runs past midnight: the day is over, and the party spends the night with rest_night.",
                ));
            }
        }
        let result = self.game_mut()?.short_rest(participants, hit_dice);
        self.after_decision(result.as_ref().map(|_| ()).map_err(Clone::clone))?;
        if let Some(campaign) = self.campaign.as_mut() {
            campaign.world.delay(minutes);
            let clock = clock_view(campaign.world.state.clock);
            self.push(Pending::public(
                None,
                EventKind::TimePassed { minutes, clock },
            ));
        }
        Ok(CommandResult::ShortRest {
            healed: result.expect("errors returned above"),
        })
    }

    /// The Help action in explore mode; what it rolled and changed is in the log.
    pub fn help(&mut self, actor: &str, help: &HelpSpec) -> Result<CommandResult, ApiError> {
        let result = self.game_mut()?.help(actor, help);
        self.after_decision(result.clone())?;
        Ok(CommandResult::Help {})
    }

    /// `give`: coin or one carried item to a creature within 5 feet; the `ledger` entry is in
    /// the log.
    pub fn give(&mut self, actor: &str, to: &str, what: &Goods) -> Result<CommandResult, ApiError> {
        let result = self.game_mut()?.give(actor, to, what);
        self.after_decision(result.clone())?;
        Ok(CommandResult::Give {})
    }

    /// `steal`: Sleight of Hand against passive Perception; the roll and what moved are in the
    /// log, seen by the thief and the DM.
    pub fn steal(
        &mut self,
        actor: &str,
        target: &str,
        what: &Goods,
    ) -> Result<CommandResult, ApiError> {
        let result = self.game_mut()?.steal(actor, target, what);
        self.after_decision(result.as_ref().map(|_| ()).map_err(Clone::clone))?;
        let outcome = result.expect("errors returned above");
        Ok(CommandResult::Steal {
            roll_id: self
                .roll_keys
                .get(&outcome.key)
                .cloned()
                .expect("the theft's roll was logged"),
            success: outcome.success,
        })
    }

    /// `search`: what a fallen or surrendered creature carries, named to everyone. The caravan's
    /// owner is not searched: what becomes of that purse is the road card's to ask (§4.17).
    pub fn search(&mut self, actor: &str, from: &str) -> Result<CommandResult, ApiError> {
        // A scene or the DM may place the owner under another handle: the person counts.
        let person = self.card_npcs.get(from).map_or(from, String::as_str);
        if self
            .campaign
            .as_ref()
            .is_some_and(|campaign| campaign.npc_owner() == Some(person))
        {
            return Err(rejected(
                RejectReason::InvalidTarget,
                format!("{from} owns the caravan: that purse is the road card's to tell."),
            ));
        }
        let result = self.game_mut()?.search(actor, from);
        self.after_decision(result.clone())?;
        Ok(CommandResult::Search {})
    }

    /// `loot`: what is named of a fallen or surrendered creature's things, or all of them; one
    /// `ledger` entry each.
    pub fn loot(
        &mut self,
        actor: &str,
        from: &str,
        what: Option<&Goods>,
    ) -> Result<CommandResult, ApiError> {
        let result = self.game_mut()?.loot(actor, from, what);
        self.after_decision(result.clone())?;
        Ok(CommandResult::Loot {})
    }

    /// `drop` (protocol §4.19): the item lies on the ground under the returned handle.
    pub fn drop_item(&mut self, actor: &str, item: &str) -> Result<CommandResult, ApiError> {
        let result = self.game_mut()?.drop_item(actor, item);
        self.push_entries();
        Ok(CommandResult::Drop {
            handle: Handle(result?),
        })
    }

    /// `equip` (protocol §4.20). In a fight the actor's prompt is renewed: its options changed.
    pub fn equip(&mut self, actor: &str, item: &str) -> Result<CommandResult, ApiError> {
        let result = self.game_mut()?.equip(actor, item);
        self.after_decision(result)?;
        Ok(CommandResult::Equip {})
    }

    /// `unequip` (protocol §4.20), as `equip`.
    pub fn unequip(&mut self, actor: &str, item: &str) -> Result<CommandResult, ApiError> {
        let result = self.game_mut()?.unequip(actor, item);
        self.after_decision(result)?;
        Ok(CommandResult::Unequip {})
    }

    /// `attune` (protocol §4.21): the wish is held; nothing changes before the rest.
    pub fn attune(
        &mut self,
        actor: &str,
        item: &str,
        end: bool,
    ) -> Result<CommandResult, ApiError> {
        self.game_mut()?.attune(actor, item, end)?;
        Ok(CommandResult::Attune {})
    }

    /// `place_item` (protocol §4.19).
    pub fn place_item(
        &mut self,
        item: &str,
        handle: &str,
        at: &str,
    ) -> Result<CommandResult, ApiError> {
        let result = self.game_mut()?.place_item(item, handle, at);
        self.push_entries();
        result?;
        Ok(CommandResult::PlaceItem {})
    }

    /// `lay_mark` (protocol §4.24).
    pub fn lay_mark(
        &mut self,
        command: &Command,
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        let Command::LayMark {
            by,
            effect,
            handle,
            name,
            kind,
            near,
            toward,
            ft,
        } = command
        else {
            unreachable!("only lay_mark is sent here");
        };
        let result = self.game_mut()?.lay_mark(&NewMark {
            by: &by.0,
            effect,
            handle: &handle.0,
            name,
            kind: *kind,
            near,
            toward: toward.as_deref(),
            ft: *ft,
        });
        self.push_entries();
        result?;
        Ok(CommandResult::LayMark {
            state: self.state_for(viewer)?,
        })
    }

    /// `notice_mark` (protocol §4.24).
    pub fn notice_mark(
        &mut self,
        mark: &str,
        noticed: &[Handle],
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        let result = self.game_mut()?.notice_mark(mark, noticed);
        self.push_entries();
        result?;
        Ok(CommandResult::NoticeMark {
            state: self.state_for(viewer)?,
        })
    }

    /// `pick_up` out of a fight (protocol §4.19).
    pub fn pick_up(&mut self, actor: &str, item: &str) -> Result<CommandResult, ApiError> {
        let result = self.game_mut()?.pick_up(actor, item);
        self.push_entries();
        result?;
        Ok(CommandResult::PickUp {})
    }

    /// Places one monster the scene file doesn't list (`place_creature`, API-33).
    pub fn place_creature(
        &mut self,
        command: &Command,
        viewer: &Viewer,
    ) -> Result<CommandResult, ApiError> {
        let Command::PlaceCreature {
            handle,
            monster,
            side,
            at,
            name,
            carries,
            npc,
            stays,
            hurt,
            capped,
        } = command
        else {
            unreachable!("the server dispatches place_creature here");
        };
        if hurt.is_some() && *side == nat20_api_contract::Side::Party {
            return Err(error(
                ErrorCode::BadRequest,
                format!(
                    "{} is on the party's side, so it can't be placed hurt.",
                    handle.0
                ),
            ));
        }
        // A person of the story (API-65): the id is checked as a scene creature's is, and the
        // dead are not placed again, as `load_scene` leaves them out.
        if let Some(npc) = npc {
            if !crate::scene::is_snake_case(npc) {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!("{}'s npc {npc:?} must be in snake_case.", handle.0),
                ));
            }
            if *side == nat20_api_contract::Side::Party {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!(
                        "{} is on the party's side, so it cannot be an npc ({npc}).",
                        handle.0
                    ),
                ));
            }
            let dead = self.remembers(&world::killed_deed(npc))
                || self
                    .campaign
                    .as_ref()
                    .is_some_and(|c| c.world.state.npcs.get(npc).is_some_and(|n| !n.alive));
            if dead {
                return Err(rejected(
                    RejectReason::PersonDead,
                    format!("The world remembers {npc} dead; the dead are not placed again."),
                ));
            }
            // Somebody the party left tied, yielded or down lies where they were left (R4).
            let here = self.game.as_ref().map_or("", |g| g.scene_id());
            if self.kept_elsewhere(here, None, npc) {
                return Err(rejected(
                    RejectReason::PersonKept,
                    format!(
                        "The party left {npc} tied, down or captive in another scene, so they can't come here."
                    ),
                ));
            }
        }
        let def = nat20_api_contract::SceneCreature {
            handle: handle.clone(),
            pregen: None,
            monster: Some(monster.clone()),
            side: *side,
            control: nat20_api_contract::Control::Scripted,
            at: at.clone(),
            carries: carries.clone(),
            npc: None,
            stays: false,
            hurt: hurt.clone().filter(|_| !self.was_healed(npc.as_deref())),
            bound: None,
            with: None,
        };
        let game = self.game_mut()?;
        if *capped {
            game.can_be_faced(monster, *side)?;
        }
        let result = game.place_def(&def, monster, name.as_deref());
        // Like a spawn, placing is not a decision: a pending prompt keeps its id.
        self.push_entries();
        result?;
        if *stays {
            self.game_mut()?.hold_place(&handle.0);
        }
        // Its death writes `killed_<npc>`, as a scene creature's does (API-57). A creature
        // placed as nobody is not the person who once stood under its handle and fled.
        match npc {
            Some(npc) => {
                let game = self.game_mut()?;
                game.name_person(&handle.0, npc);
                game.keep_wound(&handle.0, Some(npc));
                self.card_npcs.insert(handle.0.clone(), npc.clone())
            }
            None => self.card_npcs.remove(&handle.0),
        };
        Ok(CommandResult::PlaceCreature {
            state: self.state_for(viewer)?,
            handle: handle.clone(),
        })
    }

    /// Places a `when: dm` spawn's creatures.
    pub fn spawn(&mut self, spawn_id: &str, viewer: &Viewer) -> Result<CommandResult, ApiError> {
        let result = self.game_mut()?.spawn(spawn_id);
        // A spawn is not a decision: a pending prompt keeps its id, and a pending reaction keeps
        // the event it answers.
        self.push_entries();
        let handles = result?;
        Ok(CommandResult::Spawn {
            state: self.state_for(viewer)?,
            handles,
        })
    }

    /// `save_roster`: the party and the world, for the next game session (API-45). DM only.
    pub fn save_roster(&self, viewer: &Viewer) -> Result<CommandResult, ApiError> {
        if *viewer != Viewer::Dm {
            return Err(error(
                ErrorCode::NotVisible,
                "save_roster is the game's own command; send it as dm.",
            ));
        }
        let party = self.campaign.as_ref().map(|c| c.party.as_slice());
        let mut characters = self
            .game
            .as_ref()
            .map(|g| g.roster_characters(party))
            .unwrap_or_default();
        // The party's dead who are in no scene stay in the roster, dead (API-122): in their own
        // place when the scene's list still has them, else after those in the scene. So does a
        // dead Blade whom a new contract's party no longer names.
        let in_scene = |handle: &Handle| {
            let game = self.game.as_ref();
            game.is_some_and(|g| g.has_creature(&handle.0))
        };
        for gone in self.fallen.iter().filter(|f| !in_scene(&f.handle)) {
            match characters.iter_mut().find(|c| c.handle == gone.handle) {
                Some(kept) => *kept = gone.clone(),
                None => characters.push(gone.clone()),
            }
        }
        // The place NPCs in the scene now are saved as they are now (API-48).
        let mut saving = self.campaign.clone();
        if let (Some(campaign), Some(game)) = (saving.as_mut(), self.game.as_ref()) {
            for id in &self.npcs_here {
                if let Some(now) = game.npc_now(id) {
                    campaign.left(id, now);
                }
            }
        }
        // A site session saves its memory with the place it left the party at, and no contract
        // part, so no contract can be played again from its start (ENG-44).
        if let Some(site) = &self.site {
            let mut memory = site.memory.clone();
            memory.left_at = Some(site.place.clone());
            let state = world::SavedWorld {
                memory,
                contract: None,
            };
            return Ok(CommandResult::SaveRoster {
                roster: Roster {
                    format: ROSTER_FORMAT,
                    characters,
                    world: Some(RosterWorld {
                        map: site.map.clone(),
                        state: serde_json::to_value(state).map_err(|e| {
                            error(
                                ErrorCode::Internal,
                                format!("The world memory does not serialize: {e}."),
                            )
                        })?,
                    }),
                    contract_start: None,
                },
                scenes: self.scenes_to_go_on(),
                came_to: self.came_here(),
            });
        }
        let world = match &saving {
            Some(campaign) => Some(RosterWorld {
                map: campaign.map_id.clone(),
                // Format 2: the memory and the contract apart (API-51).
                state: serde_json::to_value(world::SavedWorld::from(campaign.world.state.clone()))
                    .map_err(|e| {
                        error(
                            ErrorCode::Internal,
                            format!("The world state does not serialize: {e}."),
                        )
                    })?,
            }),
            None => None,
        };
        Ok(CommandResult::SaveRoster {
            roster: Roster {
                format: ROSTER_FORMAT,
                characters,
                world,
                contract_start: self.contract_start.clone(),
            },
            scenes: self.scenes_to_go_on(),
            came_to: self.came_here(),
        })
    }

    /// Who came into the loaded scene with the party, for a session that goes on from it.
    fn came_here(&self) -> Option<CameTo> {
        let scene_id = self.game.as_ref()?.scene_id().to_owned();
        let people = self.came.clone();
        (!people.is_empty()).then_some(CameTo { scene_id, people })
    }

    /// What the engine waits on, with the prompt id to echo.
    pub fn awaiting(&mut self) -> Awaiting {
        let wait = self.game.as_ref().map_or(Wait::Idle, |g| g.wait());
        if matches!(wait, Wait::Action { .. } | Wait::Reaction { .. }) {
            let fresh = match &self.prompt {
                Some(prompt) => self.decided || prompt.wait != wait,
                None => true,
            };
            if fresh {
                self.prompts_issued += 1;
                let event_seq = match &wait {
                    Wait::Reaction {
                        cause: Some(cause), ..
                    } => self.trigger_seq(cause),
                    _ => None,
                }
                .unwrap_or_else(|| self.log_head());
                self.prompt = Some(Prompt {
                    wait: wait.clone(),
                    id: format!("p{}", self.prompts_issued),
                    event_seq,
                });
            }
        } else {
            self.prompt = None;
        }
        self.decided = false;
        let (prompt_id, event_seq) = self
            .prompt
            .as_ref()
            .map(|p| (PromptId(p.id.clone()), p.event_seq))
            .unwrap_or((PromptId(String::new()), 0));
        match wait {
            Wait::Idle => match self.game.as_ref().and_then(|g| g.open_level_up()) {
                Some((actor, prompt_id)) => Awaiting::LevelUp {
                    prompt_id: PromptId(prompt_id),
                    actor: Handle(actor),
                },
                None => Awaiting::Idle,
            },
            Wait::CombatOver { winner, reason } => Awaiting::CombatOver { winner, reason },
            Wait::Action { actor } => Awaiting::Action {
                prompt_id,
                actor: Handle(actor),
            },
            Wait::Reaction {
                actor,
                options,
                trigger,
                ..
            } => Awaiting::Reaction {
                prompt_id,
                actor: Handle(actor),
                trigger: ReactionTrigger {
                    event_seq,
                    summary: trigger,
                },
                options,
            },
        }
    }

    // ---- helpers --------------------------------------------------------

    /// The `seq` of the logged event a reaction answers: the latest `moved` of the creature
    /// moving out of reach, or the latest `action` of the creature that triggered it.
    fn trigger_seq(&self, cause: &TriggerCause) -> Option<u64> {
        self.log
            .iter()
            .rev()
            .find(|e| match (cause, &e.kind) {
                (TriggerCause::Moved(by), EventKind::Moved { actor, .. })
                | (TriggerCause::Acted(by), EventKind::Action { actor, .. }) => actor.0 == *by,
                _ => false,
            })
            .map(|e| e.seq)
    }

    /// Drops the option list the last `legal_actions` kept for a following `submit` (API-17).
    pub fn forget_options(&mut self) {
        if let Some(game) = self.game.as_mut() {
            game.forget_options();
        }
    }

    fn game_mut(&mut self) -> Result<&mut Game, ApiError> {
        self.game
            .as_mut()
            .ok_or_else(|| error(ErrorCode::NoScene, "Load a scene first."))
    }

    /// Checks that the engine waits on `actor` (for a reaction when `reaction`) and, when given,
    /// that `prompt_id` is the pending prompt's. Returns the pending prompt's id.
    fn require_prompt(
        &mut self,
        actor: &str,
        prompt_id: Option<&str>,
        reaction: bool,
    ) -> Result<String, ApiError> {
        let game = self.game_mut()?;
        if !game.has_creature(actor) {
            return Err(error(
                ErrorCode::UnknownCreature,
                format!("There is no creature {actor} in this scene."),
            ));
        }
        // Explore mode, also once a fight ended by itself: nothing is pending, so retrying
        // cannot help (wrong_mode is not retryable).
        if game.mode() == Mode::Explore {
            let message = if matches!(game.wait(), Wait::CombatOver { .. }) {
                "Combat is over; the scene is back in explore mode. Call start_combat or load_scene to go on."
            } else {
                "There is no combat in this scene yet; call start_combat first."
            };
            return Err(error(ErrorCode::WrongMode, message));
        }
        let awaiting = self.awaiting();
        // An old id is stale whoever it was for, also once no prompt is pending (protocol §3).
        let current = match &awaiting {
            Awaiting::Action { prompt_id, .. } | Awaiting::Reaction { prompt_id, .. } => {
                Some(prompt_id.0.as_str())
            }
            _ => None,
        };
        if let Some(given) = prompt_id
            && Some(given) != current
        {
            let message = match current {
                Some(pending) => {
                    format!(
                        "Prompt {given} is not the pending prompt; the pending prompt is {pending}."
                    )
                }
                None => format!(
                    "Prompt {given} is not pending; the engine is waiting on {}.",
                    describe(&awaiting)
                ),
            };
            return Err(with_awaiting(
                error(ErrorCode::StalePrompt, message),
                awaiting,
            ));
        }
        let pending = match &awaiting {
            Awaiting::Action {
                prompt_id,
                actor: a,
            } if !reaction && a.0 == actor => prompt_id.0.clone(),
            Awaiting::Reaction {
                prompt_id,
                actor: a,
                ..
            } if reaction && a.0 == actor => prompt_id.0.clone(),
            other => {
                return Err(error(
                    ErrorCode::NotYourTurn,
                    format!(
                        "The engine is not waiting on {} from {actor}; it is waiting on {}.",
                        if reaction { "a reaction" } else { "an action" },
                        describe(other)
                    ),
                ));
            }
        };
        Ok(pending)
    }

    fn after_decision(&mut self, result: Result<(), ApiError>) -> Result<(), ApiError> {
        // A refused decision can still have produced log entries (an engine-side partial
        // resolution); the log never drops what the engine did.
        self.push_entries();
        if result.is_ok() {
            self.decided = true;
            // A fight a destination's arrival card started is over: the pay comes now (ENG-35).
            self.settle_if_arrived()?;
        }
        result
    }

    /// Logs the entries the engine produced since the last call.
    fn push_entries(&mut self) {
        let entries = self
            .game
            .as_mut()
            .map(|g| g.take_entries())
            .unwrap_or_default();
        for entry in entries {
            self.push(entry);
        }
    }

    fn state_for(&self, viewer: &Viewer) -> Result<State, ApiError> {
        let game = self
            .game
            .as_ref()
            .ok_or_else(|| error(ErrorCode::NoScene, "Load a scene first."))?;
        let full = FullState {
            mode: game.mode(),
            scene_id: Some(game.scene_id().to_owned()),
            round: game.round(),
            light: game.light(),
            initiative: game.initiative(),
            creatures: game.creatures(),
            anchors: game.anchors().to_vec(),
            ground_items: game.ground_items(),
            marks: game.marks(),
            unplaced_illusions: game.unplaced_illusions(),
            flags: game.flags(),
            checks: game.checks(),
            encounters: game.encounters(),
            spawns: game.spawns(),
            captives: game.captives(),
            world: self.campaign.as_ref().map(|c| WorldFull {
                view: c.dm_view(|h| game.is_up(h)),
                drivers: c.drivers(),
                reach: c.reach(),
                trip: c.trip(),
            }),
            site_deeds: match (&self.campaign, &self.site) {
                (None, Some(site)) => site.deeds(),
                _ => Vec::new(),
            },
            notes: match (&self.campaign, &self.site) {
                (Some(c), _) => c.notes(),
                (None, Some(site)) => site.notes(),
                (None, None) => Vec::new(),
            },
        };
        projection::state(viewer, full).ok_or_else(|| {
            error(
                ErrorCode::UnknownCreature,
                "The viewer must be dm or a creature in this scene.",
            )
        })
    }

    fn push(&mut self, pending: Pending) {
        let scene = self.game.as_ref().map(|g| g.scene_id().to_owned());
        self.push_in(scene, pending);
    }

    /// `push` for what happened in `scene`, which may be the one just left.
    fn push_in(&mut self, scene: Option<String>, pending: Pending) {
        let seq = self.log.len() as u64 + 1;
        let mut kind = pending.kind;
        match &mut kind {
            EventKind::Roll {
                roll: RollView::Full { id, .. },
            } => {
                let real = RollId(format!("r{seq}"));
                if !id.0.is_empty() {
                    self.roll_keys.insert(id.0.clone(), real.clone());
                }
                *id = real;
            }
            // The adapter names the roll behind a change by its local key; a key with no
            // logged roll cites nothing rather than a guess.
            EventKind::DamageTaken { source_roll, .. } | EventKind::Healed { source_roll, .. } => {
                *source_roll = source_roll
                    .take()
                    .and_then(|key| self.roll_keys.get(&key.0).cloned());
            }
            EventKind::EffectEnded { roll, .. } => {
                *roll = roll
                    .take()
                    .and_then(|key| self.roll_keys.get(&key.0).cloned());
            }
            EventKind::CheckResolved { roll_id, .. } => {
                if let Some(real) = self.roll_keys.get(&roll_id.0) {
                    *roll_id = real.clone();
                }
            }
            EventKind::Ledger {
                from,
                to,
                what,
                reason,
                roll_id,
            } => {
                if let Some(key) = roll_id.as_mut()
                    && let Some(real) = self.roll_keys.get(&key.0)
                {
                    *key = real.clone();
                }
                let entry = ledger_entry(from, to, what, *reason, roll_id.as_ref());
                self.open_accounts(&entry);
                self.ledger
                    .post(entry)
                    .expect("the engine logs ledger entries only for goods that moved");
                self.check_coin();
            }
            _ => {}
        }
        let death = self.follow_blows(&kind);
        let mut deeds = self.scene_deeds(&kind);
        deeds.extend(self.wagon_deeds(&kind));
        deeds.extend(self.follow_driven(&kind));
        self.log.push(Event {
            seq,
            round: pending.round,
            scene,
            visibility: pending.visibility,
            text: render::text(&kind),
            kind,
        });
        // A named NPC's death writes its deed right after the death (ENG-36, API-52).
        for (deed, by) in death {
            self.remember(&deed, by);
        }
        // So does a scene check's or a scene fight's, right after its `check_resolved` or
        // `combat_over` (API-57).
        for (deed, by) in deeds {
            self.remember(&deed, by);
        }
    }

    /// The deeds a scene writes on the event about to be logged (API-57): a scenario check's
    /// `remember`s by its roller, and a scene fight's `on_end` deed by the party's side, unless
    /// the world already remembers a deed of that fight's `on_end` (it keeps the first outcome).
    fn scene_deeds(&mut self, kind: &EventKind) -> Vec<(String, Vec<String>)> {
        let Some(game) = self.game.as_mut() else {
            return Vec::new();
        };
        match kind {
            EventKind::CheckResolved {
                check_id: Some(check),
                actor,
                success,
                ..
            } => game
                .check_deeds(check, *success)
                .into_iter()
                .map(|deed| (deed, vec![actor.0.clone()]))
                .collect(),
            EventKind::CombatOver { .. } => {
                let Some(end) = game.take_fight_end() else {
                    return Vec::new();
                };
                if end.named.iter().any(|d| self.remembers(d)) {
                    return Vec::new();
                }
                vec![(end.deed, end.by)]
            }
            // Somebody the scene placed hurt is healed (API-124), by whoever acted last.
            EventKind::EffectEnded { target, effect, .. } if effect.starts_with("injury/") => {
                let alive = game.npc_now(&target.0).is_some_and(|n| n.alive);
                let person = self.card_npcs.get(&target.0).filter(|_| alive);
                person
                    .map(|npc| {
                        let by = self.last_actor.clone().into_iter().collect();
                        (world::healed_deed(npc), by)
                    })
                    .into_iter()
                    .collect()
            }
            _ => Vec::new(),
        }
    }
}

impl Session {
    /// Opens the journal account of a creature it meets for the first time, from its purse in
    /// core before this entry: core has already moved the coin, so the giver had `copper` more
    /// and the receiver `copper` less. Each command logs at most one coin entry per creature, so
    /// the purse read now is the one this entry left.
    fn open_accounts(&mut self, entry: &Entry) {
        let copper = match entry.what {
            Asset::Coin { copper } => i64::from(copper),
            Asset::Item { .. } => 0,
        };
        for (holder, before) in [(&entry.from, copper), (&entry.to, -copper)] {
            let Holder::Creature(handle) = holder else {
                continue;
            };
            let Some(now) = self.game.as_ref().and_then(|g| g.purse_copper(handle)) else {
                continue;
            };
            self.ledger.open_account(
                holder.clone(),
                Holdings {
                    copper: now + before,
                    ..Holdings::default()
                },
            );
        }
    }

    /// The coin trial balance (AGT-78): every creature the journal knows holds, in core, the
    /// copper the journal says, a creature that gave away all it had included. Items are left
    /// out: a potion drunk leaves the pack with no ledger entry. A creature no longer in the
    /// scene isn't compared.
    fn check_coin(&mut self) {
        let Some(game) = self.game.as_ref() else {
            return;
        };
        let mut balances = self.ledger.balances();
        for holder in self.ledger.holders() {
            let Holder::Creature(handle) = &holder else {
                continue;
            };
            let holdings = balances.remove(&holder).unwrap_or_default();
            if let Some(core) = game.purse_copper(handle)
                && core != holdings.copper
            {
                let line = format!(
                    "ledger: {handle} holds {core} cp in core but {} cp in the journal",
                    holdings.copper
                );
                crate::log::log_line!("{line}");
                self.ledger_mismatches.push(line);
            }
        }
    }

    /// The merchant's trial balance (API-47): the journal's account for the escort's merchant
    /// holds what the world says their purse holds.
    fn check_merchant(&mut self) {
        let Some((merchant, purse)) = self.campaign.as_ref().and_then(|c| c.merchant_purse())
        else {
            return;
        };
        let Ok(holder) = merchant.parse::<Holder>() else {
            return;
        };
        if !self.ledger.holders().contains(&holder) {
            return;
        }
        let held = self.ledger.balance(&holder).copper;
        if i64::try_from(purse).ok() != Some(held) {
            let line = format!(
                "ledger: {merchant} holds {purse} cp in the world but {held} cp in the journal"
            );
            crate::log::log_line!("{line}");
            self.ledger_mismatches.push(line);
        }
    }

    /// Every failed coin trial balance so far (AGT-78).
    pub fn ledger_mismatches(&self) -> &[String] {
        &self.ledger_mismatches
    }
}

/// A logged `ledger` event as a journal entry.
fn ledger_entry(
    from: &str,
    to: &str,
    what: &LedgerGoods,
    reason: LedgerReason,
    roll_id: Option<&RollId>,
) -> Entry {
    let holder = |h: &str| h.parse().unwrap_or_else(|_| Holder::Creature(h.to_owned()));
    Entry {
        from: holder(from),
        to: holder(to),
        what: match what {
            LedgerGoods::Coins { copper } => Asset::Coin { copper: *copper },
            LedgerGoods::Item { item, quantity } => Asset::Item {
                item: item.clone(),
                quantity: *quantity,
            },
        },
        reason: match reason {
            LedgerReason::Trade => Reason::Trade,
            LedgerReason::Wage => Reason::Wage,
            LedgerReason::Loot => Reason::Loot,
            LedgerReason::Toll => Reason::Toll,
            LedgerReason::Inn => Reason::Inn,
            LedgerReason::Theft => Reason::Theft,
            LedgerReason::Reward => Reason::Reward,
        },
        roll: roll_id.map(|r| r.0.clone()),
    }
}

fn describe(awaiting: &Awaiting) -> String {
    match awaiting {
        Awaiting::NoSession | Awaiting::Idle => "nobody".into(),
        Awaiting::Action { actor, .. } => format!("{}'s action", actor.0),
        Awaiting::Reaction { actor, .. } => format!("{}'s reaction", actor.0),
        Awaiting::CombatOver { .. } => "nothing, because combat is over".into(),
        Awaiting::LevelUp { actor, .. } => format!("{}'s level-up choice", actor.0),
    }
}

/// Builds each cast seat's party creature from its pregen instead of the scene file's
/// (`load_scene.cast`, CON-92). A handle twice, or one that is not a party creature of the
/// scene file with a pregen, is `bad_request` and changes nothing.
fn seat_cast(scene: &mut SceneFile, cast: &[CastSeat]) -> Result<(), ApiError> {
    let mut seen = std::collections::HashSet::new();
    for seat in cast {
        if !seen.insert(&seat.handle) {
            return Err(error(
                ErrorCode::BadRequest,
                format!("The cast lists {} twice.", seat.handle.0),
            ));
        }
        let Some(creature) = scene.creatures.iter_mut().find(|c| {
            c.handle == seat.handle
                && c.side == nat20_api_contract::Side::Party
                && c.pregen.is_some()
        }) else {
            return Err(error(
                ErrorCode::BadRequest,
                format!(
                    "{} is not a party seat of scene {}: cast names a party creature the scene \
                     builds from a pregen.",
                    seat.handle.0, scene.id
                ),
            ));
        };
        creature.pregen = Some(seat.pregen.clone());
    }
    Ok(())
}

/// Adds each `join` entry to the scene as a party creature of its own, decided by the client,
/// built from its pregen and standing at `party_start` after the creatures carried in `party`,
/// no two on one point ([`scene::party_spots`]; `load_scene.join`, API-120). They come before the scene file's creatures, so the party
/// keeps its order. A handle that is no creature's name (`dm`, `world`, not a plain name),
/// carried in, defined by the scene or its spawns, or listed twice, or a scene with no
/// `party_start`, is `bad_request` and changes nothing.
fn join_party(scene: &mut SceneFile, party: &[Handle], join: &[CastSeat]) -> Result<(), ApiError> {
    if join.is_empty() {
        return Ok(());
    }
    if scene.party_start.is_empty() {
        return Err(error(
            ErrorCode::BadRequest,
            format!(
                "Scene {} takes no party (it has no party_start), so nobody can join it.",
                scene.id
            ),
        ));
    }
    let spots = scene::party_spots(scene, party.len() + join.len());
    let mut joined = Vec::with_capacity(join.len());
    for (i, seat) in join.iter().enumerate() {
        let handle = &seat.handle;
        let why = if !scene::is_creature_handle(&handle.0) {
            return Err(error(
                ErrorCode::BadRequest,
                format!(
                    "{:?} cannot be a creature handle, so nobody joins as it.",
                    handle.0
                ),
            ));
        } else if join[..i].iter().any(|s| s.handle == *handle) {
            Some("is listed twice".to_owned())
        } else if party.contains(handle) {
            Some("is carried in with the party".to_owned())
        } else if scene
            .creatures
            .iter()
            .chain(scene.spawns.iter().flat_map(|s| &s.creatures))
            .any(|c| c.handle == *handle)
        {
            Some(format!("is a creature of scene {}", scene.id))
        } else {
            None
        };
        if let Some(why) = why {
            return Err(error(
                ErrorCode::BadRequest,
                format!(
                    "{} {why}: join names a new party creature, each handle once.",
                    handle.0
                ),
            ));
        }
        let spot = spots[party.len() + i];
        joined.push(nat20_api_contract::SceneCreature {
            handle: handle.clone(),
            pregen: Some(seat.pregen.clone()),
            monster: None,
            side: nat20_api_contract::Side::Party,
            control: nat20_api_contract::Control::Client,
            at: nat20_api_contract::Placement::Point { point: spot },
            carries: None,
            npc: None,
            stays: false,
            hurt: None,
            bound: None,
            with: None,
        });
    }
    scene.creatures.splice(0..0, joined);
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn maren(xp: u32) -> Value {
        json!({"handle": "maren", "pregen": "cleric_l2", "level": 2, "xp": xp, "equipment": [],
            "purse": {}, "exhaustion": 0, "malnutrition": 0, "days_without_food": 0})
    }

    /// Somebody the party brings along was built already: an older visit's record of them in the
    /// scene they come to says nothing of who they are now (API-128).
    #[test]
    fn an_old_record_is_not_who_comes_along() {
        let read = |v: Value| serde_json::from_value(v).expect("a character");
        let mut session = Session::new(PathBuf::new(), "", 1, None, None);
        session.rebuilt = vec![read(maren(600))];
        let again: LeftScene = serde_json::from_value(json!({"scene_id": "hall", "creatures": [{
            "placed": {"handle": "maren", "pregen": "cleric_l2", "side": "party",
                "control": "client", "at": {"kind": "anchor", "anchor": "door"}},
            "life": "up", "xp_paid": 0, "character": maren(300)}]}))
        .expect("a scene");
        let xp = |party: &[Handle]| session.characters(Some(&again), party)[0].xp;
        assert_eq!(xp(&[Handle("maren".into())]), 600, "she comes along");
        assert_eq!(xp(&[]), 300, "she stayed there");
    }
}
