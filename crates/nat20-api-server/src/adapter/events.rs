//! Turns Nat20 engine events into session log entries, in full (DM) form with their visibility.

use std::collections::HashMap;

use nat20_api_contract::{
    AdvantageState, Against, AgainstKind, AttunementEnd, CombatOverReason, ConcentrationEndReason,
    DamagePart, DcSource, DiceRolled, EventKind, Handle, LifeState as WireLife, Modifier, OptionId,
    RestKind as WireRest, RollId, RollKind, RollOutcome, RollView, Side, Visibility,
};
use nat20_core::hecs::Entity;
use nat20_core::{
    components::{
        ability::Ability,
        actions::{
            action::{
                ActionResult, ActionResultComponent, DamageResult, EffectResult, EffectResultKind,
                HealingResult,
            },
            targeting::{TargetInstance, TargetingKind},
        },
        d20::{
            AdvantageAware, AdvantageType, D20CheckDC, D20CheckOutcome, D20CheckResult, RollMode,
        },
        damage::{DamageMitigationResult, DamageReduction, DamageRollResult},
        dice::DiceSetResult,
        effects::web,
        health::life_state::LifeState,
        id::{ActionId, EffectId, EntityIdentifier, ItemId},
        items::{attunement::AttunementEnd as CoreAttunementEnd, charges::ChargeRegain},
        level::ChallengeRating,
        modifier::{FlatModifiable, ModifierKindResult, ModifierResult, ModifierSource},
        saving_throw::SavingThrowKind,
        spells::{concentration::ConcentrationInstance, spellbook::Spellbook},
        time::TurnBoundary,
    },
    engine::{
        action_prompt::ActionData,
        engine_state::EngineState,
        event::{EncounterEvent, Event, EventKind as EngineKind},
    },
    registry::registry::ActionsRegistry,
    systems::{self, time::RestKind},
};

use crate::adapter::{conditions::condition_named, game::from_core_point, names};

/// One log entry before the session gives it a `seq` and roll ids.
#[derive(Debug, Clone)]
pub struct Pending {
    /// Combat round, when in combat.
    pub round: Option<u32>,
    /// Who may see it.
    pub visibility: Visibility,
    /// What happened, in full form. A roll's id is a local key such as `#3`, and a `damage_taken`
    /// or `healed` `source_roll` names the key of the roll that caused it; the session swaps both
    /// for the roll's real id. `None` means no roll caused it.
    pub kind: EventKind,
}

impl Pending {
    pub fn public(round: Option<u32>, kind: EventKind) -> Self {
        Self {
            round,
            visibility: Visibility::Public,
            kind,
        }
    }
}

/// Hit points per creature as the log has told them: (current, max, temp).
pub type HpTracker = HashMap<Entity, (u32, u32, u32)>;

/// Local keys for logged rolls, so a damage or healing event names the exact roll behind it
/// whatever else was logged in between. Lives as long as the scene.
#[derive(Debug, Default)]
pub struct RollKeys {
    next: u64,
    /// Recent damage rolls with their keys, newest last.
    damage: Vec<(DamageRollResult, String)>,
    /// Who took the last few actions, newest last: a reaction that takes damage off is one of
    /// them, and its dice are rolled by whoever took it (ENG-102).
    actions: Vec<(ActionId, String)>,
}

/// The logged roll behind the damage a creature took, and what came to it since.
#[derive(Debug, PartialEq)]
struct SourceRoll {
    key: String,
    /// Dice an effect on the target added once the blow landed (API-112).
    added: Option<DamageRollResult>,
}

impl RollKeys {
    fn key(&mut self) -> String {
        self.next += 1;
        format!("#{}", self.next)
    }

    /// The key of the newest logged damage roll equal to `roll`, or else the newest one `roll`
    /// halves on a successful save: core's Death Burst logs its roll once and halves a copy of
    /// it for each creature that saved, with one more modifier (core #157).
    fn damage_key(&self, roll: &DamageRollResult) -> Option<String> {
        self.damage
            .iter()
            .rev()
            .find(|(logged, _)| logged == roll)
            .or_else(|| {
                let unhalved = without_save_halving(roll)?;
                self.damage
                    .iter()
                    .rev()
                    .find(|(logged, _)| {
                        logged.components == unhalved.components
                            && logged.reductions == unhalved.reductions
                    })
            })
            .map(|(_, key)| key.clone())
    }

    /// The key of the newest logged damage roll that `roll` grew from, and what was added to it
    /// since. An effect on the target adds its damage once the blow has landed, after core said
    /// what the blow rolled (Hunter's Mark, Hex, a coat of oil), so the log knows only the first
    /// part (API-112).
    fn grown_from(&self, roll: &DamageRollResult) -> Option<(String, DamageRollResult)> {
        let (logged, key) = self
            .damage
            .iter()
            .rev()
            .filter(|(logged, _)| {
                !logged.components.is_empty() && logged.reductions == roll.reductions
            })
            .find(|(logged, _)| roll.components.starts_with(&logged.components))?;
        let mut added = DamageRollResult {
            components: roll.components[logged.components.len()..].to_vec(),
            total: 0,
            crit: roll.crit,
            reductions: Vec::new(),
        };
        added.recalculate_total();
        Some((key.clone(), added))
    }

    /// The logged roll behind `roll`, and the dice that took damage off since it was logged: the
    /// target's Resistance rolls its 1d4 after core said what the blow rolled (ENG-102). Every
    /// such die when no logged roll is behind it.
    fn source_of<'r>(
        &self,
        roll: &'r DamageRollResult,
    ) -> (Option<SourceRoll>, &'r [DamageReduction]) {
        for since in 0..=roll.reductions.len() {
            let before = without_last_reductions(roll, since);
            let source = match self.damage_key(&before) {
                Some(key) => Some(SourceRoll { key, added: None }),
                None => self.grown_from(&before).map(|(key, added)| SourceRoll {
                    key,
                    added: Some(added),
                }),
            };
            if source.is_some() {
                return (source, &roll.reductions[roll.reductions.len() - since..]);
            }
        }
        (None, &roll.reductions)
    }

    fn acted(&mut self, action: &ActionId, actor: String) {
        self.actions.push((action.clone(), actor));
        if self.actions.len() > 8 {
            self.actions.remove(0);
        }
    }

    /// Who rolled the dice of a reaction that took damage off `dealer`'s roll: whoever took the
    /// action the dice name, or else the last one but the dealer to act.
    fn reducer(&self, reduction: &DamageReduction, dealer: &str) -> Option<String> {
        self.actions
            .iter()
            .rev()
            .find(|(action, actor)| match &reduction.source {
                ModifierSource::Action(source) => action == source,
                _ => actor != dealer,
            })
            .map(|(_, actor)| actor.clone())
    }
}

/// `roll` as it was before the last `count` dice that took damage off it.
fn without_last_reductions(roll: &DamageRollResult, count: usize) -> DamageRollResult {
    let mut before = roll.clone();
    let taken_off = before.reductions.split_off(roll.reductions.len() - count);
    for component in &mut before.components {
        component.result = ModifierResult::from_iter(
            component
                .result
                .iter()
                .filter(|(source, _)| !taken_off.iter().any(|r| r.source == **source))
                .map(|(source, result)| (source.clone(), result.clone())),
        );
    }
    before.recalculate_total();
    before
}

/// The modifier core adds to a copy of a damage roll that a successful save halves.
const SAVE_HALVING: &str = "Successful Save";

/// "If any of the d6s rolls a 3 or higher, one of the duplicates is hit instead of you" (SRD
/// 5.2.1, Mirror Image); core keeps its own number private.
const IMAGE_STRUCK_FROM: i32 = 3;

/// `roll` without the halving a successful save added to it, or `None` when it has none.
fn without_save_halving(roll: &DamageRollResult) -> Option<DamageRollResult> {
    let halving = ModifierSource::Custom(SAVE_HALVING.to_owned());
    if !roll
        .components
        .iter()
        .any(|c| c.result.contains_key(&halving))
    {
        return None;
    }
    let mut unhalved = roll.clone();
    for component in &mut unhalved.components {
        component.result = ModifierResult::from_iter(
            component
                .result
                .iter()
                .filter(|(source, _)| **source != halving)
                .map(|(source, result)| (source.clone(), result.clone())),
        );
    }
    unhalved.recalculate_total();
    Some(unhalved)
}

/// `(hp, hp_max, temp_hp)` after a change of `delta`, as the core applies it: damage spends
/// Temporary Hit Points first, healing never restores them, HP stays within 0..=max.
fn apply_hp((hp, hp_max, temp): (u32, u32, u32), delta: i32) -> (u32, u32, u32) {
    let (delta, temp) = if delta < 0 {
        let absorbed = temp.min(delta.unsigned_abs());
        (delta + absorbed as i32, temp - absorbed)
    } else {
        (delta, temp)
    };
    let hp = (hp as i64 + delta as i64).clamp(0, hp_max as i64) as u32;
    (hp, hp_max, temp)
}

/// The part of every Breath Weapon action id in core
/// (`action.dragonborn.breath_weapon.<ancestry>.<shape>`).
const BREATH_WEAPON: &str = "action.dragonborn.breath_weapon.";

/// Core's Redirect Attack (the Goblin Boss's reaction), which swaps the boss and an ally.
const REDIRECT_ATTACK: &str = "action.monster.redirect_attack";

/// The part of every monster action id in core (`action.monster.<name>`).
const MONSTER_ACTION: &str = "::action.monster.";

/// Where a saving throw's DC came from. Concentration's DC is a rule. A monster's DC is its stat
/// block's, however core builds it (`by_monster`): the Hell Hound's Fire Breath is 8 +
/// Constitution modifier + Proficiency Bonus, as a spell save DC is (Codex review, finding 34).
/// Otherwise a DC core builds from an ability modifier is the caster's spell save DC: core builds
/// one only in its spellbook (spells, and class features such as Divine Spark that use the spell
/// save DC), for a monster's ability DC and for weapon saves, which no hero makes. A Breath
/// Weapon's DC is built the same way but is a rule; the caller checks for it.
fn save_dc_source(kind: &SavingThrowKind, dc: &ModifierResult, by_monster: bool) -> DcSource {
    if *kind == SavingThrowKind::Concentration {
        return DcSource::Rule;
    }
    if by_monster
        || !dc
            .keys()
            .any(|source| matches!(source, ModifierSource::Ability(_)))
    {
        DcSource::StatBlock
    } else {
        DcSource::SpellSaveDc
    }
}

/// Where a skill check's DC came from, when the engine rolls one itself. An Escape's DC is the
/// grapple's, which only a stat block states (core's `GrappleTemplate::escape_dc`); any other is
/// an action's own rule, such as Help's DC 10 Medicine check to stabilize.
/// "an Intelligence check": a plain ability check's label
fn ability_check_label(ability: Ability) -> String {
    let name = format!("{ability:?}");
    let article = if name.starts_with(['A', 'E', 'I', 'O', 'U']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {name} check")
}

fn skill_dc_source(dc: &ModifierResult) -> DcSource {
    let grappled = ModifierSource::Effect(systems::grapple::grappled());
    if dc.contains_key(&grappled) {
        DcSource::StatBlock
    } else {
        DcSource::Rule
    }
}

fn keyed(mut roll: RollView, key: &str) -> RollView {
    if let RollView::Full { id, .. } = &mut roll {
        *id = RollId(key.to_owned());
    }
    roll
}

/// The spell `entity` concentrates on now, if any.
pub fn concentrating_on(engine: &EngineState, entity: Entity) -> Option<String> {
    let book = engine.world.get::<&Spellbook>(entity).ok()?;
    book.concentration_tracker()
        .instances()
        .first()
        .map(names::concentration_spell)
}

/// Turns engine events into log entries. Knows the scene's handles, so entries use the names the
/// API takes as input, and tracks Hit Points so each `hit_points` entry carries the value right
/// after that hit even when several land in one batch.
pub struct LogWriter<'a> {
    pub engine: &'a EngineState,
    pub handles: &'a HashMap<Entity, String>,
    pub round: Option<u32>,
    pub hp: &'a mut HpTracker,
    pub keys: &'a mut RollKeys,
    /// Handles in initiative order, for `combat_started`.
    pub initiative: Vec<String>,
    /// What this batch has seen that explains a start or end of concentration.
    pub concentration: ConcentrationBatch,
    /// The creatures an area option submitted in this batch catches, found before it resolved,
    /// so its `action` entry names those it killed too. Empty when none was submitted.
    pub area_targets: &'a [Entity],
    /// Whether the action requested last in this batch sets its saves' DC by a rule rather than
    /// a spell save DC: a Dragonborn's Breath Weapon (8 + Constitution modifier + Proficiency
    /// Bonus), which core builds the same way as a spell save DC.
    pub rule_dc: bool,
}

/// Concentration clues within one batch of engine events: core logs that concentration was lost,
/// but not why, and logs no start at all.
#[derive(Default)]
pub struct ConcentrationBatch {
    /// Casters who cast a Concentration spell in this batch.
    casting: Vec<Entity>,
    /// Creatures that failed a Concentration save in this batch.
    failed_save: Vec<Entity>,
    /// `concentration_started` entries already made, one per caster and spell.
    started: Vec<(Entity, String)>,
}
/// What a check is (its kind and label), what it is against, at whom, and whose number that is.
struct CheckSubject {
    kind: RollKind,
    label: String,
    against: Against,
    target: Option<String>,
    dc_source: Option<DcSource>,
}

impl LogWriter<'_> {
    fn who(&self, id: &EntityIdentifier) -> String {
        self.handles
            .get(&id.id())
            .cloned()
            .unwrap_or_else(|| self.engine.entity_name(id).as_str().to_string())
    }

    /// The two `moved` of a swap of places (Redirect Attack): core swaps the two creatures with
    /// no movement event, so each is logged from where the other stands now.
    fn swap_moves(&self, actor: Entity, targets: &[TargetInstance]) -> Vec<Pending> {
        let Some(ally) = targets.iter().find_map(|t| match t {
            TargetInstance::Entity { entity, .. } => Some(entity.id()),
            _ => None,
        }) else {
            return Vec::new();
        };
        let world = &self.engine.world;
        let (Some(at), Some(ally_at)) = (
            systems::geometry::get_foot_position(world, actor),
            systems::geometry::get_foot_position(world, ally),
        ) else {
            return Vec::new();
        };
        [(actor, ally_at, at), (ally, at, ally_at)]
            .into_iter()
            .map(|(who, from, to)| {
                self.public(EventKind::Moved {
                    actor: Handle(self.who(&EntityIdentifier::from_world(world, who))),
                    from: from_core_point(from),
                    to: from_core_point(to),
                    anchor: None,
                    mark: None,
                    forced: None,
                    pulled: None,
                })
            })
            .collect()
    }

    /// The spell `entity` concentrates on once the whole batch has run.
    fn concentrating_on(&self, entity: Entity) -> Option<String> {
        concentrating_on(self.engine, entity)
    }

    fn public(&self, kind: EventKind) -> Pending {
        Pending::public(self.round, kind)
    }

    /// Whether a check's DC is a monster's (finding 34): the check is made for a monster's own
    /// action (`action.monster.*`, also when no action event leads to it: a turn-start aura, a
    /// Death Burst), or it is part of an action a stat-block creature took.
    fn monster_dc(&self, event: &Event, result: &D20CheckResult) -> bool {
        if result
            .check
            .action()
            .is_some_and(|id| id.to_string().contains(MONSTER_ACTION))
        {
            return true;
        }
        event
            .parent
            .as_ref()
            .and_then(|parent| self.engine.event_log.get(parent))
            .is_some_and(|parent| {
                matches!(&parent.kind, EngineKind::ActionRequested { action }
                    if self.engine.world.get::<&ChallengeRating>(action.actor.id()).is_ok())
            })
    }

    /// A die set's roll that changed a creature without damage, with a local key (Rule 4).
    fn plain_dice_roll(
        &mut self,
        label: String,
        roller: String,
        target: Option<String>,
        source: &str,
        roll: &DiceSetResult,
    ) -> Pending {
        let key = self.keys.key();
        let total = i32::try_from(roll.total()).unwrap_or(i32::MAX);
        let dice = vec![DiceRolled {
            source: source.into(),
            dice: roll.dice().to_string(),
            kept: total,
            results: roll.rolls().to_vec(),
        }];
        let mut view = plain_roll(RollKind::Damage, label, roller, dice, Vec::new(), total);
        if let RollView::Full { target: t, .. } = &mut view {
            *t = target.map(Handle);
        }
        self.public(EventKind::Roll {
            roll: keyed(view, &key),
        })
    }

    /// The dice an item rolls for its charges, with a session id (Rule 4). `against` is the DC, set
    /// by the item's rule, and whether the roll met it.
    fn item_roll(
        &mut self,
        kind: RollKind,
        label: String,
        roller: String,
        visibility: Visibility,
        (roll, bonus): (&DiceSetResult, u32),
        against: Option<(i32, bool)>,
    ) -> Pending {
        let key = self.keys.key();
        let kept = i32::try_from(roll.total()).unwrap_or(i32::MAX);
        let bonus = i32::try_from(bonus).unwrap_or(0);
        let dice = vec![DiceRolled {
            source: roll.dice().to_string(),
            dice: roll.dice().to_string(),
            kept,
            results: roll.rolls().to_vec(),
        }];
        let modifiers = (bonus != 0)
            .then(|| Modifier {
                source: "the item".to_owned(),
                value: bonus,
            })
            .into_iter()
            .collect();
        let mut view = plain_roll(kind, label, roller, dice, modifiers, kept + bonus);
        if let (
            Some((value, met)),
            RollView::Full {
                against,
                outcome,
                dc_source,
                ..
            },
        ) = (against, &mut view)
        {
            *against = Some(Against {
                kind: AgainstKind::Dc,
                value,
            });
            *outcome = if met {
                RollOutcome::Success
            } else {
                RollOutcome::Failure
            };
            *dc_source = Some(DcSource::Rule);
        }
        Pending {
            round: self.round,
            visibility,
            kind: EventKind::Roll {
                roll: keyed(view, &key),
            },
        }
    }

    /// The public entry for a magic item gone for good.
    fn item_destroyed(&self, holder: &EntityIdentifier, item: &ItemId) -> Pending {
        self.public(EventKind::ItemDestroyed {
            actor: Handle(self.who(holder)),
            item: names::item_word(item),
        })
    }

    /// The owner-only `hit_points` entry at the tracker's numbers.
    fn hit_points_now(&self, entity: Entity, handle: &str) -> Pending {
        let (hp, hp_max, temp_hp) = self.hp.get(&entity).copied().unwrap_or((0, 0, 0));
        Pending {
            round: self.round,
            visibility: Visibility::Owner {
                handle: Handle(handle.to_owned()),
                also: None,
            },
            kind: EventKind::HitPoints {
                target: Handle(handle.to_owned()),
                hp,
                hp_max,
                temp_hp,
            },
        }
    }

    /// Zero or more entries for one engine event.
    pub fn entries(&mut self, event: &Event) -> Vec<Pending> {
        match &event.kind {
            EngineKind::Encounter(event) => self.encounter_event(event),
            EngineKind::TurnBoundary { entity, boundary } => {
                let actor = Handle(self.who(entity));
                vec![self.public(match boundary {
                    TurnBoundary::Start => EventKind::TurnStart { actor },
                    TurnBoundary::End => EventKind::TurnEnd { actor },
                })]
            }
            EngineKind::ActionRequested { action } => self.action_requested(action),
            EngineKind::D20CheckResolved { actor, result, dc } => {
                self.check_resolved(event, actor, result, dc)
            }
            EngineKind::DamageRollResolved { actor, result } => self.damage_rolled(actor, result),
            EngineKind::ActionResult {
                result,
                actor,
                action,
            } => self.action_result(result, actor.as_ref(), action.as_ref()),
            EngineKind::LifeStateChanged {
                entity, new_state, ..
            } => self.life_state_changed(event, entity, new_state),
            EngineKind::LostConcentration { entity, instances } => {
                self.concentration_lost(entity, instances)
            }
            EngineKind::ConditionImmune {
                entity,
                condition,
                by,
            } => self
                .condition_immune(entity, condition, by)
                .into_iter()
                .collect(),
            EngineKind::RechargeRolled {
                entity,
                action,
                roll,
                min,
                recharged,
            } => vec![self.recharge_rolled(entity, action, roll, *min, *recharged)],
            EngineKind::AttunementChanged {
                entity,
                item,
                attuned,
                ended,
            } => vec![self.attunement_changed(entity, item, *attuned, ended.as_ref())],
            EngineKind::ChargesSpent {
                entity, item, left, ..
            } => self.charges_spent(entity, item, *left),
            EngineKind::LastChargeRolled {
                entity,
                item,
                roll,
                destroyed_on,
                destroyed,
            } => self.last_charge_rolled(entity, item, roll, *destroyed_on, *destroyed),
            EngineKind::ChargesRegained {
                item,
                roll: Some(roll),
                ..
            } => vec![self.charges_regained(item, roll)],
            EngineKind::HitPointsLost {
                entity,
                current,
                roll,
                ..
            } => self.hit_points_lost(entity, *current, roll.as_ref()),
            EngineKind::AbilityScoreDecreased {
                entity,
                ability,
                roll,
                actor,
                ..
            } => vec![self.ability_score_decreased(entity, *ability, roll, actor.as_ref())],
            EngineKind::HitPointMaximumDecreased {
                entity,
                max,
                actor,
                roll,
                ..
            } => self.hit_point_maximum_decreased(entity, *max, actor.as_ref(), roll.as_ref()),
            EngineKind::RestFinished { kind, participants } => {
                vec![self.public(EventKind::Rest {
                    participants: participants.iter().map(|p| Handle(self.who(p))).collect(),
                    rest: match kind {
                        RestKind::Short => WireRest::Short,
                        RestKind::Long => WireRest::Long,
                    },
                })]
            }
            // Performed events are followed by Resolved events carrying the final result after
            // any reactions; logging both would show every die twice.
            _ => Vec::new(),
        }
    }

    /// A fight's start and each new round, whose number every later entry of the batch carries.
    fn encounter_event(&mut self, event: &EncounterEvent) -> Vec<Pending> {
        match event {
            EncounterEvent::EncounterStarted(_) => {
                vec![self.public(EventKind::CombatStarted {
                    participants: self.initiative.iter().cloned().map(Handle).collect(),
                })]
            }
            EncounterEvent::NewRound(_, round) => {
                self.round = Some(*round as u32);
                vec![self.public(EventKind::Round {
                    number: *round as u32,
                })]
            }
            EncounterEvent::EncounterEnded(_) => Vec::new(),
        }
    }

    /// The `action` entry, with what the action used up, broke or swapped as it started.
    fn action_requested(&mut self, action: &ActionData) -> Vec<Pending> {
        self.rule_dc = action.action_id.to_string().contains(BREATH_WEAPON);
        if names::option_spell(&action.context).is_some_and(|s| s.concentration) {
            self.concentration.casting.push(action.actor.id());
        }
        let (option_id, mut name) = names::option_for(
            self.engine,
            action.actor.id(),
            &action.action_id,
            &action.context,
        );
        // A spell cast as one of its variants names the variant ("Command: Flee"), so
        // the Narrator can tell one word of Command from another.
        if let (Some(_), Some(variant)) = (&action.context.spell, &action.variant) {
            name = names::spell_variant_name(&name, variant);
        }
        let targets = self.action_targets(action);
        let actor = Handle(self.who(&action.actor));
        self.keys.acted(&action.action_id, actor.0.clone());
        // An item option names one creature: whoever drinks it. Only a thing used up: a wand
        // stays in the hand (API-94).
        let used_up = systems::item_spells::used_up(&action.context).is_some();
        let item_used = action
            .context
            .carried_item()
            .filter(|item| used_up || systems::inventory::is_consumable(item))
            .map(|item| EventKind::ItemUsed {
                actor: actor.clone(),
                item: names::item_word(item),
                target: targets.first().cloned().unwrap_or_else(|| actor.clone()),
            });
        let swapped = if action.action_id.to_string().ends_with(REDIRECT_ATTACK) {
            self.swap_moves(action.actor.id(), &action.targets)
        } else {
            Vec::new()
        };
        let mut entries = vec![self.public(EventKind::Action {
            actor,
            option_id: OptionId(option_id),
            name,
            targets,
            narrated: names::narrated(action),
        })];
        entries.extend(item_used.map(|kind| self.public(kind)));
        // An action that destroys its item (snapping a Bubble Wand), which core does as the
        // action starts, with no event of its own.
        if ActionsRegistry::get(&action.action_id).is_some_and(|a| a.destroys_item)
            && let Some(item) = action.context.carried_item().or(action.context.worn_item())
        {
            entries.push(self.item_destroyed(&action.actor, item));
        }
        entries.extend(swapped);
        entries
    }

    /// Who an action is at. An area names the creatures it catches, not where it was aimed.
    fn action_targets(&self, action: &ActionData) -> Vec<Handle> {
        let area = matches!(
            systems::actions::targeting_context_data(&self.engine.world, action).kind,
            TargetingKind::Area { .. }
        );
        if !area {
            return action
                .targets
                .iter()
                .filter_map(|t| match t {
                    TargetInstance::Entity { entity, .. } => Some(Handle(self.who(entity))),
                    _ => None,
                })
                .collect();
        }
        let caught = if self.area_targets.is_empty() {
            systems::actions::get_targeted_entities(self.engine, action, None)
        } else {
            self.area_targets.to_vec()
        };
        caught
            .into_iter()
            .map(|e| Handle(self.who(&EntityIdentifier::from_world(&self.engine.world, e))))
            .collect()
    }

    /// The `roll` entry of a d20 the engine rolled, at its final result.
    fn check_resolved(
        &mut self,
        event: &Event,
        actor: &EntityIdentifier,
        result: &D20CheckResult,
        dc: &D20CheckDC,
    ) -> Vec<Pending> {
        let CheckSubject {
            kind,
            label,
            against,
            target,
            dc_source,
        } = self.check_subject(event, result, dc);
        let success = result.is_success(dc);
        if !success
            && matches!(
                dc,
                D20CheckDC::SavingThrow {
                    saving_throw: SavingThrowKind::Concentration,
                    ..
                }
            )
        {
            self.concentration.failed_save.push(actor.id());
        }
        let outcome = match (kind, result.outcome, success) {
            // Core turns a hit on an image into a miss of its creature; the roll itself hit. An
            // image takes no damage, so a natural 20 is no Critical Hit there.
            _ if result.diverted.is_some() => RollOutcome::Hit,
            (RollKind::Attack, Some(D20CheckOutcome::CriticalSuccess), _) => {
                RollOutcome::CriticalHit
            }
            (RollKind::Attack, _, true) => RollOutcome::Hit,
            (RollKind::Attack, _, false) => RollOutcome::Miss,
            (_, _, true) => RollOutcome::Success,
            (_, _, false) => RollOutcome::Failure,
        };
        let roll = d20_roll(D20Roll {
            kind,
            label,
            roller: self.who(actor),
            target,
            result,
            against: Some(against),
            outcome,
            dc_source,
        });
        // An effect this roll uses up cites it.
        let key = self.keys.key();
        let mut entries = vec![self.public(EventKind::Roll {
            roll: keyed(roll, &key),
        })];
        if let D20CheckDC::AttackRoll { target, .. } = dc {
            if let Some(dice) = &result.diverted {
                entries.push(self.images_rolled(target, dice, true));
            } else if let Some(dice) = &result.not_diverted {
                entries.push(self.images_rolled(target, dice, false));
            }
        }
        entries
    }

    /// Mirror Image's d6s (Rule 4), one for each image `owner` had: when the highest is a 3 or
    /// more the hit `struck` an image, else it stands.
    fn images_rolled(&mut self, owner: &EntityIdentifier, faces: &[u8], struck: bool) -> Pending {
        let key = self.keys.key();
        let highest = i32::from(faces.iter().copied().max().unwrap_or(0));
        let dice = vec![DiceRolled {
            source: "Mirror Image".to_owned(),
            dice: format!("{}d6", faces.len()),
            kept: highest,
            results: faces.iter().copied().map(u32::from).collect(),
        }];
        let mut view = plain_roll(
            RollKind::MirrorImage,
            "for an image to take the hit".to_owned(),
            self.who(owner),
            dice,
            Vec::new(),
            highest,
        );
        if let RollView::Full {
            against,
            outcome,
            dc_source,
            ..
        } = &mut view
        {
            *against = Some(Against {
                kind: AgainstKind::Dc,
                value: IMAGE_STRUCK_FROM,
            });
            *outcome = if struck {
                RollOutcome::Success
            } else {
                RollOutcome::Failure
            };
            *dc_source = Some(DcSource::Rule);
        }
        self.public(EventKind::Roll {
            roll: keyed(view, &key),
        })
    }

    /// What a check is, what it is against and whose number that is.
    fn check_subject(
        &self,
        event: &Event,
        result: &D20CheckResult,
        dc: &D20CheckDC,
    ) -> CheckSubject {
        match dc {
            D20CheckDC::AttackRoll {
                target,
                armor_class,
                ..
            } => CheckSubject {
                kind: RollKind::Attack,
                label: format!("an attack roll vs {}", self.who(target)),
                against: Against {
                    kind: AgainstKind::Ac,
                    value: armor_class.total(),
                },
                target: Some(self.who(target)),
                dc_source: None,
            },
            // A death save's DC 10 is a rule, not a stat block.
            D20CheckDC::SavingThrow {
                saving_throw: SavingThrowKind::Death,
                dc,
            } => CheckSubject {
                kind: RollKind::DeathSave,
                label: "a death saving throw".into(),
                against: Against {
                    kind: AgainstKind::Dc,
                    value: dc.total(),
                },
                target: None,
                dc_source: Some(DcSource::Rule),
            },
            D20CheckDC::SavingThrow { saving_throw, dc } => CheckSubject {
                kind: RollKind::SavingThrow,
                label: match saving_throw {
                    SavingThrowKind::Ability(ability) => {
                        format!("a {ability:?} saving throw")
                    }
                    // Concentration is a Constitution save (SRD 5.2.1, Concentration).
                    SavingThrowKind::Concentration => {
                        "a Constitution saving throw to keep Concentration".into()
                    }
                    other => format!("a {} saving throw", words(&format!("{other:?}"))),
                },
                against: Against {
                    kind: AgainstKind::Dc,
                    value: dc.total(),
                },
                target: None,
                dc_source: Some(if self.rule_dc {
                    DcSource::Rule
                } else {
                    save_dc_source(saving_throw, dc, self.monster_dc(event, result))
                }),
            },
            // The engine rolls a skill check itself only for an action's own rule,
            // such as Help's DC 10 Medicine check to stabilize, or an Escape from a
            // grapple, whose DC is the grappler's stat block's; the table's checks are
            // logged by `explore_check`.
            D20CheckDC::Skill { skill, dc } => CheckSubject {
                kind: RollKind::SkillCheck,
                label: format!(
                    "a {:?} ({}) check",
                    skill.ability(),
                    super::sheet::core_skill_word(*skill)
                ),
                against: Against {
                    kind: AgainstKind::Dc,
                    value: dc.total(),
                },
                target: None,
                dc_source: Some(skill_dc_source(dc)),
            },
            // A plain ability check, which the engine rolls only for a rule:
            // a Spell Scroll's reading check, DC 10 plus the spell's level.
            D20CheckDC::Ability { ability, dc } => CheckSubject {
                kind: RollKind::AbilityCheck,
                label: ability_check_label(*ability),
                against: Against {
                    kind: AgainstKind::Dc,
                    value: dc.total(),
                },
                target: None,
                dc_source: Some(DcSource::Rule),
            },
        }
    }

    /// The dice that took damage off, a roll of their own (ENG-102). A spell on the target is
    /// named, for nothing else in the log says it worked; a reaction has its own `action`.
    fn reduction_roll(&mut self, reduction: &DamageReduction, roller: String) -> Pending {
        let source = reduction.source.to_string();
        let kept = reduction.roll.total() as i32;
        let dice = vec![DiceRolled {
            source: source.clone(),
            dice: reduction.roll.dice().to_string(),
            results: reduction.roll.rolls().to_vec(),
            kept,
        }];
        let modifiers = (reduction.bonus != 0)
            .then_some(Modifier {
                source,
                value: reduction.bonus,
            })
            .into_iter()
            .collect();
        let total = (kept + reduction.bonus).max(0);
        let label = match &reduction.source {
            ModifierSource::Effect(effect) if effect.id().starts_with("effect.spell.") => {
                let spell = names::title(&names::effect_spell(effect).replace('_', " "));
                format!("damage reduction from {spell}")
            }
            _ => "damage reduction".into(),
        };
        let roll = plain_roll(
            RollKind::DamageReduction,
            label,
            roller,
            dice,
            modifiers,
            total,
        );
        let key = self.keys.key();
        self.public(EventKind::Roll {
            roll: keyed(roll, &key),
        })
    }

    /// A damage roll, with the key the damage it deals cites, and after it the dice a reaction
    /// took off it before it counted (Deflect Attacks, Cutting Words).
    fn damage_rolled(
        &mut self,
        actor: &EntityIdentifier,
        result: &DamageRollResult,
    ) -> Vec<Pending> {
        let key = self.keys.key();
        let dealer = self.who(actor);
        let rolled = without_last_reductions(result, result.reductions.len());
        let roll = keyed(damage_roll(dealer.clone(), &rolled), &key);
        self.keys.damage.push((result.clone(), key));
        // Area damage shares one roll across targets; keep a short history only.
        if self.keys.damage.len() > 32 {
            self.keys.damage.remove(0);
        }
        let mut entries = vec![self.public(EventKind::Roll { roll })];
        for reduction in &result.reductions {
            let reducer = self.keys.reducer(reduction, &dealer);
            entries.push(self.reduction_roll(reduction, reducer.unwrap_or_else(|| dealer.clone())));
        }
        entries
    }

    /// What an action did to one target: the Concentration it started, the Hit Points taken or
    /// given back, and the state it left the target in.
    fn action_result(
        &mut self,
        result: &ActionResult,
        actor: Option<&EntityIdentifier>,
        action: Option<&ActionId>,
    ) -> Vec<Pending> {
        // An attack on a web (core #153) damages the web that holds the target, not the
        // target: its roll is logged, the target's Hit Points are not touched.
        let on_web = action.is_some_and(web::attacks_web);
        let target = (result.target.id(), self.who(&result.target));
        // Whoever acted rolls the healing and the damage; only an actor-less effect falls back to
        // the target.
        let roller = actor.map_or_else(|| target.1.clone(), |a| self.who(a));
        let mut entries = Vec::new();
        entries.extend(actor.and_then(|caster| self.concentration_started(caster, result)));
        for component in &result.components {
            let new_life_state = match component {
                ActionResultComponent::Damage(damage) => {
                    if !on_web {
                        entries.extend(self.damage_taken(damage, &target, &roller));
                    }
                    &damage.new_life_state
                }
                ActionResultComponent::Healing(healing) => {
                    entries.extend(self.healed(healing, &target, &roller));
                    // Nothing was regained, so nothing changed.
                    if healing.prevented {
                        continue;
                    }
                    &healing.new_life_state
                }
                _ => &None,
            };
            if let Some(state) = new_life_state {
                entries.push(self.public(EventKind::LifeState {
                    target: Handle(target.1.clone()),
                    state: wire_life_state(state),
                }));
            }
        }
        entries
    }

    /// The Concentration a caster's spell started in this batch, once per spell.
    fn concentration_started(
        &mut self,
        caster: &EntityIdentifier,
        result: &ActionResult,
    ) -> Option<Pending> {
        if !self.concentration.casting.contains(&caster.id()) {
            return None;
        }
        let spell = result.components.iter().find_map(|c| match c {
            ActionResultComponent::Effect(EffectResult {
                effects,
                result: EffectResultKind::Applied,
                ..
            }) => effects.first().map(names::effect_spell),
            _ => None,
        })?;
        let start = (caster.id(), spell.clone());
        if self.concentration.started.contains(&start) {
            return None;
        }
        self.concentration.started.push(start);
        Some(self.public(EventKind::ConcentrationStarted {
            actor: Handle(self.who(caster)),
            spell,
        }))
    }

    /// The damage a target took and its owner's Hit Points after it. Damage with no roll (a fixed
    /// amount) cites nothing. Dice an effect on the target added to the blow, or took off it, are
    /// rolls of their own, logged first; the damage cites the blow's.
    fn damage_taken(
        &mut self,
        damage: &DamageResult,
        target: &(Entity, String),
        roller: &str,
    ) -> Vec<Pending> {
        let Some(taken) = &damage.damage_taken else {
            return Vec::new();
        };
        let (entity, handle) = target;
        let mut entries = Vec::new();
        let (source, reductions) = match &damage.damage_roll {
            Some(roll) => self.keys.source_of(roll),
            None => (None, [].as_slice()),
        };
        if let Some(added) = source.as_ref().and_then(|s| s.added.as_ref()) {
            let added = damage_roll(roller.to_owned(), added);
            if matches!(&added, RollView::Full { dice, .. } if !dice.is_empty()) {
                let own = self.keys.key();
                entries.push(self.public(EventKind::Roll {
                    roll: keyed(added, &own),
                }));
            }
        }
        for reduction in reductions {
            entries.push(self.reduction_roll(reduction, handle.clone()));
        }
        let source_roll = source.map(|s| s.key);
        entries.push(self.public(damage_event(handle, taken, source_roll)));
        entries.push(self.hit_points(*entity, handle, -taken.total));
        entries
    }

    /// The healing roll, what the target regained by it and its owner's Hit Points after.
    fn healed(
        &mut self,
        result: &HealingResult,
        (entity, handle): &(Entity, String),
        healer: &str,
    ) -> Vec<Pending> {
        let healing = &result.healing;
        let mut entries = Vec::new();
        // Healing with no dice (Lay On Hands' pool) is no roll and cites nothing, as fixed damage
        // above.
        let roll = modifier_roll(
            RollKind::Healing,
            "healing".into(),
            healer.to_owned(),
            healing,
        );
        let rolled = matches!(&roll, RollView::Full { dice, .. } if !dice.is_empty());
        let source_roll = rolled.then(|| {
            let key = self.keys.key();
            let roll = keyed(roll, &key);
            entries.push(self.public(EventKind::Roll { roll }));
            RollId(key)
        });
        // A target that can't regain Hit Points (core #157's `prevented`, a Mummy's curse): the
        // roll stands, nothing was regained.
        if result.prevented {
            return entries;
        }
        // The roll keeps the raw total; the event says what was regained.
        let missing = self
            .hp
            .get(entity)
            .map(|(hp, hp_max, _)| hp_max.saturating_sub(*hp))
            .unwrap_or(u32::MAX);
        entries.push(self.public(EventKind::Healed {
            target: Handle(handle.clone()),
            amount: (healing.total().max(0) as u32).min(missing),
            source_roll,
        }));
        entries.push(self.hit_points(*entity, handle, healing.total()));
        entries
    }

    /// A state that changed with no action result behind it.
    fn life_state_changed(
        &mut self,
        event: &Event,
        entity: &EntityIdentifier,
        new_state: &LifeState,
    ) -> Vec<Pending> {
        // Core nests a change an action result caused under that result, which
        // already logged it from its damage or healing component.
        if event
            .parent
            .as_ref()
            .and_then(|parent| self.engine.event_log.get(parent))
            .is_some_and(|parent| matches!(parent.kind, EngineKind::ActionResult { .. }))
        {
            return Vec::new();
        }
        let handle = self.who(entity);
        let mut entries = Vec::new();
        // Back up from 0 HP with no healing logged before it: a natural 20 on a Death
        // Saving Throw, which restores 1 Hit Point without a roll of its own.
        if *new_state == LifeState::Normal
            && self.hp.get(&entity.id()).is_some_and(|(hp, _, _)| *hp == 0)
        {
            entries.push(self.public(EventKind::Healed {
                target: Handle(handle.clone()),
                amount: 1,
                source_roll: None,
            }));
            entries.push(self.hit_points(entity.id(), &handle, 1));
        }
        // Dead with Hit Points left, with no damage: a drain that kills (the Shadow's
        // Strength at 0, a Hit Point maximum at 0). Core sets its Hit Points to 0 and
        // drops any Temporary Hit Points, even when the maximum's fall already put the
        // current ones at 0.
        if *new_state == LifeState::Dead
            && let Some(entry) = self.hp.get_mut(&entity.id())
            && (entry.0 > 0 || entry.2 > 0)
        {
            entry.0 = 0;
            entry.2 = 0;
            entries.push(self.hit_points_now(entity.id(), &handle));
        }
        entries.push(self.public(EventKind::LifeState {
            target: Handle(handle),
            state: wire_life_state(new_state),
        }));
        entries
    }

    /// The end of a creature's Concentration, and why, from what the batch has seen.
    fn concentration_lost(
        &self,
        entity: &EntityIdentifier,
        instances: &[ConcentrationInstance],
    ) -> Vec<Pending> {
        let Some(instance) = instances.first() else {
            return Vec::new();
        };
        let id = entity.id();
        let spell = names::concentration_spell(instance);
        let reason = if self.concentration.failed_save.contains(&id) {
            ConcentrationEndReason::FailedSave
        } else if !systems::health::is_alive(&self.engine.world, id)
            || self.hp.get(&id).is_some_and(|(hp, _, _)| *hp == 0)
        {
            ConcentrationEndReason::Incapacitated
        } else if self.concentration.casting.contains(&id)
            || self.concentrating_on(id).is_some_and(|now| now != spell)
        {
            // Core drops the old spell before it logs the new cast, so a caster now
            // holding another spell replaced this one.
            ConcentrationEndReason::Replaced
        } else {
            ConcentrationEndReason::Ended
        };
        vec![self.public(EventKind::ConcentrationEnded {
            actor: Handle(self.who(entity)),
            spell,
            reason,
        })]
    }

    /// A condition an immunity kept off (core #265): DM only, as the immunity is.
    fn condition_immune(
        &self,
        target: &EntityIdentifier,
        condition: &EffectId,
        source: &EntityIdentifier,
    ) -> Option<Pending> {
        Some(Pending {
            round: self.round,
            visibility: Visibility::Dm,
            kind: EventKind::ConditionImmune {
                target: Handle(self.who(target)),
                condition: condition_named(condition)?,
                source: Handle(self.who(source)),
            },
        })
    }

    /// A spent Recharge X–Y action's d6 at its owner's turn start (core #138): a `recharge`
    /// roll with a session id (Rule 4), DM only, since whether the ability is back is
    /// stat-block data (protocol.md §5).
    fn recharge_rolled(
        &self,
        entity: &EntityIdentifier,
        action: &ActionId,
        roll: &DiceSetResult,
        min: u8,
        recharged: bool,
    ) -> Pending {
        let id = action.id();
        let word = id.rsplit('.').next().unwrap_or(id).replace('_', " ");
        let results: Vec<u32> = roll.rolls().to_vec();
        let total = i32::try_from(roll.total()).unwrap_or(i32::MAX);
        Pending {
            round: self.round,
            visibility: Visibility::Dm,
            kind: EventKind::Roll {
                roll: RollView::Full {
                    id: RollId(String::new()),
                    kind: RollKind::Recharge,
                    label: format!("recharge of {word}"),
                    roller: Handle(self.who(entity)),
                    target: None,
                    dice: vec![DiceRolled {
                        source: word,
                        dice: roll.dice().to_string(),
                        kept: total,
                        results,
                    }],
                    modifiers: Vec::new(),
                    total,
                    against: Some(Against {
                        kind: AgainstKind::Dc,
                        value: i32::from(min),
                    }),
                    outcome: if recharged {
                        RollOutcome::Success
                    } else {
                        RollOutcome::Failure
                    },
                    advantage: AdvantageState::Normal,
                    dc_source: Some(DcSource::StatBlock),
                    advantage_sources: Vec::new(),
                },
            },
        }
    }

    /// A bond is its holder's own business: the owner and the DM (protocol.md §5).
    fn attunement_changed(
        &self,
        entity: &EntityIdentifier,
        item: &ItemId,
        attuned: bool,
        ended: Option<&CoreAttunementEnd>,
    ) -> Pending {
        let actor = Handle(self.who(entity));
        let item = names::item_word(item);
        Pending {
            round: self.round,
            visibility: Visibility::Owner {
                handle: actor.clone(),
                also: None,
            },
            kind: if attuned {
                EventKind::Attuned { actor, item }
            } else {
                EventKind::AttunementEnded {
                    actor,
                    item,
                    reason: match ended {
                        Some(CoreAttunementEnd::NotCarried) => AttunementEnd::NotCarried,
                        Some(CoreAttunementEnd::Death) => AttunementEnd::Death,
                        Some(CoreAttunementEnd::Choice) | None => AttunementEnd::Choice,
                    },
                }
            },
        }
    }

    /// The charges left are on the sheet. An item gone with its last charge, with no roll,
    /// is seen to go.
    fn charges_spent(&self, entity: &EntityIdentifier, item: &ItemId, left: u32) -> Vec<Pending> {
        if left == 0
            && systems::charges::definition(item).is_some_and(|d| d.destroyed_with_last_charge)
        {
            vec![self.item_destroyed(entity, item)]
        } else {
            Vec::new()
        }
    }

    /// The last charge's d20 (Rule 4): the table sees the wand crumble, or hold.
    fn last_charge_rolled(
        &mut self,
        entity: &EntityIdentifier,
        item: &ItemId,
        roll: &DiceSetResult,
        destroyed_on: u32,
        destroyed: bool,
    ) -> Vec<Pending> {
        let mut entries = vec![self.item_roll(
            RollKind::LastCharge,
            format!("the last charge of {}", names::item_name(item)),
            self.who(entity),
            Visibility::Public,
            (roll, 0),
            Some((
                i32::try_from(destroyed_on).unwrap_or(i32::MAX - 1) + 1,
                !destroyed,
            )),
        )];
        if destroyed {
            entries.push(self.item_destroyed(entity, item));
        }
        entries
    }

    /// Dawn's dice for an item's charges: DM only; the owner's sheet has the new count. An
    /// item that regains a set number rolls nothing and logs nothing.
    fn charges_regained(&mut self, item: &ItemId, roll: &DiceSetResult) -> Pending {
        let bonus = match systems::charges::definition(item).and_then(|d| d.regain_at_dawn) {
            Some(ChargeRegain::Dice { bonus, .. }) => bonus,
            _ => 0,
        };
        self.item_roll(
            RollKind::ItemRecharge,
            format!("charges regained by {}", names::item_name(item)),
            "world".to_owned(),
            Visibility::Dm,
            (roll, bonus),
            None,
        )
    }

    /// Hit Points lost, not to damage (core #149's infernal wound at a turn's start, #154's Sea
    /// Hag's drop to 0): no damage type and no Temporary Hit Points spent, so the wire has
    /// no `damage_taken` for it, only the owner's `hit_points` at the engine's numbers.
    /// A loss a die set (the wound's 1d10) logs that roll first, with a session id
    /// (Rule 4). A fall it causes comes as its own `LifeStateChanged`.
    fn hit_points_lost(
        &mut self,
        entity: &EntityIdentifier,
        current: u32,
        roll: Option<&DiceSetResult>,
    ) -> Vec<Pending> {
        let handle = self.who(entity);
        let mut entries = Vec::new();
        if let Some(roll) = roll {
            let key = self.keys.key();
            let total = i32::try_from(roll.total()).unwrap_or(i32::MAX);
            let dice = vec![DiceRolled {
                source: "hit point loss".into(),
                dice: roll.dice().to_string(),
                kept: total,
                results: roll.rolls().to_vec(),
            }];
            let view = plain_roll(
                RollKind::Damage,
                "hit points lost".into(),
                handle.clone(),
                dice,
                Vec::new(),
                total,
            );
            entries.push(self.public(EventKind::Roll {
                roll: keyed(view, &key),
            }));
        }
        let entry = self.hp.entry(entity.id()).or_insert((0, 0, 0));
        // The tracker is seeded when the scene loads; its maximum stands.
        entry.0 = current;
        entry.1 = entry.1.max(current);
        let (hp, hp_max, temp_hp) = *entry;
        entries.push(Pending {
            round: self.round,
            visibility: Visibility::Owner {
                handle: Handle(handle.clone()),
                also: None,
            },
            kind: EventKind::HitPoints {
                target: Handle(handle),
                hp,
                hp_max,
                temp_hp,
            },
        });
        entries
    }

    /// An attack rider's drain of an ability score (core #128, the Shadow's Strength Drain,
    /// finding 8): its die set is logged with a session id (Rule 4), public as any damage
    /// roll is, the drained creature as its target. The wire has no score event: the new
    /// score is on the owner's sheet, a monster's on the DM's (Rule 3). A drain to a
    /// score of 0 that kills comes as its own `LifeStateChanged`.
    fn ability_score_decreased(
        &mut self,
        entity: &EntityIdentifier,
        ability: Ability,
        roll: &DiceSetResult,
        actor: Option<&EntityIdentifier>,
    ) -> Pending {
        let target = self.who(entity);
        let roller = actor.map_or_else(|| target.clone(), |a| self.who(a));
        let word = format!("{ability:?}").to_lowercase();
        self.plain_dice_roll(
            format!("{word} drained"),
            roller,
            Some(target),
            &format!("{word} drain"),
            roll,
        )
    }

    /// A Hit Point maximum decreased (finding 9): the Death Dog's poison by its own 1d10,
    /// logged first with a session id (Rule 4); the Wight's and Specter's Life Drain by
    /// the damage it dealt, whose roll the `damage_taken` before it already cites. Then
    /// the owner's `hit_points` at both new numbers. A maximum at 0 kills, logged as its
    /// own `LifeStateChanged`.
    fn hit_point_maximum_decreased(
        &mut self,
        entity: &EntityIdentifier,
        max: u32,
        actor: Option<&EntityIdentifier>,
        roll: Option<&DiceSetResult>,
    ) -> Vec<Pending> {
        let handle = self.who(entity);
        let mut entries = Vec::new();
        if let Some(roll) = roll {
            let roller = actor.map_or_else(|| handle.clone(), |a| self.who(a));
            entries.push(self.plain_dice_roll(
                "hit point maximum decreased".into(),
                roller,
                Some(handle.clone()),
                "hit point maximum",
                roll,
            ));
        }
        let entry = self.hp.entry(entity.id()).or_insert((max, max, 0));
        entry.1 = max;
        entry.0 = entry.0.min(max);
        entries.push(self.hit_points_now(entity.id(), &handle));
        entries
    }

    /// The owner-only `hit_points` entry after a change of `delta`.
    fn hit_points(&mut self, entity: Entity, handle: &str, delta: i32) -> Pending {
        let entry = self.hp.entry(entity).or_insert((0, 0, 0));
        *entry = apply_hp(*entry, delta);
        let (hp, hp_max, temp_hp) = *entry;
        Pending {
            round: self.round,
            visibility: Visibility::Owner {
                handle: Handle(handle.to_owned()),
                also: None,
            },
            kind: EventKind::HitPoints {
                target: Handle(handle.to_owned()),
                hp,
                hp_max,
                temp_hp,
            },
        }
    }

    /// The roll entry for an ability check or saving throw the session asked for outside combat,
    /// with its local key, so the caller can cite the roll. `dc` is a skill check or an ability
    /// saving throw.
    pub fn explore_check(
        &mut self,
        roller: &str,
        label: String,
        result: &D20CheckResult,
        dc: &D20CheckDC,
        dc_source: DcSource,
    ) -> (Pending, String) {
        let (kind, value) = match dc {
            D20CheckDC::Skill { dc, .. } => (RollKind::SkillCheck, dc.total()),
            D20CheckDC::SavingThrow { dc, .. } => (RollKind::SavingThrow, dc.total()),
            D20CheckDC::Ability { dc, .. } => (RollKind::AbilityCheck, dc.total()),
            D20CheckDC::AttackRoll { .. } => unreachable!("explore checks are never attacks"),
        };
        let key = self.keys.key();
        let roll = keyed(
            d20_roll(D20Roll {
                kind,
                label,
                roller: roller.to_owned(),
                target: None,
                result,
                against: Some(Against {
                    kind: AgainstKind::Dc,
                    value,
                }),
                outcome: if result.is_success(dc) {
                    RollOutcome::Success
                } else {
                    RollOutcome::Failure
                },
                dc_source: Some(dc_source),
            }),
            &key,
        );
        (self.public(EventKind::Roll { roll }), key)
    }

    /// The entries for damage dealt to `target` outside an action: the damage roll and the dice that
    /// took damage off, then, if the target took damage, `damage_taken` citing that roll and its
    /// `hit_points`, then its new life state if it changed.
    pub fn plain_damage(
        &mut self,
        roller: &str,
        target: Entity,
        roll: &DamageRollResult,
        taken: Option<&DamageMitigationResult>,
        new_life_state: Option<&LifeState>,
    ) -> Vec<Pending> {
        let key = self.keys.key();
        let handle = self.handles.get(&target).cloned().unwrap_or_default();
        let rolled = without_last_reductions(roll, roll.reductions.len());
        let mut entries = vec![self.public(EventKind::Roll {
            roll: keyed(damage_roll(roller.to_owned(), &rolled), &key),
        })];
        for reduction in &roll.reductions {
            entries.push(self.reduction_roll(reduction, handle.clone()));
        }
        if let Some(taken) = taken {
            entries.push(self.public(damage_event(&handle, taken, Some(key))));
            entries.push(self.hit_points(target, &handle, -taken.total));
        }
        if let Some(state) = new_life_state {
            entries.push(self.public(EventKind::LifeState {
                target: Handle(handle),
                state: wire_life_state(state),
            }));
        }
        entries
    }

    /// The entries for one Hit Point Die `entity` spent on a short rest: its roll, `healed`
    /// citing it and `hit_points`. The roll keeps its raw total; `regained` is what the engine
    /// healed (at least 1, at most what was missing).
    pub fn hit_point_die(
        &mut self,
        entity: Entity,
        die: u8,
        result: &ModifierResult,
        regained: u32,
    ) -> Vec<Pending> {
        let key = self.keys.key();
        let handle = self.handles.get(&entity).cloned().unwrap_or_default();
        let roll = keyed(
            modifier_roll(
                RollKind::Healing,
                format!("a d{die} Hit Point Die"),
                handle.clone(),
                result,
            ),
            &key,
        );
        vec![
            self.public(EventKind::Roll { roll }),
            self.public(EventKind::Healed {
                target: Handle(handle.clone()),
                amount: regained,
                source_roll: Some(RollId(key)),
            }),
            self.hit_points(entity, &handle, regained as i32),
        ]
    }

    /// The initiative roll for one creature.
    pub fn initiative(&self, entity: &EntityIdentifier, result: &D20CheckResult) -> Pending {
        let roll = d20_roll(D20Roll {
            kind: RollKind::Initiative,
            label: "initiative".into(),
            roller: self.who(entity),
            target: None,
            result,
            against: None,
            outcome: RollOutcome::Value,
            dc_source: None,
        });
        self.public(EventKind::Roll { roll })
    }
}

/// The entry for the end of combat.
pub fn combat_over(round: Option<u32>, winner: Option<Side>, reason: CombatOverReason) -> Pending {
    Pending::public(round, EventKind::CombatOver { winner, reason })
}

pub fn wire_life_state(state: &LifeState) -> WireLife {
    match state {
        LifeState::Normal => WireLife::Conscious,
        LifeState::Unconscious(_) => WireLife::Unconscious,
        LifeState::Stable => WireLife::Stable,
        LifeState::Dead => WireLife::Dead,
    }
}

/// `StrengthSave` becomes `strength save`.
fn words(s: &str) -> String {
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push(' ');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// What `target` took, each type with its share when more than one got through.
fn damage_event(target: &str, taken: &DamageMitigationResult, roll: Option<String>) -> EventKind {
    let mut parts: Vec<DamagePart> = Vec::new();
    for component in taken.components.iter().filter(|c| c.after_mods > 0) {
        let damage_type = names::damage_type(&component.damage_type);
        let amount = component.after_mods as u32;
        match parts.iter_mut().find(|p| p.damage_type == damage_type) {
            Some(part) => part.amount += amount,
            None => parts.push(DamagePart {
                damage_type,
                amount,
            }),
        }
    }
    let first = parts.first().map(|p| p.damage_type).or_else(|| {
        let rolled = taken.components.first()?;
        Some(names::damage_type(&rolled.damage_type))
    });
    if parts.len() < 2 {
        parts.clear();
    }
    EventKind::DamageTaken {
        target: Handle(target.to_owned()),
        amount: taken.total.max(0) as u32,
        damage_type: first.unwrap_or(nat20_api_contract::DamageType::Slashing),
        parts,
        source_roll: roll.map(RollId),
    }
}

fn collect_modifiers(
    result: &ModifierResult,
    dice: &mut Vec<DiceRolled>,
    mods: &mut Vec<Modifier>,
) {
    fn walk(
        source: &str,
        kind: &ModifierKindResult,
        dice: &mut Vec<DiceRolled>,
        mods: &mut Vec<Modifier>,
    ) {
        match kind {
            ModifierKindResult::Flat(value) => mods.push(Modifier {
                source: source.to_string(),
                value: *value,
            }),
            ModifierKindResult::Dice(result) => {
                let results: Vec<u32> = result.rolls().to_vec();
                dice.push(DiceRolled {
                    source: source.to_string(),
                    dice: result.dice().to_string(),
                    kept: results.iter().sum::<u32>() as i32,
                    results,
                })
            }
            ModifierKindResult::Composite(parts) => {
                for part in parts {
                    walk(source, part, dice, mods);
                }
            }
        }
    }
    for (source, kind) in result.iter() {
        walk(&source.to_string(), kind, dice, mods);
    }
}

struct D20Roll<'a> {
    kind: RollKind,
    label: String,
    roller: String,
    target: Option<String>,
    result: &'a D20CheckResult,
    against: Option<Against>,
    outcome: RollOutcome,
    dc_source: Option<DcSource>,
}

fn d20_roll(roll: D20Roll) -> RollView {
    let result = roll.result;
    let advantage = match (result.rolls.len(), result.roll_mode()) {
        (1, _) | (_, RollMode::Normal) => AdvantageState::Normal,
        (_, RollMode::Advantage) => AdvantageState::Advantage,
        (_, RollMode::Disadvantage) => AdvantageState::Disadvantage,
    };
    let mut dice = vec![DiceRolled {
        source: "d20".into(),
        dice: format!("{}d20", result.rolls.len()),
        results: result.rolls.iter().map(|r| *r as u32).collect(),
        kept: result.selected_roll as i32,
    }];
    let mut modifiers = Vec::new();
    collect_modifiers(result.modifiers(), &mut dice, &mut modifiers);
    let advantage_sources = result
        .advantage_tracker()
        .summary()
        .iter()
        .map(|(source, kind)| {
            let kind = match kind {
                AdvantageType::Advantage => "advantage",
                AdvantageType::Disadvantage => "disadvantage",
            };
            format!("{source} ({kind})")
        })
        .collect();
    RollView::Full {
        id: RollId(String::new()),
        kind: roll.kind,
        label: roll.label,
        roller: Handle(roll.roller),
        target: roll.target.map(Handle),
        dice,
        modifiers,
        total: result.total(),
        against: roll.against,
        outcome: roll.outcome,
        advantage,
        dc_source: roll.dc_source,
        advantage_sources,
    }
}

fn damage_roll(roller: String, result: &DamageRollResult) -> RollView {
    let mut dice = Vec::new();
    let mut modifiers = Vec::new();
    let mut types = Vec::new();
    for component in &result.components {
        collect_modifiers(&component.result, &mut dice, &mut modifiers);
        types.push(component.damage_type.to_string().to_lowercase());
    }
    types.dedup();
    let label = format!(
        "{}{} damage",
        if result.crit { "critical " } else { "" },
        types.join(" and ")
    );
    plain_roll(
        RollKind::Damage,
        label,
        roller,
        dice,
        modifiers,
        result.total,
    )
}

fn modifier_roll(
    kind: RollKind,
    label: String,
    roller: String,
    result: &ModifierResult,
) -> RollView {
    let mut dice = Vec::new();
    let mut modifiers = Vec::new();
    collect_modifiers(result, &mut dice, &mut modifiers);
    plain_roll(kind, label, roller, dice, modifiers, result.total())
}

fn plain_roll(
    kind: RollKind,
    label: String,
    roller: String,
    dice: Vec<DiceRolled>,
    modifiers: Vec<Modifier>,
    total: i32,
) -> RollView {
    RollView::Full {
        id: RollId(String::new()),
        kind,
        label,
        roller: Handle(roller),
        target: None,
        dice,
        modifiers,
        total,
        against: None,
        outcome: RollOutcome::Value,
        advantage: AdvantageState::Normal,
        dc_source: None,
        advantage_sources: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_spends_temporary_hit_points_first() {
        assert_eq!(apply_hp((20, 20, 5), -7), (18, 20, 0));
        assert_eq!(apply_hp((20, 20, 5), -3), (20, 20, 2));
        assert_eq!(apply_hp((4, 20, 0), -9), (0, 20, 0));
        assert_eq!(apply_hp((15, 20, 3), 10), (20, 20, 3));
    }

    /// An effect on the target adds its dice once the blow has landed (Hunter's Mark): the roll
    /// the damage carries is the logged one and more. The log finds the blow's roll and what was
    /// added; a roll that shares nothing with a logged one grew from none (API-112).
    #[test]
    fn a_roll_with_dice_added_later_is_told_apart_from_the_blow() {
        use nat20_core::components::{
            damage::{DamageComponent, DamageModifiable, DamageRoll, DamageType},
            modifier::{ModifierKind, ModifierMap, ModifierSource},
        };

        let of = |dice: &str| {
            ModifierMap::from(
                ModifierSource::Base,
                ModifierKind::Dice(dice.parse().unwrap()),
            )
        };
        let blow = DamageRoll::new(of("1d8"), DamageType::Piercing).roll(true);
        let mut keys = RollKeys::default();
        let key = keys.key();
        keys.damage.push((blow.clone(), key.clone()));

        let mut marked = blow.clone();
        marked.add_damage_component(DamageComponent::new(of("1d6"), DamageType::Force));
        assert_eq!(keys.damage_key(&marked), None);
        let (from, added) = keys.grown_from(&marked).expect("the blow's roll");
        assert_eq!(from, key);
        assert_eq!(added.components, marked.components[1..]);
        assert_eq!(added.total, added.components[0].result.total());
        assert!(added.crit);

        let other = DamageRoll::new(of("9d6"), DamageType::Cold).roll(false);
        assert_eq!(keys.grown_from(&other), None);
    }

    /// Resistance takes its 1d4 off once the blow's roll was logged, and an effect on the target
    /// may have added dice before that. The log still finds the blow's roll, what was added and
    /// what was taken off, each at what it rolled. Dice taken off before the roll was logged
    /// (Deflect Attacks) are not told twice, and damage with no logged roll tells all (ENG-102).
    #[test]
    fn dice_that_take_damage_off_are_told_apart_from_the_blow() {
        use nat20_core::components::{
            damage::{DamageComponent, DamageModifiable, DamageRoll, DamageType},
            dice::DiceSet,
            modifier::ModifierMap,
        };

        let of = |amount: i32| ModifierMap::from(ModifierSource::Base, amount);
        let die = || "1d4".parse::<DiceSet>().unwrap().roll();
        let source = |name: &str| ModifierSource::Custom(name.into());
        let blow = DamageRoll::new(of(1), DamageType::Piercing).roll(false);
        let mut keys = RollKeys::default();
        let mut log = |keys: &mut RollKeys, roll: &DamageRollResult| {
            let key = keys.key();
            keys.damage.push((roll.clone(), key.clone()));
            key
        };
        let key = log(&mut keys, &blow);

        // The mark's Force is reached too: one Piercing can't take a die that shows 2 or more.
        let mut hit = blow.clone();
        hit.add_damage_component(DamageComponent::new(of(6), DamageType::Force));
        let marked = hit.clone();
        hit.reduce(die(), 1, source("Resistance"));
        let (found, off) = keys.source_of(&hit);
        let found = found.expect("the blow's roll");
        assert_eq!(found.key, key);
        let added = found.added.expect("the mark's damage");
        assert_eq!(added.components, marked.components[1..]);
        assert_eq!(off, hit.reductions);

        let mut deflected = DamageRoll::new(of(9), DamageType::Slashing).roll(false);
        deflected.reduce(die(), 0, source("Deflect"));
        let key = log(&mut keys, &deflected);
        assert_eq!(keys.source_of(&deflected).1, []);
        deflected.reduce(die(), 0, source("Resistance"));
        let (found, off) = keys.source_of(&deflected);
        assert_eq!(found, Some(SourceRoll { key, added: None }));
        assert_eq!(off, &deflected.reductions[1..]);
        assert_eq!(without_last_reductions(&deflected, 2).total, 9);

        let mut fixed = DamageRoll::new(of(5), DamageType::Cold).roll(false);
        fixed.reduce(die(), 0, source("Resistance"));
        assert_eq!(keys.source_of(&fixed), (None, fixed.reductions.as_slice()));
    }

    /// Core #157's Death Burst logs its roll once and halves a copy of it for each creature that
    /// saved, with one more modifier: the halved damage cites the one logged roll, so the roll is
    /// neither logged twice nor left uncited. A roll never logged cites nothing.
    #[test]
    fn a_halved_copy_of_a_logged_roll_cites_it() {
        use nat20_core::components::{
            damage::{DamageRoll, DamageType},
            dice::DiceSet,
            modifier::{ModifierKind, ModifierKindResult, ModifierMap, ModifierSource},
        };

        let dice: DiceSet = "2d6".parse().unwrap();
        let roll = DamageRoll::new(
            ModifierMap::from(ModifierSource::Base, ModifierKind::Dice(dice)),
            DamageType::Fire,
        )
        .roll(false);
        let mut keys = RollKeys::default();
        let key = keys.key();
        keys.damage.push((roll.clone(), key.clone()));
        assert_eq!(keys.damage_key(&roll), Some(key.clone()));

        let mut halved = roll.clone();
        for component in &mut halved.components {
            let total = component.result.total();
            component.result.add_modifier_result(
                ModifierSource::Custom(SAVE_HALVING.to_owned()),
                ModifierKindResult::Flat(-(total + 1) / 2),
            );
        }
        halved.recalculate_total();
        assert_eq!(keys.damage_key(&halved), Some(key));

        let other = DamageRoll::new(
            ModifierMap::from(
                ModifierSource::Base,
                ModifierKind::Dice("9d6".parse().unwrap()),
            ),
            DamageType::Cold,
        )
        .roll(false);
        assert_eq!(keys.damage_key(&other), None);
    }

    /// Finding 34: a monster's DC is its stat block's even when core builds it from an ability
    /// modifier; a hero's ability DC is the spell save DC; a stated DC is the stat block's.
    #[test]
    fn a_save_dc_names_its_origin() {
        use nat20_core::components::modifier::ModifierMap;

        let mut built = ModifierMap::from(ModifierSource::Base, 8);
        built.add_modifier(ModifierSource::Ability(Ability::Constitution), 2);
        let built = built.evaluate();
        let stated = ModifierMap::from(ModifierSource::Base, 12).evaluate();
        let save = SavingThrowKind::Ability(Ability::Dexterity);
        assert_eq!(save_dc_source(&save, &built, true), DcSource::StatBlock);
        assert_eq!(save_dc_source(&save, &built, false), DcSource::SpellSaveDc);
        assert_eq!(save_dc_source(&save, &stated, false), DcSource::StatBlock);
        assert_eq!(
            save_dc_source(&SavingThrowKind::Concentration, &built, true),
            DcSource::Rule
        );
    }

    /// A Spell Scroll's reading check is a plain ability check, labelled by its ability.
    #[test]
    fn a_plain_ability_check_is_labelled_by_its_ability() {
        assert_eq!(
            ability_check_label(Ability::Intelligence),
            "an Intelligence check"
        );
        assert_eq!(ability_check_label(Ability::Wisdom), "a Wisdom check");
    }
}
