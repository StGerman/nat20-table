//! What its condition leaves a scripted creature to do on its turn (API-85, new-trades design rule
//! T4).

use super::*;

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
        let Ok(game) = Game::load(None, &scene, &[], &[]) else {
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
                    game.react(&who, None).unwrap();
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

    /// Charmed by the hero beside it, a foe goes for the other one; its own roar, no attack, is not
    /// for the charmer either.
    #[test]
    fn a_charmed_foe_leaves_its_charmer_alone() {
        for monster in ["goblin_warrior", "wolf", "lion"] {
            let (did, _) = plays(monster, 5.0, ("bren", "foe", CHARMED));
            assert!(!did.is_empty(), "{monster} does nothing");
            assert!(at(&did).iter().all(|t| *t == "maren"), "{monster}: {did:?}");
        }
        // Maren is past a Zombie's walk, and Bren in reach: it ends its turn.
        assert_eq!(
            plays("zombie", 5.0, ("bren", "foe", CHARMED)),
            (Vec::new(), 0.0)
        );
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
