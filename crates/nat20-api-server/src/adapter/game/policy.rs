//! What a scripted creature does on its turn when it is not attacking: what its condition leaves it
//! (API-85, new-trades design rule T4), the fire on it, and the walk to a foe it can't reach yet
//! (MON-29, what-never-worked design rules F6 and W1 to W4).

use super::*;

const DASH: &str = "nat20_core::action.dash";
const EXTINGUISH: &str = "nat20_core::action.extinguish_burning";

/// What a scripted creature coming for an enemy does next on this turn.
#[derive(Debug, Clone, Copy)]
pub(super) enum Approach {
    /// Walk its Speed.
    Walk,
    /// Take Dash.
    Dash,
    /// Walk on with what Dash gave.
    WalkOn,
    /// Nothing more.
    Done,
}

impl Game {
    /// A creature turned by Turn Undead walks as far from the Cleric as it can, and then ends its
    /// turn: it takes no action. Whether `actor` is turned.
    pub(super) fn follow_turning(&mut self, actor: Entity) -> bool {
        let turned = systems::turn_undead::turned();
        if !systems::effects::has_effect(&self.engine, actor, &turned) {
            return false;
        }
        let from = systems::geometry::get_foot_position(&self.engine.world, actor);
        let goal = systems::turn_undead::flight_goal(&self.engine, actor);
        if let (Some(from), Some(goal)) = (from, goal) {
            let walk = Activity::Move {
                entity: actor,
                goal,
            };
            if self.engine.submit_activity(walk).is_ok() {
                self.walks.push(Walk {
                    entity: actor,
                    from,
                    after_reaction: false,
                    anchor: None,
                });
                return true;
            }
        }
        systems::combat::end_turn(&mut self.engine, actor)
            .expect("a scripted turn ends on the current creature with no prompt open");
        true
    }

    /// A creature that is burning drops and rolls before anything else (rule F6). Whether it did.
    pub(super) fn drop_and_roll(&mut self, actor: Entity) -> bool {
        // Core lists the action for every creature, and refuses it to one that isn't burning
        let burning = EffectId::new("nat20_core", "effect.burning");
        if !systems::effects::has_effect(&self.engine, actor, &burning) {
            return false;
        }
        let extinguish: ActionId = EXTINGUISH.parse().expect("a valid action id");
        self.offers(actor, &extinguish)
            && self
                .submit_entity(actor, &extinguish, None, 0, &[], None)
                .is_ok()
    }

    /// Whether the engine offers `actor` the action now.
    fn offers(&mut self, actor: Entity, action: &ActionId) -> bool {
        matches!(
            ActionBuilder::available(&self.engine, actor).state(),
            Ok(ActionBuilderState::Action { actions }) if actions.contains_key(action)
        )
    }

    /// Whether the scene has `actor` hold its place (rule W3): it attacks what comes within its
    /// reach or range, and walks to nobody.
    pub(super) fn holds_its_place(&self, actor: Entity) -> bool {
        let creatures = &self.scene.creatures;
        creatures.iter().any(|c| c.entity == actor && c.stays)
    }

    /// A creature that has its action and nobody to attack comes for the nearest enemy it has a
    /// way to: it walks its Speed, takes Dash and walks again, one step a call, so an attack that
    /// comes within reach or range on the way is taken instead (rules W1 and W2). One the scene
    /// has hold its place never does (W3). Whether it took a step.
    pub(super) fn come_closer(&mut self, actor: Entity, round: usize) -> bool {
        if self.holds_its_place(actor) {
            return false;
        }
        let step = match self.approach {
            Some((r, e, step)) if r == round && e == actor => step,
            _ => Approach::Walk,
        };
        let dash: ActionId = DASH.parse().expect("a valid action id");
        let (went, next) = match step {
            // With its action spent it has had its turn's attack, and stays by whom it hit
            Approach::Walk => (
                self.offers(actor, &dash) && self.walk_closer(actor),
                Approach::Dash,
            ),
            Approach::Dash => (
                self.ran_out_of_walk(actor)
                    && self.submit_entity(actor, &dash, None, 0, &[], None).is_ok(),
                Approach::WalkOn,
            ),
            Approach::WalkOn => (self.walk_closer(actor), Approach::Done),
            Approach::Done => (false, Approach::Done),
        };
        self.approach = Some((round, actor, next));
        went
    }

    /// Whether `actor` stopped because its Speed was spent, with nobody beside it: a Dash takes
    /// it further. Movement left over means that its way ended there.
    fn ran_out_of_walk(&self, actor: Entity) -> bool {
        remaining_movement_m(&self.engine, actor) < REACH_M
            && self
                .targets_of(actor)
                .first()
                .is_some_and(|nearest| nearest.distance_m > REACH_M)
    }

    /// Has `actor` walk toward the nearest enemy it has a way to, as far as its movement goes.
    fn walk_closer(&mut self, actor: Entity) -> bool {
        let Some(from) = systems::geometry::get_foot_position(&self.engine.world, actor) else {
            return false;
        };
        for target in self.targets_of(actor) {
            let Some(goal) = self.way_closer(actor, &target, from) else {
                continue;
            };
            let walk = Activity::Move {
                entity: actor,
                goal,
            };
            // Core refuses one Frightened of whoever it would come closer to: the next, then
            if self.engine.submit_activity(walk).is_ok() {
                self.walks.push(Walk {
                    entity: actor,
                    from,
                    after_reaction: false,
                    anchor: None,
                });
                return true;
            }
        }
        false
    }

    /// The last free spot on the way from `from` to `target` that `actor` gets to with the
    /// movement it has left. None when there is no way, or no step of it.
    fn way_closer(
        &self,
        actor: Entity,
        target: &Candidate,
        from: Point3<f32>,
    ) -> Option<Point3<f32>> {
        let beside = TargetInstance::Entity {
            entity: EntityIdentifier::from_world(&self.engine.world, target.entity),
            point_on_entity: None,
        };
        let (goal, _, _) = self
            .spot_beside(actor, &beside, &target.handle, true, true)
            .ok()?;
        let route = systems::movement::path(&self.engine, actor, &goal, true, true).ok()?;
        let (end, _) = self.last_free_spot(actor, &route.taken_path)?;
        ((end - from).norm() >= 0.05).then_some(end)
    }

    /// The hostile creatures `actor` may go for, nearest first: [`Game::hostiles_of`] without
    /// whoever has charmed it.
    pub(super) fn targets_of(&self, actor: Entity) -> Vec<Candidate> {
        let charmers = systems::charmed::charmers(&self.engine.world, actor);
        let mut targets = self.hostiles_of(actor);
        targets.retain(|t| !charmers.contains(&t.entity));
        targets
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use nat20_core::components::{
        actions::action::ActionConditionResolution,
        effects::effect::{EffectInstanceTemplate, EffectLifetimeTemplate},
    };

    use super::*;

    const CHARMED: &str = "effect.condition.charmed";
    const FRIGHTENED: &str = "effect.condition.frightened";
    const INVISIBLE: &str = "effect.condition.invisible";
    const TURNED: &str = "effect.cleric.turned";

    /// A fight of Bren, Maren 20 feet to his left and one scripted `monster`, `feet` to his right,
    /// not begun yet: whoever wins the initiative has the condition from its first turn.
    fn yard(monster: &str, feet: f32) -> Game {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let mut scene = scene::read(&data, "word_yard").unwrap();
        scene
            .creatures
            .retain(|c| ["bren", "maren", "goblin"].contains(&c.handle.0.as_str()));
        for (creature, x_ft) in scene.creatures.iter_mut().zip([0.0, -20.0, feet]) {
            creature.at = nat20_api_contract::Placement::Point {
                point: PointFt {
                    x_ft,
                    y_ft: 0.0,
                    z_ft: 0.0,
                },
            };
            if creature.monster.is_some() {
                creature.handle = Handle("foe".to_owned());
                creature.monster = Some(monster.to_owned());
            }
        }
        scene.encounters[0].participants = ["bren", "maren", "foe"]
            .map(|w| Handle(w.to_owned()))
            .to_vec();
        crate::adapter::seed_dice(3);
        let Ok(game) = Game::load(None, &scene, &[], &[], None) else {
            panic!("the yard loads");
        };
        game
    }

    fn lay(game: &mut Game, by: &str, target: &str, effect: &str) {
        let (by, target) = (game.entity(by).unwrap(), game.entity(target).unwrap());
        systems::effects::add_effect_template(
            &mut game.engine,
            by,
            target,
            ModifierSource::Custom("Test".into()),
            &EffectInstanceTemplate {
                effect_id: EffectId::new("nat20_core", effect),
                lifetime: EffectLifetimeTemplate::Permanent,
                end_condition: None,
                grapple: None,
            },
            None,
            ActionConditionResolution::Unconditional,
        );
        game.drain();
        game.log_unseen_changes();
    }

    /// Passes every hero's turn until the foe has ended `turns` of its own; what was logged.
    fn foes_turns(game: &mut Game, turns: usize) -> Vec<Pending> {
        let mut entries = Vec::new();
        for _ in 0..40 {
            entries.extend(game.take_entries());
            let ended =
                |e: &&Pending| matches!(&e.kind, EventKind::TurnEnd { actor } if actor.0 == "foe");
            if entries.iter().filter(ended).count() >= turns {
                return entries;
            }
            match game.awaiting() {
                Awaiting::Action { actor } => {
                    let who = game.handle_of(actor);
                    game.end_turn(&who).unwrap();
                }
                Awaiting::Reaction { reactor, .. } => {
                    let who = game.handle_of(reactor);
                    game.react(&who, None, None).unwrap();
                }
                other => panic!("the fight stops at {other:?}"),
            }
        }
        panic!("the foe's turn never ends");
    }

    fn acts(entries: &[Pending]) -> Vec<(String, Vec<String>)> {
        entries
            .iter()
            .filter_map(|e| match &e.kind {
                EventKind::Action {
                    actor,
                    option_id,
                    targets,
                    ..
                } if actor.0 == "foe" => Some((
                    option_id.0.clone(),
                    targets.iter().map(|t| t.0.clone()).collect(),
                )),
                _ => None,
            })
            .collect()
    }

    /// Lays `effect` on `target` from `by`, starts the fight and plays the foe's first two turns:
    /// what it did, and how much farther from Bren it stands, in feet.
    fn plays(
        monster: &str,
        feet: f32,
        (by, target, effect): (&str, &str, &str),
    ) -> (Vec<(String, Vec<String>)>, f32) {
        let mut game = yard(monster, feet);
        lay(&mut game, by, target, effect);
        game.start_combat("yard").unwrap();
        let entries = foes_turns(&mut game, 2);
        let (foe, bren) = (game.entity("foe").unwrap(), game.entity("bren").unwrap());
        let apart = distance_m(&game.engine, foe, bren).unwrap() / 0.3048;
        (acts(&entries), apart - feet)
    }

    fn at(acts: &[(String, Vec<String>)]) -> Vec<&str> {
        acts.iter()
            .flat_map(|(_, targets)| targets.iter().map(String::as_str))
            .collect()
    }

    /// Bren and Maren carried from the yard into a scene with one way in, and an Ogre 10 feet
    /// from it: who the Ogre struck by the time the fight was over, both heroes ending every turn.
    fn struck_after_one_way_in() -> Vec<String> {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let mut first = scene::read(&data, "word_yard").unwrap();
        first
            .creatures
            .retain(|c| ["bren", "maren"].contains(&c.handle.0.as_str()));
        first.encounters.clear();
        let mut second = scene::read(&data, "word_yard").unwrap();
        second.id = "past_the_gate".to_owned();
        second.creatures.retain(|c| c.handle.0 == "goblin");
        second.creatures[0].handle = Handle("foe".to_owned());
        second.creatures[0].monster = Some("ogre".to_owned());
        second.creatures[0].at = nat20_api_contract::Placement::Point {
            point: PointFt {
                x_ft: 10.0,
                y_ft: 20.0,
                z_ft: 0.0,
            },
        };
        second.party_start = vec!["bench".to_owned()];
        second.encounters[0].participants = ["bren", "maren", "foe"]
            .map(|w| Handle(w.to_owned()))
            .to_vec();
        crate::adapter::seed_dice(3);
        let Ok(game) = Game::load(None, &first, &[], &[], None) else {
            panic!("the yard loads");
        };
        let party = ["bren", "maren"].map(|w| Handle(w.to_owned()));
        let Ok(mut game) = Game::load(Some(game), &second, &party, &[], None) else {
            panic!("the party is carried past the gate");
        };
        game.start_combat("yard").unwrap();
        let mut struck = Vec::new();
        for _ in 0..400 {
            let entries = game.take_entries();
            struck.extend(at(&acts(&entries)).into_iter().map(str::to_owned));
            match game.awaiting() {
                Awaiting::Action { actor } => {
                    let who = game.handle_of(actor);
                    game.end_turn(&who).unwrap();
                }
                Awaiting::Reaction { reactor, .. } => {
                    let who = game.handle_of(reactor);
                    game.react(&who, None, None).unwrap();
                }
                _ => return struck,
            }
        }
        panic!("the fight never ends: the Ogre struck {struck:?}");
    }

    /// A party carried to one anchor stands apart, so a foe that has felled the first of it goes
    /// for the next (API-123): on one point each body hid the other from the foe's sight, and it
    /// passed its turns beside a hero it could not see.
    #[test]
    fn a_foe_reaches_each_of_a_party_carried_to_one_anchor() {
        let struck = struck_after_one_way_in();
        for hero in ["bren", "maren"] {
            assert!(struck.iter().any(|s| s == hero), "{hero}: {struck:?}");
        }
    }

    /// Charmed by the hero beside it, a foe goes for the other one; its own roar, no attack, is not
    /// for the charmer either.
    #[test]
    fn a_charmed_foe_leaves_its_charmer_alone() {
        for monster in ["goblin_warrior", "wolf", "lion"] {
            let (did, _) = plays(monster, 5.0, ("bren", "foe", CHARMED));
            assert!(!did.is_empty(), "{monster} does nothing");
            assert!(at(&did).iter().all(|t| *t == "maren"), "{monster}: {did:?}");
        }
        // Maren is past a Zombie's walk, and Bren in reach: it goes to her, not to him (MON-29).
        let (did, moved) = plays("zombie", 5.0, ("bren", "foe", CHARMED));
        assert!(
            moved > 0.0 && at(&did).iter().all(|t| *t == "maren"),
            "{did:?}"
        );
    }

    /// A foe with nobody in reach or range walks, takes Dash and walks again, and strikes on its
    /// second turn (rule W1); one the scene has hold its place never moves (W3).
    #[test]
    fn a_foe_out_of_reach_comes_closer() {
        let from = |feet: f32, stays: bool| {
            let mut game = yard("giant_rat", feet);
            for c in &mut game.scene.creatures {
                c.stays = stays && c.handle == "foe";
            }
            game.start_combat("yard").unwrap();
            let entries = foes_turns(&mut game, 2);
            let (foe, bren) = (game.entity("foe").unwrap(), game.entity("bren").unwrap());
            (
                acts(&entries),
                distance_m(&game.engine, foe, bren).unwrap() / 0.3048,
            )
        };
        let (did, apart) = from(80.0, false);
        let taken: Vec<&str> = did.iter().map(|(option, _)| option.as_str()).collect();
        assert_eq!(taken, ["dash", "melee_attack/giant_rat_bite"]);
        assert!(apart < 7.0, "{apart}");
        // Within one turn's walk of a hero too
        for feet in [80.0, 20.0] {
            let (did, apart) = from(feet, true);
            assert_eq!(did, Vec::new(), "{feet} ft");
            assert!((apart - feet).abs() < 0.5, "{feet} ft: {apart}");
        }
        assert!(!from(5.0, true).0.is_empty(), "beside a hero it bites");
    }

    /// A foe that starts its turn burning drops and rolls before it does anything else (rule F6).
    #[test]
    fn a_burning_foe_drops_and_rolls() {
        let (did, _) = plays("wolf", 5.0, ("bren", "foe", "effect.burning"));
        assert_eq!(did[0].0, "extinguish_burning", "{did:?}");
        assert_eq!(at(&did[1..]), ["bren"], "{did:?}");
    }

    /// Frightened, a foe strikes whoever it can from where it stands, and comes no closer.
    #[test]
    fn a_frightened_foe_comes_no_closer() {
        let (did, moved) = plays("wolf", 30.0, ("bren", "foe", FRIGHTENED));
        assert_eq!((did, moved), (Vec::new(), 0.0));
        let (did, moved) = plays("wolf", 5.0, ("bren", "foe", FRIGHTENED));
        assert_eq!((at(&did), moved), (vec!["bren", "bren"], 0.0));
        let (did, moved) = plays("goblin_warrior", 40.0, ("bren", "foe", FRIGHTENED));
        assert_eq!((at(&did), moved), (vec!["bren", "bren"], 0.0));
        // Afraid of Maren beyond him, it still may not come to Bren.
        let (did, moved) = plays("wolf", 30.0, ("maren", "foe", FRIGHTENED));
        assert_eq!((did, moved), (Vec::new(), 0.0));
    }

    /// Turned, an Undead spends its move going away and does nothing else.
    #[test]
    fn a_turned_foe_only_flees() {
        let (did, moved) = plays("zombie", 10.0, ("bren", "foe", TURNED));
        assert_eq!(did, Vec::new());
        assert!((38.0..=41.0).contains(&moved), "{moved} feet in two turns");
    }

    /// Asleep, it does nothing at all.
    #[test]
    fn a_sleeping_foe_does_nothing() {
        for effect in [
            "effect.condition.unconscious",
            "effect.condition.incapacitated",
        ] {
            let played = plays("wolf", 5.0, ("bren", "foe", effect));
            assert_eq!(played, (Vec::new(), 0.0), "{effect}");
        }
    }

    /// Stunned, it could walk (SRD 5.2.1 takes its action, not its Speed), and it stays where it
    /// is: to stagger up to a hero it can't strike would only cost it.
    #[test]
    fn a_stunned_foe_stays_where_it_is() {
        for (monster, feet) in [("wolf", 30.0), ("goblin_warrior", 5.0), ("lion", 30.0)] {
            let played = plays(monster, feet, ("bren", "foe", "effect.condition.stunned"));
            assert_eq!(played, (Vec::new(), 0.0), "{monster}");
        }
    }

    /// A Stunned hero has their turn: nothing on the list, and their feet are their own.
    #[test]
    fn a_stunned_hero_may_still_walk() {
        // The Zombie's walk doesn't bring it to him in the first round
        let mut game = yard("zombie", 30.0);
        lay(&mut game, "foe", "bren", "effect.condition.stunned");
        game.start_combat("yard").unwrap();
        let bren = game.entity("bren").unwrap();
        for _ in 0..6 {
            match game.awaiting() {
                Awaiting::Action { actor } if actor == bren => {
                    let (options, _) = game.legal_actions("bren").unwrap();
                    assert!(options.is_empty(), "{options:?}");
                    let to = MoveTarget::Point {
                        point: PointFt {
                            x_ft: 0.0,
                            y_ft: 10.0,
                            z_ft: 0.0,
                        },
                    };
                    let (walked, ..) = game.move_to("bren", &to, false).unwrap();
                    assert!((walked - 10.0).abs() < 0.5, "{walked} feet");
                    return;
                }
                Awaiting::Action { actor } => {
                    let who = game.handle_of(actor);
                    game.end_turn(&who).unwrap();
                }
                other => panic!("the fight stops at {other:?}"),
            }
        }
        panic!("Bren has no turn");
    }

    /// A hero asleep or deafened is a target as any other; one it can't see comes after one it
    /// sees, and is struck when there is no other.
    #[test]
    fn a_foe_goes_for_the_hero_it_sees() {
        for effect in ["effect.condition.unconscious", "effect.condition.deafened"] {
            let (did, _) = plays("wolf", 30.0, ("foe", "bren", effect));
            assert_eq!(at(&did), ["bren", "bren"], "{effect}");
        }
        // The Lion's walk reaches either hero.
        let (did, _) = plays("lion", 30.0, ("bren", "bren", INVISIBLE));
        assert!(at(&did).iter().all(|t| *t == "maren"), "{did:?}");
        let (did, _) = plays("wolf", 30.0, ("bren", "bren", INVISIBLE));
        assert_eq!(at(&did), ["bren", "bren"]);
    }
}
