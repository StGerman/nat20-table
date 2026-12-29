//! A told illusion's mark at the table (AGT-209, decision 0171, protocol §4.24): who walked to one
//! and from where, for the seat's map, and the reminder that a cast has no place yet.

use std::collections::BTreeMap;

use nat20_api_contract::{Event, EventKind, Handle, Mode, PointFt, State, UnplacedIllusion};
use nat20_seat_contract::BriefingLine;

/// Who stands at a mark because they walked to it, with where each set out from.
#[derive(Debug, Clone, Default)]
pub struct Came(BTreeMap<Handle, (Handle, PointFt)>);

impl Came {
    /// Takes in one engine event: a walk to a mark is kept until its walker goes elsewhere, the
    /// mark is gone, a fight starts or the scene changes.
    pub fn note(&mut self, kind: &EventKind) {
        match kind {
            EventKind::Moved {
                actor, from, mark, ..
            } => {
                let stood = self.0.remove(actor);
                let Some(mark) = mark else { return };
                // One who was at the mark already keeps the way they came by.
                let from = stood.filter(|(at, _)| at == mark).map_or(*from, |(_, f)| f);
                self.0.insert(actor.clone(), (mark.clone(), from));
            }
            EventKind::MarkGone { mark, .. } => self.0.retain(|_, (at, _)| at != mark),
            EventKind::SceneLoaded { .. } | EventKind::CombatStarted { .. } => self.0.clear(),
            _ => {}
        }
    }

    /// Who walked to `mark`, and from where.
    pub fn to<'a>(&'a self, mark: &'a Handle) -> impl Iterator<Item = (&'a Handle, &'a PointFt)> {
        self.0
            .iter()
            .filter(move |(_, (at, _))| at == mark)
            .map(|(who, (_, from))| (who, from))
    }
}

/// The illusions `state` says have no place yet; none in a fight, where nobody minds a mark.
pub fn unplaced(state: &State) -> &[UnplacedIllusion] {
    match state {
        State::Dm {
            mode: Mode::Explore,
            unplaced_illusions,
            ..
        } => unplaced_illusions,
        _ => &[],
    }
}

/// The reminder that `illusion` has no place yet.
pub fn lay_line(illusion: &UnplacedIllusion) -> BriefingLine {
    BriefingLine::LayIllusion {
        by: illusion.by.0.clone(),
        spell: illusion.name.clone(),
        feet: illusion.within_ft,
    }
}

/// The reminders a wake that tells `told` needs: one for each illusion cast in it that `state`
/// says has no place yet. Any other cast, and one told before, needs none.
pub fn lay_lines(told: &[Event], state: &State) -> Vec<BriefingLine> {
    unplaced(state)
        .iter()
        .filter(|i| {
            told.iter().any(|e| {
                matches!(&e.kind, EventKind::EffectStarted { target, effect, .. }
                    if *target == i.by && *effect == i.effect)
            })
        })
        .map(lay_line)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn kind(v: serde_json::Value) -> EventKind {
        serde_json::from_value(v).expect("an event kind")
    }

    fn walk(actor: &str, x: f32, mark: Option<&str>) -> EventKind {
        let at = |x: f32| json!({"x_ft": x, "y_ft": 0.0, "z_ft": 0.0});
        let mut v = json!({"kind": "moved", "actor": actor, "from": at(x), "to": at(0.0)});
        if let Some(mark) = mark {
            v["mark"] = json!(mark);
        }
        kind(v)
    }

    fn at_squeal(came: &Came) -> Vec<(String, f32)> {
        came.to(&Handle("squeal".into()))
            .map(|(who, from)| (who.0.clone(), from.x_ft))
            .collect()
    }

    #[test]
    fn a_walk_to_a_mark_is_kept_until_its_walker_leaves() {
        let mut came = Came::default();
        came.note(&walk("wolf_1", 30.0, Some("squeal")));
        came.note(&walk("wolf_2", 35.0, Some("squeal")));
        came.note(&walk("bren", 10.0, None));
        // A second step to the same mark is no new way.
        came.note(&walk("wolf_1", 1.0, Some("squeal")));
        assert_eq!(
            at_squeal(&came),
            [("wolf_1".into(), 30.0), ("wolf_2".into(), 35.0)]
        );
        came.note(&walk("wolf_1", 2.0, None));
        assert_eq!(at_squeal(&came), [("wolf_2".into(), 35.0)]);
        came.note(&kind(
            json!({"kind": "mark_gone", "mark": "squeal", "name": "a squeal"}),
        ));
        assert!(at_squeal(&came).is_empty());
    }

    #[test]
    fn a_fight_and_a_new_scene_forget_who_came() {
        for end in [
            json!({"kind": "combat_started", "participants": []}),
            json!({"kind": "scene_loaded", "scene_id": "s2", "mode": "explore"}),
        ] {
            let mut came = Came::default();
            came.note(&walk("wolf_1", 30.0, Some("squeal")));
            came.note(&kind(end));
            assert!(at_squeal(&came).is_empty());
        }
    }
}
