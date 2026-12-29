//! A told illusion's place in the scene (protocol §4.24, decision 0171). Core only lays a lasting
//! effect on whoever cast it and knows how far off the illusion can be put
//! (`illusion_within_feet`); the scene keeps where the story put it and who notices it. A mark
//! goes with the effect that holds it, and with the scene.

use nat20_api_contract::{MarkView, UnplacedIllusion};
use nat20_core::registry::registry::EffectsRegistry;

use super::*;

/// What `lay_mark` asks for.
pub struct NewMark<'a> {
    pub by: &'a str,
    pub effect: &'a str,
    pub handle: &'a str,
    pub name: &'a str,
    pub kind: MarkKind,
    pub near: &'a str,
    pub toward: Option<&'a str>,
    pub ft: Option<f32>,
}

/// One mark in the scene.
#[derive(Clone)]
pub(super) struct Mark {
    view: MarkView,
    /// Whoever carries the effect that holds it.
    caster: Entity,
    /// The effect that holds it: a recast is another instance, and lets this mark go.
    held_by: EffectInstanceId,
}

impl Game {
    /// The marks in the scene, in the order they were laid.
    pub fn marks(&self) -> Vec<MarkView> {
        self.scene.marks.iter().map(|m| m.view.clone()).collect()
    }

    /// The lasting illusions somebody holds up that no mark places yet.
    pub fn unplaced_illusions(&self) -> Vec<UnplacedIllusion> {
        let mut unplaced = Vec::new();
        for c in &self.scene.creatures {
            for e in conditions::effects_of(&self.engine, c.entity, &self.scene.handles) {
                let within_ft = illusion_within(&e.effect);
                if within_ft > 0 && !self.scene.marks.iter().any(|m| m.held_by == e.instance) {
                    unplaced.push(UnplacedIllusion {
                        by: Handle(c.handle.clone()),
                        effect: e.line.id,
                        name: e.line.name,
                        within_ft,
                    });
                }
            }
        }
        unplaced
    }

    /// `lay_mark`: gives a told illusion its place.
    pub fn lay_mark(&mut self, new: &NewMark) -> Result<(), ApiError> {
        let caster = self.entity(new.by)?;
        if !crate::scene::is_creature_handle(new.handle) {
            return Err(bad(format!(
                "The handle {:?} must be a plain snake_case name, not dm.",
                new.handle
            )));
        }
        if self.handle_taken(new.handle) {
            return Err(bad(format!(
                "The handle {} is already taken in this scene.",
                new.handle
            )));
        }
        if new.name.trim().is_empty() {
            return Err(bad("The mark needs a name: what is heard or seen there."));
        }
        let (held_by, within_ft) = self.illusion_of(caster, new)?;
        let position_ft = self.mark_point(new)?;
        let feet = systems::geometry::get_foot_position(&self.engine.world, caster)
            .expect("scene creatures have a position");
        let off_ft = (feet - to_core_point(position_ft)).norm() / METERS_PER_FOOT;
        if off_ft > within_ft + 0.05 {
            return Err(rejected(
                RejectReason::OutOfRange,
                format!(
                    "That is {off_ft:.0} ft from {}; this illusion can be put within {within_ft} \
                     ft of its caster.",
                    new.by
                ),
            ));
        }
        let view = MarkView {
            handle: Handle(new.handle.to_owned()),
            name: new.name.trim().to_owned(),
            kind: new.kind,
            position_ft,
            noticed: Vec::new(),
            by: Handle(new.by.to_owned()),
            effect: new.effect.to_owned(),
        };
        self.pending.push(Pending::public(
            self.round(),
            EventKind::MarkLaid {
                mark: view.handle.clone(),
                name: view.name.clone(),
                mark_kind: view.kind,
                position_ft,
            },
        ));
        self.scene.marks.push(Mark {
            view,
            caster,
            held_by,
        });
        self.close_finished_fight();
        self.drain();
        Ok(())
    }

    /// The caster's effect a new mark belongs to, and how many feet from the caster it can lie.
    fn illusion_of(
        &self,
        caster: Entity,
        new: &NewMark,
    ) -> Result<(EffectInstanceId, f32), ApiError> {
        let NewMark { by, effect, .. } = new;
        let held: Vec<_> = conditions::effects_of(&self.engine, caster, &self.scene.handles)
            .into_iter()
            .filter(|e| e.line.id == *effect)
            .collect();
        let Some(last) = held.last() else {
            return Err(bad(format!(
                "{by} has no lasting effect {effect}: cast the spell first, and take the id from \
                 {by}'s effects."
            )));
        };
        let within = illusion_within(&last.effect);
        if within == 0 {
            return Err(bad(format!(
                "{effect} puts nothing at a place, so it holds no mark."
            )));
        }
        // One mark for each effect: what the spell put somewhere stays there (rule K1).
        if let Some(mark) = self
            .scene
            .marks
            .iter()
            .find(|m| held.iter().any(|e| e.instance == m.held_by))
        {
            return Err(bad(format!(
                "{by}'s {effect} already holds the mark {}.",
                mark.view.handle.0
            )));
        }
        Ok((last.instance, within as f32))
    }

    /// Where a new mark lies: at `near`, or `ft` feet from it toward `toward`, never past it.
    fn mark_point(&self, new: &NewMark) -> Result<PointFt, ApiError> {
        let near = self.place_named(new.near)?;
        let (toward, ft) = match (new.toward, new.ft) {
            (None, None) => return Ok(near),
            (Some(toward), Some(ft)) => (self.place_named(toward)?, ft),
            _ => return Err(bad("toward and ft go together, or neither.")),
        };
        if !ft.is_finite() || ft < 0.0 {
            return Err(bad("ft is a distance in feet, 0 or more."));
        }
        let (from, to) = (to_core_point(near), to_core_point(toward));
        let way = to - from;
        let length = way.norm();
        if length < 0.01 {
            return Ok(near);
        }
        Ok(from_core_point(
            from + way * (ft * METERS_PER_FOOT / length).min(1.0),
        ))
    }

    /// Where the anchor or the creature called `name` is.
    fn place_named(&self, name: &str) -> Result<PointFt, ApiError> {
        if let Some(anchor) = self.scene.anchors.iter().find(|a| a.id == name) {
            return Ok(anchor.position_ft);
        }
        let creature = self.scene.creatures.iter().find(|c| c.handle == name);
        creature
            .and_then(|c| systems::geometry::get_foot_position(&self.engine.world, c.entity))
            .map(from_core_point)
            .ok_or_else(|| {
                let mut e = error(
                    ErrorCode::UnknownAnchor,
                    format!(
                        "Scene {} has no anchor and no creature {name}.",
                        self.scene.id
                    ),
                );
                e.hint = Some(ErrorHint {
                    legal_option_ids: Vec::new(),
                    awaiting: None,
                    known_ids: self
                        .scene
                        .anchors
                        .iter()
                        .map(|a| a.id.clone())
                        .chain(self.scene.creatures.iter().map(|c| c.handle.clone()))
                        .collect(),
                });
                e
            })
    }

    /// `notice_mark`: the whole list of who notices it now.
    pub fn notice_mark(&mut self, mark: &str, noticed: &[Handle]) -> Result<(), ApiError> {
        if self.mode() == Mode::Combat {
            return Err(error(
                ErrorCode::WrongMode,
                "Nobody minds a mark in a fight: notice_mark is served out of combat only.",
            ));
        }
        let index = self.mark_index(mark)?;
        let mut whole: Vec<Handle> = Vec::new();
        for handle in noticed {
            let entity = self.entity(&handle.0)?;
            self.require_conscious(entity, &handle.0, "notice anything")?;
            if !whole.contains(handle) {
                whole.push(handle.clone());
            }
        }
        self.set_noticed(index, whole);
        self.close_finished_fight();
        self.drain();
        Ok(())
    }

    /// Where the mark called `mark` is, for a `move` to it (rule K6).
    pub(super) fn mark_position(&self, mark: &str) -> Result<PointFt, ApiError> {
        Ok(self.scene.marks[self.mark_index(mark)?].view.position_ft)
    }

    fn mark_index(&self, mark: &str) -> Result<usize, ApiError> {
        self.scene
            .marks
            .iter()
            .position(|m| m.view.handle.0 == mark)
            .ok_or_else(|| {
                let known: Vec<&str> = self
                    .scene
                    .marks
                    .iter()
                    .map(|m| m.view.handle.0.as_str())
                    .collect();
                bad(match known.as_slice() {
                    [] => "There is no mark in this scene: lay it first.".to_owned(),
                    known => format!(
                        "There is no mark {mark} in this scene; there is {}.",
                        known.join(", ")
                    ),
                })
            })
    }

    /// Writes who notices the mark at `index`, and logs it when it changed.
    fn set_noticed(&mut self, index: usize, noticed: Vec<Handle>) {
        let round = self.round();
        let view = &mut self.scene.marks[index].view;
        if view.noticed == noticed {
            return;
        }
        view.noticed.clone_from(&noticed);
        let kind = EventKind::MarkNoticed {
            mark: view.handle.clone(),
            name: view.name.clone(),
            noticed,
        };
        self.pending.push(Pending::public(round, kind));
    }

    /// A fight starts: nobody notices a mark any more, and the marks stay (rule K7).
    pub(super) fn nobody_notices(&mut self) {
        for index in 0..self.scene.marks.len() {
            self.set_noticed(index, Vec::new());
        }
    }

    /// Lets go of each mark whose effect is over: it ran out, was cast again, or its
    /// Concentration ended (rule K4).
    pub(super) fn drop_spent_marks(&mut self) {
        if self.scene.marks.is_empty() {
            return;
        }
        let round = self.round();
        for mark in std::mem::take(&mut self.scene.marks) {
            let holds = conditions::effects_of(&self.engine, mark.caster, &self.scene.handles)
                .iter()
                .any(|e| e.instance == mark.held_by);
            if holds {
                self.scene.marks.push(mark);
            } else {
                self.pending.push(Pending::public(
                    round,
                    EventKind::MarkGone {
                        mark: mark.view.handle,
                        name: mark.view.name,
                    },
                ));
            }
        }
    }
}

/// How many feet from its caster what an effect tells of can be put; 0 when it puts nothing at a
/// place.
fn illusion_within(effect: &EffectId) -> u32 {
    EffectsRegistry::get(effect).map_or(0, |e| e.illusion_within_feet)
}

fn bad(message: impl Into<String>) -> ApiError {
    error(ErrorCode::BadRequest, message)
}
