//! Loading a scene (protocol `load_scene`): what is checked before anything changes, the
//! creatures it carries in and spawns, and the ten minutes that pass on the way.

use super::*;
use nat20_api_contract::{LeftHow, LeftScene};

/// The scene's own creatures, then those its spawns place later.
fn scene_defs(scene: &SceneFile) -> impl Iterator<Item = &nat20_api_contract::SceneCreature> {
    scene
        .creatures
        .iter()
        .chain(scene.spawns.iter().flat_map(|s| &s.creatures))
}

/// Why `party` cannot enter `scene` from the game `previous`, before anything is read or changed.
fn check_load(
    previous: Option<&Game>,
    scene: &SceneFile,
    party: &[Handle],
) -> Result<(), ApiError> {
    // An open level-up belongs to a creature of this game: a scene that leaves it behind
    // would leave its prompt unanswerable (API-44).
    if let Some(open) = previous.and_then(|g| g.level_up.as_ref())
        && !party.iter().any(|h| h.0 == open.handle())
    {
        return Err(rejected(
            RejectReason::LevelUpOpen,
            format!(
                "{} is open; carry {} into the next scene or answer it first.",
                open.what(),
                open.handle()
            ),
        ));
    }
    if scene.creatures.is_empty() && party.is_empty() {
        return Err(if scene.party_start.is_empty() {
            error(ErrorCode::BadScene, "A scene needs at least one creature.")
        } else {
            error(
                ErrorCode::BadRequest,
                format!(
                    "Scene {} places no creature of its own; carry its party in with load_scene{{party}}.",
                    scene.id
                ),
            )
        });
    }
    if !party.is_empty() && scene.party_start.is_empty() {
        return Err(error(
            ErrorCode::BadRequest,
            format!("Scene {} takes no party (it has no party_start).", scene.id),
        ));
    }
    // Carried creatures share the scene's handle space, spawn creatures included.
    if let Some(clash) = party
        .iter()
        .find(|h| scene_defs(scene).any(|c| c.handle == **h))
    {
        return Err(error(
            ErrorCode::BadScene,
            format!(
                "{} is carried in and also defined by scene {}.",
                clash.0, scene.id
            ),
        ));
    }
    Ok(())
}

/// The pregen files `scene` names. Files are read and stat block ids checked before anything is
/// spawned, the spawns' with the scene's own.
fn read_pregens(scene: &SceneFile) -> Result<HashMap<String, PregenFile>, ApiError> {
    let mut pregens = HashMap::new();
    for def in scene_defs(scene) {
        if let Some(id) = &def.pregen
            && !pregens.contains_key(id)
        {
            let file = pregen::read(id).map_err(|m| error(ErrorCode::BadScene, m))?;
            pregens.insert(id.clone(), file);
        }
        if let Some(monster) = &def.monster {
            monster::check(monster).map_err(|m| error(ErrorCode::BadScene, m))?;
        }
    }
    Ok(pregens)
}

impl Game {
    /// Loads `scene` in explore mode. The first scene gets a new engine; every later scene
    /// reuses the previous one, so the creatures in `party` keep everything the engine tracks
    /// (Hit Points, resources, spell slots, life state). They are placed at the scene's
    /// `party_start` anchors in party order, the last anchor taking any extra creatures and no two
    /// standing in one space. Every
    /// other creature of the previous scene is removed, and a running fight is abandoned.
    ///
    /// The scene has been read and checked by [`crate::scene::read`], and the session has
    /// checked that every party handle is a creature of `previous`. If loading fails, `previous`
    /// comes back unchanged in the error, so a refused load changes nothing. With `left`, the
    /// scene was played before and `scene` lists its creatures as they were left (API-128).
    pub fn load(
        previous: Option<Game>,
        scene: &SceneFile,
        party: &[Handle],
        roster: &[RosterCharacter],
        left: Option<&LeftScene>,
    ) -> Result<Self, (Option<Game>, ApiError)> {
        let read = check_load(previous.as_ref(), scene, party).and_then(|()| read_pregens(scene));
        let pregens = match read {
            Ok(pregens) => pregens,
            Err(e) => return Err((previous, e)),
        };

        let had_previous = previous.is_some();
        let (mut game, carried) = match previous {
            Some(mut game) => {
                let carried = game.carried(party);
                game.keys = RollKeys::default();
                (game, carried)
            }
            None => {
                let mut game = Self::empty(scene.id.clone(), scene.map.as_deref());
                if let Err(why) = bonds::restore_charges(&mut game.engine, roster) {
                    let message = format!("The roster's {why}.");
                    return Err((None, error(ErrorCode::BadRoster, message)));
                }
                (game, Vec::new())
            }
        };
        game.roster = roster.to_vec();
        let creatures = match game.spawn_scene(scene, carried, &pregens, left.is_some()) {
            Ok(creatures) => creatures,
            Err(e) => return Err((had_previous.then_some(game), e)),
        };

        // Commit: nothing below can fail.
        if let Some(id) = game.encounter.take()
            && game.engine.encounter(&id).is_some()
        {
            systems::combat::end_encounter(&mut game.engine, &id);
        }
        game.stand_up();
        game.pass_ten_minutes();
        // The update sweeps what expired, and what ran out is logged while the old scene's
        // casters still have their handles, before anyone leaves.
        game.engine.update(0.0);
        game.log_unseen_changes();
        game.clear_old_scene(&creatures);
        game.set_place(scene);
        game.place_creatures(scene, party.len(), &creatures);
        game.start_scene(scene, creatures, pregens);
        if let Some(left) = left {
            game.stand_as_left(left, party);
        }
        Ok(game)
    }

    /// The living creatures that surrendered or are tied up and are not of the party, in scene
    /// order, each with what ties it.
    fn captured(
        &self,
    ) -> impl Iterator<Item = (&SceneCreature, Option<nat20_api_contract::Binding>)> {
        self.scene.creatures.iter().filter_map(|c| {
            if c.side == Side::Party || life_state_name(&self.engine, c.entity) == "dead" {
                return None;
            }
            let bound = conditions::binding(&self.engine, c.entity, &self.scene.handles);
            (bound.is_some() || self.yielded.contains(&c.entity)).then_some((c, bound))
        })
    }

    /// The captives of the scene, for the DM.
    pub fn captives(&self) -> Vec<Handle> {
        self.captured()
            .map(|(c, _)| Handle(c.handle.clone()))
            .collect()
    }

    /// The `left_behind` events of the captives a `load_scene` with this `party` leaves here
    /// (API-118), in scene order: every living creature that surrendered or is tied up and is
    /// not of the party. `released` are the ones let go; each must be such a captive.
    pub fn left_behind(
        &self,
        party: &[Handle],
        released: &[Handle],
    ) -> Result<Vec<EventKind>, ApiError> {
        let mut left = Vec::new();
        let mut free: Vec<&Handle> = released.iter().collect();
        for (c, bound) in self.captured() {
            if party.iter().any(|h| h.0 == c.handle) {
                continue;
            }
            let let_go = free.iter().position(|h| h.0 == c.handle);
            let (how, bound) = match (let_go, bound) {
                (Some(i), _) => {
                    free.remove(i);
                    (LeftHow::Released, None)
                }
                (None, Some(binding)) => (LeftHow::Bound, Some(binding)),
                (None, None) => (LeftHow::Unbound, None),
            };
            left.push(EventKind::LeftBehind {
                handle: Handle(c.handle.clone()),
                how,
                bound,
            });
        }
        match free.first() {
            None => Ok(left),
            Some(h) => Err(error(
                ErrorCode::BadRequest,
                format!(
                    "{} is no captive to let go: released names living creatures of this scene that surrendered or are tied up and stay behind, each once.",
                    h.0
                ),
            )),
        }
    }

    /// The creatures of the running scene that `party` names, in its order.
    fn carried(&self, party: &[Handle]) -> Vec<SceneCreature> {
        party
            .iter()
            .map(|h| {
                let found = self.scene.creatures.iter().find(|c| c.handle == h.0);
                SceneCreature {
                    carried: true,
                    ..found.expect("the session checks party handles").clone()
                }
            })
            .collect()
    }

    /// Spawns the scene's own creatures and returns them after those `carried` in. On any failure
    /// they are removed again. In a scene stood up as it was left (`again`) everybody goes by
    /// their side: whoever gave up there is nobody's foe, whatever the factions say.
    fn spawn_scene(
        &mut self,
        scene: &SceneFile,
        carried: Vec<SceneCreature>,
        pregens: &HashMap<String, PregenFile>,
        again: bool,
    ) -> Result<Vec<SceneCreature>, ApiError> {
        let spawned = self.spawn_all(&scene.creatures, pregens)?;
        self.settle_captives(&carried, &spawned);
        if again {
            for (i, c) in spawned.iter().enumerate() {
                for other in carried.iter().chain(&spawned[i + 1..]) {
                    if !sides_agree(&self.engine, c, other) {
                        self.align_attitudes(c, other);
                    }
                }
            }
        }
        let creatures: Vec<SceneCreature> =
            carried.into_iter().chain(spawned.iter().cloned()).collect();
        if let Err(e) = self.try_spawns(scene, &creatures, pregens) {
            self.remove_spawned(&spawned);
            return Err(e);
        }
        Ok(creatures)
    }

    /// Spawn creatures are placed later. Spawning each one now, and removing it again, runs
    /// every check placing it will, so a scene that loads can always place its spawns.
    fn try_spawns(
        &mut self,
        scene: &SceneFile,
        creatures: &[SceneCreature],
        pregens: &HashMap<String, PregenFile>,
    ) -> Result<(), ApiError> {
        let trial = self.spawn_all(scene.spawns.iter().flat_map(|s| &s.creatures), pregens)?;
        self.settle_captives(creatures, &trial);
        let all: Vec<SceneCreature> = creatures.iter().chain(&trial).cloned().collect();
        self.keep_neutral(&all);
        let sides = check_sides(&self.engine, &all);
        self.remove_spawned(&trial);
        sides
    }

    /// A goblin that gave up, or a boss led in tied, comes to people its faction calls enemies,
    /// and no scene file could have foreseen it (API-127): each of the `present` creatures that
    /// was carried in and is not of the party, and each of the `new` ones, go by their sides
    /// instead. The party and the scene's own creatures are left to [`check_sides`].
    pub(super) fn settle_captives(&mut self, present: &[SceneCreature], new: &[SceneCreature]) {
        for captive in present
            .iter()
            .filter(|c| c.carried && c.side != Side::Party)
        {
            for other in new {
                if !sides_agree(&self.engine, captive, other) {
                    self.align_attitudes(captive, other);
                }
            }
        }
    }

    /// Spawns each of `defs`, or none: a failure removes those before it.
    fn spawn_all<'a>(
        &mut self,
        defs: impl IntoIterator<Item = &'a nat20_api_contract::SceneCreature>,
        pregens: &HashMap<String, PregenFile>,
    ) -> Result<Vec<SceneCreature>, ApiError> {
        let mut spawned: Vec<SceneCreature> = Vec::new();
        for def in defs {
            match spawn_creature(&mut self.engine, def, pregens, &self.roster) {
                Ok(entity) => spawned.push(SceneCreature {
                    handle: def.handle.0.clone(),
                    entity,
                    side: def.side,
                    control: def.control,
                    pregen: def.pregen.clone(),
                    monster: def.monster.clone(),
                    npc: def.npc.clone(),
                    stays: def.stays,
                    block_pack: goods::block_pack(&self.engine, entity, def),
                    carried: false,
                }),
                Err(e) => {
                    self.remove_spawned(&spawned);
                    return Err(e);
                }
            }
        }
        Ok(spawned)
    }

    fn remove_spawned(&mut self, spawned: &[SceneCreature]) {
        for c in spawned {
            let _ = self.engine.despawn(c.entity);
        }
        self.global_seen = self.engine.event_log.events.len();
    }

    /// Ten minutes pass between scenes (decision D9): a round of turns for every 6 seconds,
    /// counted on the turns of the scene being left, helpers the new scene leaves behind
    /// included. Whatever lasts until someone's next turn (a Help's Advantage) ends, and so
    /// does every spell of ten minutes or less (Bless, Guidance, Shield of Faith) with the
    /// Concentration holding it. Time passes for the creatures left behind too, so a spell
    /// they shared with a carried creature ends on both sides.
    fn pass_ten_minutes(&mut self) {
        let turns: Vec<Entity> = self.scene.creatures.iter().map(|c| c.entity).collect();
        for _ in 0..ROUNDS_BETWEEN_SCENES {
            for &turn in &turns {
                for boundary in [TurnBoundary::Start, TurnBoundary::End] {
                    for &entity in &turns {
                        systems::effects::effects_mut(&mut self.engine.world, entity).advance_time(
                            TimeStep::TurnBoundary {
                                entity: turn,
                                boundary,
                            },
                        );
                    }
                }
            }
        }
        // The creatures' own clocks move on by the same ten minutes, effects aside (the rounds
        // above did those), so the 16 hours core counts before the next Long Rest keep step
        // with the world's clock across scene changes.
        for &entity in &turns {
            if let Ok(mut clock) = self.engine.world.get::<&mut EntityClock>(entity) {
                let mode = clock.mode();
                clock.set_mode(TimeMode::RealTime);
                clock.update(TimeStep::RealTime {
                    delta_seconds: (ROUNDS_BETWEEN_SCENES * 6) as f32,
                });
                clock.set_mode(mode);
            }
        }
    }

    /// Removes the old scene's creatures that are not among `creatures`, and what lay on its
    /// ground: items stay where they lay, with the scene they lay in.
    fn clear_old_scene(&mut self, creatures: &[SceneCreature]) {
        for old in &self.scene.creatures {
            if !creatures.iter().any(|c| c.entity == old.entity) {
                let _ = self.engine.despawn(old.entity);
                self.hp.remove(&old.entity);
            }
        }
        for item in &self.scene.ground {
            let _ = self.engine.despawn(item.entity);
        }
    }

    /// The scene's terrain, and its light over the whole place (API-80): absent is Bright Light.
    fn set_place(&mut self, scene: &SceneFile) {
        if self.map != scene.map {
            self.engine.geometry = load_geometry(scene.map.as_deref());
            self.map = scene.map.clone();
        }
        self.engine.ambient_light = match scene.light {
            None | Some(Light::Bright) => LightLevel::Bright,
            Some(Light::Dim) => LightLevel::Dim,
            Some(Light::Darkness) => LightLevel::Darkness,
        };
    }

    /// Stands the first `carried` creatures at the scene's `party_start`, no two on one point
    /// ([`scene::party_spots`]), and each new one where the scene puts it.
    fn place_creatures(&mut self, scene: &SceneFile, carried: usize, creatures: &[SceneCreature]) {
        let spots = scene::party_spots(scene, carried);
        for (i, c) in creatures.iter().enumerate() {
            let at = if let Some(point) = spots.get(i) {
                Placement::Point { point: *point }
            } else {
                scene
                    .creatures
                    .iter()
                    .find(|d| d.handle.0 == c.handle)
                    .expect("every new creature comes from the scene")
                    .at
                    .clone()
            };
            systems::geometry::teleport_to_ground(
                &mut self.engine.world,
                &self.engine.geometry,
                c.entity,
                &to_core_point(scene::position(scene, &at)),
            );
            self.hp
                .entry(c.entity)
                .or_insert_with(|| hit_points(&self.engine, c.entity));
        }
    }

    /// Makes `scene` the running one, with nothing tried, fought or placed in it yet.
    fn start_scene(
        &mut self,
        scene: &SceneFile,
        creatures: Vec<SceneCreature>,
        pregens: HashMap<String, PregenFile>,
    ) {
        self.scene = Scene {
            id: scene.id.clone(),
            handles: creatures
                .iter()
                .map(|c| (c.entity, c.handle.clone()))
                .collect(),
            creatures,
            anchors: scene.anchors.clone(),
            checks: scene.checks.clone(),
            hazards: scene.hazards.clone(),
            encounters: scene.encounters.clone(),
            attempted: HashSet::new(),
            told: Vec::new(),
            unmoved: Vec::new(),
            fought: HashSet::new(),
            own_fights: HashSet::new(),
            spawns: scene.spawns.clone(),
            placed: BTreeSet::new(),
            pregens,
            allies: HashSet::new(),
            ground: Vec::new(),
            marks: Vec::new(),
        };
        self.scene_encounter = None;
        self.winner = None;
        self.scripted_turn = None;
        self.scripted_block = None;
        self.spawn_round = 0;
        // Spawning, despawning and ending a fight write nothing the log shows; skip them.
        self.global_seen = self.engine.event_log.events.len();
        for c in &scene.creatures {
            if let Some(bound) = &c.bound {
                self.tie_up(&c.handle.0, bound);
            }
        }
        let known = |c: &&nat20_api_contract::SceneCreature| c.hurt.is_some() || c.bound.is_some();
        for c in scene.creatures.iter().filter(known) {
            if let Ok(entity) = self.entity(&c.handle.0) {
                self.known_hurt(entity);
            }
        }
    }

    /// Ties `handle` up as its scene says somebody already did (API-126). Whoever tied it may be
    /// gone from the scene: then nobody is named for it.
    fn tie_up(&mut self, handle: &str, bound: &nat20_api_contract::Binding) {
        let Ok(entity) = self.entity(handle) else {
            return;
        };
        let by = bound.by.as_ref().and_then(|by| self.entity(&by.0).ok());
        systems::effects::add_effect_template(
            &mut self.engine,
            by.unwrap_or(entity),
            entity,
            ModifierSource::Custom("Bound".into()),
            &EffectInstanceTemplate {
                effect_id: conditions::binding_effect(bound.with),
                lifetime: EffectLifetimeTemplate::Permanent,
                end_condition: None,
                grapple: None,
            },
            None,
            ActionConditionResolution::Unconditional,
        );
    }

    /// The Hit Points people were left with, by npc id, for whoever this scene places from now
    /// on, its spawns included.
    pub fn remember_wounds(&mut self, wounds: HashMap<String, u32>) {
        self.wounds = wounds;
    }

    /// A person comes back with the Hit Points they were last left with (API-126), where the
    /// scene has them with more.
    pub fn keep_wound(&mut self, handle: &str, npc: Option<&str>) {
        let (Some(&hp), Ok(entity)) = (
            npc.and_then(|npc| self.wounds.get(npc)),
            self.entity(handle),
        ) else {
            return;
        };
        if hp < hit_points(&self.engine, entity).0 {
            systems::health::restore(&mut self.engine.world, entity, hp);
            self.hp.insert(entity, hit_points(&self.engine, entity));
        }
    }

    /// A night's sleep brings a wounded person back to their maximum (API-126). It knits no
    /// broken leg and cures no illness, so somebody with an injury stays as they are, and so
    /// does somebody down.
    pub fn sleep_wound_off(&mut self, handle: &str) {
        let Ok(entity) = self.entity(handle) else {
            return;
        };
        let world = &self.engine.world;
        let up = matches!(
            world.get::<&LifeState>(entity).as_deref(),
            Ok(LifeState::Normal)
        );
        if up && !conditions::injured(&self.engine, entity) {
            let (_, max, _) = hit_points(&self.engine, entity);
            systems::health::restore(&mut self.engine.world, entity, max);
            self.hp.insert(entity, hit_points(&self.engine, entity));
        }
    }

    /// What is wrong with somebody who comes hurt, ill or tied up (API-124 to API-126) is how the
    /// party finds them, not news, so its beginning is not logged.
    pub(super) fn known_hurt(&mut self, entity: Entity) {
        self.shown.insert(entity, self.snapshot(entity));
    }
}
