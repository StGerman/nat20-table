//! What a creature can do now: every action, context and variant core offers it, with the targets
//! in reach of each, as the wire's options.

use nat20_api_contract::{ItemCandidate, Spot};
use nat20_core::components::actions::action::ActionContext;

use super::*;

/// What an option may be taken on or aimed at.
#[derive(Clone)]
struct Surroundings {
    /// Every creature of the scene: handle, entity and side.
    creatures: Vec<(String, Entity, Side)>,
    /// The items on the ground.
    ground: Vec<ground::GroundEntry>,
    /// What an area can be aimed at: each other living creature, then each anchor.
    aims: Vec<(Aim, TargetInstance)>,
    /// The scene's anchors, each with where it is.
    anchors: Vec<(String, PointFt)>,
}

/// An action of `entity` in one of its contexts: what becomes one option.
struct Start<'a> {
    entity: Entity,
    action_id: &'a ActionId,
    context: &'a ActionContext,
    index: usize,
}

/// What an option can be taken on, over all its variants.
#[derive(Default)]
struct Reach {
    /// How it is targeted, at how many, and its range in meters: its first usable variant's.
    shape: Option<(Targeting, u32, f32)>,
    /// The variants with something to use them on.
    usable: Vec<ActionVariantId>,
    targets: Vec<TargetCandidate>,
    items: Vec<ItemCandidate>,
    area: Option<OptionArea>,
    spots: Vec<Spot>,
}

impl Reach {
    /// Adds the targets of one more variant; one variant's reach is enough to be in range.
    fn add_targets(&mut self, found: Vec<TargetCandidate>) {
        for candidate in found {
            match self
                .targets
                .iter_mut()
                .find(|t| t.handle == candidate.handle)
            {
                Some(known) => known.in_range |= candidate.in_range,
                None => self.targets.push(candidate),
            }
        }
    }
}

impl Start<'_> {
    /// A builder at the point where the action takes its targets.
    fn builder(
        &self,
        engine: &EngineState,
        variant: Option<&ActionVariantId>,
    ) -> Option<ActionBuilder> {
        let mut builder = ActionBuilder::available(engine, self.entity);
        builder.action(engine, self.action_id);
        if let Some(variant) = variant {
            builder.variant(&engine.world, variant);
        }
        pick_context(&mut builder, &engine.world, self.index).then_some(builder)
    }

    /// Whether `target` is in range now (`Some(true)`) or after a walk (`Some(false)`); `None`
    /// when the action can't be taken on it at all.
    fn in_range(
        &self,
        engine: &EngineState,
        variant: Option<&ActionVariantId>,
        target: Entity,
    ) -> Option<bool> {
        let mut probe = self.builder(engine, variant)?;
        probe.target_entity(engine, target);
        match probe.state() {
            Ok(ActionBuilderState::Targets {
                path_to_target: Some(TargetPathFindingResult::AlreadyInRange(_)),
                ..
            }) => Some(true),
            Ok(ActionBuilderState::Targets {
                path_to_target: Some(TargetPathFindingResult::PathFound(path)),
                ..
            }) if path.path_result.reaches_goal() => Some(false),
            _ => None,
        }
    }

    /// Adds what one variant (or the action itself, when it has none) can be taken on. A variant
    /// with nothing to use it on adds nothing.
    fn add_variant(
        &self,
        engine: &mut EngineState,
        variant: Option<&ActionVariantId>,
        around: &Surroundings,
        reach: &mut Reach,
    ) {
        let Some(builder) = self.builder(engine, variant) else {
            return;
        };
        let Ok(ActionBuilderState::Targets { action, .. }) = builder.state() else {
            return;
        };
        let targeting_context = systems::actions::targeting_context_data(&engine.world, action);
        let range_m: f32 = targeting_context
            .range
            .max()
            .get::<uom::si::length::meter>();
        let (targeting, max_targets) = match targeting_context.kind {
            // Core fills in the actor and checks no allowed target until the action is
            // validated: Extinguish (core #150) is only for a burning actor.
            TargetingKind::SelfTarget if engine.validate_action(action).is_err() => return,
            TargetingKind::SelfTarget => (Targeting::OnSelf, 0),
            TargetingKind::Single => (Targeting::Single, 1),
            TargetingKind::Multiple { max_targets, .. } => {
                (Targeting::Multiple, max_targets as u32)
            }
            TargetingKind::Area {
                shape,
                fixed_on_actor,
                ..
            } => {
                let Some((shape, size_m)) = wire_area_shape(&shape) else {
                    let found = self
                        .leap(engine, variant, range_m)
                        .spots(&around.creatures, &around.anchors);
                    if found.is_empty() {
                        return;
                    }
                    if reach.spots.is_empty() {
                        reach.spots = found;
                    }
                    reach.usable.extend(variant.cloned());
                    reach.shape.get_or_insert((Targeting::Point, 0, range_m));
                    return;
                };
                if reach.area.is_none() {
                    reach.area = Some(OptionArea {
                        shape,
                        size_ft: round_ft(size_m),
                        from_self: fixed_on_actor,
                        aims: self.area_aims(engine, variant, around),
                    });
                }
                (Targeting::Area, 0)
            }
        };
        if !matches!(targeting, Targeting::OnSelf | Targeting::Area) {
            let found = self.creatures_in_reach(engine, variant, around);
            self.add_items(engine, variant, around, &mut reach.items);
            if found.is_empty() && reach.items.is_empty() {
                return;
            }
            reach.add_targets(found);
        }
        reach.usable.extend(variant.cloned());
        reach.shape.get_or_insert((targeting, max_targets, range_m));
    }

    /// The option as one that goes to a free space.
    fn leap<'e>(
        &'e self,
        engine: &'e EngineState,
        variant: Option<&'e ActionVariantId>,
        range_m: f32,
    ) -> spots::Leap<'e> {
        spots::Leap {
            engine,
            entity: self.entity,
            action_id: self.action_id,
            context: self.index,
            variant,
            range_ft: round_ft(range_m),
        }
    }

    /// The aims of an area that catch somebody, each with whom it catches.
    fn area_aims(
        &self,
        engine: &mut EngineState,
        variant: Option<&ActionVariantId>,
        around: &Surroundings,
    ) -> Vec<AreaAim> {
        let mut aims = Vec::new();
        for (aim, target) in &around.aims {
            let Some(mut probe) = self.builder(engine, variant) else {
                continue;
            };
            let caught = area_catches(engine, &mut probe, target.clone()).unwrap_or_default();
            let catches: Vec<Handle> = around
                .creatures
                .iter()
                .filter(|(_, e, _)| caught.contains(e))
                .map(|(h, _, _)| Handle(h.clone()))
                .collect();
            if !catches.is_empty() {
                aims.push(AreaAim {
                    aim: aim.clone(),
                    catches,
                });
            }
        }
        aims
    }

    /// The creatures one variant can be taken on. A creature at 0 Hit Points stays a target: Help
    /// can stabilize it. The actor itself is a target only for an item it can drink, or for an
    /// action that tends what holds or hurts it (a web, a wound).
    fn creatures_in_reach(
        &self,
        engine: &EngineState,
        variant: Option<&ActionVariantId>,
        around: &Surroundings,
    ) -> Vec<TargetCandidate> {
        let on_self = self.context.carried_item().is_some()
            || ON_SELF_TOO.contains(&self.action_id.to_string().as_str());
        around
            .creatures
            .iter()
            .filter(|(_, other, _)| {
                (on_self || *other != self.entity) && life_state_name(engine, *other) != "dead"
            })
            .filter_map(|(handle, other, side)| {
                Some(TargetCandidate {
                    in_range: self.in_range(engine, variant, *other)?,
                    handle: Handle(handle.clone()),
                    side: *side,
                    distance_ft: distance_m(engine, self.entity, *other)
                        .map(round_ft)
                        .unwrap_or(0.0),
                })
            })
            .collect()
    }

    /// Adds the items on the ground one variant can be taken on. An item is a target only for an
    /// option that may take one (`pick_up`, §4.19); core's allowed targets say which.
    fn add_items(
        &self,
        engine: &EngineState,
        variant: Option<&ActionVariantId>,
        around: &Surroundings,
        items: &mut Vec<ItemCandidate>,
    ) {
        for g in &around.ground {
            let Some(in_range) = self.in_range(engine, variant, g.entity) else {
                continue;
            };
            if !items.iter().any(|i| i.handle.0 == g.handle) {
                items.push(ItemCandidate {
                    handle: Handle(g.handle.clone()),
                    item: goods::short_item_id(&g.item),
                    name: ground::item_display_name(&g.item),
                    distance_ft: ground::item_distance_ft(engine, self.entity, g.entity),
                    in_range,
                });
            }
        }
    }
}

/// An action's variants. One with variants (Help with a check: which skill) is one option; its
/// variants are the ones the actor can use on at least one target. One without has the one `None`.
fn variants_of(
    engine: &EngineState,
    entity: Entity,
    action_id: &ActionId,
) -> Vec<Option<ActionVariantId>> {
    let mut builder = ActionBuilder::available(engine, entity);
    builder.action(engine, action_id);
    match builder.state() {
        Ok(ActionBuilderState::Variant { variants, .. }) => {
            variants.iter().cloned().map(Some).collect()
        }
        _ => vec![None],
    }
}

impl Game {
    /// Every option `entity` can take now, with the engine action and context behind each id.
    pub(super) fn options(&mut self, entity: Entity) -> Vec<OptionEntry> {
        let around = self.surroundings(entity);
        // Out of a fight nobody lays a hold on the party (protocol §4.22): it is a hero's turns
        // that a hold takes, and there are none.
        let past_the_party = self.running_encounter().is_none().then(|| Surroundings {
            creatures: around
                .creatures
                .iter()
                .filter(|(_, _, side)| *side != Side::Party)
                .cloned()
                .collect(),
            ..around.clone()
        });
        let engine = &mut self.engine;
        let actions = match ActionBuilder::available(engine, entity).state() {
            Ok(ActionBuilderState::Action { actions }) => actions.clone(),
            _ => return Vec::new(),
        };

        let mut out: Vec<OptionEntry> = Vec::new();
        for (action_id, contexts) in &actions {
            let variants = variants_of(engine, entity, action_id);
            for (index, (context, cost)) in contexts.iter().enumerate() {
                let start = Start {
                    entity,
                    action_id,
                    context,
                    index,
                };
                let around = past_the_party
                    .as_ref()
                    .filter(|_| compelled::compels(action_id, context))
                    .unwrap_or(&around);
                let mut reach = Reach::default();
                for variant in &variants {
                    start.add_variant(engine, variant.as_ref(), around, &mut reach);
                }
                let Some(mut entry) = start.entry(engine, action_cost(cost), reach) else {
                    continue;
                };
                let id = &mut entry.option.option_id.0;
                if out.iter().any(|o| o.option.option_id.0 == *id) {
                    *id = format!("{id}/{index}");
                }
                out.push(entry);
            }
        }
        out.sort_by(|a, b| a.option.option_id.0.cmp(&b.option.option_id.0));
        out
    }

    fn surroundings(&self, entity: Entity) -> Surroundings {
        let world = &self.engine.world;
        let creatures: Vec<(String, Entity, Side)> = self
            .scene
            .creatures
            .iter()
            .map(|c| (c.handle.clone(), c.entity, c.side))
            .collect();
        let living = creatures.iter().filter(|(_, other, _)| {
            *other != entity && life_state_name(&self.engine, *other) != "dead"
        });
        let aims = living
            .map(|(handle, other, _)| {
                (
                    Aim::Creature {
                        handle: Handle(handle.clone()),
                    },
                    TargetInstance::entity(EntityIdentifier::from_world(world, *other)),
                )
            })
            .chain(self.scene.anchors.iter().map(|a| {
                (
                    Aim::Anchor {
                        anchor: a.id.clone(),
                    },
                    TargetInstance::Point(to_core_point(a.position_ft)),
                )
            }))
            .collect();
        Surroundings {
            creatures,
            ground: self.scene.ground.clone(),
            aims,
            anchors: self
                .scene
                .anchors
                .iter()
                .map(|a| (a.id.clone(), a.position_ft))
                .collect(),
        }
    }
}

impl Start<'_> {
    /// The option on the wire, unless no variant can be taken on anything.
    fn entry(&self, engine: &EngineState, cost: ActionCost, reach: Reach) -> Option<OptionEntry> {
        let (targeting, max_targets, range_m) = reach.shape?;
        let mut variants = reach.usable;
        variants.sort_by_key(names::variant_stem);
        let (option_id, name) =
            names::option_for(engine, self.entity, self.action_id, self.context);
        Some(OptionEntry {
            option: ActionOption {
                option_id: OptionId(option_id),
                action: self.action_id.to_string(),
                name,
                summary: names::option_summary(self.action_id, self.context),
                cost,
                targeting,
                max_targets,
                range_ft: match &reach.area {
                    Some(area) => (!area.from_self).then(|| round_ft(range_m)),
                    None => (targeting != Targeting::OnSelf).then(|| round_ft(range_m)),
                },
                targets: reach.targets,
                variants: variants
                    .iter()
                    .map(|v| OptionVariant {
                        variant: names::variant_stem(v),
                        name: names::variant_name(v),
                    })
                    .collect(),
                spell: names::option_spell(self.context),
                item: names::option_item(engine, self.entity, self.context),
                area: reach.area,
                items: reach.items,
                spots: reach.spots,
                takes_words: compelled::takes_words(self.action_id, self.context),
            },
            action_id: self.action_id.clone(),
            context: self.index,
            variants,
            compels: compelled::compels(self.action_id, self.context),
        })
    }
}
