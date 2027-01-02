//! Request handling: parse a line into a contract `Request`, execute it once, answer with a `Response`.

use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
};

use nat20_api_contract::{
    Aim, ApiError, Awaiting, CONTRACT_VERSION, CheckSpec, Command, CommandResult, ErrorCode,
    PROTOCOL_MAJOR, PROTOCOL_NAME, RejectReason, Request, Response, Resume, Roster, Site, V1,
};

use crate::{
    adapter::{self, game::With},
    campaign::SiteWorld,
    errors, paths,
    projection::{self, Viewer},
    session::Session,
};

/// SHA-256 over the wire, scene and pregen schemas (`generated/nat20-api.schema.json`, then
/// `generated/nat20-scene.schema.json`, then `generated/nat20-pregen.schema.json`), written by
/// `cargo run -p xtask -- gen`.
pub const SCHEMA_SHA256: &str = include_str!("../../../generated/nat20-api.schema.sha256");

/// How many request ids are remembered for idempotent replay (contract/protocol.md §Envelope).
const REMEMBERED_IDS: usize = 256;

/// The engine's request handler: request-id idempotency and at most one session.
pub struct Server {
    data_dir: PathBuf,
    session: Option<Session>,
    sessions_started: u64,
    answered: HashMap<String, Response>,
    order: VecDeque<String>,
}

impl Default for Server {
    fn default() -> Self {
        Self::with_data_dir(paths::data_dir())
    }
}

impl Server {
    pub fn new() -> Self {
        Self::default()
    }

    /// A server that reads scenes and stat blocks from `data_dir` (`scenes/`, `monsters/`).
    pub fn with_data_dir(data_dir: PathBuf) -> Self {
        crate::adapter::use_registry_overlay();
        Self {
            data_dir,
            session: None,
            sessions_started: 0,
            answered: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    /// Every failed coin trial balance of the current session (AGT-78); empty in a sound run.
    pub fn ledger_mismatches(&self) -> Vec<String> {
        self.session
            .as_ref()
            .map(|s| s.ledger_mismatches().to_vec())
            .unwrap_or_default()
    }

    /// Handles one request line and returns one response line (no trailing newline).
    pub fn handle_line(&mut self, line: &str) -> String {
        let value: serde_json::Value = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(error) => {
                let failure = self.failure(
                    None,
                    errors::error(
                        ErrorCode::BadRequest,
                        format!("The request line is not valid JSON: {error}."),
                    ),
                );
                return encode(&failure);
            }
        };
        let id = value
            .get("id")
            .and_then(|id| id.as_str())
            .map(str::to_owned);

        if let Some(v) = value.get("v").and_then(|v| v.as_u64())
            && v != u64::from(PROTOCOL_MAJOR)
        {
            let failure = self.failure(
                id,
                errors::error(
                    ErrorCode::UnsupportedVersion,
                    format!("This engine speaks protocol version {PROTOCOL_MAJOR}, not {v}."),
                ),
            );
            return encode(&failure);
        }

        let request: Request = match serde_json::from_value(value) {
            Ok(request) => request,
            Err(error) => {
                let failure = self.failure(
                    id,
                    errors::error(
                        ErrorCode::BadRequest,
                        format!("The request is malformed: {error}."),
                    ),
                );
                return encode(&failure);
            }
        };

        encode(&self.handle(request))
    }

    /// Handles one typed request: the in-process call (CON-47). A request id seen among the last 256
    /// gets the stored response again and runs nothing (protocol §Envelope).
    pub fn handle(&mut self, request: Request) -> Response {
        if let Some(stored) = self.answered.get(&request.id) {
            return stored.clone();
        }
        let response = self.execute(&request);
        self.remember(request.id, response.clone());
        response
    }

    fn execute(&mut self, request: &Request) -> Response {
        let viewer = Viewer::parse(&request.viewer.0);
        let session_before = self.sessions_started;
        let head_before = self.session.as_ref().map_or(0, |s| s.log_head());
        let result = self.run(&request.command, &viewer);
        // A new session starts a new log, so all of it is new.
        let since = if self.sessions_started != session_before {
            0
        } else {
            head_before
        };
        // A refused decision can still have logged what the engine did before refusing, so an
        // error response carries the new events too.
        let events = self
            .session
            .as_ref()
            .map(|s| s.events(since, &viewer))
            .unwrap_or_default();
        let (ok, result, error) = match result {
            Ok(result) => (true, Some(result), None),
            Err(error) => (false, None, Some(for_viewer(error, &viewer))),
        };
        Response {
            v: V1::CURRENT,
            id: Some(request.id.clone()),
            ok,
            result,
            error,
            events,
            awaiting: self.awaiting(),
            log_head: self.session.as_ref().map_or(0, |s| s.log_head()),
        }
    }

    fn run(&mut self, command: &Command, viewer: &Viewer) -> Result<CommandResult, ApiError> {
        match command {
            Command::Hello => return Ok(hello()),
            Command::NewSession {
                seed,
                roster,
                site,
                resume,
            } => {
                return self.new_session(*seed, roster.as_ref(), site.as_ref(), resume.as_ref());
            }
            _ => {}
        }
        let Some(session) = self.session.as_mut() else {
            return Err(errors::error(
                ErrorCode::NoSession,
                "Start a session with new_session first.",
            ));
        };
        // A creature viewer must be in the scene, except on load_scene, which checks the new one.
        // Before any scene a creature viewer gets the same no_scene as the DM.
        if !matches!(command, Command::LoadScene { .. }) && !session.knows_viewer(viewer) {
            if !session.has_scene() {
                return Err(errors::error(ErrorCode::NoScene, "Load a scene first."));
            }
            return Err(errors::error(
                ErrorCode::UnknownCreature,
                "The viewer must be dm or a creature in this scene.",
            ));
        }
        // A submit reuses the option list the last legal_actions kept (API-17), so any command
        // that can change the game drops it first. Reads leave it.
        if !matches!(
            command,
            Command::LegalActions { .. }
                | Command::Submit { .. }
                | Command::GetState
                | Command::GetSheet { .. }
                | Command::Events { .. }
                | Command::SaveRoster
        ) {
            session.forget_options();
        }
        dm_only(command, viewer, session.in_combat())?;
        session.check_driver(command, viewer)?;
        play(session, command, viewer)
    }

    /// Seeds the dice and starts a session with no scene.
    fn new_session(
        &mut self,
        seed: Option<u32>,
        roster: Option<&Roster>,
        site: Option<&Site>,
        resume: Option<&Resume>,
    ) -> Result<CommandResult, ApiError> {
        if let Some(roster) = roster {
            check_roster(roster)?;
        }
        let site = site
            .map(|site| SiteWorld::open(&self.data_dir, site, roster, resume.is_some()))
            .transpose()?;
        let seed = seed.unwrap_or_else(random_seed);
        adapter::seed_dice(seed);
        self.sessions_started += 1;
        self.session = Some(Session::new(
            self.data_dir.clone(),
            CONTRACT_VERSION,
            seed,
            roster.cloned(),
            site,
        ));
        if let (Some(session), Some(resume)) = (&mut self.session, resume) {
            session.goes_on(resume);
        }
        Ok(CommandResult::NewSession {
            session_id: format!("s{}", self.sessions_started),
            seed,
        })
    }

    /// The session log's length and who the engine waits on, as they stand now.
    pub fn head(&mut self) -> (u64, Awaiting) {
        let log_head = self.session.as_ref().map_or(0, |s| s.log_head());
        (log_head, self.awaiting())
    }

    fn awaiting(&mut self) -> Awaiting {
        match self.session.as_mut() {
            Some(session) => session.awaiting(),
            None => Awaiting::NoSession,
        }
    }

    fn failure(&mut self, id: Option<String>, error: ApiError) -> Response {
        Response {
            v: V1::CURRENT,
            id,
            ok: false,
            result: None,
            error: Some(error),
            events: Vec::new(),
            awaiting: self.awaiting(),
            log_head: self.session.as_ref().map_or(0, |s| s.log_head()),
        }
    }

    fn remember(&mut self, id: String, response: Response) {
        if self.order.len() == REMEMBERED_IDS
            && let Some(oldest) = self.order.pop_front()
        {
            self.answered.remove(&oldest);
        }
        self.order.push_back(id.clone());
        self.answered.insert(id, response);
    }
}

fn hello() -> CommandResult {
    CommandResult::Hello {
        protocol: PROTOCOL_NAME.to_owned(),
        version: CONTRACT_VERSION.to_owned(),
        engine_rev: adapter::engine_rev().to_owned(),
        schema_sha256: SCHEMA_SHA256.trim().to_owned(),
    }
}

/// Refuses a command another creature's viewer may not send.
fn dm_only(command: &Command, viewer: &Viewer, in_combat: bool) -> Result<(), ApiError> {
    let refusal = match command {
        // The roll and its outcome are the thief's and the DM's only (§4.9, §5), and the result
        // carries both: another creature's viewer may not send it.
        Command::Steal { actor, .. } if !projection::lists_options(viewer, &actor.0) => {
            "A steal is sent as the thief or as dm: its roll is theirs only."
        }
        // Items on the ground are the DM's to move (§4.19): a player's viewer may neither lay an
        // item nor empty another creature's hands.
        Command::Drop { .. } | Command::PlaceItem { .. } | Command::PickUp { .. }
            if *viewer != Viewer::Dm =>
        {
            "drop, place_item and pick_up are the DM's to send; send them as dm."
        }
        // What a creature wears and wields is the DM's to change, and in a fight its own too
        // (§4.20): the turn and its cost are the engine's to check.
        Command::Equip { actor, .. } | Command::Unequip { actor, .. }
            if *viewer != Viewer::Dm
                && !(in_combat && projection::lists_options(viewer, &actor.0)) =>
        {
            "equip and unequip are the DM's to send, and in a fight the creature's own."
        }
        // Who goes through the fallen's things is the story's to say (§4.9).
        Command::Search { .. } if *viewer != Viewer::Dm => {
            "search is the DM's to send; send it as dm."
        }
        // Where an illusion is and who believes it is the story's to say (§4.24).
        Command::LayMark { .. } | Command::NoticeMark { .. } if *viewer != Viewer::Dm => {
            "lay_mark and notice_mark are the DM's to send; send them as dm."
        }
        // Who is let go and whether the foes were warned are the story's to say (§4.4, §4.9).
        Command::LoadScene { released, .. } if !released.is_empty() && *viewer != Viewer::Dm => {
            "load_scene's released is the DM's to send; send it as dm."
        }
        // Who walks with the party is the story's to say (§2).
        Command::LoadScene { join, .. } if !join.is_empty() && *viewer != Viewer::Dm => {
            "load_scene's join is the DM's to send; send it as dm."
        }
        Command::StartCombat { alerted: true, .. } if *viewer != Viewer::Dm => {
            "start_combat's alerted is the DM's to send; send it as dm."
        }
        Command::Attune { .. } if *viewer != Viewer::Dm => {
            "attune is the DM's to send; send it as dm."
        }
        // What weighs on a creature, and why, is the DM's to know (§4.3).
        Command::RequestCheck { check, because, .. }
            if *viewer != Viewer::Dm
                && (because.is_some() || matches!(check, CheckSpec::Influence { .. })) =>
        {
            "influence and because are the DM's to send; send them as dm."
        }
        // What could turn up is the story's to know (§4.10).
        Command::Bestiary if *viewer != Viewer::Dm => {
            "bestiary is the DM's to send; send it as dm."
        }
        // What moves a foe to stop is the story's to say (§4.4).
        Command::StandDown { .. } if *viewer != Viewer::Dm => {
            "stand_down is the DM's to send; send it as dm."
        }
        // When a hold has run its course is the story's to say (§4.22).
        Command::Release { .. } if *viewer != Viewer::Dm => {
            "release is the DM's to send; send it as dm."
        }
        _ => return Ok(()),
    };
    Err(errors::error(ErrorCode::NotVisible, refusal))
}

/// Runs a command that moves goods between creatures, or looks at what one carries.
fn goods(session: &mut Session, command: &Command) -> Result<CommandResult, ApiError> {
    match command {
        Command::Give { actor, to, what } => session.give(&actor.0, &to.0, what),
        Command::Steal {
            actor,
            target,
            what,
        } => session.steal(&actor.0, &target.0, what),
        Command::Search { actor, from } => session.search(&actor.0, &from.0),
        Command::Loot { actor, from, what } => session.loot(&actor.0, &from.0, what.as_ref()),
        _ => unreachable!("not about goods"),
    }
}

/// Runs a command about one item: worn, in hand, attuned to, or on the ground.
fn things(session: &mut Session, command: &Command) -> Result<CommandResult, ApiError> {
    match command {
        Command::Attune { actor, item, end } => session.attune(&actor.0, item, *end),
        Command::Equip { actor, item } => session.equip(&actor.0, item),
        Command::Unequip { actor, item } => session.unequip(&actor.0, item),
        Command::Drop { actor, item } => session.drop_item(&actor.0, item),
        Command::PlaceItem { item, handle, at } => session.place_item(item, &handle.0, at),
        Command::PickUp { actor, item } => session.pick_up(&actor.0, &item.0),
        _ => unreachable!("not about an item"),
    }
}

/// Settles the road card with a hero's own words.
fn own_move(
    session: &mut Session,
    command: &Command,
    viewer: &Viewer,
) -> Result<CommandResult, ApiError> {
    let Command::OwnMove {
        actor,
        text,
        ability,
        skill,
        dc,
        success,
        failure,
    } = command
    else {
        unreachable!("not an own move");
    };
    session.own_move(
        &actor.0,
        text,
        (*ability, *skill, *dc),
        (success, failure.as_deref()),
        viewer,
    )
}

/// Runs a command of the session.
fn play(
    session: &mut Session,
    command: &Command,
    viewer: &Viewer,
) -> Result<CommandResult, ApiError> {
    match command {
        Command::Hello | Command::NewSession { .. } => unreachable!("handled by run"),
        Command::LoadScene {
            scene_id,
            party,
            cast,
            join,
            released,
        } => session.load_scene(scene_id, party, (cast, join), released, viewer),
        Command::StartCombat {
            encounter_id,
            alerted,
        } => session.start_combat(encounter_id, *alerted, viewer),
        Command::GetState => session.state(viewer),
        Command::EndCombat { reason, why } => session.end_combat(*reason, why.as_ref(), viewer),
        Command::StandDown { handles, how, why } => session.stand_down(handles, *how, why, viewer),
        Command::LegalActions { actor } => session.legal_actions(&actor.0, viewer),
        Command::Submit { .. } => submit(session, command, viewer),
        Command::React {
            actor,
            prompt_id,
            choice,
            spare,
        } => session.react(&actor.0, &prompt_id.0, *choice, spare.as_deref()),
        Command::EndTurn { actor, prompt_id } => session.end_turn(&actor.0, &prompt_id.0),
        Command::Release { actor, why } => session.release(&actor.0, *why),
        Command::Events { since } => Ok(CommandResult::Events {
            events: session.events(*since, viewer),
            next: session.log_head(),
        }),
        Command::Move {
            actor,
            to,
            prompt_id,
            partial,
        } => session.move_creature(
            &actor.0,
            to,
            prompt_id.as_ref().map(|p| p.0.as_str()),
            *partial,
        ),
        Command::GetSheet { actor } => session.sheet(&actor.0, viewer),
        Command::RequestCheck {
            actor,
            check,
            because,
        } => session.request_check(&actor.0, check, because.as_ref()),
        Command::ShortRest {
            participants,
            hit_dice,
        } => session.short_rest(participants, hit_dice),
        Command::Spawn { spawn_id } => session.spawn(spawn_id, viewer),
        Command::Help { actor, help } => session.help(&actor.0, help),
        Command::Give { .. }
        | Command::Steal { .. }
        | Command::Search { .. }
        | Command::Loot { .. } => goods(session, command),
        Command::Attune { .. }
        | Command::Equip { .. }
        | Command::Unequip { .. }
        | Command::Drop { .. }
        | Command::PlaceItem { .. }
        | Command::PickUp { .. } => things(session, command),
        Command::LayMark { .. } => session.lay_mark(command, viewer),
        Command::NoticeMark { mark, noticed } => session.notice_mark(&mark.0, noticed, viewer),
        Command::Bestiary => Ok(CommandResult::Bestiary {
            creatures: crate::adapter::monster::bestiary(),
        }),
        Command::PlaceCreature { .. } => session.place_creature(command, viewer),
        Command::StartFight { .. } => session.start_fight(command, viewer),
        Command::Mention { npcs } => session.mention(npcs, viewer),
        Command::StartCampaign { party, human } => {
            session.start_campaign(party, human.as_ref(), viewer)
        }
        Command::RestNight { actor, lodging } => session.rest_night(&actor.0, *lodging, viewer),
        Command::PassTime { span } => session.pass_time(*span, viewer),
        Command::EndScene { ending } => session.end_scene(ending, viewer),
        Command::CarryScene { scene_id } => session.carry_scene(scene_id, viewer),
        Command::ChooseCard { actor, choice } => session.choose_card(&actor.0, choice, viewer),
        Command::PickCard {
            card,
            reason,
            fallback,
        } => session.pick_card(card, reason, *fallback, viewer),
        Command::OwnMove { .. } => own_move(session, command, viewer),
        Command::Scout { actor } => session.scout(&actor.0, viewer),
        Command::SaveRoster => session.save_roster(viewer),
        Command::LevelUp { actor } => session.level_up(&actor.0, viewer),
        Command::PrepareSpells { actor } => session.prepare_spells(&actor.0, viewer),
        Command::AnswerLevelUp {
            actor,
            prompt_id,
            picks,
        } => session.answer_level_up(&actor.0, &prompt_id.0, picks, viewer),
        Command::Travel { actor, to, pace } => {
            session.travel(&actor.0, to.as_deref(), *pace, viewer)
        }
    }
}

fn submit(
    session: &mut Session,
    command: &Command,
    viewer: &Viewer,
) -> Result<CommandResult, ApiError> {
    let Command::Submit {
        actor,
        prompt_id,
        option_id,
        targets,
        point,
        aim,
        variant,
        words,
        spare,
    } = command
    else {
        unreachable!("play sends a submit");
    };
    // `point` is the older spelling of `aim: {kind: point}`.
    let aim = match (aim, point) {
        (Some(_), Some(_)) => {
            return Err(errors::error(
                ErrorCode::BadRequest,
                "Send aim or point, not both.",
            ));
        }
        (Some(aim), None) => Some(aim.clone()),
        (None, Some(point)) => Some(Aim::Point { point: *point }),
        (None, None) => None,
    };
    let submitted = session.submit(
        &actor.0,
        prompt_id.as_ref().map(|p| p.0.as_str()),
        option_id,
        targets,
        With {
            aim: aim.as_ref(),
            variant: variant.as_deref(),
            words: words.as_deref(),
            spare: *spare,
        },
    );
    // A refused variant lists the actor's valid ones (AGT-50): only the actor's
    // owner and the DM may list its options, as with legal_actions.
    submitted.map_err(|mut error| {
        if !projection::lists_options(viewer, &actor.0)
            && let Some(at) = error.message.find(adapter::game::VALID_VARIANTS)
        {
            error.message.truncate(at);
            error.message.push_str("; see legal_actions.");
        }
        error
    })
}

fn encode(response: &Response) -> String {
    serde_json::to_string(response).expect("contract types always serialize")
}

/// Scene validation messages quote stat-block numbers (AC, proficiency bonus) that only the DM
/// may see (protocol §5), so a creature viewer gets a plain `bad_scene` and the details go to
/// stderr.
fn for_viewer(mut error: ApiError, viewer: &Viewer) -> ApiError {
    if error.code == ErrorCode::BadScene && *viewer != Viewer::Dm {
        crate::log::log_line!("bad_scene: {}", error.message);
        error.message = "The scene is invalid; the DM can see why.".into();
    }
    // Why a fight cannot end early names the encounter's scene rules (surrender, end reasons),
    // and an automatic spawn names its trigger: scenario data.
    if *viewer != Viewer::Dm {
        let player_message = match (error.code, error.reason) {
            (ErrorCode::SurrenderNotAvailable, _) => {
                Some("Surrender is not available in this fight right now; the DM can see why.")
            }
            (ErrorCode::Rejected, Some(RejectReason::ConditionNotMet)) => {
                Some("This fight cannot end that way right now; the DM can see why.")
            }
            (ErrorCode::Rejected, Some(RejectReason::Automatic)) => {
                Some("Those creatures arrive by themselves; the DM can see when.")
            }
            _ => None,
        };
        if let Some(message) = player_message {
            crate::log::log_line!("{:?}: {}", error.code, error.message);
            error.message = message.into();
        }
    }
    // Scene ids are scenario data: only the DM learns which ones exist.
    if *viewer != Viewer::Dm
        && let Some(hint) = &mut error.hint
    {
        hint.known_ids.clear();
        if hint.legal_option_ids.is_empty() && hint.awaiting.is_none() {
            error.hint = None;
        }
    }
    error
}

/// A seed for a session that did not ask for one, from the standard library's per-process
/// random hasher keys, so no RNG dependency is needed here.
fn random_seed() -> u32 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish() as u32
}

/// A roster this engine can read: format 2 (a format 1 roster is refused in one plain line,
/// API-51), each handle once, each pregen a file it has, at the contract's start too.
fn check_roster(roster: &nat20_api_contract::Roster) -> Result<(), nat20_api_contract::ApiError> {
    let bad = |message: String| errors::error(ErrorCode::BadRoster, message);
    if roster.format == 1 {
        return Err(bad(
            "This party was saved before the road learned to remember, and this engine cannot read it. Start a new party.".to_owned(),
        ));
    }
    if roster.format != nat20_api_contract::ROSTER_FORMAT {
        return Err(bad(format!(
            "The roster is format {}; this engine reads format {}.",
            roster.format,
            nat20_api_contract::ROSTER_FORMAT
        )));
    }
    if let Some(start) = &roster.contract_start {
        check_characters(&start.characters)?;
    }
    check_characters(&roster.characters)
}

/// Each handle once, each pregen a file this engine has.
fn check_characters(
    characters: &[nat20_api_contract::RosterCharacter],
) -> Result<(), nat20_api_contract::ApiError> {
    let bad = |message: String| errors::error(ErrorCode::BadRoster, message);
    let mut seen = std::collections::HashSet::new();
    for character in characters {
        if !seen.insert(&character.handle.0) {
            return Err(bad(format!(
                "The roster lists {} twice.",
                character.handle.0
            )));
        }
        adapter::pregen::read(&character.pregen).map_err(|_| {
            bad(format!(
                "The roster's {} names pregen {}, which this engine does not have.",
                character.handle.0, character.pregen
            ))
        })?;
    }
    Ok(())
}
