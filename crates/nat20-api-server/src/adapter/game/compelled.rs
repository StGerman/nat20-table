//! A compelled creature at the table (decision 0157, protocol §4.22). Core holds the rule
//! (`systems::compelled`): what a body whose turn is not its own may do, the save that shakes the
//! hold off, and every end of it. Here is what the wire adds: whose turn it is not, the words of a
//! Suggestion, when a fight may end around a compelled hero, and the scripted creature that
//! follows its order.

use nat20_api_contract::{CompelledKind, CompulsionEndReason, Driven, ReleaseWhy};
use nat20_core::{
    components::{
        actions::action::{Action, ActionContext},
        effects::{
            compelled::{CompelledKind as CoreKind, CompulsionEnd},
            effect::EffectInstanceId,
        },
    },
    entities::item::WorldItem,
    registry::registry::{ActionsRegistry, EffectsRegistry, SpellsRegistry},
};

use super::{ground::GroundEntry, *};

/// The actions only a compelling effect gives: offered while they can be taken, and never listed
/// as unavailable.
pub(super) const OF_A_HOLD: [&str; 3] = [
    "nat20_core::action.compelled.resist",
    "nat20_core::action.compelled.drop",
    "nat20_core::action.compelled.grovel",
];

/// The most words a Suggestion may hold (SRD 5.2.1: "described in no more than 25 words").
const MOST_WORDS: usize = 25;

/// A Suggestion's words on their way to whoever fails the save against it.
pub(super) struct Told {
    by: Entity,
    words: String,
    /// The holds that stood when they were said: the words are for none of these.
    before: Vec<EffectInstanceId>,
}

/// The kind of hold, as the wire names it.
pub(in crate::adapter) fn wire_kind(kind: CoreKind) -> CompelledKind {
    match kind {
        CoreKind::Possession => CompelledKind::Possession,
        CoreKind::Curse => CompelledKind::Curse,
        CoreKind::Word => CompelledKind::Word,
    }
}

/// Why a hold ended, as the wire names it.
pub(super) fn wire_end(end: CompulsionEnd) -> CompulsionEndReason {
    match end {
        CompulsionEnd::Resisted => CompulsionEndReason::Resisted,
        CompulsionEnd::ZeroHitPoints => CompulsionEndReason::ZeroHitPoints,
        CompulsionEnd::FightOver => CompulsionEndReason::FightOver,
        CompulsionEnd::SourceGone => CompulsionEndReason::SourceGone,
        CompulsionEnd::HurtBySource => CompulsionEndReason::HurtBySource,
        CompulsionEnd::Completed => CompulsionEndReason::Completed,
        CompulsionEnd::Released => CompulsionEndReason::Released,
        CompulsionEnd::RanOut => CompulsionEndReason::RanOut,
    }
}

/// The effects an action lays, whichever of its variants is taken.
fn laid_effects(action_id: &ActionId, context: &ActionContext) -> Vec<EffectId> {
    let action: Option<&Action> = match &context.spell {
        Some(spell) => SpellsRegistry::get(&spell.id).map(|s| s.action()),
        None => ActionsRegistry::get(action_id),
    };
    let Some(action) = action else {
        return Vec::new();
    };
    let variants = match &action.kind {
        ActionKind::Variant { variants, .. } => variants.iter().map(Some).collect(),
        ActionKind::Standard { .. } | ActionKind::Reaction { .. } => vec![None],
    };
    variants
        .into_iter()
        .flat_map(|variant| action.kind.phases(variant))
        .flat_map(|phase| phase.payload.components())
        .filter_map(|component| match component {
            ActionPayloadComponent::Effect(template) => Some(template.effect_id.clone()),
            _ => None,
        })
        .collect()
}

/// Whether the action lays an effect that compels its target, or a curse that will.
pub(super) fn compels(action_id: &ActionId, context: &ActionContext) -> bool {
    laid_effects(action_id, context)
        .iter()
        .filter_map(EffectsRegistry::get)
        .any(|effect| effect.compelled.is_some() || effect.curse.is_some())
}

/// Whether the action tells its target a course to follow from turn to turn (Suggestion).
pub(super) fn takes_words(action_id: &ActionId, context: &ActionContext) -> bool {
    laid_effects(action_id, context)
        .iter()
        .filter_map(EffectsRegistry::get)
        .filter_map(|effect| effect.compelled.as_ref())
        .any(|compelled| compelled.kind == CoreKind::Word && compelled.resisted)
}

impl Game {
    // -- Whose turn it is --

    /// Whether `actor`'s turn has opened and it has still to resist before anything else.
    pub fn owes_resist(&self, actor: &str) -> bool {
        self.entity(actor)
            .is_ok_and(|e| systems::compelled::owes_resist(&self.engine, e).is_some())
    }

    /// Who drives `actor`'s turn, when it is not its own.
    pub fn driven(&self, actor: &str) -> Option<Driven> {
        let entity = self.entity(actor).ok()?;
        let compelled = systems::compelled::driven(&self.engine, entity)?;
        let walk_to = systems::compelled::approach_goal(&self.engine, entity)
            .or_else(|| systems::compelled::flight_goal(&self.engine, entity));
        Some(Driven {
            by: self.source_of(entity, compelled.by),
            kind: wire_kind(compelled.definition.kind),
            words: compelled.words.clone(),
            one_turn: !compelled.definition.resisted,
            walk_to: walk_to.map(from_core_point),
        })
    }

    /// Whoever laid the hold on `entity`: the creature itself when they are gone.
    fn source_of(&self, entity: Entity, by: Option<Entity>) -> Handle {
        Handle(self.handle_of(by.unwrap_or(entity)))
    }

    /// Refuses `actor` handling its things on a turn that is not its own: a driven body hands
    /// over, takes, puts on and puts down nothing (Command's Drop is an option).
    pub fn refuse_while_held(&self, actor: &str) -> Result<(), ApiError> {
        let held = self
            .entity(actor)
            .is_ok_and(|e| systems::compelled::holds(&self.engine, e));
        if held {
            return Err(rejected(
                RejectReason::ConditionPrevents,
                format!("{actor} is compelled this turn: it hands over, takes and wields nothing."),
            ));
        }
        Ok(())
    }

    /// Refuses anything but the save to a creature that has still to make it.
    pub(super) fn require_resisted(&self, entity: Entity, actor: &str) -> Result<(), ApiError> {
        if systems::compelled::owes_resist(&self.engine, entity).is_some() {
            return Err(rejected(
                RejectReason::ResistFirst,
                format!("{actor} is compelled: its turn opens with the resist option."),
            ));
        }
        Ok(())
    }

    /// Logs `turn_driven` once for each hold that takes `actor`'s turn from it.
    pub(super) fn log_driven_turn(&mut self, actor: Entity) {
        let Some(compelled) = systems::compelled::driven(&self.engine, actor) else {
            return;
        };
        let turn = (self.round(), actor, compelled.instance);
        if self.driven_turn == Some(turn) {
            return;
        }
        self.driven_turn = Some(turn);
        self.pending.push(Pending::public(
            self.round(),
            EventKind::TurnDriven {
                actor: Handle(self.handle_of(actor)),
                by: self.source_of(actor, compelled.by),
                hold: wire_kind(compelled.definition.kind),
                one_turn: !compelled.definition.resisted,
            },
        ));
    }

    /// A scripted creature that is compelled resists, or does what core finds in its order, and
    /// otherwise stands still. Whether it was compelled at all.
    pub(super) fn follow_order(&mut self, actor: Entity) -> bool {
        if !systems::compelled::holds(&self.engine, actor) {
            return false;
        }
        if let Some(activity) = systems::compelled::decide(&self.engine, actor) {
            let from = matches!(activity, Activity::Move { .. })
                .then(|| systems::geometry::get_foot_position(&self.engine.world, actor))
                .flatten();
            if self.engine.submit_activity(activity).is_ok() {
                self.walks.extend(from.map(|from| Walk {
                    entity: actor,
                    from,
                    after_reaction: false,
                    anchor: None,
                }));
                return true;
            }
        }
        systems::combat::end_turn(&mut self.engine, actor)
            .expect("a scripted turn ends on the current creature with no prompt open");
        true
    }

    // -- A Suggestion's words --

    /// Keeps the words of the option `entity` is about to take, for whoever fails the save.
    pub(super) fn keep_words(
        &mut self,
        entity: Entity,
        option: &ActionOption,
        words: Option<&str>,
    ) -> Result<(), ApiError> {
        self.told = None;
        let Some(words) = words else {
            return Ok(());
        };
        let id = &option.option_id.0;
        if !option.takes_words {
            return Err(error(
                ErrorCode::BadRequest,
                format!("{id} takes no words; leave them out."),
            ));
        }
        let count = words.split_whitespace().count();
        if count == 0 || count > MOST_WORDS {
            return Err(error(
                ErrorCode::BadRequest,
                format!("{id} is told in 1 to {MOST_WORDS} words, not {count}."),
            ));
        }
        // They stand in every player's view of whoever they hold (protocol §4.22, §5).
        if crate::leaks::names_a_target_number(words) {
            return Err(error(
                ErrorCode::BadRequest,
                format!("The words of {id} reach every player, so they never name a DC or an AC."),
            ));
        }
        let before = self.scene.creatures.iter();
        self.told = Some(Told {
            by: entity,
            words: words.trim().to_owned(),
            before: before
                .filter_map(|c| systems::compelled::compelled(&self.engine.world, c.entity))
                .map(|c| c.instance)
                .collect(),
        });
        Ok(())
    }

    /// Gives the kept words to the effect they were told with, once it holds somebody.
    pub(super) fn give_words(&mut self) {
        let Some(told) = self.told.take() else {
            return;
        };
        let new: Vec<Entity> = self
            .scene
            .creatures
            .iter()
            .map(|c| c.entity)
            .filter(|e| {
                systems::compelled::compelled(&self.engine.world, *e)
                    .is_some_and(|c| c.by == Some(told.by) && !told.before.contains(&c.instance))
            })
            .collect();
        let mut given = false;
        for entity in new {
            given |=
                systems::compelled::set_words(&mut self.engine.world, entity, &told.words).is_ok();
        }
        if !given {
            self.told = Some(told);
        }
    }

    // -- Letting go --

    /// `release`: the DM says a hold is over that the engine can't see the end of.
    pub fn release(&mut self, actor: &str, why: ReleaseWhy) -> Result<(), ApiError> {
        let entity = self.entity(actor)?;
        let reason = match why {
            ReleaseWhy::Completed => CompulsionEnd::Completed,
            ReleaseWhy::Released => CompulsionEnd::Released,
        };
        if !self.held(entity) {
            return Err(rejected(
                RejectReason::ConditionNotMet,
                format!("Nothing holds {actor} from turn to turn."),
            ));
        }
        systems::compelled::release(&mut self.engine, entity, reason);
        self.listed = None;
        self.drain();
        self.log_unseen_changes();
        // With every foe down the hold was all that kept the fight going (rule C5).
        if self.running_encounter().is_some() {
            self.advance();
        }
        Ok(())
    }

    /// Out of a fight no option lays a hold on the party (protocol §4.22), whoever asks for it:
    /// such a target is missing from the option's list, and refused here if it is sent anyway.
    pub(super) fn spare_the_party(
        &self,
        option: &OptionEntry,
        targets: &[Entity],
    ) -> Result<(), ApiError> {
        if !option.compels {
            return Ok(());
        }
        let ours = |&&t: &&Entity| self.side_of(t) == Some(Side::Party);
        targets.iter().find(ours).map_or(Ok(()), |&t| {
            Err(rejected(
                RejectReason::InvalidTarget,
                format!(
                    "{} cannot be laid on {} out of a fight; see its targets in legal_actions.",
                    option.option.option_id.0,
                    self.handle_of(t)
                ),
            ))
        })
    }

    /// Whether an effect holds `entity` from turn to turn (Command's one turn is not such a hold).
    fn held(&self, entity: Entity) -> bool {
        systems::compelled::compelled(&self.engine.world, entity)
            .is_some_and(|c| c.definition.resisted)
    }

    /// Keeps why each hold ended, for the `effect_ended` the log is yet to show.
    pub(super) fn note_ends(&mut self, ended: Vec<(Entity, EffectId, CompulsionEnd)>) {
        self.let_go.extend(ended);
    }

    /// Why the hold of `instance` on `entity` ended.
    pub(super) fn why_ended(&self, entity: Entity, effect: &EffectId) -> CompulsionEndReason {
        self.let_go
            .iter()
            .find(|(e, id, _)| *e == entity && id == effect)
            .map_or(CompulsionEndReason::RanOut, |(_, _, end)| wire_end(*end))
    }

    /// The holds the end of a fight broke are logged before its `combat_over`: whoever they held
    /// is their own again by then.
    pub(super) fn log_let_go(&mut self) {
        if !self.let_go.is_empty() {
            self.log_unseen_changes();
        }
    }

    /// Whether the fight goes on for want of nobody but a compelled hero to stop (rule C8), with
    /// the heroes of the party among `participants`. When the others are all down, the last one
    /// standing is let go and fights on.
    pub(super) fn fight_holds_a_hero(&mut self, participants: &[Entity]) -> bool {
        let party: Vec<Entity> = participants
            .iter()
            .copied()
            .filter(|e| self.side_of(*e) == Some(Side::Party) && !self.scene.allies.contains(e))
            .collect();
        let standing: Vec<Entity> = party
            .iter()
            .copied()
            .filter(|e| life_state_name(&self.engine, *e) == "normal")
            .collect();
        if let [last] = standing[..]
            && party.len() > 1
        {
            if self.held(last) {
                systems::compelled::release(&mut self.engine, last, CompulsionEnd::Released);
                self.drain();
                self.log_unseen_changes();
            }
            return false;
        }
        standing.iter().any(|e| self.held(*e))
    }

    // -- What falls from its hands --

    /// Weapons a creature let go of under Command's Drop lie on the ground of the scene: core has
    /// put them there, and the scene gives each its handle.
    pub(super) fn find_dropped(
        &mut self,
        dropper: Option<Entity>,
        round: Option<u32>,
        entries: &mut Vec<Pending>,
    ) {
        let Some(dropper) = dropper else {
            return;
        };
        let mut fallen: Vec<(Entity, ItemId)> = self
            .engine
            .world
            .query::<(Entity, &WorldItem)>()
            .iter()
            .filter(|(entity, _)| !self.scene.ground.iter().any(|g| g.entity == *entity))
            .map(|(entity, lying)| (entity, lying.item.clone()))
            .collect();
        fallen.sort_by_key(|(entity, _)| entity.to_bits());
        for (entity, item) in fallen {
            let word = goods::short_item_id(&item);
            let handle = self.new_ground_handle(&word);
            self.scene.ground.push(GroundEntry {
                handle: handle.clone(),
                entity,
                item,
            });
            entries.push(Pending::public(
                round,
                EventKind::ItemDropped {
                    actor: Handle(self.handle_of(dropper)),
                    item: word,
                    handle: Handle(handle),
                },
            ));
        }
    }
}

/// One turn that was not its creature's: the round, the creature and the hold.
pub(super) type DrivenTurn = (Option<u32>, Entity, EffectInstanceId);

#[cfg(test)]
mod tests {
    use std::path::Path;

    use nat20_core::components::{
        ability::Ability,
        actions::action::ActionConditionResolution,
        d20::D20CheckDC,
        effects::effect::{EffectInstanceTemplate, EffectLifetimeTemplate},
        modifier::ModifierMap,
        saving_throw::SavingThrowKind,
    };

    use super::*;

    const POSSESSION: &str = "effect.monster.possession";
    const CURSE: &str = "effect.monster.lycanthropy";
    const RISEN: &str = "effect.monster.lycanthropy.risen";
    const SUGGESTION: &str = "effect.spell.suggestion";
    const APPROACH: &str = "effect.spell.command.approach";

    /// A save nobody makes, and one nobody fails.
    const NEVER: i32 = 60;
    const ALWAYS: i32 = -20;

    /// The word yard, its fight just begun: Bren, Maren and Ilsa against a Cultist Fanatic and a
    /// scripted goblin.
    fn yard() -> Game {
        yard_with(&["bren", "maren", "ilsa", "fanatic", "goblin"])
    }

    /// The fight in `word_yard` with only these in it.
    fn yard_with(who: &[&str]) -> Game {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let mut scene = scene::read(&data, "word_yard").unwrap();
        scene.encounters[0].participants = who.iter().map(|w| Handle((*w).to_owned())).collect();
        crate::adapter::seed_dice(3);
        let Ok(mut game) = Game::load(None, &scene, &[], &[], None) else {
            panic!("word_yard loads");
        };
        game.start_combat("yard").unwrap();
        game.take_entries();
        game
    }

    /// Lays core's `effect` on `target` from `by`, by a failed Wisdom save repeated against `dc`.
    fn lay(game: &mut Game, by: &str, target: &str, effect: &str, dc: i32) {
        let (by, target) = (game.entity(by).unwrap(), game.entity(target).unwrap());
        let dc = D20CheckDC::SavingThrow {
            saving_throw: SavingThrowKind::Ability(Ability::Wisdom),
            dc: ModifierMap::from(ModifierSource::Custom("Test".into()), dc).evaluate(),
        };
        let result = systems::d20::check_no_event(&game.engine, target, &dc, None);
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
            ActionConditionResolution::Conditional { dc, result },
        );
        game.drain();
        game.log_unseen_changes();
    }

    /// Ends turns, and lets reactions pass, until `handle` is asked to act; what was logged.
    fn until(game: &mut Game, handle: &str) -> Vec<Pending> {
        let mut entries = game.take_entries();
        for _ in 0..40 {
            match game.awaiting() {
                Awaiting::Action { actor } => {
                    let who = game.handle_of(actor);
                    if who == handle {
                        return entries;
                    }
                    if game.owes_resist(&who) {
                        game.submit(&who, "resist", &[], With::default()).unwrap();
                    } else {
                        game.end_turn(&who).unwrap();
                    }
                }
                Awaiting::Reaction { reactor, .. } => {
                    let who = game.handle_of(reactor);
                    game.react(&who, None, None).unwrap();
                }
                other => panic!("the fight stops at {other:?} before {handle}'s turn"),
            }
            entries.extend(game.take_entries());
        }
        panic!("{handle}'s turn never comes");
    }

    fn ids(game: &mut Game, actor: &str) -> Vec<String> {
        let (options, _) = game.legal_actions(actor).unwrap();
        options.into_iter().map(|o| o.option_id.0).collect()
    }

    /// Why holds ended in `entries`, by creature.
    fn ends(entries: &[Pending]) -> Vec<(String, CompulsionEndReason)> {
        entries
            .iter()
            .filter_map(|e| match &e.kind {
                EventKind::EffectEnded {
                    target,
                    reason: Some(reason),
                    ..
                } => Some((target.0.clone(), *reason)),
                _ => None,
            })
            .collect()
    }

    /// Plays the fight on, `by` striking `target` whenever they can, until `target` is down or
    /// stands up cursed; what was logged. Every other turn is passed.
    fn struck_down(game: &mut Game, by: &[&str], target: &str) -> Vec<Pending> {
        let mut entries = game.take_entries();
        let rose = |entries: &[Pending]| {
            entries.iter().any(|e| {
                matches!(&e.kind, EventKind::EffectStarted { compelled: Some(_), target: t, .. } if t.0 == target)
            })
        };
        for _ in 0..400 {
            let body = game.entity(target).unwrap();
            if life_state_name(&game.engine, body) != "normal" || rose(&entries) {
                return entries;
            }
            match game.awaiting() {
                Awaiting::Action { actor } => {
                    let who = game.handle_of(actor);
                    let blow = by
                        .contains(&who.as_str())
                        .then(|| blow_at(game, &who, target));
                    if game.owes_resist(&who) {
                        game.submit(&who, "resist", &[], With::default()).unwrap();
                    } else if let Some(blow) = blow.flatten() {
                        let at = [target.to_owned()];
                        game.submit(&who, &blow, &at, With::default()).unwrap();
                    } else {
                        game.end_turn(&who).unwrap();
                    }
                }
                Awaiting::Reaction { reactor, .. } => {
                    let who = game.handle_of(reactor);
                    game.react(&who, None, None).unwrap();
                }
                other => panic!("the fight stops at {other:?} before {target} falls"),
            }
            entries.extend(game.take_entries());
        }
        panic!("{target} never falls");
    }

    /// An attack of `who`'s that `target` is open to now.
    fn blow_at(game: &mut Game, who: &str, target: &str) -> Option<String> {
        let (options, _) = game.legal_actions(who).unwrap();
        let strikes =
            |id: &str| id.starts_with("melee_attack/") || id.starts_with("ranged_attack/");
        options
            .into_iter()
            .find(|o| strikes(&o.option_id.0) && o.targets.iter().any(|t| t.handle.0 == target))
            .map(|o| o.option_id.0)
    }

    /// Rules C3, C5 and C6: a possessed hero's turn opens with the save and nothing else. Failed,
    /// the turn is the possessor's, with the body's own blows and nothing that is used up; and so
    /// again on the next turn.
    #[test]
    fn a_possessed_heros_turn_opens_with_the_save_and_is_driven_when_it_fails() {
        let mut game = yard();
        lay(&mut game, "fanatic", "bren", POSSESSION, NEVER);
        for turn in 1..=2 {
            until(&mut game, "bren");
            assert_eq!(ids(&mut game, "bren"), ["resist"], "turn {turn}");
            assert!(game.owes_resist("bren") && game.driven("bren").is_none());
            let refused = [
                game.end_turn("bren").unwrap_err(),
                game.submit("bren", "dodge", &[], With::default())
                    .unwrap_err(),
            ];
            for refusal in refused {
                assert_eq!(refusal.reason, Some(RejectReason::ResistFirst));
            }

            game.submit("bren", "resist", &[], With::default()).unwrap();
            let driven = game.driven("bren").unwrap();
            assert_eq!(driven.by.0, "fanatic");
            assert_eq!(driven.kind, CompelledKind::Possession);
            let told: Vec<EventKind> = game.take_entries().into_iter().map(|e| e.kind).collect();
            let drives = told
                .iter()
                .filter(|k| matches!(k, EventKind::TurnDriven { .. }));
            assert_eq!(drives.count(), 1, "{told:?}");

            let offered = ids(&mut game, "bren");
            assert!(
                offered.contains(&"melee_attack/longsword".to_owned()),
                "{offered:?}"
            );
            for spent in ["use/", "fighter/", "pick_up", "cast/", "resist"] {
                assert!(
                    !offered.iter().any(|id| id.starts_with(spent)),
                    "{spent} is offered: {offered:?}"
                );
            }
            let held = game.refuse_while_held("bren").unwrap_err();
            assert_eq!(held.reason, Some(RejectReason::ConditionPrevents));
            game.end_turn("bren").unwrap();
        }
    }

    /// Rule C4: the save made ends the hold, and the whole turn is the hero's own.
    #[test]
    fn a_hero_who_resists_has_the_whole_turn() {
        let mut game = yard();
        lay(&mut game, "fanatic", "bren", POSSESSION, ALWAYS);
        until(&mut game, "bren");
        game.submit("bren", "resist", &[], With::default()).unwrap();
        let entries = game.take_entries();
        assert_eq!(
            ends(&entries),
            [("bren".to_owned(), CompulsionEndReason::Resisted)]
        );
        assert!(
            !entries
                .iter()
                .any(|e| matches!(e.kind, EventKind::TurnDriven { .. }))
        );
        assert!(game.driven("bren").is_none());
        assert_eq!(game.turn_budget("bren").unwrap().action, 1);
        assert!(ids(&mut game, "bren").contains(&"fighter/second_wind".to_owned()));
    }

    /// The curse at 0 Hit Points: the bitten hero stands up at 10 with the curse in the body, and
    /// everyone sees it.
    #[test]
    fn a_bitten_hero_who_falls_stands_up_cursed() {
        let mut game = yard();
        lay(&mut game, "fanatic", "bren", CURSE, NEVER);
        game.take_entries();
        let entries = struck_down(&mut game, &["fanatic"], "bren");
        let bren = game.entity("bren").unwrap();
        assert_eq!(hit_points(&game.engine, bren).0, 10);
        let hold = entries.iter().find_map(|e| match &e.kind {
            EventKind::EffectStarted {
                target,
                compelled: Some(compelled),
                ..
            } => Some((target.0.clone(), compelled.kind, e.visibility.clone())),
            _ => None,
        });
        assert_eq!(
            hold,
            Some(("bren".to_owned(), CompelledKind::Curse, Visibility::Public))
        );
    }

    /// Rule C8 and design §16: when the others are down, the last hero standing is let go and
    /// fights on.
    #[test]
    fn the_last_hero_standing_is_let_go() {
        let mut game = yard();
        lay(&mut game, "fanatic", "bren", POSSESSION, NEVER);
        let entries = struck_down(&mut game, &["fanatic"], "ilsa");
        assert!(ends(&entries).is_empty(), "Maren still stands");
        let entries = struck_down(&mut game, &["fanatic"], "maren");
        assert_eq!(game.winner, None, "Bren fights on");
        assert_eq!(
            ends(&entries),
            [("bren".to_owned(), CompulsionEndReason::Released)]
        );
        assert!(!game.owes_resist("bren"));
    }

    /// Rule C8: with no foe left the fight goes on while a hero is held, and is won once the hero
    /// is free.
    #[test]
    fn a_fight_goes_on_while_a_hero_is_held() {
        let mut game = yard();
        lay(&mut game, "ilsa", "bren", SUGGESTION, NEVER);
        for foe in ["goblin", "fanatic"] {
            struck_down(&mut game, &["maren", "ilsa"], foe);
        }
        assert_eq!(game.winner, None, "Bren is not his own yet");
        game.take_entries();
        game.release("bren", ReleaseWhy::Completed).unwrap();
        assert_eq!(
            game.winner,
            Some((Some(Side::Party), CombatOverReason::SideDown))
        );
        let entries = game.take_entries();
        let over = |e: &Pending| matches!(e.kind, EventKind::CombatOver { .. });
        assert_eq!(entries.iter().filter(|e| over(e)).count(), 1, "{entries:?}");
    }

    /// The same for a hero who fights alone: nobody has fallen, so nobody lets them go, and the
    /// fight goes on until they are free.
    #[test]
    fn a_hero_alone_is_held_past_the_last_foe() {
        let mut game = yard_with(&["bren", "fanatic"]);
        lay(&mut game, "fanatic", "bren", RISEN, NEVER);
        let entries = struck_down(&mut game, &["bren"], "fanatic");
        assert!(ends(&entries).is_empty(), "{entries:?}");
        assert_eq!(game.winner, None, "Bren is not his own yet");
        game.release("bren", ReleaseWhy::Released).unwrap();
        assert_eq!(
            game.winner,
            Some((Some(Side::Party), CombatOverReason::SideDown))
        );
    }

    /// Rule C8: a hold is over before the fight is.
    #[test]
    fn a_hold_ends_before_the_fight_does() {
        let mut game = yard();
        lay(&mut game, "fanatic", "bren", POSSESSION, NEVER);
        game.take_entries();
        game.end_combat(EndCombatReason::Scenario, false).unwrap();
        let entries = game.take_entries();
        assert_eq!(
            ends(&entries),
            [("bren".to_owned(), CompulsionEndReason::FightOver)]
        );
        let at = |wanted: fn(&EventKind) -> bool| entries.iter().position(|e| wanted(&e.kind));
        let freed = at(|k| matches!(k, EventKind::EffectEnded { .. }));
        let over = at(|k| matches!(k, EventKind::CombatOver { .. }));
        assert!(freed < over, "{entries:?}");
    }

    /// A scripted creature does what the word says and no more.
    #[test]
    fn a_scripted_creature_follows_the_word() {
        let mut game = yard();
        lay(&mut game, "maren", "goblin", APPROACH, NEVER);
        let place = |game: &Game, who: &str| {
            let entity = game.entity(who).unwrap();
            systems::geometry::get_foot_position(&game.engine.world, entity).unwrap()
        };
        let (maren, before) = (place(&game, "maren"), place(&game, "goblin"));
        let mut entries = Vec::new();
        for _ in 0..12 {
            if entries.iter().any(
                |e: &Pending| matches!(&e.kind, EventKind::TurnEnd { actor } if actor.0 == "goblin"),
            ) {
                break;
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
                _ => panic!("nobody is asked to act"),
            }
            entries.extend(game.take_entries());
        }
        assert!((place(&game, "goblin") - maren).norm() < (before - maren).norm());
        assert!(
            !entries
                .iter()
                .any(|e| matches!(&e.kind, EventKind::Action { actor, .. } if actor.0 == "goblin")),
            "{entries:?}"
        );
    }

    /// `release` lets go of what holds from turn to turn, and of nothing else.
    #[test]
    fn a_hold_is_released_and_a_command_is_not() {
        let mut game = yard();
        lay(&mut game, "fanatic", "maren", APPROACH, NEVER);
        for free in ["maren", "ilsa"] {
            let refusal = game.release(free, ReleaseWhy::Released).unwrap_err();
            assert_eq!(refusal.reason, Some(RejectReason::ConditionNotMet));
        }
        lay(&mut game, "fanatic", "bren", POSSESSION, NEVER);
        game.take_entries();
        game.release("bren", ReleaseWhy::Released).unwrap();
        assert_eq!(
            ends(&game.take_entries()),
            [("bren".to_owned(), CompulsionEndReason::Released)]
        );
    }

    /// Rule C2: out of a fight a Suggestion is never offered against the party; in one it is.
    #[test]
    fn a_hold_is_laid_on_the_party_only_in_a_fight() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let scene = scene::read(&data, "word_yard").unwrap();
        crate::adapter::seed_dice(3);
        let Ok(mut game) = Game::load(None, &scene, &[], &[], None) else {
            panic!("word_yard loads");
        };
        let ilsa = game.entity("ilsa").unwrap();
        let scroll = ItemId::new("nat20_core", "item.spell_scroll_suggestion");
        systems::inventory::add_item(&mut game.engine.world, ilsa, scroll);
        let party = ["bren", "maren", "ilsa"];
        let at = |options: Vec<ActionOption>| -> Vec<String> {
            let scroll = options
                .into_iter()
                .find(|o| o.option_id.0 == "use/spell_scroll_suggestion")
                .expect("the scroll is offered");
            assert!(scroll.takes_words);
            scroll.targets.into_iter().map(|t| t.handle.0).collect()
        };
        let peace = at(game.explore_legal_actions("ilsa").unwrap().0);
        assert!(
            !peace.iter().any(|t| party.contains(&t.as_str())),
            "{peace:?}"
        );
        // Nor may it be sent there past the list.
        let with = With {
            words: Some("Leave the goblin alone."),
            ..With::default()
        };
        let refused = game
            .explore_submit(
                "ilsa",
                "use/spell_scroll_suggestion",
                &["bren".into()],
                with,
            )
            .unwrap_err();
        assert_eq!(refused.reason, Some(RejectReason::InvalidTarget));
        game.start_combat("yard").unwrap();
        until(&mut game, "ilsa");
        let fight = at(game.legal_actions("ilsa").unwrap().0);
        assert!(fight.contains(&"bren".to_owned()), "{fight:?}");
    }

    /// A Suggestion's words are public, so no DC or AC is among them, and they belong to the
    /// casting they were said with: a refused one tells an older hold nothing.
    #[test]
    fn a_suggestions_words_name_no_dc_and_stay_with_their_casting() {
        let mut game = yard();
        let ilsa = game.entity("ilsa").unwrap();
        let scroll = ItemId::new("nat20_core", "item.spell_scroll_suggestion");
        systems::inventory::add_item(&mut game.engine.world, ilsa, scroll);
        lay(&mut game, "ilsa", "goblin", SUGGESTION, NEVER);
        until(&mut game, "ilsa");
        let mut read = |targets: &[String], words: &str| {
            let with = With {
                words: Some(words),
                ..With::default()
            };
            let refused = game
                .submit("ilsa", "use/spell_scroll_suggestion", targets, with)
                .unwrap_err();
            game.take_entries();
            let goblin = game.entity("goblin").unwrap();
            let held = systems::compelled::compelled(&game.engine.world, goblin).unwrap();
            assert_eq!(held.words, None, "{words}");
            refused
        };
        let numbers = read(&["fanatic".into()], "Sit, for the DC 13 of it.");
        assert_eq!(numbers.code, ErrorCode::BadRequest);
        assert!(numbers.message.contains("never name"), "{numbers:?}");
        read(&[], "Go home and sleep.");
    }
}
