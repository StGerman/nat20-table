//! Foes that leave a fight while the rest fight on (API-131, design `trust-the-narrator` §4.2,
//! decision 0182): one that gives up is out of the order at once, one that runs makes for the
//! edge on its next turn and is gone if it gets clear.

use nat20_api_contract::StandDown;
use nat20_core::parry3d::na::Vector3;

use super::*;

const DASH: &str = "nat20_core::action.dash";
/// How many ways a runner looks for the one that takes it farthest.
const WAYS: usize = 16;
/// The shortest run worth making, in metres.
const LEAST_RUN_M: f32 = 0.3;

/// Who has left the running fight, and who is about to. Forgotten when a fight starts.
#[derive(Default)]
pub(super) struct Leavers {
    /// Who gave up, in order. They stand in the scene.
    pub(super) yielded: Vec<Entity>,
    /// Who got away, in order. They are in no scene.
    pub(super) ran: Vec<Runaway>,
    /// Who runs on its next turn.
    running: Vec<Entity>,
    /// How far the one whose turn it is has got: its round, itself and its next step.
    flight: Option<(usize, Entity, Flight)>,
    /// How the last of them left, until the fight is looked at: the end it makes, if nobody of
    /// their side is left in it.
    pub(super) last: Option<CombatOverReason>,
}

/// A foe that got away.
pub(super) struct Runaway {
    pub(super) entity: Entity,
    pub(super) handle: String,
    pub(super) npc: Option<String>,
    /// Its whole worth in Experience Points.
    pub(super) worth: u32,
}

/// What a runner does next on its turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flight {
    Run,
    Dash,
    RunOn,
    /// Gone, if it got clear.
    Leave,
}

impl Leavers {
    /// Whether the creature under `handle` left the fight, either way.
    pub(super) fn ran(&self, handle: &str) -> bool {
        self.ran.iter().any(|gone| gone.handle == handle)
    }

    pub(super) fn runs(&self, entity: Entity) -> bool {
        self.running.contains(&entity)
    }
}

impl Game {
    /// Takes `handles` out of the running fight: they give up, or run on their next turns. The
    /// fight ends when nobody of their side is left in it.
    pub fn stand_down(&mut self, handles: &[Handle], how: StandDown) -> Result<(), ApiError> {
        let foes = self.foes_named(handles)?;
        let Some(fight) = self.running_encounter() else {
            return Err(no_fight());
        };
        match how {
            StandDown::Run => {
                let news = foes.into_iter().filter(|e| !self.leavers.runs(*e));
                let news: Vec<Entity> = news.collect();
                self.leavers.running.extend(news);
            }
            StandDown::Yield => self.give_up(fight, &foes),
        }
        self.advance();
        Ok(())
    }

    /// The foes `handles` names, each one that can still choose to stop.
    fn foes_named(&self, handles: &[Handle]) -> Result<Vec<Entity>, ApiError> {
        if self.running_encounter().is_none() {
            return Err(no_fight());
        }
        if handles.is_empty() {
            return Err(error(
                ErrorCode::BadRequest,
                "Name who stands down, by handle.",
            ));
        }
        // What is under way would be resolved against somebody no longer in the fight.
        if let Awaiting::Reaction { reactor, .. } = self.awaiting() {
            return Err(rejected(
                RejectReason::ConditionNotMet,
                format!(
                    "{} has a reaction to answer first; call it again after that.",
                    self.handle_of(reactor)
                ),
            ));
        }
        let mut foes = Vec::new();
        for handle in handles {
            let entity = self.entity(&handle.0)?;
            if foes.contains(&entity) {
                return Err(error(
                    ErrorCode::BadRequest,
                    format!("{} is named twice.", handle.0),
                ));
            }
            let fights = self.side_of(entity) == Some(Side::Hostile)
                && systems::combat::is_in_combat(&self.engine, entity);
            if !fights || life_state_name(&self.engine, entity) != "normal" {
                return Err(rejected(
                    RejectReason::InvalidTarget,
                    format!("{} is no foe on its feet in this fight.", handle.0),
                ));
            }
            foes.push(entity);
        }
        Ok(foes)
    }

    /// `foes` lay down their arms and leave the order; the turn of one that has it now ends.
    fn give_up(&mut self, fight: EncounterId, foes: &[Entity]) {
        let round = self.round();
        self.drain();
        self.lay_down_arms(foes, Some(Side::Party), round);
        self.leavers.running.retain(|e| !foes.contains(e));
        self.leavers.yielded.extend(foes);
        self.leavers.last = Some(CombatOverReason::Surrender);
        let current = self.engine.encounter(&fight).map(|f| f.current_entity());
        if let Some(current) = current.filter(|e| foes.contains(e)) {
            self.leave_turn(current);
        }
        for foe in foes {
            systems::combat::remove_participant(&mut self.engine, fight, *foe);
        }
        self.drain();
    }

    /// Ends the turn of a creature that is leaving the fight on it.
    fn leave_turn(&mut self, actor: Entity) {
        systems::combat::end_turn(&mut self.engine, actor)
            .expect("the turn ends on the current creature with no prompt open");
        self.drain();
    }

    /// The turn of a creature that runs: as far from its enemies as its Speed takes it, a Dash and
    /// on again, one step a call. At the end it is gone, unless an enemy stands beside it or it
    /// has no way to go at all: then it tries again on its next turn. Whether it is such a creature.
    pub(super) fn run_away(&mut self, actor: Entity, round: usize) -> bool {
        let stuck = EffectId::new("nat20_core", INCAPACITATED);
        if !self.leavers.runs(actor) || systems::effects::has_effect(&self.engine, actor, &stuck) {
            return false;
        }
        let step = match self.leavers.flight {
            Some((r, e, step)) if r == round && e == actor => step,
            _ => Flight::Run,
        };
        // Held fast, or hemmed in with no way to go: not even the nearest enemy's distance helps.
        if step == Flight::Run && self.ways(actor).is_empty() {
            self.leave_turn(actor);
            return true;
        }
        let dash: ActionId = DASH.parse().expect("a valid action id");
        let (went, next) = match step {
            Flight::Run => (self.walk_off(actor), Flight::Dash),
            Flight::Dash => (
                self.submit_entity(actor, &dash, None, 0, &[], None).is_ok(),
                Flight::RunOn,
            ),
            Flight::RunOn => (self.walk_off(actor), Flight::Leave),
            Flight::Leave => (false, Flight::Leave),
        };
        self.leavers.flight = Some((round, actor, if went { next } else { Flight::Leave }));
        if went {
            return true;
        }
        let beside = self.targets_of(actor).first().map(|near| near.distance_m);
        if beside.is_some_and(|m| m <= REACH_M) {
            self.leave_turn(actor);
        } else {
            self.get_away(actor);
        }
        true
    }

    /// Where a walk of all its movement ends, each way `actor` can go at all.
    fn ways(&self, actor: Entity) -> Vec<Point3<f32>> {
        let Some(here) = systems::geometry::get_foot_position(&self.engine.world, actor) else {
            return Vec::new();
        };
        let reach = remaining_movement_m(&self.engine, actor);
        (0..WAYS)
            .map(|way| std::f32::consts::TAU * way as f32 / WAYS as f32)
            .map(|angle| here + Vector3::new(angle.cos(), 0.0, angle.sin()) * reach)
            .filter_map(|goal| systems::movement::walk(&self.engine, actor, &goal).ok())
            .filter_map(|path| path.taken_path.end().copied())
            .filter(|end| (end - here).norm() >= LEAST_RUN_M)
            .collect()
    }

    /// Has `actor` walk as far from its nearest enemy as its movement takes it. False when no walk
    /// takes it farther.
    fn walk_off(&mut self, actor: Entity) -> bool {
        let world = &self.engine.world;
        let Some(here) = systems::geometry::get_foot_position(world, actor) else {
            return false;
        };
        let enemies: Vec<Point3<f32>> = self
            .hostiles_of(actor)
            .iter()
            .filter_map(|t| systems::geometry::get_foot_position(world, t.entity))
            .collect();
        let clear = |p: &Point3<f32>| {
            let near = enemies.iter().map(|e| (p - e).norm());
            near.fold(f32::INFINITY, f32::min)
        };
        let farther = self.ways(actor).into_iter();
        let goal = farther
            .filter(|end| clear(end) > clear(&here))
            .max_by(|a, b| clear(a).total_cmp(&clear(b)));
        let Some(goal) = goal else {
            return false;
        };
        let walk = Activity::Move {
            entity: actor,
            goal,
        };
        if self.engine.submit_activity(walk).is_err() {
            return false;
        }
        self.walks.push(Walk {
            entity: actor,
            from: here,
            after_reaction: false,
            anchor: None,
        });
        true
    }

    /// `actor` is out of sight: out of the fight and of the scene, its turn over.
    fn get_away(&mut self, actor: Entity) {
        self.drain();
        self.log_unseen_changes();
        let handle = self.handle_of(actor);
        let handles = vec![Handle(handle.clone())];
        let round = self.round();
        self.pending
            .push(Pending::public(round, EventKind::Fled { handles }));
        let npc = self.npc_of(actor);
        self.leavers.ran.push(Runaway {
            entity: actor,
            handle,
            npc,
            worth: systems::experience::worth(&self.engine.world, actor),
        });
        self.leavers.running.retain(|e| *e != actor);
        self.leavers.last = Some(CombatOverReason::Fled);
        self.leave_turn(actor);
        let _ = self.engine.despawn(actor);
        self.hp.remove(&actor);
        self.scene.creatures.retain(|c| c.entity != actor);
        self.drain();
    }

    /// The person of the story `entity` is, if it is one.
    pub(super) fn npc_of(&self, entity: Entity) -> Option<String> {
        let found = self.scene.creatures.iter().find(|c| c.entity == entity);
        found.and_then(|c| c.npc.clone())
    }

    /// Who of the running fight runs on their next turn, in the order they were named.
    pub(super) fn running_away(&self) -> Vec<Handle> {
        let running = self.leavers.running.iter();
        running.map(|e| Handle(self.handle_of(*e))).collect()
    }
}

fn no_fight() -> ApiError {
    error(
        ErrorCode::WrongMode,
        "There is no combat in this scene to stand down from.",
    )
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    const RESTRAINED: &str = "effect.condition.restrained";

    /// Ends turns until Bren has his next one; what was logged on the way.
    fn to_bren(game: &mut Game) -> Vec<EventKind> {
        let mut kinds = Vec::new();
        for turn in 0..40 {
            kinds.extend(game.take_entries().into_iter().map(|e| e.kind));
            match game.awaiting() {
                Awaiting::Action { actor } => {
                    let who = game.handle_of(actor);
                    if turn > 0 && who == "bren" {
                        return kinds;
                    }
                    game.end_turn(&who).unwrap();
                }
                Awaiting::Reaction { reactor, .. } => {
                    let who = game.handle_of(reactor);
                    game.react(&who, None, None).unwrap();
                }
                Awaiting::CombatOver { .. } => return kinds,
                other => panic!("the fight stops at {other:?}"),
            }
        }
        panic!("Bren's turn never comes");
    }

    /// A foe held fast does not get away, beside an enemy or far from every one: it stays in the
    /// fight, does nothing else, and runs as soon as it can.
    #[test]
    fn a_foe_that_cannot_get_clear_stays_and_tries_again() {
        stays_while_held(None);
        stays_while_held(Some(Point3::new(12.0, 0.0, 12.0)));
    }

    fn stays_while_held(stands: Option<Point3<f32>>) {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "stand_down_yard").unwrap();
        crate::adapter::seed_dice(29);
        let Ok(mut game) = Game::load(None, &scene, &[], &[], None) else {
            panic!("stand_down_yard loads");
        };
        game.start_combat("yard_fight").unwrap();
        let snag = game.entity("snag").unwrap();
        if let Some(stands) = stands {
            systems::geometry::teleport_to(&mut game.engine.world, snag, &stands);
            let near = game.targets_of(snag).first().map(|t| t.distance_m);
            assert!(near.is_some_and(|m| m > REACH_M), "{near:?}");
        }
        let held = EffectId::new("nat20_core", RESTRAINED);
        systems::effects::add_permanent_effect(
            &mut game.engine,
            snag,
            held.clone(),
            &ModifierSource::Custom("Test".into()),
            None,
        );
        game.stand_down(&[Handle("snag".into())], StandDown::Run)
            .unwrap();
        assert_eq!(game.running_away(), [Handle("snag".into())]);
        let fled = |kinds: &[EventKind]| kinds.iter().any(|k| matches!(k, EventKind::Fled { .. }));
        let kinds = to_bren(&mut game);
        assert!(!fled(&kinds), "{kinds:?}");
        assert!(
            !kinds
                .iter()
                .any(|k| matches!(k, EventKind::Action { actor, .. } if actor.0 == "snag")),
            "{kinds:?}"
        );
        assert_eq!(game.running_away(), [Handle("snag".into())]);

        systems::effects::remove_effects_by_id(&mut game.engine, snag, &held);
        let kinds = to_bren(&mut game);
        assert!(fled(&kinds), "{kinds:?}");
        assert!(game.running_away().is_empty());
        assert!(game.entity("snag").is_err());
    }
}
