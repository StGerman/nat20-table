//! Whether a creature may be its own target (API-82).

use nat20_core::{
    components::{
        actions::action::{
            Action, ActionCondition, ActionContext, ActionKind, ActionPayloadComponent,
        },
        effects::effect::EffectKind,
        id::ActionId,
    },
    registry::registry::{EffectsRegistry, SpellsRegistry},
};

/// Actions that are no spell and that the actor may take on itself as well as on a creature beside
/// it: core's default ones that tend a creature a web or Ensnaring Strike's vines hold, or an
/// infernal wound hurts (core #149, #153, #257), and the Paladin's Lay On Hands, whose touch may
/// be their own.
const ON_SELF_TOO: [&str; 4] = [
    "nat20_core::action.attack_web",
    "nat20_core::action.break_ensnaring_vines",
    "nat20_core::action.paladin.lay_on_hands",
    "nat20_core::action.stanch_infernal_wound",
];

/// Whether the actor itself is a target of the action, where core's own target rules allow it: a
/// spell that only helps (Cure Wounds, Bless, Mage Armor; SRD 5.2.1 lets a caster choose
/// themself unless the spell says otherwise), an item it can drink, or an action that tends what
/// holds or hurts it (a web, a wound).
pub(super) fn may_take_on_self(action_id: &ActionId, context: &ActionContext) -> bool {
    if let Some(spell) = &context.spell {
        return SpellsRegistry::get(&spell.id).is_some_and(|s| only_helps(s.action()));
    }
    context.carried_item().is_some() || ON_SELF_TOO.contains(&action_id.to_string().as_str())
}

/// Whether nothing the action does, in any of its variants, is meant for a foe: no attack roll,
/// saving throw or damage, and no effect that core calls a debuff.
fn only_helps(action: &Action) -> bool {
    let variants = match &action.kind {
        ActionKind::Variant { variants, .. } => variants.iter().map(Some).collect(),
        ActionKind::Standard { .. } => vec![None],
        ActionKind::Reaction { .. } => return false,
    };
    variants
        .into_iter()
        .flat_map(|variant| action.kind.phases(variant))
        .all(|phase| {
            !matches!(
                phase.condition,
                ActionCondition::AttackRoll(_) | ActionCondition::SavingThrow(_)
            ) && phase.payload.components().iter().all(|part| match part {
                ActionPayloadComponent::Damage { .. } => false,
                ActionPayloadComponent::Effect(laid) => EffectsRegistry::get(&laid.effect_id)
                    .is_some_and(|effect| effect.kind == EffectKind::Buff),
                _ => true,
            })
        })
}

#[cfg(test)]
mod tests {
    use nat20_core::components::id::SpellId;

    use super::*;

    /// The SRD's own words say who a spell may take: these let a caster choose themself, and
    /// those are cast at a foe.
    #[test]
    fn a_caster_may_help_themself_and_never_harms_themself() {
        let helps = [
            "aid",
            "barkskin",
            "bless",
            "cure_wounds",
            "darkvision",
            "dragons_breath",
            "enhance_ability",
            "guidance",
            "healing_word",
            "heroism",
            "invisibility",
            "lesser_restoration",
            "longstrider",
            "mage_armor",
            "magic_weapon",
            "prayer_of_healing",
            "protection_from_evil_and_good",
            "protection_from_poison",
            "resistance",
            "shield_of_faith",
        ];
        let harms = [
            "bane",
            "blindness_deafness",
            "charm_person",
            "chromatic_orb",
            "command",
            "eldritch_blast",
            "fire_bolt",
            "heat_metal",
            "hex",
            "hold_person",
            "hunters_mark",
            "inflict_wounds",
            "magic_missile",
            "sacred_flame",
            "sorcerous_burst",
            "suggestion",
            "vicious_mockery",
        ];
        let wrong = |only: bool| {
            let names = if only { &helps[..] } else { &harms[..] };
            names
                .iter()
                .filter(|name| {
                    let spell = SpellId::new("nat20_core", format!("spell.{name}"));
                    let spell = SpellsRegistry::get(&spell).expect("a spell of core");
                    only_helps(spell.action()) != only
                })
                .collect::<Vec<_>>()
        };
        assert!(wrong(true).is_empty(), "refused: {:?}", wrong(true));
        assert!(wrong(false).is_empty(), "taken: {:?}", wrong(false));
    }
}
