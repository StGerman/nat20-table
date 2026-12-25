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
        self.told = Some(Told {
            by: entity,
            words: words.trim().to_owned(),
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
                    .is_some_and(|c| c.by == Some(told.by) && c.words.is_none())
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
        Ok(())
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
        if let [last] = standing[..] {
            if party.len() > 1 && self.held(last) {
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
