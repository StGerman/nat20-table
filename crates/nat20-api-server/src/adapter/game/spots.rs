//! Options that go to a free space (Misty Step, API-101). Core aims them at a point where nobody
//! stands; the wire names the spaces a player can mean: beside a creature, at an anchor, or as far
//! from the other side as the option reaches (protocol §4.4).

use nat20_api_contract::Spot;

use super::*;

/// Two creatures side by side, or corner to corner, are this near, middle to middle, in feet.
const BESIDE_FT: f32 = 7.5;
/// How far from an anchor still counts as standing at it.
const AT_ANCHOR_FT: f32 = 5.0;
/// How many squares out from a creature, and from an anchor, a space still counts as there: the
/// squares around a creature are the ones beside it.
const SQUARES_BESIDE: i32 = 1;
const SQUARES_AT_ANCHOR: i32 = 2;
/// How much farther from the nearest foe a space must be to be worth offering as `away`.
const WORTH_FLEEING_FT: f32 = 5.0;

/// What an option that goes to a free space is tried from.
pub(super) struct Leap<'a> {
    pub engine: &'a EngineState,
    pub entity: Entity,
    pub action_id: &'a ActionId,
    /// Which of the action's contexts (its slot level, its item) the option is.
    pub context: usize,
    pub variant: Option<&'a ActionVariantId>,
    pub range_ft: f32,
}

impl Leap<'_> {
    /// Whether the option takes its actor to `point`: in range, in sight, and room to stand.
    pub fn reaches(&self, point: PointFt) -> bool {
        let mut probe = ActionBuilder::available(self.engine, self.entity);
        probe.action(self.engine, self.action_id);
        if let Some(variant) = self.variant {
            probe.variant(&self.engine.world, variant);
        }
        if !pick_context(&mut probe, &self.engine.world, self.context) {
            return false;
        }
        probe.target(self.engine, TargetInstance::Point(to_core_point(point)));
        match probe.state() {
            Ok(ActionBuilderState::Targets {
                action,
                path_to_target: None | Some(TargetPathFindingResult::AlreadyInRange(_)),
            }) => self.engine.validate_action(action).is_ok(),
            _ => false,
        }
    }

    /// The space nearest `at` that the option reaches: `at` itself, then the squares around it,
    /// `out` of them at most, the ones on the actor's side first.
    fn near(&self, at: PointFt, out: i32, here: PointFt) -> Option<PointFt> {
        let mut squares: Vec<(i32, f32, PointFt)> = (-out..=out)
            .flat_map(|dx| (-out..=out).map(move |dy| (dx, dy)))
            .map(|(dx, dy)| {
                let square = self.on_the_ground(PointFt {
                    x_ft: at.x_ft + dx as f32 * 5.0,
                    y_ft: at.y_ft + dy as f32 * 5.0,
                    z_ft: at.z_ft,
                });
                (dx.abs().max(dy.abs()), apart(square, here), square)
            })
            .collect();
        squares.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        squares
            .into_iter()
            .map(|(_, _, square)| square)
            .find(|square| self.reaches(*square))
    }

    /// The space the option reaches that is farthest from the nearest of `foes`, when it is
    /// farther than where the actor stands now.
    fn away(&self, foes: &[PointFt], here: PointFt) -> Option<PointFt> {
        let nearest = |from: PointFt| {
            foes.iter()
                .map(|foe| apart(from, *foe))
                .min_by(f32::total_cmp)
        };
        let now = nearest(here)?;
        // Rounding a point to a tenth of a foot must not put it out of range.
        let reach = self.range_ft - 0.5;
        let mut spaces: Vec<(f32, PointFt)> = [1.0, 0.75, 0.5, 0.25]
            .into_iter()
            .flat_map(|part| (0..16u8).map(move |step| (part * reach, f32::from(step))))
            .filter_map(|(far, step)| {
                let angle = step * std::f32::consts::TAU / 16.0;
                let space = self.on_the_ground(PointFt {
                    x_ft: here.x_ft + far * angle.cos(),
                    y_ft: here.y_ft + far * angle.sin(),
                    z_ft: here.z_ft,
                });
                let gap = nearest(space)?;
                (gap >= now + WORTH_FLEEING_FT).then_some((gap, space))
            })
            .collect();
        spaces.sort_by(|a, b| b.0.total_cmp(&a.0));
        spaces
            .into_iter()
            .map(|(_, space)| space)
            .find(|space| self.reaches(*space))
    }

    /// `point` at the height of the ground under it, in the wire's tenths of a foot.
    fn on_the_ground(&self, point: PointFt) -> PointFt {
        let point = to_core_point(point);
        from_core_point(
            systems::geometry::ground_position(&self.engine.geometry, &point).unwrap_or(point),
        )
    }

    /// Every space worth naming: away from the other side, beside each other living creature the
    /// actor doesn't stand beside already, and at each anchor it isn't at.
    pub fn spots(
        &self,
        creatures: &[(String, Entity, Side)],
        anchors: &[(String, PointFt)],
    ) -> Vec<Spot> {
        let feet = |e: Entity| {
            systems::geometry::get_foot_position(&self.engine.world, e).map(from_core_point)
        };
        let Some(here) = feet(self.entity) else {
            return Vec::new();
        };
        let side = creatures
            .iter()
            .find(|(_, e, _)| *e == self.entity)
            .map(|(_, _, side)| *side);
        let others: Vec<(&String, PointFt, Side)> = creatures
            .iter()
            .filter(|(_, e, _)| *e != self.entity && life_state_name(self.engine, *e) != "dead")
            .filter_map(|(handle, e, side)| Some((handle, feet(*e)?, *side)))
            .collect();
        let foes: Vec<PointFt> = others
            .iter()
            .filter(|(_, _, other)| {
                matches!(
                    (side, other),
                    (Some(Side::Party), Side::Hostile) | (Some(Side::Hostile), Side::Party)
                )
            })
            .map(|(_, at, _)| *at)
            .collect();
        let named = others
            .iter()
            .filter(|(_, at, _)| apart(*at, here) > BESIDE_FT)
            .map(|(handle, at, _)| {
                let handle = Handle((*handle).clone());
                (Aim::Creature { handle }, *at, SQUARES_BESIDE)
            })
            .chain(
                anchors
                    .iter()
                    .filter(|(_, at)| apart(*at, here) > AT_ANCHOR_FT)
                    .map(|(anchor, at)| {
                        let anchor = anchor.clone();
                        (Aim::Anchor { anchor }, *at, SQUARES_AT_ANCHOR)
                    }),
            );
        self.away(&foes, here)
            .map(|space| (Aim::Away, space))
            .into_iter()
            .chain(named.filter_map(|(aim, at, out)| Some((aim, self.near(at, out, here)?))))
            .map(|(aim, point)| Spot {
                aim,
                distance_ft: round_ft(apart(point, here) * METERS_PER_FOOT),
                point,
            })
            .collect()
    }
}

/// How far apart two points are, in feet.
fn apart(a: PointFt, b: PointFt) -> f32 {
    ((a.x_ft - b.x_ft).powi(2) + (a.y_ft - b.y_ft).powi(2) + (a.z_ft - b.z_ft).powi(2)).sqrt()
}

impl Game {
    /// Where `aim` takes the actor of an option that goes to a free space, or why it can't.
    pub(super) fn landing(
        &self,
        entity: Entity,
        option: &OptionEntry,
        variant: Option<&ActionVariantId>,
        aim: &Aim,
    ) -> Result<TargetInstance, ApiError> {
        let option_id = &option.option.option_id.0;
        if let Some(spot) = option.option.spots.iter().find(|s| s.aim == *aim) {
            return Ok(TargetInstance::Point(to_core_point(spot.point)));
        }
        let feet = |game: &Self, e: Entity| {
            systems::geometry::get_foot_position(&game.engine.world, e).map(from_core_point)
        };
        let asked = match aim {
            Aim::Away => None,
            Aim::Creature { handle } => feet(self, self.entity(&handle.0)?),
            Aim::Anchor { .. } | Aim::Point { .. } => self
                .aim_target(aim)?
                .position(&self.engine.world)
                .map(from_core_point),
        };
        let Some((asked, here)) = asked.zip(feet(self, entity)) else {
            return Err(rejected(
                RejectReason::NoFreeSpace,
                format!("{option_id} finds no free space farther from the other side."),
            ));
        };
        let range_ft = option.option.range_ft.unwrap_or(0.0);
        let leap = Leap {
            engine: &self.engine,
            entity,
            action_id: &option.action_id,
            context: option.context,
            variant,
            range_ft,
        };
        if matches!(aim, Aim::Point { .. }) && leap.reaches(asked) {
            return Ok(TargetInstance::Point(to_core_point(asked)));
        }
        if apart(asked, here) > range_ft {
            return Err(rejected(
                RejectReason::OutOfRange,
                format!("That is beyond {option_id}'s range of {range_ft} feet; aim closer."),
            ));
        }
        Err(rejected(
            RejectReason::NoFreeSpace,
            format!(
                "{option_id} needs a free space in sight there, and there is none, or {} is there already; see spots in legal_actions.",
                self.handle_of(entity)
            ),
        ))
    }
}
