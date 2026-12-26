//! Which roll used an ended effect up (CON-112), for `effect_ended.roll`. Core says that an
//! effect is gone and not why, so the roll is found by what it shows of the effect.

use nat20_api_contract::RollOutcome;

use super::*;

impl Game {
    /// The roll that used an ended effect up: the first one logged since the last look, by the
    /// creature under the effect or against it, that shows the effect's part in it and is not
    /// already named by the end of another such effect (each of Mirror Image's three is one).
    /// Its key, which the session swaps for the roll's id.
    pub(super) fn roll_that_used(
        &self,
        effect: &conditions::EffectSnap,
        on: &Handle,
    ) -> Option<RollId> {
        let named = |key: &RollId| {
            self.pending.iter().any(|e| {
                matches!(&e.kind, EventKind::EffectEnded { target, effect: id, roll: Some(roll), .. }
                    if target == on && *id == effect.line.id && roll == key)
            })
        };
        self.pending.iter().find_map(|e| {
            let EventKind::Roll { roll } = &e.kind else {
                return None;
            };
            let RollView::Full { id, .. } = roll else {
                return None;
            };
            let used = used_by(&effect.line.id, effect.until_roll.as_deref(), on, roll);
            (used && !named(id)).then(|| id.clone())
        })
    }
}

/// Whether `roll` used up the effect `id` on the creature `on`. An effect that a d20 roll ends
/// (`until_roll`, core's id of it) shows in that roll: it gave Advantage or Disadvantage, or a
/// die or number of its own. Three leave no such mark, and are known by the kind of roll.
fn used_by(id: &str, until_roll: Option<&str>, on: &Handle, roll: &RollView) -> bool {
    let RollView::Full {
        kind,
        roller,
        target,
        dice,
        modifiers,
        outcome,
        advantage_sources,
        ..
    } = roll
    else {
        return false;
    };
    let by = roller == on;
    let against = target.as_ref() == Some(on);
    match id {
        // The images' own dice, which say that one was hit.
        "spell/mirror_image" => {
            by && *kind == RollKind::MirrorImage && *outcome == RollOutcome::Success
        }
        // It adds to AC, and the first attack that hits bursts it.
        "item/soap_bubble" => {
            against
                && *kind == RollKind::Attack
                && matches!(outcome, RollOutcome::Hit | RollOutcome::CriticalHit)
        }
        // Any skill check spends it; its die is for Arcana and History alone.
        "item/forbidden_text" => by && *kind == RollKind::SkillCheck,
        _ => until_roll.is_some_and(|effect| {
            (by || against)
                && advantage_sources
                    .iter()
                    .chain(dice.iter().map(|d| &d.source))
                    .chain(modifiers.iter().map(|m| &m.source))
                    .any(|source| names_effect(source, effect))
        }),
    }
}

/// Whether a roll's source ("Effect: nat20_core::effect.mastery.sap (disadvantage)") is `effect`.
fn names_effect(source: &str, effect: &str) -> bool {
    source
        .split_once(": ")
        .is_some_and(|(_, rest)| rest.split(" (").next() == Some(effect))
}

#[cfg(test)]
mod tests {
    use nat20_api_contract::{AdvantageState, DiceRolled};

    use super::*;

    fn roll(kind: RollKind, roller: &str, target: Option<&str>, outcome: RollOutcome) -> RollView {
        RollView::Full {
            id: RollId("k1".into()),
            kind,
            label: "a roll".into(),
            roller: Handle(roller.into()),
            target: target.map(|t| Handle(t.into())),
            dice: Vec::new(),
            modifiers: Vec::new(),
            total: 12,
            against: None,
            outcome,
            advantage: AdvantageState::Normal,
            dc_source: None,
            advantage_sources: Vec::new(),
        }
    }

    /// A roll that bears the effect's mark used it up; the same roll without the mark, or one of
    /// somebody else's, did not.
    #[test]
    fn a_roll_that_shows_the_effect_used_it_up() {
        let bren = Handle("bren".into());
        let effect = "nat20_core::effect.item.wood_woad_whispers";
        let source = format!("Effect: {effect}");
        let uses = |roll: &RollView| used_by("item/wood_woad_whispers", Some(effect), &bren, roll);
        let plain = roll(RollKind::SkillCheck, "bren", None, RollOutcome::Success);
        assert!(!uses(&plain));

        let mut with_a_die = plain.clone();
        if let RollView::Full { dice, .. } = &mut with_a_die {
            dice.push(DiceRolled {
                source: source.clone(),
                dice: "1d4".into(),
                results: vec![3],
                kept: 3,
            });
        }
        assert!(uses(&with_a_die));

        let mut with_advantage = plain;
        if let RollView::Full {
            advantage_sources, ..
        } = &mut with_advantage
        {
            advantage_sources.push(format!("{source} (advantage)"));
        }
        assert!(uses(&with_advantage));

        let mut anothers = with_a_die;
        if let RollView::Full { roller, .. } = &mut anothers {
            *roller = Handle("ilsa".into());
        }
        assert!(!uses(&anothers));
    }

    /// The three that leave no mark on the roll: only the kind of roll that ends each does.
    #[test]
    fn a_roll_that_ends_an_effect_without_a_mark_is_known_by_its_kind() {
        let bren = Handle("bren".into());
        let uses = |id, roll: &RollView| used_by(id, None, &bren, roll);
        let images = |outcome| roll(RollKind::MirrorImage, "bren", None, outcome);
        assert!(uses("spell/mirror_image", &images(RollOutcome::Success)));
        assert!(!uses("spell/mirror_image", &images(RollOutcome::Failure)));

        let attack = |outcome| roll(RollKind::Attack, "goblin", Some("bren"), outcome);
        assert!(uses("item/soap_bubble", &attack(RollOutcome::Hit)));
        assert!(uses("item/soap_bubble", &attack(RollOutcome::CriticalHit)));
        assert!(!uses("item/soap_bubble", &attack(RollOutcome::Miss)));
        assert!(!uses("spell/mirror_image", &attack(RollOutcome::Hit)));

        let check = roll(RollKind::SkillCheck, "bren", None, RollOutcome::Failure);
        assert!(uses("item/forbidden_text", &check));
        assert!(!uses("item/forbidden_text", &attack(RollOutcome::Hit)));
    }
}
