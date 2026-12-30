//! A told illusion's mark at the table (AGT-209, decision 0171, protocol §4.24): who walked to one
//! and from where, for the seat's map, and the reminder that a cast has no place yet.

use std::collections::BTreeMap;

use nat20_api_contract::{Event, EventKind, Handle, Mode, PointFt, State, UnplacedIllusion};
use nat20_seat_contract::BriefingLine;
use serde::{Deserialize, Serialize};

/// Who stands at a mark because they walked to it, with where each set out from.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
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

/// The illusion of `unplaced` that `by` means to lay: the one they hold up, or the one `spell`
/// names. Each spell has its own reach and its own end, so of two none is guessed; the refusal
/// names what there is.
pub fn to_lay<'a>(
    unplaced: &'a [UnplacedIllusion],
    by: &str,
    spell: &str,
) -> Result<&'a UnplacedIllusion, String> {
    let theirs: Vec<&UnplacedIllusion> = unplaced.iter().filter(|u| u.by.0 == by).collect();
    if theirs.is_empty() {
        return Err(format!(
            "{by} holds up no illusion that still needs a place: the spell is cast first, and \
             what it put somewhere stays there until it is cast again"
        ));
    }
    let named =
        |u: &&&UnplacedIllusion| spell.is_empty() || u.name.to_lowercase() == spell.to_lowercase();
    match theirs.iter().filter(named).collect::<Vec<_>>()[..] {
        [one] => Ok(one),
        _ => {
            let names: Vec<&str> = theirs.iter().map(|u| u.name.as_str()).collect();
            Err(format!(
                "say in spell which of {by}'s illusions this is: {}",
                names.join(" or ")
            ))
        }
    }
}

/// How near a mark somebody stands for the Narrator to be told of them, in feet.
const BESIDE_FT: f32 = 10.0;

/// Who stands by `mark` without minding it, as the end of a tool's answer: a sound laid at the
/// party's feet brings whoever heeds it there, and the Narrator says so. Empty when nobody does.
pub fn beside(state: &State, mark: &str) -> String {
    let State::Dm {
        creatures, marks, ..
    } = state
    else {
        return String::new();
    };
    let Some(mark) = marks.iter().find(|m| m.handle.0 == mark) else {
        return String::new();
    };
    let near: Vec<String> = creatures
        .iter()
        .filter(|c| !mark.noticed.contains(&c.handle))
        .filter_map(|c| {
            let (dx, dy) = (
                c.position_ft.x_ft - mark.position_ft.x_ft,
                c.position_ft.y_ft - mark.position_ft.y_ft,
            );
            let feet = dx.hypot(dy);
            (feet <= BESIDE_FT).then(|| format!("{} ({feet:.0} ft)", c.handle.0))
        })
        .collect();
    if near.is_empty() {
        String::new()
    } else {
        format!(", right by {}", near.join(", "))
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
    fn of_two_illusions_the_named_one_is_laid() {
        let held = |by: &str, name: &str, within_ft: u32| UnplacedIllusion {
            by: Handle(by.into()),
            effect: format!("nat20_core::effect.{name}"),
            name: name.into(),
            within_ft,
        };
        let both = [
            held("ilsa", "Silent Image", 60),
            held("kit", "Minor Illusion", 30),
            held("kit", "Silent Image", 60),
        ];
        let laid = |by, spell| to_lay(&both, by, spell).map(|u| u.within_ft);
        assert_eq!(laid("kit", "silent image"), Ok(60));
        assert_eq!(laid("kit", "Minor Illusion"), Ok(30));
        assert_eq!(laid("ilsa", ""), Ok(60));
        for spell in ["", "Phantasmal Force"] {
            let why = laid("kit", spell).expect_err("not guessed");
            assert!(why.ends_with("Minor Illusion or Silent Image"), "{why}");
        }
        let why = laid("bren", "").expect_err("nothing cast");
        assert!(why.contains("the spell is cast first"), "{why}");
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
